use clap::Command;

use crate::cli::*;

#[test]
fn native_address_argument_decodes_to_the_premine_recipient() {
    let address = "kry1ql34pfmazrhdfs05xx4yu93sp2yepg7s7xppnmduwqgntl660nyyq6zrd7k";
    let matches = basic_app()
        .try_get_matches_from([BIN_NAME, "init", "--ba-arg", address])
        .unwrap();
    let (_, args) = matches.subcommand().unwrap();
    assert_eq!(
        args.get_one::<String>(ARG_BA_ARG).unwrap(),
        "0xfc6a14efa21dda983e863549c2c6015132147a1e30433db78e0226bfeb4f9908"
    );
    assert!(
        basic_app()
            .try_get_matches_from([BIN_NAME, "init", "--ba-arg", "0x00"])
            .is_err()
    );
}

#[test]
fn stats_args() {
    let app = Command::new("stats_args_test")
        .arg_required_else_help(true)
        .subcommand(stats());

    let stats = app.clone().try_get_matches_from(vec!["", CMD_STATS]);
    assert!(stats.is_ok());

    let stats = app
        .clone()
        .try_get_matches_from(vec!["", CMD_STATS, "--from", "10"]);
    assert!(stats.is_ok());

    let stats = app
        .clone()
        .try_get_matches_from(vec!["", CMD_STATS, "--to", "100"]);
    assert!(stats.is_ok());

    let stats = app.try_get_matches_from(vec!["", CMD_STATS, "--from", "10", "--to", "100"]);
    assert!(stats.is_ok());

    let matches = basic_app()
        .try_get_matches_from([BIN_NAME, "--stats", "--from", "10", "--to", "100"])
        .unwrap();
    let (command, args) = matches.subcommand().unwrap();
    assert_eq!(command, CMD_STATS);
    assert_eq!(args.get_one::<u64>(ARG_FROM), Some(&10));
    assert_eq!(args.get_one::<u64>(ARG_TO), Some(&100));
}

#[test]
fn ba_message_requires_ba_arg_or_ba_code_hash() {
    let ok_ba_arg = basic_app().try_get_matches_from([
        BIN_NAME,
        "init",
        "--ba-message",
        "0x00",
        "--ba-arg",
        "0xfc6a14efa21dda983e863549c2c6015132147a1e30433db78e0226bfeb4f9908",
    ]);
    let ba_code_hash = basic_app().try_get_matches_from([
        BIN_NAME,
        "init",
        "--ba-message",
        "0x00",
        "--ba-code-hash",
        "0x00",
    ]);
    let err = basic_app().try_get_matches_from([BIN_NAME, "init", "--ba-message", "0x00"]);

    assert!(
        ok_ba_arg.is_ok(),
        "--ba-message is ok with --ba-arg, but gets error: {:?}",
        ok_ba_arg.err()
    );
    assert!(ba_code_hash.is_err());
    assert!(
        err.is_err(),
        "--ba-message requires --ba-arg or --ba-code-hash"
    );

    let err = err.err().unwrap();
    assert_eq!(clap::error::ErrorKind::MissingRequiredArgument, err.kind());
    assert!(err.to_string().contains("--ba-arg"));
    assert!(err.to_string().contains("--ba-code-hash"));
}

#[test]
fn ba_arg_and_ba_code_hash() {
    let matches = basic_app().try_get_matches_from([
        BIN_NAME,
        "init",
        "--ba-code-hash",
        "0x00",
        "--ba-arg",
        "0xfc6a14efa21dda983e863549c2c6015132147a1e30433db78e0226bfeb4f9908",
    ]);
    assert!(matches.is_err());
}

#[test]
fn rejects_advanced_block_assembler_flag() {
    assert!(
        basic_app()
            .try_get_matches_from([BIN_NAME, "run", "--ba-advanced"])
            .is_err()
    );
}

#[test]
/// 2 cases in which use h256 validator:
/// kryvon init --ba-code-hash
/// kryvon run --assume-valid-target
/// not for `kryvon init --ba-arg` && `kryvon init --ba-message`
fn h256_as_validator() {
    let ok_matches = basic_app().try_get_matches_from([
        BIN_NAME,
        "init",
        "--ba-code-hash",
        "0x00d1b86f6824d33a91b72ec20e2118cf7788a5ffff656bd1ea1ea638c764cb5f",
        "--ba-arg",
        "0xfc6a14efa21dda983e863549c2c6015132147a1e30433db78e0226bfeb4f9908",
    ]);
    assert!(ok_matches.is_ok());

    let err_matches = basic_app().try_get_matches_from([
        BIN_NAME,
        "init",
        "--ba-code-hash",
        "0xd1b86f6824d33a91b72ec20e2118cf7788a5ffff656bd1ea1ea638c764cb5f",
        "--ba-arg",
        "0xfc6a14efa21dda983e863549c2c6015132147a1e30433db78e0226bfeb4f9908",
    ]);
    let err = err_matches.err().unwrap();
    assert_eq!(clap::error::ErrorKind::ValueValidation, err.kind());

    let err_matches = basic_app().try_get_matches_from([
        BIN_NAME,
        "init",
        "--ba-code-hash",
        "0x4630c0",
        "--ba-arg",
        "0xfc6a14efa21dda983e863549c2c6015132147a1e30433db78e0226bfeb4f9908",
    ]);
    let err = err_matches.err().unwrap();
    assert_eq!(clap::error::ErrorKind::ValueValidation, err.kind());

    let ok_matches = basic_app().try_get_matches_from([
        BIN_NAME,
        "run",
        "--assume-valid-target",
        "0x94a4e93601f7295501891764880d37e9fcf886d02bf64b3d06f9137db8fa981e",
    ]);
    assert!(ok_matches.is_ok());
    let err_matches = basic_app().try_get_matches_from([
        BIN_NAME,
        "run",
        "--assume-valid-target",
        "0x94a4e93601f729550",
    ]);
    let err = err_matches.err().unwrap();
    assert_eq!(clap::error::ErrorKind::ValueValidation, err.kind());
}
