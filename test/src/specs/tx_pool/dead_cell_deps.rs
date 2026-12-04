use crate::util::{
    cell::gen_spendable, check::is_transaction_committed, transaction::always_success_transaction,
};
use crate::utils::assert_send_transaction_fail;
use crate::{Node, Spec};
use kryvon_types::{
    core::{Capacity, TransactionView},
    packed::{CellDep, OutPoint},
    prelude::*,
};

fn payments(node: &Node) -> (TransactionView, TransactionView) {
    let inputs = gen_spendable(node, 2);
    let parent = always_success_transaction(node, &inputs[0]);
    let hash = node.submit_transaction(&parent);
    node.mine_until_transaction_confirm(&hash);

    let amount = Capacity::from(parent.output(0).unwrap().capacity())
        .safe_sub(1000u32)
        .unwrap();
    let spend = node.new_transaction_with_since_capacity(hash.clone(), 0, amount);
    let unsupported = always_success_transaction(node, &inputs[1])
        .as_advanced_builder()
        .cell_dep(
            CellDep::new_builder()
                .out_point(OutPoint::new(hash, 0))
                .build(),
        )
        .build();
    (spend, unsupported)
}

fn rejects_block_with_cell_dep(node: &Node, spend_first: bool) {
    let (spend, unsupported) = payments(node);
    let proposal = crate::utils::propose(node, &[&spend, &unsupported]);
    node.submit_block(&proposal);
    node.mine(node.consensus().tx_proposal_window().closest());

    let txs = if spend_first {
        [&spend, &unsupported]
    } else {
        [&unsupported, &spend]
    };
    let tip = node.get_tip_block().hash();
    let block = crate::utils::commit(node, &txs);
    let error = node
        .rpc_client()
        .submit_block(String::new(), block.data().into())
        .expect_err("block with a cell dependency was accepted");
    assert!(error.to_string().contains("TransactionReader"), "{error}");
    assert!(node.rpc_client().get_block(block.hash()).is_none());
    assert_eq!(node.get_tip_block().hash(), tip);
    node.submit_block(&crate::utils::commit(node, &[&spend]));
    assert!(is_transaction_committed(node, &spend));
}

pub struct CellBeingCellDepThenSpentInSameBlockTestSubmitBlock;

impl Spec for CellBeingCellDepThenSpentInSameBlockTestSubmitBlock {
    fn run(&self, nodes: &mut Vec<Node>) {
        rejects_block_with_cell_dep(&nodes[0], false);
    }
}

pub struct CellBeingSpentThenCellDepInSameBlockTestSubmitBlock;

impl Spec for CellBeingSpentThenCellDepInSameBlockTestSubmitBlock {
    fn run(&self, nodes: &mut Vec<Node>) {
        rejects_block_with_cell_dep(&nodes[0], true);
    }
}

pub struct CellBeingCellDepAndSpentInSameBlockTestGetBlockTemplate;

impl Spec for CellBeingCellDepAndSpentInSameBlockTestGetBlockTemplate {
    fn run(&self, nodes: &mut Vec<Node>) {
        for node in nodes {
            let (spend, unsupported) = payments(node);
            let proposal = crate::utils::propose(node, &[&spend, &unsupported]);
            node.submit_block(&proposal);

            assert_send_transaction_fail(node, &unsupported, "Malformed payment transaction");
            node.submit_transaction(&spend);
            node.mine(node.consensus().tx_proposal_window().closest() + 1);
            assert!(is_transaction_committed(node, &spend));
            assert!(!is_transaction_committed(node, &unsupported));
        }
    }
}

pub struct CellBeingCellDepAndSpentInSameBlockTestGetBlockTemplateMultiple;

impl Spec for CellBeingCellDepAndSpentInSameBlockTestGetBlockTemplateMultiple {
    crate::setup!(num_nodes: 10);

    fn run(&self, nodes: &mut Vec<Node>) {
        CellBeingCellDepAndSpentInSameBlockTestGetBlockTemplate.run(nodes);
    }
}
