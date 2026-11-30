//! KRYVON chain service.
#![allow(missing_docs)]

use crate::orphan_broker::OrphanBroker;
use crate::{LonelyBlock, ProcessBlockRequest};
use kryvon_channel::{Receiver, Request, select};
use kryvon_error::{Error, InternalErrorKind};
use kryvon_logger::{self, debug, error, info, warn};
use kryvon_shared::block_status::BlockStatus;
use kryvon_shared::shared::Shared;
use kryvon_stop_handler::new_crossbeam_exit_rx;
use kryvon_store::ChainStore;
use kryvon_types::{core::BlockView, packed, prelude::*};
use kryvon_verification::{
    BlockErrorKind, BlockVerifier, MerkleRootVerifier, NonContextualBlockTxsVerifier,
    UnclesBodyVerifier,
};
use kryvon_verification_traits::Verifier;

/// Chain background service to receive LonelyBlock and only do `non_contextual_verify`
pub(crate) struct ChainService {
    shared: Shared,
    process_block_rx: Receiver<ProcessBlockRequest>,
    orphan_broker: OrphanBroker,
}
impl ChainService {
    /// Create a new ChainService instance with shared.
    pub(crate) fn new(
        shared: Shared,
        process_block_rx: Receiver<ProcessBlockRequest>,
        consume_orphan: OrphanBroker,
    ) -> ChainService {
        ChainService {
            shared,
            process_block_rx,
            orphan_broker: consume_orphan,
        }
    }

    /// Receive block from `process_block_rx` and do `non_contextual_verify`
    pub(crate) fn start_process_block(self) {
        let signal_receiver = new_crossbeam_exit_rx();

        let clean_expired_orphan_timer =
            crossbeam::channel::tick(std::time::Duration::from_secs(60));

        loop {
            select! {
                recv(self.process_block_rx) -> msg => match msg {
                    Ok(Request { responder, arguments: lonely_block }) => {
                        // asynchronous_process_block doesn't interact with tx-pool,
                        // no need to pause tx-pool's chunk_process here.
                        let _trace_now = minstant::Instant::now();
                        self.asynchronous_process_block(lonely_block);
                        if let Some(handle) = kryvon_metrics::handle(){
                            handle.kryvon_chain_async_process_block_duration.observe(_trace_now.elapsed().as_secs_f64())
                        }
                        let _ = responder.send(());
                    },
                    _ => {
                        error!("process_block_receiver closed");
                        break;
                    },
                },
                recv(clean_expired_orphan_timer) -> _ => {
                    self.orphan_broker.clean_expired_orphans();
                },
                recv(signal_receiver) -> _ => {
                    info!("ChainService received exit signal, exit now");
                    break;
                }
            }
        }
    }

    fn non_contextual_verify(&self, block: &BlockView) -> Result<(), Error> {
        let consensus = self.shared.consensus();
        BlockVerifier::new(consensus).verify(block).map_err(|e| {
            debug!("[process_block] BlockVerifier error {:?}", e);
            e
        })?;

        NonContextualBlockTxsVerifier::new(consensus)
            .verify(block)
            .map_err(|e| {
                debug!(
                    "[process_block] NonContextualBlockTxsVerifier error {:?}",
                    e
                );
                e
            })
            .map(|_| ())
    }

    fn reject_block_body(&self, block_hash: &packed::Byte32, committed: bool) {
        if self.shared.store().get_block_header(block_hash).is_none() {
            if committed {
                self.shared
                    .insert_block_status(block_hash.clone(), BlockStatus::BLOCK_INVALID);
            } else {
                self.shared
                    .block_status_map()
                    .remove_if(block_hash, |_, status| {
                        *status == BlockStatus::BLOCK_RECEIVED
                    });
            }
        }
    }

    // `self.non_contextual_verify` is very fast.
    fn asynchronous_process_block(&self, lonely_block: LonelyBlock) {
        let block_number = lonely_block.block().number();
        let block_hash = lonely_block.block().hash();
        // Skip verifying a genesis block if its hash is equal to our genesis hash,
        // otherwise, return error and ban peer.
        if block_number < 1 {
            if self.shared.genesis_hash() != block_hash {
                warn!(
                    "receive 0 number block: 0-{}, expect genesis hash: {}",
                    block_hash,
                    self.shared.genesis_hash()
                );
                self.shared
                    .insert_block_status(lonely_block.block().hash(), BlockStatus::BLOCK_INVALID);
                let error = InternalErrorKind::System
                    .other("Invalid genesis block received")
                    .into();
                lonely_block.execute_callback(Err(error));
            } else {
                warn!("receive 0 number block: 0-{}", block_hash);
                lonely_block.execute_callback(Ok(false));
            }
            return;
        }

        let uncle_verifier = UnclesBodyVerifier::new(
            self.shared.consensus().max_uncles_num(),
            self.shared.consensus().max_block_proposals_limit(),
        );
        if let Err(err) = uncle_verifier.verify(lonely_block.block()) {
            error!(
                "block {}-{} uncles body verify failed: {:?}",
                block_number, block_hash, err
            );
            self.reject_block_body(&block_hash, false);
            lonely_block.execute_callback(Err(err));
            return;
        }

        if lonely_block.switch().is_none()
            || matches!(lonely_block.switch(), Some(switch) if !switch.disable_non_contextual())
        {
            let block = lonely_block.block();
            let data = block.data();
            let reader = data.as_reader();
            // Extra fields beyond the extension are not committed by the header.
            let extra_hash_error = if reader.count_extra_fields() > 1
                || reader
                    .extra_field(0)
                    .is_some_and(|field| packed::BytesReader::from_slice(field).is_err())
            {
                Some(BlockErrorKind::UnknownFields)
            } else if block.calc_extra_hash().extra_hash() != block.extra_hash() {
                Some(BlockErrorKind::InvalidExtraHash)
            } else {
                None
            };
            if let Some(err) = extra_hash_error {
                self.reject_block_body(&block_hash, false);
                lonely_block.execute_callback(Err(err.into()));
                return;
            }
            if let Err(err) = self.non_contextual_verify(block) {
                error!(
                    "block {}-{} verify failed: {:?}",
                    block_number, block_hash, err
                );
                // Structural checks can fail before the transaction or proposal commitments.
                let committed = MerkleRootVerifier::new().verify(block).is_ok();
                self.reject_block_body(&block_hash, committed);
                lonely_block.execute_callback(Err(err));
                return;
            }
        }

        if let Err(err) = self.insert_block(&lonely_block) {
            error!(
                "insert block {}-{} failed: {:?}",
                block_number, block_hash, err
            );
            self.shared.block_status_map().remove(&block_hash);
            lonely_block.execute_callback(Err(err));
            return;
        }

        self.orphan_broker.process_lonely_block(lonely_block.into());
    }

    fn insert_block(&self, lonely_block: &LonelyBlock) -> Result<(), kryvon_error::Error> {
        let db_txn = self.shared.store().begin_transaction();
        db_txn.insert_block(lonely_block.block())?;
        db_txn.commit()?;
        Ok(())
    }
}
