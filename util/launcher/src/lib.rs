//! KRYVON launcher.
//!
//! kryvon launcher is helps to launch kryvon node.

use kryvon_app_config::{
    BlockAssemblerConfig, ExitCode, RpcConfig, RpcModule, RunArgs, SupportProtocol,
};
use kryvon_async_runtime::Handle;
use kryvon_block_filter::filter::BlockFilter as BlockFilterService;
use kryvon_build_info::Version;
use kryvon_chain::ChainController;
use kryvon_channel::Receiver;
use kryvon_light_client_protocol_server::LightClientProtocol;
use kryvon_logger::{error, info, warn};
use kryvon_network::Error;
use kryvon_network::{
    Flags, KRYVONProtocol, NetworkController, NetworkService, NetworkState, SupportProtocols,
    network::TransportType, observe_listen_port_occupancy,
};
use kryvon_onion::OnionServiceConfig;
use kryvon_rpc::{RpcServer, ServiceBuilder};
use kryvon_shared::shared_builder::{SharedBuilder, SharedPackage};
use kryvon_shared::{ChainServicesBuilder, Shared};
use kryvon_store::ChainDB;
use kryvon_sync::{BlockFilter, NetTimeProtocol, Relayer, SyncShared, Synchronizer};
use kryvon_tx_pool::service::TxVerificationResult;
use kryvon_types::prelude::*;
use kryvon_verification::GenesisVerifier;
use kryvon_verification_traits::Verifier;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

/// Kryvon launcher is helps to launch kryvon node.
pub struct Launcher {
    /// cli `run` subcommand parsed args
    pub args: RunArgs,
    /// kryvon node version
    pub version: Version,
    /// kryvon global runtime handle
    pub async_handle: Handle,
    /// rpc global runtime handle
    pub rpc_handle: Handle,
}

impl Launcher {
    /// Construct new Launcher from cli args
    pub fn new(args: RunArgs, version: Version, async_handle: Handle, rpc_handle: Handle) -> Self {
        Launcher {
            args,
            version,
            async_handle,
            rpc_handle,
        }
    }

    /// Sanitize block assembler config
    pub fn sanitize_block_assembler_config(
        &self,
    ) -> Result<Option<BlockAssemblerConfig>, ExitCode> {
        let block_assembler_config = if let Some(mut block_assembler) =
            self.args.config.block_assembler.clone()
        {
            if block_assembler
                .notify_auth_token
                .as_deref()
                .is_some_and(|token| token.trim().is_empty() || token.trim() != token)
            {
                eprintln!(
                    "block_assembler.notify_auth_token must be non-empty and contain no leading or trailing whitespace"
                );
                return Err(ExitCode::Config);
            }

            let output = kryvon_types::packed::CellOutput::new_builder()
                .lock(
                    kryvon_types::packed::Script::new_builder()
                        .code_hash(block_assembler.code_hash.clone())
                        .hash_type(kryvon_types::core::ScriptHashType::from(
                            block_assembler.hash_type,
                        ))
                        .args(block_assembler.args.clone())
                        .build(),
                )
                .build();
            if kryvon_crypto::transaction::validate_payment_output(&output).is_ok() {
                if block_assembler.use_binary_version_as_message_prefix {
                    block_assembler.binary_version = self.version.long();
                }
                Some(block_assembler)
            } else {
                warn!(
                    "Miner is disabled because block assembler uses a non-recommended lock format. \
                     Configure a native SQIsign recipient in kryvon.toml"
                );

                None
            }
        } else {
            info!("Miner is disabled; edit kryvon.toml to enable it");

            None
        };
        Ok(block_assembler_config)
    }

    fn write_chain_spec_hash(&self, store: &ChainDB) -> Result<(), ExitCode> {
        store
            .put_chain_spec_hash(&self.args.chain_spec_hash)
            .map_err(|err| {
                eprintln!(
                    "store.put_chain_spec_hash {} error: {}",
                    self.args.chain_spec_hash, err
                );
                ExitCode::IO
            })
    }

    // internal check
    // panic immediately if migration_version is none
    fn assert_migrate_version_is_some(&self, shared: &Shared) {
        let store = shared.store();
        assert!(store.get_migration_version().is_some());
    }

