use super::*;

pub(super) fn payment_lock() -> Script {
    kryvon_test_chain_utils::always_success_cell().2.clone()
}

impl Node {
    pub fn sign_payment(&self, tx: TransactionView) -> TransactionView {
        let mut cells = Vec::with_capacity(tx.inputs().len());
        for input in tx.inputs() {
            let out = input.previous_output();
            let response = self.rpc_client().get_transaction(out.tx_hash());
            // Preserve malformed-reference fixtures for the node's resolution rejection tests.
            let Some(format) = response.transaction else {
                return tx;
            };
            let kryvon_jsonrpc_types::Either::Left(parent) = format.inner else {
                return tx;
            };
            let parent: packed::Transaction = parent.inner.into();
            let parent = parent.into_view();
            let Some((output, data)) = parent.output_with_data(u32::from(out.index()) as usize)
            else {
                return tx;
            };
            cells.push(
                packed::ResolvedInput::new_builder()
                    .output(output)
                    .data(data.pack())
                    .build(),
            );
        }
        let cells: packed::ResolvedInputVec = cells.into_iter().collect();
        let genesis = self.consensus().genesis_hash();
        kryvon_test_chain_utils::sign_payment(&tx.data(), &cells, &genesis)
            .unwrap()
            .into_view()
    }
}
