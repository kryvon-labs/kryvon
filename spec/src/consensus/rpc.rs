use super::*;

impl From<Consensus> for kryvon_jsonrpc_types::Consensus {
    fn from(consensus: Consensus) -> Self {
        Self {
            id: consensus.id,
            genesis_hash: consensus.genesis_hash.into(),
            sqisign_lock_code_hash: SQISIGN_LOCK_CODE_HASH.pack().into(),
            initial_block_reward: kryvon_types::core::Capacity::shannons(
                crate::issuance::INITIAL_BLOCK_REWARD,
            )
            .into(),
            block_reward_halving_interval: crate::issuance::HALVING_INTERVAL.into(),
            premine: kryvon_types::core::Capacity::shannons(crate::issuance::PREMINE).into(),
            max_supply: kryvon_types::core::Capacity::shannons(crate::issuance::MAX_SUPPLY).into(),
            supply_cap_enforced: true,
            max_uncles_num: (consensus.max_uncles_num as u64).into(),
            orphan_rate_target: consensus.orphan_rate_target,
            epoch_duration_target: consensus.epoch_duration_target.into(),
            tx_proposal_window: kryvon_jsonrpc_types::ProposalWindow {
                closest: consensus.tx_proposal_window.0.into(),
                farthest: consensus.tx_proposal_window.1.into(),
            },
            proposer_reward_ratio: RationalU256::new_raw(
                consensus.proposer_reward_ratio.numer().into(),
                consensus.proposer_reward_ratio.denom().into(),
            ),
            cellbase_maturity: consensus.cellbase_maturity.into(),
            median_time_block_count: (consensus.median_time_block_count as u64).into(),
            max_block_cycles: consensus.max_block_cycles.into(),
            max_block_bytes: consensus.max_block_bytes.into(),
            block_version: consensus.block_version.into(),
            tx_version: consensus.tx_version.into(),
            type_id_code_hash: consensus.type_id_code_hash,
            max_block_proposals_limit: consensus.max_block_proposals_limit.into(),
            permanent_difficulty_in_dummy: consensus.permanent_difficulty_in_dummy,
        }
    }
}