    fn check_spec(&self, shared: &Shared) -> Result<(), ExitCode> {
        let store = shared.store();
        let stored_spec_hash = store.get_chain_spec_hash();

        if let Some(stored_hash) = stored_spec_hash {
            if stored_hash == self.args.chain_spec_hash {
                // stored == configured
                // do nothing
            } else if let Some((legacy_hash, activation)) = &self.args.mainnet_asert_upgrade
                && &stored_hash == legacy_hash
            {
                let tip = shared.snapshot().tip_number();
                if tip >= *activation {
                    eprintln!(
                        "Mainnet spec upgrade requires a tip below {activation}. Stored tip is {tip}."
                    );
                    return Err(ExitCode::Config);
                }
                self.write_chain_spec_hash(store)?;
                eprintln!("Updated the stored mainnet spec for ASERT at height {activation}");
            } else if self.args.overwrite_chain_spec {
                // stored != configured with --overwrite-spec
                self.write_chain_spec_hash(store)?;
                info!(
                    "Overwrite chain spec hash from {} to {}",
                    stored_hash, self.args.overwrite_chain_spec,
                );
            } else if self.args.skip_chain_spec_check {
                // stored != configured with --skip-spec-check
                // do nothing
            } else {
                // stored != configured
                eprintln!(
                    "chain_spec_hash mismatch: Config({}), storage({}). \
                        If the two chains are compatible, pass command line argument --skip-spec-check; \
                        otherwise, pass --overwrite-spec to enforce overriding the stored chain spec with the configured one.",
                    self.args.chain_spec_hash, stored_hash
                );
                return Err(ExitCode::Config);
            }
        } else {
            // fresh yet
            self.write_chain_spec_hash(store)?;
            info!("Touch chain spec hash: {}", self.args.chain_spec_hash);
        }
        Ok(())
    }

    fn verify_genesis(&self, shared: &Shared) -> Result<(), ExitCode> {
        GenesisVerifier::new()
            .verify(shared.consensus())
            .map_err(|err| {
                eprintln!("genesis error: {err}");
                ExitCode::Config
            })
    }

    /// Build shared
    pub fn build_shared(
        &self,
        block_assembler_config: Option<BlockAssemblerConfig>,
    ) -> Result<(Shared, SharedPackage), ExitCode> {
        self.async_handle.block_on(observe_listen_port_occupancy(
            &self.args.config.network.listen_addresses,
        ))?;

        let shared_builder = SharedBuilder::new(
            &self.args.config.bin_name,
            self.args.config.root_dir.as_path(),
            &self.args.config.db,
            Some(self.args.config.ancient.clone()),
            self.async_handle.clone(),
            self.args.consensus.clone(),
        )?;

        let (shared, pack) = shared_builder
            .tx_pool_config(self.args.config.tx_pool.clone())
            .notify_config(self.args.config.notify.clone())
            .store_config(self.args.config.store)
            .sync_config(self.args.config.network.sync.clone())
            .header_map_tmp_dir(self.args.config.tmp_dir.clone())
            .block_assembler_config(block_assembler_config)
            .fee_estimator_config(self.args.config.fee_estimator.clone())
            .build()?;

        // internal check migrate_version
        self.assert_migrate_version_is_some(&shared);

        // Verify genesis every time starting node
        self.verify_genesis(&shared)?;
        self.check_spec(&shared)?;

        Ok((shared, pack))
    }

    /// Start chain service, return ChainController
    pub fn start_chain_service(
        &self,
        shared: &Shared,
        chain_services_builder: ChainServicesBuilder,
    ) -> ChainController {
        let chain_controller = kryvon_chain::start_chain_services(chain_services_builder);
        info!("chain genesis hash: {:#x}", shared.genesis_hash());
        chain_controller
    }

    fn adjust_rpc_config(&self) -> RpcConfig {
        let mut config = self.args.config.rpc.clone();
        if self.args.indexer && !config.indexer_enable() {
            config.modules.push(RpcModule::Indexer);
        }
        if self.args.rich_indexer && !config.rich_indexer_enable() {
            config.modules.push(RpcModule::RichIndexer);
        }
        config
    }

