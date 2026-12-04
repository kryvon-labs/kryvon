use crate::{DEFAULT_TX_PROPOSAL_WINDOW, Node, Spec};
use kryvon_test_chain_utils::always_success_cell;
use kryvon_types::{core::BlockView, prelude::*};

pub struct BootstrapCellbase;

impl Spec for BootstrapCellbase {
    // Since mining reward is delay sent in kryvon, the 0 - PROPOSAL_WINDOW.furthest blocks'
    //    cellbase's outputs is empty, which called as bootstrap_cellbase

    fn run(&self, nodes: &mut Vec<Node>) {
        let node = &nodes[0];

        node.mine(DEFAULT_TX_PROPOSAL_WINDOW.1 + 1);

        let miner = &always_success_cell().2;

        let is_bootstrap_cellbase = |number| {
            let blk: BlockView = node.get_block_by_number(number);
            blk.transactions()[0].is_cellbase()
                && blk.transactions()[0].outputs().as_reader().is_empty()
        };

        (1..=node.get_tip_block_number()).for_each(|number| {
            assert!(
                is_bootstrap_cellbase(number),
                "The {number} block's cellbase should be bootstrap_cellbase"
            );
        });

        node.mine(1);
        let blk = node.get_tip_block();
        assert!(
            blk.transactions()[0].is_cellbase()
                && blk.transactions()[0]
                    .outputs()
                    .as_reader()
                    .get(0)
                    .unwrap()
                    .to_entity()
                    .lock()
                    == *miner,
            "PROPOSAL_WINDOW.furthest + 1 block's cellbase should not be bootstrap_cellbase"
        )
    }
}
