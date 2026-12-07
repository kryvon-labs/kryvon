use kryvon_app_config::{ExitCode, KRYVONAppConfig};
use kryvon_chain_spec::ChainSpec;
use kryvon_resource::{Resource, SPEC_MAINNET_FILE_NAME};
use kryvon_types::H256;
use std::{fs, io::Write, path::PathBuf};
use tempfile::NamedTempFile;

pub fn update_mainnet_config(root_dir: PathBuf) -> Result<(), ExitCode> {
    let config = Resource::kryvon_config(&root_dir);
    let mut spec = KRYVONAppConfig::load_from_slice(&config.get()?)?.chain.spec;
    spec.absolutize(&root_dir);

    if spec == Resource::bundled(SPEC_MAINNET_FILE_NAME.to_owned()) {
        eprintln!("Node uses the mainnet spec bundled with this release");
        return Ok(());
    }
    let Resource::FileSystem { file } = spec else {
        eprintln!("Keeping the configured chain spec");
        return Ok(());
    };
    let contents = fs::read_to_string(&file)?;
    let current = ChainSpec::load_from(&Resource::raw(contents.clone())).map_err(config_error)?;
    if H256::from(current.hash) != ChainSpec::LEGACY_MAINNET_HASH {
        eprintln!("Keeping the configured chain spec at {}", file.display());
        return Ok(());
    }

    let bundled = ChainSpec::load_from(&Resource::bundled(SPEC_MAINNET_FILE_NAME.to_owned()))
        .map_err(config_error)?;
    let asert = bundled
        .params
        .asert
        .ok_or_else(|| config_error("Bundled ASERT parameters are missing"))?;
    let params = toml::to_string(&asert).map_err(config_error)?;
    let updated = format!("{contents}\n[params.asert]\n{params}");
    if ChainSpec::load_from(&Resource::raw(updated.clone()))
        .map_err(config_error)?
        .hash
        != bundled.hash
    {
        return Err(config_error(
            "The updated spec differs from the bundled mainnet spec",
        ));
    }

    let directory = file
        .parent()
        .ok_or_else(|| config_error("The spec file has no parent directory"))?;
    let mut staged = NamedTempFile::new_in(directory)?;
    staged
        .as_file()
        .set_permissions(fs::metadata(&file)?.permissions())?;
    staged.write_all(updated.as_bytes())?;
    staged.as_file().sync_all()?;
    staged.persist(&file).map_err(|err| err.error)?;
    eprintln!("Updated the mainnet chain spec at {}", file.display());
    Ok(())
}

fn config_error(err: impl std::fmt::Display) -> ExitCode {
    eprintln!("Could not update the mainnet config: {err}");
    ExitCode::Config
}
