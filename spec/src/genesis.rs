use super::*;

impl ChainSpec {
    /// Build a native payment genesis without contracts or dependency-group transactions.
    pub fn build_genesis(&self) -> Result<BlockView, Box<dyn Error>> {
        self.validate_params()?;
        let genesis = &self.genesis;
        let data = Bytes::copy_from_slice(genesis.genesis_cell.message.as_bytes());
        let mut outputs = vec![];
        let mut outputs_data = vec![];
        for issued in &genesis.issued_cells {
            if issued.data.as_ref().is_some_and(|data| !data.is_empty()) {
                return Err("Native genesis allocations must have empty cell data".into());
            }
            let output = packed::CellOutput::new_builder()
                .capacity(issued.capacity)
                .lock(issued.lock.clone())
                .type_(issued.type_.clone().map(Into::into))
                .build();
            validate_payment_output(&output)?;
            if output.is_lack_of_capacity(Capacity::zero())? {
                return Err("Genesis output is below its occupied-capacity minimum".into());
            }
            outputs.push(output);
            outputs_data.push(issued.data.clone().unwrap_or_default().into_bytes());
        }
        let bootstrap: packed::Script = genesis.bootstrap_lock.clone().into();
        validate_payment_output(
            &packed::CellOutput::new_builder()
                .lock(bootstrap.clone())
                .build(),
        )?;
        let tx = TransactionBuilder::default()
            .input(packed::CellInput::new_cellbase_input(0))
            .outputs(outputs)
            .outputs_data(outputs_data.into_iter().map(|data| data.pack()))
            .witness(
                packed::CellbaseWitness::new_builder()
                    .lock(bootstrap)
                    .message(data)
                    .build()
                    .as_bytes(),
            )
            .build();
        if tx.outputs_capacity()?.as_u64() != crate::issuance::PREMINE {
            return Err("Genesis allocations must total exactly 3,000,000 KRVN".into());
        }
        Ok(BlockBuilder::default()
            .version(genesis.version)
            .parent_hash(&genesis.parent_hash)
            .timestamp(genesis.timestamp)
            .compact_target(genesis.compact_target)
            .extra_hash(&genesis.uncles_hash)
            .epoch(EpochNumberWithFraction::new_unchecked(0, 0, 0))
            .nonce(u128::from_le_bytes(genesis.nonce.to_le_bytes()))
            .transaction(tx)
            .build())
    }
}
