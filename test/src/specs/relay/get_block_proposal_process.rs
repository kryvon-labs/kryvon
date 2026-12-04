use crate::util::cell::{as_inputs, as_outputs, gen_spendable};
use crate::{Net, Node, Spec};
use kryvon_network::SupportProtocols;
use kryvon_types::{core::TransactionBuilder, packed, prelude::*};
use std::{collections::HashSet, time::Duration};

pub struct ProposalRespondSizelimit;

const BATCH_BYTES: usize = 1024 * 1024;
const CELLS: usize = 128;

impl Spec for ProposalRespondSizelimit {
    fn run(&self, nodes: &mut Vec<Node>) {
        let node = &nodes[0];
        let cells = gen_spendable(node, CELLS);
        let cells = &cells[..CELLS];
        let mut tx = node.sign_payment(
            TransactionBuilder::default()
                .inputs(as_inputs(cells))
                .outputs(as_outputs(cells))
                .set_outputs_data(vec![packed::Bytes::default(); CELLS])
                .build(),
        );
        let mut ids = HashSet::new();
        let mut payload = 0;
        loop {
            node.submit_transaction(&tx);
            ids.insert(tx.proposal_short_id());
            payload += tx.data().total_size();
            if payload > BATCH_BYTES {
                break;
            }
            let inputs = (0..CELLS as u32)
                .map(|index| packed::CellInput::new(packed::OutPoint::new(tx.hash(), index), 0))
                .collect();
            let next = tx.as_advanced_builder().set_inputs(inputs).build();
            tx = node.sign_payment_from_parents(next, &[&tx]);
        }

        let mut net = Net::new(
            self.name(),
            node.consensus(),
            vec![SupportProtocols::RelayV3],
        );
        net.connect(node);
        let request = packed::GetBlockProposal::new_builder()
            .block_hash(node.get_tip_block().hash())
            .proposals(ids.iter().cloned().collect::<Vec<_>>())
            .build();
        net.send(
            node,
            SupportProtocols::RelayV3,
            packed::RelayMessage::new_builder()
                .set(request)
                .build()
                .as_bytes(),
        );

        let mut batches = 0;
        while !ids.is_empty() {
            let (_, _, bytes) = net
                .receive_timeout(node, Duration::from_secs(10))
                .expect("timed out waiting for a block proposal batch");
            let msg = packed::RelayMessage::from_slice(&bytes).unwrap();
            if let packed::RelayMessageUnion::BlockProposal(batch) = msg.to_enum() {
                assert!(
                    batch
                        .transactions()
                        .into_iter()
                        .map(|tx| tx.total_size())
                        .sum::<usize>()
                        <= BATCH_BYTES
                );
                for tx in batch.transactions() {
                    assert!(ids.remove(&tx.into_view().proposal_short_id()));
                }
                batches += 1;
            }
        }
        assert!(batches > 1);
        assert!(node.rpc_client().get_banned_addresses().is_empty());
    }

    fn modify_app_config(&self, config: &mut kryvon_app_config::KRYVONAppConfig) {
        config.tx_pool.max_ancestors_count = 256;
    }
}
