use crate::util::cell::{as_input, as_output};
use crate::{Net, Node};
use kryvon_jsonrpc_types::{RawTxPool, TxPoolEntries};
use kryvon_network::SupportProtocols;
use kryvon_types::{
    bytes::Bytes,
    core::{Capacity, TransactionBuilder, TransactionView, cell::CellMeta},
    packed::{self, CellInput, OutPoint},
    prelude::*,
};

pub fn payment_chain(node: &Node, first: TransactionView, count: usize) -> Vec<TransactionView> {
    let mut transactions = Vec::with_capacity(count);
    transactions.push(first);
    while transactions.len() < count {
        let parent = transactions.last().unwrap();
        let tx = parent
            .as_advanced_builder()
            .set_inputs(vec![CellInput::new(OutPoint::new(parent.hash(), 0), 0)])
            .build();
        transactions.push(node.sign_payment_from_parents(tx, &[parent]));
    }
    transactions
}

pub fn always_success_transactions(node: &Node, cells: &[CellMeta]) -> Vec<TransactionView> {
    cells
        .iter()
        .map(|cell| always_success_transaction(node, cell))
        .collect()
}

pub fn always_success_transaction(node: &Node, cell: &CellMeta) -> TransactionView {
    let amount = cell.capacity().safe_sub(Capacity::shannons(1_000)).unwrap();
    let tx = TransactionBuilder::default()
        .input(as_input(cell))
        .output(as_output(cell).as_builder().capacity(amount).build())
        .output_data(Bytes::default())
        .build();
    node.sign_payment(tx)
}

pub fn send_tx(net: &Net, node: &Node, tx: TransactionView, cycles: u64) {
    let relay_tx = packed::RelayTransaction::new_builder()
        .cycles(cycles)
        .transaction(tx.data())
        .build();

    let tx_msg = packed::RelayMessage::new_builder()
        .set(
            packed::RelayTransactions::new_builder()
                .transactions(
                    packed::RelayTransactionVec::new_builder()
                        .set(vec![relay_tx])
                        .build(),
                )
                .build(),
        )
        .build();
    net.send(node, SupportProtocols::RelayV3, tx_msg.as_bytes());
}

pub fn relay_tx(net: &Net, node: &Node, tx: TransactionView, cycles: u64) {
    let tx_hash = tx.hash();
    let tx_hashes_msg = packed::RelayMessage::new_builder()
        .set(
            packed::RelayTransactionHashes::new_builder()
                .tx_hashes(vec![tx_hash.clone()])
                .build(),
        )
        .build();
    net.send(node, SupportProtocols::RelayV3, tx_hashes_msg.as_bytes());

    let ret = net.should_receive(
        node,
        |data: &Bytes| match packed::RelayMessage::from_slice(data).map(|message| message.to_enum())
        {
            Ok(packed::RelayMessageUnion::GetRelayTransactions(get_txs)) => {
                get_txs.tx_hashes().into_iter().any(|hash| hash == tx_hash)
            }
            _ => false,
        },
    );
    assert!(ret, "node should ask for tx {tx_hash}");

    let relay_tx = packed::RelayTransaction::new_builder()
        .cycles(cycles)
        .transaction(tx.data())
        .build();

    let tx_msg = packed::RelayMessage::new_builder()
        .set(
            packed::RelayTransactions::new_builder()
                .transactions(
                    packed::RelayTransactionVec::new_builder()
                        .set(vec![relay_tx])
                        .build(),
                )
                .build(),
        )
        .build();
    net.send(node, SupportProtocols::RelayV3, tx_msg.as_bytes());
}

pub fn get_tx_pool_conflicts(node: &Node) -> Vec<kryvon_types::H256> {
    let tx_pool_raw = node.rpc_client().get_raw_tx_pool(Some(true));
    match tx_pool_raw {
        RawTxPool::Verbose(TxPoolEntries { mut conflicted, .. }) => {
            conflicted.sort_unstable();
            conflicted
        }
        _ => {
            panic!("tx_pool_raw is None");
        }
    }
}
