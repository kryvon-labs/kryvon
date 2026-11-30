use std::fs;
use std::io::{self, Read};

use crate::helper::prompt;
use base64::Engine;
use kryvon_app_config::{AppConfig, ExitCode, InitArgs};
use kryvon_constant::consensus::ENABLED_SCRIPT_HASH_TYPE;
use kryvon_jsonrpc_types::ScriptHashType;
use kryvon_resource::{
    AVAILABLE_SPECS, DB_OPTIONS_FILE_NAME, KRYVON_CONFIG_FILE_NAME, MINER_CONFIG_FILE_NAME,
    Resource, SPEC_DEV_FILE_NAME, TemplateContext,
};
use kryvon_types::H256;

use crate::cli;

const DEFAULT_LOCK_SCRIPT_HASH_TYPE: &str = "data";
const SQISIGN_LOCK_ARG_HEX_LEN: usize = 32 * 2 + 2;

pub fn init(args: InitArgs) -> Result<(), ExitCode> {
    let mut args = args;

    if args.list_chains {
        for spec in AVAILABLE_SPECS {
            println!("{spec}");
        }
        return Ok(());
    }

    if args.chain != "dev" && !args.customize_spec.is_unset() {
        eprintln!("Customizing consensus parameters for chain spec; only works for dev chains.");
        return Err(ExitCode::Failure);
    }

    let exported = Resource::exported_in(&args.root_dir);
    if !args.force && exported {
        eprintln!("Config files already exist; use --force to overwrite.");

        if args.interactive {
            let input = prompt("Overwrite config files now? ");

            if !["y", "Y"].contains(&input.trim()) {
                return Err(ExitCode::Failure);
            }
        } else {
            return Err(ExitCode::Failure);
        }
    }

    if args.interactive {
        let in_block_assembler_code_hash = prompt("code hash: ");
        let in_args = prompt("args: ");
        let in_hash_type = prompt("hash_type: ");

        args.block_assembler_code_hash = Some(in_block_assembler_code_hash.trim().to_string());

        args.block_assembler_args = in_args
            .split_whitespace()
            .map(|s| s.to_string())
            .collect::<Vec<String>>();

        args.block_assembler_hash_type =
            match serde_plain::from_str::<ScriptHashType>(in_hash_type.trim()).ok() {
                Some(hash_type) => {
                    let val = hash_type as u8;
                    if !ENABLED_SCRIPT_HASH_TYPE.contains(&val) {
                        eprintln!("Invalid block assembler hash type");
                        return Err(ExitCode::Failure);
                    }
                    hash_type
                }
                None => {
                    eprintln!("Invalid block assembler hash type");
                    return Err(ExitCode::Failure);
                }
            };

        let in_message = prompt("message: ");
        args.block_assembler_message = Some(in_message.trim().to_string());
    }

    for value in &mut args.block_assembler_args {
        if !value.starts_with("0x") {
            let hash = kryvon_crypto::address::recipient_hash(value).map_err(|error| {
                eprintln!("{error}");
                ExitCode::Config
            })?;
            *value = format!("{:#x}", H256(hash));
        }
    }

    let default_code_hash_option = Some(format!(
        "{:#x}",
        H256(kryvon_crypto::transaction::SQISIGN_LOCK_CODE_HASH)
    ));

    let block_assembler_code_hash =
        args.block_assembler_code_hash
            .as_ref()
            .or(if !args.block_assembler_args.is_empty() {
                default_code_hash_option.as_ref()
            } else {
                None
            });

    let block_assembler = match block_assembler_code_hash {
        Some(hash) => {
            if ScriptHashType::Data != args.block_assembler_hash_type
                || default_code_hash_option.as_ref() != Some(hash)
                || args.block_assembler_args.len() != 1
                || args.block_assembler_args[0].len() != SQISIGN_LOCK_ARG_HEX_LEN
            {
                eprintln!(
                    "Block assembler requires the native SQIsign code hash, hash_type=data and one 32-byte public-key hash"
                );
                return Err(ExitCode::Config);
            }
            format!(
                "[block_assembler]\n\
                 code_hash = \"{}\"\n\
                 args = \"{}\"\n\
                 hash_type = \"{}\"\n\
                 message = \"{}\"",
                hash,
                args.block_assembler_args.join("\", \""),
                args.block_assembler_hash_type,
                args.block_assembler_message
                    .unwrap_or_else(|| "0x".to_string()),
            )
        }
        None => {
            eprintln!(
                "WARN: Mining feature is disabled because of the lack of the block assembler config options."
            );
            format!(
                "# Native SQIsign payment example:\n\
                 # [block_assembler]\n\
                 # code_hash = \"{}\"\n\
                 # args = \"SHA3-256 of the 83-byte SQIsign public key\"\n\
                 # hash_type = \"{}\"\n\
                 # message = \"A 0x-prefixed hex string\"",
                default_code_hash_option.unwrap_or_default(),
                DEFAULT_LOCK_SCRIPT_HASH_TYPE,
            )
        }
    };

    println!(
        "{} KRYVON directory in {}",
        if !exported {
            "Initialized"
        } else {
            "Reinitialized"
        },
        args.root_dir.display()
    );

    let log_to_file = args.log_to_file.to_string();
    let log_to_stdout = args.log_to_stdout.to_string();
    let mut context = TemplateContext::new(
        &args.chain,
        vec![
            ("rpc_port", args.rpc_port.as_str()),
            ("p2p_port", args.p2p_port.as_str()),
            ("log_to_file", log_to_file.as_str()),
            ("log_to_stdout", log_to_stdout.as_str()),
            ("block_assembler", block_assembler.as_str()),
            ("spec_source", "bundled"),
        ],
    );

    if let Some(spec_file) = args.import_spec {
        context.insert("spec_source", "file");

        let specs_dir = args.root_dir.join("specs");
        fs::create_dir_all(&specs_dir)?;
        let target_file = specs_dir.join(format!("{}.toml", args.chain));

        if spec_file == "-" {
            println!("Create specs/{}.toml from stdin", args.chain);
            let mut encoded_content = String::new();
            io::stdin().read_to_string(&mut encoded_content)?;
            let base64_config =
                base64::engine::GeneralPurposeConfig::new().with_decode_allow_trailing_bits(true);
            let base64_engine =
                base64::engine::GeneralPurpose::new(&base64::alphabet::STANDARD, base64_config);
            let spec_content = base64_engine.encode(encoded_content.trim());
            fs::write(target_file, spec_content)?;
        } else {
            println!("copy {} to specs/{}.toml", spec_file, args.chain);
            fs::copy(spec_file, target_file)?;
        }
    } else if args.chain == "dev" {
        println!("Create {SPEC_DEV_FILE_NAME}");
        let bundled = Resource::bundled(SPEC_DEV_FILE_NAME.to_string());
        let kvs = args.customize_spec.key_value_pairs();
        let context_spec =
            TemplateContext::new("customize", kvs.iter().map(|(k, v)| (*k, v.as_str())));
        bundled.export(&context_spec, &args.root_dir)?;
    }

    println!("Create {KRYVON_CONFIG_FILE_NAME}");
    Resource::bundled_kryvon_config().export(&context, &args.root_dir)?;
    println!("Create {MINER_CONFIG_FILE_NAME}");
    Resource::bundled_miner_config().export(&context, &args.root_dir)?;
    println!("Create {DB_OPTIONS_FILE_NAME}");
    Resource::bundled_db_options().export(&context, &args.root_dir)?;

    let genesis_hash = AppConfig::load_for_subcommand(args.root_dir, cli::CMD_INIT)?
        .chain_spec()?
        .build_genesis()
        .map_err(|err| {
            eprintln!(
                "Couldn't build the genesis block from the generated chain spec, since {err}"
            );
            ExitCode::Failure
        })?
        .hash();
    println!("Genesis Hash: {genesis_hash:#x}");

    Ok(())
}
