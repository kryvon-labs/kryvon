#![allow(dead_code)]
#![allow(missing_docs)]
use crate::MockStore;
use crate::{always_success_cell, load_input_data_hash_cell, load_input_one_byte_cell};
use kryvon_chain_spec::consensus::Consensus;
use kryvon_store::ChainStore;
use kryvon_types::prelude::*;
use kryvon_types::{
    bytes::Bytes,
    core::{
        Capacity, HeaderView, TransactionBuilder, TransactionView, capacity_bytes,
        cell::{OverlayCellProvider, TransactionsProvider, resolve_transaction},
    },
    packed::{self, Byte32, CellInput, CellOutputBuilder, OutPoint},
};
use std::collections::HashSet;

const MIN_CAP: Capacity = capacity_bytes!(60);

pub fn create_always_success_tx() -> TransactionView {
    let (always_success_cell, always_success_cell_data, script) = always_success_cell();
    TransactionBuilder::default()
        .witness(script.clone().into_witness())
        .input(CellInput::new(OutPoint::null(), 0))
        .output(always_success_cell.clone())
        .output_data(always_success_cell_data)
        .build()
}

pub fn create_load_input_data_hash_cell_tx() -> TransactionView {
    let (load_input_data_hash_cell_cell, load_input_data_hash_cell_data, script) =
        load_input_data_hash_cell();
    TransactionBuilder::default()
        .witness(script.clone().into_witness())
        .input(CellInput::new(OutPoint::null(), 0))
        .output(load_input_data_hash_cell_cell.clone())
        .output_data(load_input_data_hash_cell_data)
        .build()
}

pub fn create_load_input_one_byte_cell_tx() -> TransactionView {
    let (load_input_one_byte_cell, load_input_one_byte_cell_data, script) =
        load_input_one_byte_cell();
    TransactionBuilder::default()
        .witness(script.clone().into_witness())
        .input(CellInput::new(OutPoint::null(), 0))
        .output(load_input_one_byte_cell.clone())
        .output_data(load_input_one_byte_cell_data)
        .build()
}

pub fn create_load_input_data_hash_cell_out_point() -> OutPoint {
    OutPoint::new(create_load_input_data_hash_cell_tx().hash(), 0)
}

pub fn create_load_input_one_byte_out_point() -> OutPoint {
    OutPoint::new(create_load_input_one_byte_cell_tx().hash(), 0)
}

// NOTE: this is quite a waste of resource but the alternative is to modify 100+
// invocations, let's stick to this way till this becomes a real problem
pub fn create_always_success_out_point() -> OutPoint {
    OutPoint::new(create_always_success_tx().hash(), 0)
}

pub fn calculate_reward(store: &MockStore, consensus: &Consensus, parent: &HeaderView) -> Capacity {
    let number = parent.number() + 1;
    let target_number = consensus.finalize_target(number).unwrap();
    let target_hash = store.store().get_block_hash(target_number).unwrap();
    let target = store.store().get_block_header(&target_hash).unwrap();
    kryvon_chain_spec::issuance::block_subsidy(target.number())
}

#[allow(clippy::int_plus_one)]
pub fn create_cellbase(
    store: &MockStore,
    consensus: &Consensus,
    parent: &HeaderView,
) -> TransactionView {
    let (_, _, always_success_script) = always_success_cell();
    let capacity = calculate_reward(store, consensus, parent);
    let builder = TransactionBuilder::default()
        .input(CellInput::new_cellbase_input(parent.number() + 1))
        .witness(always_success_script.clone().into_witness());

    if (parent.number() + 1) <= consensus.finalization_delay_length() {
        builder.build()
    } else {
        builder
            .output(
                CellOutputBuilder::default()
                    .capacity(capacity)
                    .lock(always_success_script.clone())
                    .build(),
            )
            .output_data(Bytes::new())
            .build()
    }
}

// more flexible mock function for make non-full-dead-cell test case
pub fn create_multi_outputs_transaction(
    parent: &TransactionView,
    indices: Vec<usize>,
    output_len: usize,
    data: Vec<u8>,
) -> TransactionView {
    let (_, _, always_success_script) = always_success_cell();

    let parent_outputs = parent.outputs();
    let total_capacity = indices
        .iter()
        .map(|i| {
            let capacity: Capacity = parent_outputs.get(*i).unwrap().capacity().into();
            capacity
        })
        .try_fold(Capacity::zero(), Capacity::safe_add)
        .unwrap()
        .safe_sub(Capacity::shannons(u64::from(
            data.first().copied().unwrap_or(0),
        )))
        .unwrap();

    let output_capacity = Capacity::shannons(total_capacity.as_u64() / output_len as u64);
    let reminder = Capacity::shannons(total_capacity.as_u64() % output_len as u64);

    assert!(output_capacity > MIN_CAP);

    let outputs = (0..output_len).map(|i| {
        let capacity = if i == output_len - 1 {
            output_capacity.safe_add(reminder).unwrap()
        } else {
            output_capacity
        };
        CellOutputBuilder::default()
            .capacity(capacity)
            .lock(always_success_script.clone())
            .build()
    });

    let outputs_data = (0..output_len)
        .map(|_| Bytes::new().pack())
        .collect::<Vec<packed::Bytes>>();

    let parent_pts = parent.output_pts();
    let inputs = indices
        .iter()
        .map(|i| CellInput::new(parent_pts[*i].clone(), 0));

    TransactionBuilder::default()
        .outputs(outputs)
        .outputs_data(outputs_data)
        .inputs(inputs)
        .build()
}

pub fn create_transaction(parent: &Byte32, unique_data: u8) -> TransactionView {
    create_transaction_with_out_point(OutPoint::new(parent.clone(), 0), unique_data)
}

pub fn create_transaction_with_out_point(out_point: OutPoint, unique_data: u8) -> TransactionView {
    let (_, _, always_success_script) = always_success_cell();

    TransactionBuilder::default()
        .output(
            CellOutputBuilder::default()
                .capacity(
                    capacity_bytes!(100)
                        .safe_sub(Capacity::shannons(u64::from(unique_data)))
                        .unwrap(),
                )
                .lock(always_success_script.clone())
                .build(),
        )
        .output_data(Bytes::new())
        .input(CellInput::new(out_point, 0))
        .build()
}

