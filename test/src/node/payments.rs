use super::*;

pub(super) fn payment_lock() -> Script {
    kryvon_test_chain_utils::always_success_cell().2.clone()
}

impl Node {
    pub fn sign_payment(&self, tx: TransactionView) -> TransactionView {
        self.sign_payment_from_parents(tx, &[])
    }

    pub fn sign_payment_from_parents(
        &self,
        tx: TransactionView,
        parents: &[&TransactionView],
    ) -> TransactionView {
        if !tx.data().is_compact_payment() {
            return tx;
        }
        let mut cells = Vec::with_capacity(tx.inputs().len());
        for input in tx.inputs() {
            let out = input.previous_output();
            let index = u32::from(out.index()) as usize;
            let cell = if let Some(parent) =
                parents.iter().find(|parent| parent.hash() == out.tx_hash())
            {
                parent.output_with_data(index)
            } else {
                self.rpc_client()
                    .get_transaction(out.tx_hash())
                    .transaction
                    .and_then(|format| {
                        let kryvon_jsonrpc_types::Either::Left(parent) = format.inner else {
                            return None;
                        };
                        packed::Transaction::from(parent.inner)
                            .into_view()
                            .output_with_data(index)
                    })
            };
            // Keep malformed references available for the node's rejection tests.
            let Some((output, data)) = cell else {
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
