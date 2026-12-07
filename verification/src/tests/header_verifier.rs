use crate::header_verifier::{
    EpochVerifier, HeaderVerifier, NumberVerifier, PowVerifier, TimestampVerifier,
};
use crate::{ALLOWED_FUTURE_BLOCKTIME, EpochError, NumberError, PowError, TimestampError};
use kryvon_chain_spec::consensus::{Asert, AsertParams, Consensus};
use kryvon_error::assert_error_eq;
use kryvon_pow::PowEngine;
use kryvon_systemtime::unix_time_as_millis;
use kryvon_test_chain_utils::{MOCK_MEDIAN_TIME_COUNT, MockMedianTime};
use kryvon_types::{
    core::{EpochNumberWithFraction, HeaderBuilder},
    packed::Header,
};
use kryvon_verification_traits::Verifier;

use super::BuilderBaseOnBlockNumber;

const MOCK_TIMESTAMP: u64 = 100_000;

#[test]
fn asert_fork_target_and_timestamp_boundaries() {
    let mut timestamps = vec![10_000; 89];
    timestamps.extend([20_000; 11]);
    let context = MockMedianTime::new(timestamps);
    let mut consensus = Consensus::default();
    let legacy_target = consensus.genesis_block().compact_target();
    let asert = Asert::new(
        AsertParams {
            anchor_height: 100,
            anchor_timestamp: MOCK_TIMESTAMP,
            anchor_difficulty: 5_000_000_000_000,
            half_life: 1_800,
        },
        legacy_target,
    )
    .unwrap();
    let verify = |number, timestamp, target| {
        let header = HeaderBuilder::new_with_number(number)
            .parent_hash(context.get_block_hash(number - 1))
            .epoch(EpochNumberWithFraction::new(number - 1, 1, 1000))
            .timestamp(timestamp)
            .compact_target(target)
            .build();
        header
    };
    let header = |timestamp| verify(100, timestamp, asert.compact_target(100, timestamp));
    consensus.asert = Some(asert.clone());
    let verifier = HeaderVerifier::new(&context, &consensus);
    assert!(
        verifier
            .verify_at(&verify(99, 20_000, legacy_target), MOCK_TIMESTAMP)
            .is_ok()
    );
    assert_error_eq!(
        verifier
            .verify_at(&verify(99, 115_001, legacy_target), MOCK_TIMESTAMP)
            .unwrap_err(),
        TimestampError::BlockTimeTooNew {
            max: 115_000,
            actual: 115_001
        }
    );
    assert_error_eq!(
        verifier
            .verify_at(&header(20_000), MOCK_TIMESTAMP)
            .unwrap_err(),
        TimestampError::BlockTimeTooOld {
            min: 20_000,
            actual: 20_000
        }
    );
    assert!(verifier.verify_at(&header(20_001), MOCK_TIMESTAMP).is_ok());
    assert!(verifier.verify_at(&header(220_000), MOCK_TIMESTAMP).is_ok());
    assert_error_eq!(
        verifier
            .verify_at(&header(220_001), MOCK_TIMESTAMP)
            .unwrap_err(),
        TimestampError::BlockTimeTooNew {
            max: 220_000,
            actual: 220_001
        }
    );
    assert!(
        verifier
            .verify_at(&header(220_001), MOCK_TIMESTAMP + 1)
            .is_ok()
    );
    let expected = asert.compact_target(100, MOCK_TIMESTAMP);
    assert_error_eq!(
        verifier
            .verify_at(&verify(100, MOCK_TIMESTAMP, expected + 1), MOCK_TIMESTAMP)
            .unwrap_err(),
        EpochError::TargetMismatch {
            expected,
            actual: expected + 1
        }
    );
}

fn mock_median_time_context() -> MockMedianTime {
    MockMedianTime::new(vec![MOCK_TIMESTAMP; 100])
}

#[test]
fn test_timestamp() {
    let fake_block_median_time_context = mock_median_time_context();
    let parent_hash = fake_block_median_time_context.get_block_hash(99);
    let timestamp = MOCK_TIMESTAMP + 1;
    let header = HeaderBuilder::new_with_number(100)
        .parent_hash(parent_hash)
        .timestamp(timestamp)
        .build();
    let timestamp_verifier = TimestampVerifier::new(
        &fake_block_median_time_context,
        &header,
        MOCK_MEDIAN_TIME_COUNT,
    );

    assert!(timestamp_verifier.verify().is_ok());
}

#[test]
fn test_header_version_is_not_reserved() {
    let context = mock_median_time_context();
    let consensus = Consensus::default();
    let header = HeaderBuilder::new_with_number(100)
        .parent_hash(context.get_block_hash(99))
        .epoch(EpochNumberWithFraction::new(99, 1, 1000))
        .timestamp(MOCK_TIMESTAMP + 1)
        .version(consensus.block_version() + 1)
        .build();
    let verifier = HeaderVerifier::new(&context, &consensus);

    assert!(verifier.verify(&header).is_ok());
}

#[test]
fn test_timestamp_too_old() {
    let fake_block_median_time_context = mock_median_time_context();
    let parent_hash = fake_block_median_time_context.get_block_hash(99);

    let min = MOCK_TIMESTAMP;
    let timestamp = min - 1;
    let header = HeaderBuilder::new_with_number(100)
        .parent_hash(parent_hash)
        .timestamp(timestamp)
        .build();
    let timestamp_verifier = TimestampVerifier::new(
        &fake_block_median_time_context,
        &header,
        MOCK_MEDIAN_TIME_COUNT,
    );

    assert_error_eq!(
        timestamp_verifier.verify().unwrap_err(),
        TimestampError::BlockTimeTooOld {
            min,
            actual: timestamp,
        },
    );
}

