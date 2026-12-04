use crate::utils::{build_compact_block, wait_until};
use crate::{Net, Node, Spec};
use kryvon_network::SupportProtocols;

pub struct LastCommonHeaderForPeerWithWorseChain;

impl Spec for LastCommonHeaderForPeerWithWorseChain {
    // As for the peers of which main chain is worse than ours, we should ensure the
    // last_common_header updating as well.
    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];

        // Node0's main chain tip is 5
        node0.mine(5);
        let worse = (1..=4)
            .map(|number| node0.get_block_by_number(number))
            .collect::<Vec<_>>();

        // Net relay blocks[1..4] to node0, let node0 knows our best chain is at 4.
        let mut net = Net::new(
            self.name(),
            node0.consensus(),
            vec![SupportProtocols::Sync, SupportProtocols::RelayV3],
        );
        net.connect(node0);
        for block in worse {
            net.send(
                node0,
                SupportProtocols::RelayV3,
                build_compact_block(&block),
            );
        }

        // peer.last_common_header is expect to be advanced to peer.best_known_header
        let last_common_header_synced = wait_until(20, || {
            let peers = node0.rpc_client().get_peers();
            peers.len() == 1
                && peers[0]
                    .sync_state
                    .as_ref()
                    .is_some_and(|state| state.last_common_header_number == Some(4.into()))
        });
        assert!(last_common_header_synced);
    }
}
