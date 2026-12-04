use crate::{
    BlockErrorKind, BlockVerifier, EpochError, NumberError, UnclesError, UnknownParentError,
    error::CellbaseError,
};
use kryvon_chain_spec::consensus::Consensus;
use kryvon_error::Error;
use kryvon_types::{core::BlockView, packed::CellInput};
use kryvon_verification_traits::Verifier;

/// The genesis verification
///
/// BlockVerifier is not applicable to genesis, genesis have particular rules,
/// It's not limited by block size. Its previous hash is zero hash, and it has no uncles.
#[derive(Clone)]
pub struct GenesisVerifier {}

impl GenesisVerifier {
    /// Create new GenesisVerifier
    pub fn new() -> Self {
        GenesisVerifier {}
    }
}

impl Default for GenesisVerifier {
    fn default() -> Self {
        Self::new()
    }
}

impl Verifier for GenesisVerifier {
    type Target = Consensus;

    fn verify(&self, consensus: &Self::Target) -> Result<(), Error> {
        NumberVerifier::verify(consensus.genesis_block())?;
        EpochVerifier::verify(consensus.genesis_block())?;
        ParentHashVerifier::verify(consensus.genesis_block())?;
        CellbaseVerifier::verify(consensus.genesis_block())?;
        UnclesVerifier::verify(consensus.genesis_block())?;
        for tx in consensus.genesis_block().transactions() {
            for (index, (output, data)) in tx.outputs_with_data_iter().enumerate() {
                let occupied =
                    output.occupied_capacity(kryvon_types::core::Capacity::bytes(data.len())?)?;
                if u64::from(output.capacity()) < occupied.as_u64() {
                    return Err(crate::TransactionError::InsufficientCellCapacity {
                        index,
                        inner: crate::error::TransactionErrorSource::Outputs,
                        capacity: output.capacity().into(),
                        occupied_capacity: occupied,
                    }
                    .into());
                }
            }
        }
        let total = consensus
            .genesis_block()
            .transactions()
            .iter()
            .try_fold(kryvon_types::core::Capacity::zero(), |sum, tx| {
                sum.safe_add(tx.outputs_capacity()?)
            })?;
        if total.as_u64() != kryvon_chain_spec::issuance::PREMINE {
            return Err(BlockErrorKind::InvalidGenesisSupply.into());
        }
        BlockVerifier::new(consensus).verify(consensus.genesis_block())
    }
}

#[derive(Clone)]
pub struct NumberVerifier {}

impl NumberVerifier {
    pub fn verify(block: &BlockView) -> Result<(), Error> {
        if block.header().number() != 0 {
            return Err((NumberError {
                expected: 0,
                actual: block.header().number(),
            })
            .into());
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct EpochVerifier {}

impl EpochVerifier {
    pub fn verify(block: &BlockView) -> Result<(), Error> {
        if block.header().epoch().number() != 0 {
            return Err((EpochError::NumberMismatch {
                expected: 0,
                actual: block.header().epoch().number(),
            })
            .into());
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct ParentHashVerifier {}

impl ParentHashVerifier {
    pub fn verify(block: &BlockView) -> Result<(), Error> {
        if block.parent_hash().raw_data()[..] != [0u8; 32][..] {
            return Err((UnknownParentError {
                parent_hash: block.parent_hash(),
            })
            .into());
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct UnclesVerifier {}

impl UnclesVerifier {
    pub fn verify(block: &BlockView) -> Result<(), Error> {
        if !block.uncles().hashes().is_empty() {
            return Err((UnclesError::OverCount {
                max: 0,
                actual: block.uncles().hashes().len() as u32,
            })
            .into());
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct CellbaseVerifier {}

impl CellbaseVerifier {
    pub fn verify(block: &BlockView) -> Result<(), Error> {
        let cellbase_len = block
            .transactions()
            .iter()
            .filter(|tx| tx.is_cellbase())
            .count();

        // empty checked, block must contain cellbase
        if cellbase_len != 1 {
            return Err((CellbaseError::InvalidQuantity).into());
        }

        let cellbase_transaction = &block.transactions()[0];

        if !cellbase_transaction.is_cellbase() {
            return Err((CellbaseError::InvalidPosition).into());
        }

        // cellbase outputs/outputs_data len must be equalized
        if cellbase_transaction.outputs().len() != cellbase_transaction.outputs_data().len() {
            return Err((CellbaseError::InvalidOutputQuantity).into());
        }

        let cellbase_input = &cellbase_transaction
            .inputs()
            .get(0)
            .expect("cellbase should have input");
        if cellbase_input != &CellInput::new_cellbase_input(block.header().number()) {
            return Err((CellbaseError::InvalidInput).into());
        }

        Ok(())
    }
}
