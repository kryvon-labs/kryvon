use crate::{Node, Spec, node::waiting_for_sync_with_timeout};
use kryvon_chain_spec::consensus::MIN_BLOCK_INTERVAL;
use kryvon_types::{packed, prelude::*};

pub struct InboundMinedDuringSync;

impl Spec for InboundMinedDuringSync {
    crate::setup!(num_nodes: 2);

    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];
        let node1 = &nodes[1];

        node0.mine(1);
        node1.mine(1);

        // node0 is outbound
        // node1 is inbound
        node0.connect(node1);

        node0.mine(2000);
        let template = node1.rpc_client().get_block_template(None, None, None);
        let block = packed::Block::from(template).into_view();
        node1.submit_block(&block);
        kryvon_logger::debug!("node1 submit block-{}", block.number());

        waiting_for_sync_with_timeout(nodes, 3 * MIN_BLOCK_INTERVAL);
    }
}
pub struct OutboundMinedDuringSync;

impl Spec for OutboundMinedDuringSync {
    crate::setup!(num_nodes: 2);

    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];
        let node1 = &nodes[1];

        node0.mine(1);
        node1.mine(1);

        // node0 is outbound
        // node1 is inbound
        node1.connect(node0);

        node0.mine(2000);
        let template = node1.rpc_client().get_block_template(None, None, None);
        let block = packed::Block::from(template).into_view();
        node1.submit_block(&block);
        kryvon_logger::debug!("node1 submit block-{}", block.number());

        waiting_for_sync_with_timeout(nodes, 3 * MIN_BLOCK_INTERVAL);
    }
}

pub struct InboundSync;

impl Spec for InboundSync {
    crate::setup!(num_nodes: 2);

    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];
        let node1 = &nodes[1];

        node0.mine(1);
        node1.mine(1);

        // node0 is outbound
        // node1 is inbound
        node0.connect(node1);

        node0.mine(2000);

        waiting_for_sync_with_timeout(nodes, 3 * MIN_BLOCK_INTERVAL);
    }
}
pub struct OutboundSync;

impl Spec for OutboundSync {
    crate::setup!(num_nodes: 2);

    fn run(&self, nodes: &mut Vec<Node>) {
        let node0 = &nodes[0];
        let node1 = &nodes[1];

        node0.mine(1);
        node1.mine(1);

        // node0 is outbound
        // node1 is inbound
        node1.connect(node0);

        node0.mine(2000);

        waiting_for_sync_with_timeout(nodes, 3 * MIN_BLOCK_INTERVAL);
    }
}
