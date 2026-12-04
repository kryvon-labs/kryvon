use crate::node::peer_has_endpoint;
use crate::util::mining::out_ibd_mode;
use crate::utils::wait_until;
use crate::{Node, Spec};

use kryvon_logger::info;

pub struct WhitelistOnSessionLimit;

impl Spec for WhitelistOnSessionLimit {
    crate::setup!(num_nodes: 5);

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        // disable outbound peer service
        config.network.connect_outbound_interval_secs = 0;
        config.network.discovery_local_address = true;
        config.network.max_peers = 2;
        config.network.max_outbound_peers = 1;
        config.network.disable_block_relay_only_connection = true;
    }

    fn run(&self, nodes: &mut Vec<Node>) {
        info!("Running whitelist on session limit");

        out_ibd_mode(nodes);
        // with no whitelist
        let node4 = nodes.pop().unwrap();
        let node3 = nodes.pop().unwrap();
        let node2 = nodes.pop().unwrap();
        let node1 = nodes.pop().unwrap();
        let mut node0 = nodes.pop().unwrap();

        node0.connect(&node1);
        // outbound session will be refused
        node0.connect_uncheck(&node2);
        node0.mine(1);
        node3.connect(&node0);
        // inbound session will be rotated by network partition
        node4.connect_uncheck(&node0);

        let rpc_client0 = node0.rpc_client();
        let is_connect_peer_num_eq_2 = wait_until(10, || {
            let peers = rpc_client0.get_peers();
            peers.len() == 2
                && peers
                    .iter()
                    .any(|peer| peer.is_outbound && peer_has_endpoint(peer, &node1.p2p_listen()))
                && node3.rpc_client().get_peers().is_empty()
                && node4
                    .rpc_client()
                    .get_peers()
                    .iter()
                    .any(|peer| peer_has_endpoint(peer, &node0.p2p_listen()))
        });

        if !is_connect_peer_num_eq_2 {
            panic!("refuse to connect fail");
        }

        // restart node0, set node1 to node0's whitelist
        node0.stop();

        node0.modify_app_config(|config| {
            config.network.whitelist_peers = vec![node1.p2p_address().parse().unwrap()]
        });
        node0.start();

        // with whitelist
        node0.connect(&node2);
        node3.connect(&node0);
        // whitelist will be connected on outbound reach limit
        node0.connect(&node1);

        let rpc_client0 = node0.rpc_client();
        let is_connect_peer_num_eq_3 = wait_until(10, || {
            let peers = rpc_client0.get_peers();
            peers.len() == 3
                && [&node1, &node2].into_iter().all(|node| {
                    peers
                        .iter()
                        .any(|peer| peer.is_outbound && peer_has_endpoint(peer, &node.p2p_listen()))
                })
                && peers.iter().any(|peer| !peer.is_outbound)
        });

        if !is_connect_peer_num_eq_3 {
            panic!("whitelist connect fail");
        }
    }
}