    /// Check indexer config
    pub fn check_indexer_config(&self) -> Result<(), ExitCode> {
        // check if indexer and rich-indexer are both set
        if (self.args.indexer || self.args.config.rpc.indexer_enable())
            && (self.args.rich_indexer || self.args.config.rpc.rich_indexer_enable())
        {
            eprintln!("Config Error: indexer and rich-indexer cannot be both set");
            return Err(ExitCode::Config);
        }
        Ok(())
    }

    /// start block filter service
    pub fn start_block_filter(&self, shared: &Shared) {
        if self
            .args
            .config
            .network
            .support_protocols
            .contains(&SupportProtocol::Filter)
        {
            BlockFilterService::new(shared.clone()).start();
        }
    }

    /// Start onion service
    pub fn start_onion_service(&self, network_controller: NetworkController) -> Result<(), Error> {
        if !self.args.config.network.onion.listen_on_onion {
            info!(
                "onion_config.listen_on_onion is false, KRYVON won't listen on the onion hidden network"
            );
            return Ok(());
        }
        let onion_config = self.args.config.network.onion.clone();

        if onion_config.onion_server.is_none() && self.args.config.network.proxy.proxy_url.is_none()
        {
            info!(
                "Neither onion_server nor proxy_url is set in the config file, KRYVON won't listen on the onion hidden network"
            );
            return Ok(());
        }

        let p2p_listen_address: SocketAddr = {
            match onion_config.p2p_listen_address {
                Some(p2p_listen_address) => {
                    let p2p_listen_address: SocketAddr =
                        p2p_listen_address.parse().map_err(|err| {
                            Error::Config(format!("Failed to parse p2p_listen_address: {}", err))
                        })?;
                    // p2p_listen_address's port shouldn't be 0
                    if p2p_listen_address.port() == 0 {
                        return Err(Error::Config(
                            "[network.onion].p2p_listen_address's port shouldn't be 0".to_string(),
                        ));
                    }
                    p2p_listen_address
                }
                None => {
                    if let Some(port) = {
                        self.args
                            .config
                            .network
                            .listen_addresses
                            .iter()
                            .find_map(|addr| {
                                use kryvon_network::multiaddr::Protocol;

                                let mut iter = addr.iter();
                                if let (Some(Protocol::Ip4(ip)), Some(Protocol::Tcp(port))) =
                                    (iter.next(), iter.next())
                                    && (ip == Ipv4Addr::new(0, 0, 0, 0)
                                        || ip == Ipv4Addr::new(127, 0, 0, 1))
                                {
                                    return Some(port);
                                }

                                None
                            })
                    } {
                        SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), port)
                    } else {
                        warn!(
                            "No suitable IPv4 listen address with host 0.0.0.0 or 127.0.0.1 was found in `[network].listen_addresses`."
                        );
                        SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 8115)
                    }
                }
            }
        };

        {
            // check tor_controller is listening
            let tor_controller_addr = onion_config.tor_controller.parse().map_err(|err| {
                Error::Config(format!("Failed to parse tor_controller address: {}", err))
            })?;
            match std::net::TcpStream::connect_timeout(
                &tor_controller_addr,
                std::time::Duration::from_secs(2),
            ) {
                Ok(_c) => {
                    info!(
                        "KRYVON has confirmed that onion_config.tor_controller is listening on {}, trying to listen on the onion hidden network by the tor_controller",
                        onion_config.tor_controller
                    );
                }
                Err(_err) => {
                    error!(
                        "tor_controller is not listening on {}, KRYVON won't try to listen on the onion hidden network",
                        tor_controller_addr
                    );
                    return Ok(());
                }
            }
        }

        let onion_service_config: OnionServiceConfig = OnionServiceConfig {
            onion_private_key_path: onion_config.onion_private_key_path.unwrap_or(
                self.args
                    .config
                    .network
                    .onion_private_key_path()
                    .display()
                    .to_string(),
            ),
            tor_controller: onion_config.tor_controller,
            tor_password: onion_config.tor_password,
            p2p_listen_address,
            onion_external_port: onion_config.onion_external_port,
        };
        let (onion_service, onion_service_addr) = kryvon_onion::onion_service::OnionService::new(
            self.async_handle.clone(),
            onion_service_config,
            network_controller.node_id(),
        )
        .map_err(|err| Error::Config(format!("Failed to create onion service: {}", err)))?;

        self.async_handle.spawn(async move {
            match onion_service
                .start(network_controller, onion_service_addr)
                .await
            {
                Ok(()) => {}
                Err(err) => error!(
                    "KRYVON failed to start listening on the onion hidden network: {}",
                    err
                ),
            }
        });
        Ok(())
    }

    /// Start network service and rpc serve
    pub fn start_network_and_rpc(
        &self,
        shared: &Shared,
        chain_controller: ChainController,
        miner_enable: bool,
        relay_tx_receiver: Receiver<TxVerificationResult>,
    ) -> NetworkController {
        let sync_shared = Arc::new(SyncShared::new(
            shared.clone(),
            self.args.config.network.sync.clone(),
            relay_tx_receiver,
        ));
        let network_state = Arc::new(
            NetworkState::from_config(self.args.config.network.clone())
                .expect("Init network state failed"),
        );

        // Sync is a core protocol, user cannot disable it via config
        let synchronizer = Synchronizer::new(chain_controller.clone(), Arc::clone(&sync_shared));
        let mut protocols = vec![KRYVONProtocol::new_with_support_protocol(
            SupportProtocols::Sync,
            Box::new(synchronizer),
            Arc::clone(&network_state),
        )];

        let support_protocols = &self.args.config.network.support_protocols;
        let mut flags = Flags::all();

        if support_protocols.contains(&SupportProtocol::Relay) {
            let relayer_v3 = Relayer::new(chain_controller.clone(), Arc::clone(&sync_shared));

            protocols.push(KRYVONProtocol::new_with_support_protocol(
                SupportProtocols::RelayV3,
                Box::new(relayer_v3),
                Arc::clone(&network_state),
            ));
        } else {
            flags.remove(Flags::RELAY);
        }

        if support_protocols.contains(&SupportProtocol::Filter) {
            let filter = BlockFilter::new(Arc::clone(&sync_shared));

            protocols.push(
                KRYVONProtocol::new_with_support_protocol(
                    SupportProtocols::Filter,
                    Box::new(filter),
                    Arc::clone(&network_state),
                )
                .compress(false),
            );
        } else {
            flags.remove(Flags::BLOCK_FILTER);
        }

        if support_protocols.contains(&SupportProtocol::Time) {
            let net_timer = NetTimeProtocol::default();
            protocols.push(KRYVONProtocol::new_with_support_protocol(
                SupportProtocols::Time,
                Box::new(net_timer),
                Arc::clone(&network_state),
            ));
        }

        if support_protocols.contains(&SupportProtocol::LightClient) {
            let light_client = LightClientProtocol::new(shared.clone());
            protocols.push(KRYVONProtocol::new_with_support_protocol(
                SupportProtocols::LightClient,
                Box::new(light_client),
                Arc::clone(&network_state),
            ));
        } else {
            flags.remove(Flags::LIGHT_CLIENT);
        }

        let required_protocol_ids = vec![SupportProtocols::Sync.protocol_id()];

        let network_controller = NetworkService::new(
            Arc::clone(&network_state),
            protocols,
            required_protocol_ids,
            (
                shared.consensus().identify_name(),
                self.version.to_string(),
                flags,
            ),
            TransportType::Tcp,
        )
        .start(shared.async_handle())
        .expect("Start network service failed");

        let rpc_config = self.adjust_rpc_config();
        let mut builder = ServiceBuilder::new(&rpc_config)
            .enable_chain(shared.clone())
            .enable_pool(shared.clone())
            .enable_miner(
                shared.clone(),
                network_controller.clone(),
                chain_controller.clone(),
                miner_enable,
            )
            .enable_net(
                network_controller.clone(),
                sync_shared,
                Arc::new(chain_controller.clone()),
            )
            .enable_stats(shared.clone())
            .enable_experiment(shared.clone())
            .enable_integration_test(shared.clone(), network_controller.clone(), chain_controller)
            .enable_terminal(shared.clone(), network_controller.clone())
            .enable_indexer(
                shared.clone(),
                &self.args.config.db,
                &self.args.config.indexer,
            )
            .enable_debug();
        builder.enable_subscription(shared.clone());
        let io_handler = builder.build();

        let _rpc = RpcServer::new(rpc_config, io_handler, self.rpc_handle.clone());

        if let Err(err) = self.start_onion_service(network_controller.clone()) {
            error!("Failed to start onion service: {}", err);
        }

        network_controller
    }
}
