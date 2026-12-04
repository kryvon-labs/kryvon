use crate::utils::{
    assert_send_transaction_fail, since_from_absolute_block_number, since_from_absolute_timestamp,
    since_from_relative_block_number, since_from_relative_timestamp,
};
use crate::{Node, Spec};
use kryvon_types::core::Capacity;

pub struct ValidSince;

impl Spec for ValidSince {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node = &nodes[0];
        node.mine_until_out_bootstrap_period();
        let cellbase = node.get_tip_block().transactions()[0].clone();
        let output = cellbase.outputs().get(0).unwrap();
        let amount = Capacity::from(output.capacity())
            .safe_sub(Capacity::shannons(1_000))
            .unwrap();
        node.mine(node.consensus().median_time_block_count() as u64);

        for since in [
            since_from_absolute_block_number(1),
            since_from_absolute_timestamp(1),
            since_from_relative_block_number(0),
            since_from_relative_timestamp(0),
        ] {
            let tx = node.new_transaction_with_since_capacity(cellbase.hash(), since, amount);
            assert_send_transaction_fail(node, &tx, "Malformed payment transaction");
        }

        let payment = node.new_transaction_with_since_capacity(cellbase.hash(), 0, amount);
        let hash = node.submit_transaction(&payment);
        node.mine_until_transaction_confirm(&hash);
    }
}
