use crate::specs::spec_name;
use crate::{Node, Spec};
use kryvon_types::{core::Capacity, prelude::*};

pub struct InsufficientReward;
impl Spec for InsufficientReward {
    fn before_run(&self) -> Vec<Node> {
        let mut node = Node::new(spec_name(self), "node1");
        node.start();
        vec![node]
    }
    fn run(&self, nodes: &mut Vec<Node>) {
        let node = &nodes[0];
        node.mine(11);
        let block = node.new_block_builder(None, None, None).build();
        let cellbase = &block.transactions()[0];
        assert_eq!(cellbase.outputs_capacity().unwrap().as_u64(), 8_500_000_000);
        let output = cellbase
            .outputs()
            .get(0)
            .unwrap()
            .as_builder()
            .capacity(Capacity::shannons(8_499_999_999))
            .build();
        let wrong = cellbase
            .as_advanced_builder()
            .set_outputs(vec![output])
            .build();
        let candidate = block
            .as_advanced_builder()
            .set_transactions(vec![wrong])
            .build();
        assert!(
            node.rpc_client()
                .submit_block("".into(), candidate.data().into())
                .is_err()
        );
        let omitted = cellbase
            .as_advanced_builder()
            .set_outputs(vec![])
            .set_outputs_data(vec![])
            .build();
        let candidate = block
            .as_advanced_builder()
            .set_transactions(vec![omitted])
            .build();
        assert!(
            node.rpc_client()
                .submit_block("".into(), candidate.data().into())
                .is_err()
        );
        assert!(
            node.rpc_client()
                .submit_block("".into(), block.data().into())
                .is_ok()
        );
    }
}