#[test]
fn test_timestamp_too_new() {
    let _faketime_guard = kryvon_systemtime::faketime();
    _faketime_guard.set_faketime(MOCK_TIMESTAMP);
    let fake_block_median_time_context = mock_median_time_context();
    let parent_hash = fake_block_median_time_context.get_block_hash(99);

    let max = unix_time_as_millis() + ALLOWED_FUTURE_BLOCKTIME;
    let timestamp = max + 1;
    let header = HeaderBuilder::new_with_number(100)
        .parent_hash(parent_hash)
        .timestamp(timestamp)
        .build();
    let timestamp_verifier = TimestampVerifier::new(
        &fake_block_median_time_context,
        &header,
        MOCK_MEDIAN_TIME_COUNT,
    );
    assert_error_eq!(
        timestamp_verifier.verify().unwrap_err(),
        TimestampError::BlockTimeTooNew {
            max,
            actual: timestamp,
        },
    );
}

#[test]
fn test_number() {
    let header = HeaderBuilder::new_with_number(10).build();

    let verifier = NumberVerifier::new(10, &header);
    assert_error_eq!(
        verifier.verify().unwrap_err(),
        NumberError {
            expected: 11,
            actual: 10,
        },
    );
}

#[test]
fn test_epoch() {
    {
        let parent = EpochNumberWithFraction::new(1, 1, 10);
        let epochs_malformed = vec![
            EpochNumberWithFraction::new_unchecked(1, 0, 0),
            EpochNumberWithFraction::new_unchecked(1, 10, 0),
            EpochNumberWithFraction::new_unchecked(1, 10, 5),
            EpochNumberWithFraction::new_unchecked(1, 10, 10),
        ];

        for epoch_malformed in epochs_malformed {
            let malformed = HeaderBuilder::default().epoch(epoch_malformed).build();
            let result = EpochVerifier::new(parent, &malformed).verify();
            assert!(result.is_err(), "input: {epoch_malformed:#}");
            assert_error_eq!(
                result.unwrap_err(),
                EpochError::Malformed {
                    value: epoch_malformed
                },
            );
        }
    }
    {
        let epochs = vec![
            (
                EpochNumberWithFraction::new_unchecked(1, 5, 10),
                EpochNumberWithFraction::new_unchecked(1, 5, 10),
            ),
            (
                EpochNumberWithFraction::new_unchecked(1, 5, 10),
                EpochNumberWithFraction::new_unchecked(1, 5, 11),
            ),
            (
                EpochNumberWithFraction::new_unchecked(1, 5, 10),
                EpochNumberWithFraction::new_unchecked(2, 5, 10),
            ),
            (
                EpochNumberWithFraction::new_unchecked(1, 5, 10),
                EpochNumberWithFraction::new_unchecked(1, 6, 11),
            ),
            (
                EpochNumberWithFraction::new_unchecked(1, 5, 10),
                EpochNumberWithFraction::new_unchecked(2, 6, 10),
            ),
            (
                EpochNumberWithFraction::new_unchecked(1, 9, 10),
                EpochNumberWithFraction::new_unchecked(2, 1, 10),
            ),
            (
                EpochNumberWithFraction::new_unchecked(1, 9, 10),
                EpochNumberWithFraction::new_unchecked(3, 0, 10),
            ),
        ];

        for (parent, epoch_current) in epochs {
            let current = HeaderBuilder::default().epoch(epoch_current).build();

            let result = EpochVerifier::new(parent, &current).verify();
            assert!(result.is_err(), "current: {current:#}, parent: {parent:#}");
            assert_error_eq!(
                result.unwrap_err(),
                EpochError::NonContinuous {
                    current: epoch_current,
                    parent,
                },
            );
        }
    }
    {
        let epochs = vec![
            (
                EpochNumberWithFraction::new_unchecked(1, 5, 10),
                EpochNumberWithFraction::new_unchecked(1, 6, 10),
            ),
            (
                EpochNumberWithFraction::new_unchecked(1, 9, 10),
                EpochNumberWithFraction::new_unchecked(2, 0, 10),
            ),
            (
                EpochNumberWithFraction::new_unchecked(1, 9, 10),
                EpochNumberWithFraction::new_unchecked(2, 0, 11),
            ),
        ];
        for (parent, epoch_current) in epochs {
            let current = HeaderBuilder::default().epoch(epoch_current).build();

            let result = EpochVerifier::new(parent, &current).verify();
            assert!(result.is_ok(), "current: {current:#}, parent: {parent:#}");
        }
    }
}

struct FakePowEngine;

impl PowEngine for FakePowEngine {
    fn verify(&self, _header: &Header) -> bool {
        false
    }
}

#[test]
fn test_pow_verifier() {
    let header = HeaderBuilder::default().build();
    let fake_pow_engine: &dyn PowEngine = &FakePowEngine;
    let verifier = PowVerifier::new(&header, fake_pow_engine);

    assert_error_eq!(verifier.verify().unwrap_err(), PowError::InvalidNonce);
}
