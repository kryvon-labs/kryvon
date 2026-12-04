use crate::node::peer_has_endpoint;
use crate::util::mining::out_ibd_mode;
use crate::utils::wait_until;
use crate::{Node, Spec};
use kryvon_network::SupportProtocols;

pub struct Discovery;

impl Spec for Discovery {
    crate::setup!(num_nodes: 3);

    fn run(&self, nodes: &mut Vec<Node>) {
        out_ibd_mode(nodes);
        for i in 0..nodes.len() - 1 {
            nodes[i].connect(&nodes[i + 1]);
        }

        let first = &nodes[0];
        let last = &nodes[nodes.len() - 1];
        let discovery = SupportProtocols::Discovery.protocol_id().value() as u64;
        assert!(
            wait_until(30, || {
                [(first, last), (last, first)]
                    .into_iter()
                    .any(|(node, peer)| {
                        let endpoint = peer.p2p_listen();
                        node.rpc_client().get_peers().iter().any(|connection| {
                            connection.is_outbound
                                && peer_has_endpoint(connection, &endpoint)
                                && connection
                                    .protocols
                                    .iter()
                                    .any(|protocol| protocol.id.value() == discovery)
                        })
                    })
            }),
            "the first and last nodes should form a direct connection through discovery"
        );
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        // enable outbound peer service to connect discovered peers
        config.network.connect_outbound_interval_secs = 1;
        config.network.discovery_local_address = true;
        config.network.discovery_announce_check_interval_secs = Some(1);
    }
}
