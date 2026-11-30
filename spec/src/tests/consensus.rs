struct DummyEpochProvider(EpochExt, u64, u64);
impl EpochProvider for DummyEpochProvider {
    fn get_epoch_ext(&self, _block_header: &HeaderView) -> Option<EpochExt> {
        Some(self.0.clone())
    }

    fn get_block_hash(&self, _number: BlockNumber) -> Option<Byte32> {
        None
    }

    fn get_block_ext(&self, _block_hash: &Byte32) -> Option<BlockExt> {
        None
    }

    fn get_block_header(&self, _hash: &Byte32) -> Option<HeaderView> {
        None
    }

    fn get_block_epoch(&self, block_header: &HeaderView) -> Option<BlockEpoch> {
        let block_epoch = if block_header.number() == self.0.start_number() + self.0.length() - 1 {
            BlockEpoch::TailBlock {
                epoch: self.0.clone(),
                epoch_uncles_count: self.1,
                epoch_duration_in_milliseconds: self.2,
            }
        } else {
            BlockEpoch::NonTailBlock {
                epoch: self.0.clone(),
            }
        };
        Some(block_epoch)
    }
}

use kryvon_traits::{BlockEpoch, EpochProvider};
use kryvon_types::{
    core::{
        BlockExt, BlockNumber, EpochExt, HeaderBuilder, HeaderView,
    },
    packed::Byte32,
};

use crate::consensus::{
    ConsensusBuilder,
};

#[test]
fn sixty_second_epoch_bounds_and_difficulty_vectors() {
    use kryvon_types::{
        U256,
        utilities::{compact_to_difficulty, difficulty_to_compact},
    };
    let consensus = ConsensusBuilder::default().build();
    assert_eq!(consensus.genesis_epoch_ext().length(), 240);
    assert_eq!(consensus.min_epoch_length(), 120);
    assert_eq!(consensus.max_epoch_length(), 240);
    for (uncles, duration, length, difficulty) in [
        (0, 14_400_000, 240, 960),
        (0, 7_200_000, 240, 1980),
        (0, 28_800_000, 240, 480),
        (6, 14_400_000, 240, 995),
        (120, 14_400_000, 120, 2500),
    ] {
        let epoch = consensus
            .genesis_epoch_ext()
            .clone()
            .into_builder()
            .compact_target(difficulty_to_compact(U256::from(1000u64)))
            .previous_epoch_hash_rate(U256::zero())
            .build();
        let header = HeaderBuilder::default()
            .number(epoch.length() - 1)
            .epoch(epoch.number_with_fraction(epoch.length() - 1))
            .compact_target(epoch.compact_target())
            .build();
        let next = consensus
            .next_epoch_ext(&header, &DummyEpochProvider(epoch, uncles, duration))
            .unwrap()
            .epoch();
        assert_eq!(next.length(), length);
        assert_eq!(
            compact_to_difficulty(next.compact_target()),
            U256::from(difficulty as u64)
        );
        assert_eq!(next.start_number(), 240);
    }
    for duration in [1, 60, 120, 600, u64::MAX] {
        let consensus = ConsensusBuilder::default()
            .epoch_duration_target(duration)
            .build();
        assert!(consensus.min_epoch_length() > 0);
        assert!(consensus.min_epoch_length() <= consensus.max_epoch_length());
        assert_eq!(consensus.max_epoch_length(), duration.div_ceil(60));
    }
}

#[test]
fn dummy_dev_epoch_stays_at_ten_blocks() {
    let spec =
        crate::ChainSpec::load_from(&kryvon_resource::Resource::bundled("specs/dev.toml".into()))
            .unwrap();
    let consensus = spec.build_consensus().unwrap();
    assert_eq!(consensus.epoch_duration_target(), 600);
    let epoch = consensus.genesis_epoch_ext().clone();
    assert_eq!(epoch.length(), 10);
    let header = HeaderBuilder::default()
        .number(9)
        .epoch(epoch.number_with_fraction(9))
        .build();
    let target = epoch.compact_target();
    let next = consensus
        .next_epoch_ext(&header, &DummyEpochProvider(epoch, 0, 600_000))
        .unwrap()
        .epoch();
    assert_eq!(next.length(), 10);
    assert_eq!(next.compact_target(), target);
}

