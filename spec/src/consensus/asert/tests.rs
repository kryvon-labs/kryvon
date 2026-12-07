use super::*;
use kryvon_types::utilities::compact_to_difficulty;

const TIME: u64 = 1_800_000_000_000;
const HEIGHT: BlockNumber = 13;
const POW_LIMIT: u32 = 0x2001_0000;
const PARAMS: AsertParams = AsertParams {
    anchor_height: HEIGHT,
    anchor_timestamp: TIME,
    anchor_difficulty: 5_000_000_000_000,
    half_life: 1_800,
};

fn work(compact: u32) -> u64 {
    let bytes = compact_to_difficulty(compact).to_le_bytes();
    assert!(bytes[8..].iter().all(|&byte| byte == 0));
    u64::from_le_bytes(bytes[..8].try_into().unwrap())
}

#[test]
fn schedule_and_known_targets() {
    let asert = Asert::new(PARAMS, POW_LIMIT).unwrap();
    for (delay, expected) in [
        (-3_600_000, 0x1b0e_12e1),
        (-1_800_000, 0x1b1c_25c2),
        (-900_001, 0x1b27_cd81),
        (-120_000, 0x1b35_c1b5),
        (-1, 0x1b38_4b68),
        (0, 0x1b38_4b84),
        (1, 0x1b38_4b84),
        (120_000, 0x1b3a_f689),
        (900_000, 0x1b4f_9b3a),
        (1_800_000, 0x1b70_9709),
        (3_600_000, 0x1be1_2e13),
    ] {
        let timestamp = TIME.checked_add_signed(delay).unwrap();
        assert_eq!(asert.compact_target(HEIGHT, timestamp), expected);
        assert_eq!(
            asert.compact_target(HEIGHT + 1_000, timestamp + 60_000_000),
            expected
        );
        println!(
            "delay_ms={delay} compact={expected:#010x} difficulty={}",
            work(expected)
        );
    }
    for (delay, expected) in [
        (0, 5_000_000_000_000),
        (1_800_000, 2_500_000_000_000),
        (3_600_000, 1_250_000_000_000),
    ] {
        assert!(
            work(asert.compact_target(HEIGHT, TIME + delay)).abs_diff(expected) * 1_000_000
                < expected
        );
    }
}

#[test]
fn clamps_and_future_advantage() {
    let asert = Asert::new(PARAMS, POW_LIMIT).unwrap();
    let day_late = asert.compact_target(HEIGHT, TIME + 86_400_000);
    assert_eq!(day_late, POW_LIMIT);
    assert_eq!(asert.compact_target(HEIGHT, TIME + 86_400_000), day_late);
    assert_eq!(asert.compact_target(HEIGHT, u64::MAX), POW_LIMIT);
    for timestamp in [0, TIME, u64::MAX] {
        assert_eq!(asert.compact_target(u64::MAX, timestamp), 0x1101_0000);
    }
    let mut max_basis_points = 0;
    for delta in (-1_800_000..1_800_000).step_by(1_000) {
        let now = TIME.checked_add_signed(delta).unwrap();
        let current = work(asert.compact_target(HEIGHT, now));
        let future = work(asert.compact_target(HEIGHT, now + Asert::ALLOWED_FUTURE_BLOCKTIME));
        assert!(future <= current);
        assert!(u128::from(current) * 100 <= u128::from(future) * 105);
        max_basis_points = max_basis_points.max((current - future) * 10_000 / future);
    }
    assert!((470..=475).contains(&max_basis_points));
    println!(
        "24h clamp compact={day_late:#010x}; largest +120s target gain={max_basis_points} basis points"
    );
}

#[test]
fn genesis_difficulty_can_anchor_at_the_exact_pow_limit() {
    let genesis = 0x1e02_cbd3;
    let params = AsertParams {
        anchor_difficulty: work(genesis),
        ..PARAMS
    };
    let asert = Asert::new(params, genesis).unwrap();
    assert_eq!(asert.compact_target(HEIGHT, TIME), genesis);
    assert_eq!(asert.compact_target(HEIGHT, TIME + 60_000), genesis);
    assert_ne!(asert.compact_target(HEIGHT + 1, TIME), genesis);
    assert!(
        Asert::new(
            AsertParams {
                anchor_difficulty: params.anchor_difficulty - 1,
                ..params
            },
            genesis
        )
        .is_err()
    );
}

#[test]
fn rejects_invalid_anchor_parameters() {
    for params in [
        AsertParams {
            anchor_height: 0,
            ..PARAMS
        },
        AsertParams {
            anchor_timestamp: 0,
            ..PARAMS
        },
        AsertParams {
            anchor_difficulty: 0,
            ..PARAMS
        },
        AsertParams {
            anchor_difficulty: 10,
            ..PARAMS
        },
        AsertParams {
            half_life: 0,
            ..PARAMS
        },
        AsertParams {
            half_life: u64::MAX,
            ..PARAMS
        },
    ] {
        assert!(Asert::new(params, POW_LIMIT).is_err());
    }
}

#[test]
fn hashrate_and_two_hour_stall() {
    let asert = Asert::new(PARAMS, POW_LIMIT).unwrap();
    let mut timestamp = TIME;
    let mut height = HEIGHT;
    let mut last_block = TIME;
    let mut credit = 0u128;
    let mut averages = Vec::new();
    for rate in [100_000_000_000u64, 1_000_000_000_000, 0, 100_000_000_000] {
        if rate == 0 {
            let before = work(asert.compact_target(height, timestamp));
            timestamp += 7_200_000;
            let after = work(asert.compact_target(height, timestamp));
            assert!(before.abs_diff(after * 16) * 10_000 < before);
            println!(
                "stall height={height} duration_s=7200 blocks=0 next difficulty {before} -> {after}"
            );
            continue;
        }
        // Integrate expected hash work in one-second steps using fixed-point credit.
        let phase_start = timestamp;
        let mut first_block = None;
        let mut interval_sum = 0;
        let mut intervals = 0;
        for second in 1..=21_600 {
            timestamp += 1_000;
            let difficulty = work(asert.compact_target(height, timestamp));
            credit += (u128::from(rate) << 32) / u128::from(difficulty);
            if credit < 1 << 32 {
                continue;
            }
            credit -= 1 << 32;
            height += 1;
            first_block.get_or_insert(timestamp - phase_start);
            if second > 14_400 {
                interval_sum += timestamp - last_block;
                intervals += 1;
            }
            last_block = timestamp;
        }
        let average = interval_sum / intervals;
        let first = first_block.unwrap();
        println!(
            "hashrate={rate} first_block_ms={first} settled_intervals={intervals} average_ms={average}"
        );
        assert!((59_000..=61_000).contains(&average));
        if averages.len() == 2 {
            assert!(first < 60_000);
        }
        averages.push(average);
    }
}
