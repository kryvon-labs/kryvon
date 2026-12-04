use super::util::start_chain;
use kryvon_test_chain_utils::sign_payment;
use kryvon_types::{
    core::{Capacity, TransactionBuilder},
    packed::{self, CellDep, CellInput, OutPoint},
    prelude::*,
};

#[test]
fn rejects_dependency_cells_in_native_payments() {
    let (_chain, shared, _) = start_chain(None);
    let genesis = shared.consensus().genesis_block();
    let parent = &genesis.transactions()[1];
    let (output, data) = parent.output_with_data(0).unwrap();
    let resolved = packed::ResolvedInput::new_builder()
        .output(output.clone())
        .data(data.pack())
        .build();
    let amount = Capacity::from(output.capacity())
        .safe_sub(Capacity::shannons(1_000))
        .unwrap();
    let payment = TransactionBuilder::default()
        .input(CellInput::new(OutPoint::new(parent.hash(), 0), 0))
        .output(output.as_builder().capacity(amount).build())
        .output_data(packed::Bytes::default())
        .build();
    let payment = sign_payment(
        &payment.data(),
        &[resolved].into_iter().collect(),
        &genesis.hash(),
    )
    .unwrap()
    .into_view();

    let dependency_cell = OutPoint::new(genesis.transactions()[0].hash(), 0);
    let with_cell_dep = payment
        .as_advanced_builder()
        .cell_dep(CellDep::new_builder().out_point(dependency_cell).build())
        .build();
    let with_header_dep = payment
        .as_advanced_builder()
        .header_dep(genesis.hash())
        .build();
    let pool = shared.tx_pool_controller();
    for tx in [with_cell_dep, with_header_dep] {
        assert!(!tx.data().is_compact_payment());
        let error = pool.submit_local_tx(tx).unwrap().unwrap_err();
        assert!(
            error.to_string().contains("Malformed payment transaction"),
            "{error}",
        );
    }
    assert!(pool.submit_local_tx(payment).unwrap().is_ok());
}
