use crate::StatusCode;
use crate::synchronizer::Synchronizer;
use crate::types::post_sync_process;
use kryvon_chain::RemoteBlock;
use kryvon_error::is_internal_db_error;
use kryvon_logger::debug;
use kryvon_network::{KRYVONProtocolContext, PeerIndex};
use kryvon_types::packed::Byte32;
use kryvon_types::{packed, prelude::*};
use std::sync::Arc;

pub struct BlockProcess<'a> {
    message: packed::SendBlockReader<'a>,
    synchronizer: &'a Synchronizer,
    peer: PeerIndex,
    nc: Arc<dyn KRYVONProtocolContext + Sync>,
}

impl<'a> BlockProcess<'a> {
    pub fn new(
        message: packed::SendBlockReader<'a>,
        synchronizer: &'a Synchronizer,
        peer: PeerIndex,
        nc: Arc<dyn KRYVONProtocolContext + Sync>,
    ) -> Self {
        BlockProcess {
            message,
            synchronizer,
            peer,
            nc,
        }
    }

    pub fn execute(self) -> crate::Status {
        let block = Arc::new(self.message.block().to_entity().into_view());
        debug!(
            "BlockProcess received block {} {}",
            block.number(),
            block.hash(),
        );
        let shared = self.synchronizer.shared();

        if shared.new_block_received(self.peer, &block) {
            let verify_callback = {
                let nc: Arc<dyn KRYVONProtocolContext + Sync> = Arc::clone(&self.nc);
                let peer_id: PeerIndex = self.peer;
                let block_hash: Byte32 = block.hash();
                Box::new(move |verify_result: Result<bool, kryvon_error::Error>| {
                    match verify_result {
                        Ok(_) => {}
                        Err(err) => {
                            let is_internal_db_error = is_internal_db_error(&err);
                            if is_internal_db_error {
                                return;
                            }

                            // punish the malicious peer
                            post_sync_process(
                                nc.as_ref(),
                                peer_id,
                                "SendBlock",
                                StatusCode::BlockIsInvalid.with_context(format!(
                                    "block {} is invalid, reason: {}",
                                    block_hash, err
                                )),
                            );
                        }
                    };
                })
            };
            let remote_block = RemoteBlock {
                block,
                verify_callback,
            };
            self.synchronizer
                .asynchronous_process_remote_block(remote_block);
        }

        // block process is asynchronous, so we only return ignored here
        crate::Status::ignored()
    }

    #[cfg(test)]
    pub fn blocking_execute(self) -> crate::Status {
        let block = self.message.block().to_entity().into_view();
        debug!(
            "BlockProcess received block {} {}",
            block.number(),
            block.hash(),
        );
        let shared = self.synchronizer.shared();

        if shared.new_block_received(self.peer, &block)
            && let Err(err) = self
                .synchronizer
                .blocking_process_new_block(block.clone(), self.peer)
            && !kryvon_error::is_internal_db_error(&err)
        {
            return crate::StatusCode::BlockIsInvalid.with_context(format!(
                "{}, error: {}",
                block.hash(),
                err,
            ));
        }
        crate::Status::ok()
    }
}
