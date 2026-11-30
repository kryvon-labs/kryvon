// SPDX-License-Identifier: Apache-2.0

use kryvon_sqisign::{PrivateKey, Sqisign};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::process::ExitCode;
use std::time::{Duration, Instant};

const HELP: &str =
    "SQIsign Rust experiment: generate keys, recover the public key, sign, and verify.

Usage: sqisign-experiment [--message TEXT] [--iterations N] [--save-private-key FILE]
       sqisign-experiment --recover-public-key FILE

  -m, --message TEXT   UTF-8 message (default: Hello from Rust SQIsign!)
  -n, --iterations N   Number of runs, each with a fresh key pair (default: 1)
  --save-private-key FILE    Save the first run's raw private key to a new file
  --recover-public-key FILE  Read only a raw private-key file and print its public key
  -h, --help           Show this help

Build settings: pinned p324_3, reference implementation (SQIsign Level I).

Native API calls are timed in milliseconds; public-key recovery is in microseconds.
Recovery borrows the public-key prefix stored in this repo's private-key format.
Build time, printing, file I/O, and secret-key cleanup are excluded.";

struct Options {
    message: String,
    iterations: usize,
    save_private_key: Option<String>,
    recover_public_key: Option<String>,
}

fn options() -> Result<Option<Options>, String> {
    let mut options = Options {
        message: "Hello from Rust SQIsign!".into(),
        iterations: 1,
        save_private_key: None,
        recover_public_key: None,
    };
    let mut experiment_options = false;
    let mut arguments = env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "-h" | "--help" => return Ok(None),
            "-m" | "--message" => {
                experiment_options = true;
                options.message = arguments.next().ok_or("--message requires a value")?;
            }
            "-n" | "--iterations" => {
                experiment_options = true;
                options.iterations = arguments
                    .next()
                    .ok_or("--iterations requires a value")?
                    .parse::<usize>()
                    .map_err(|_| "--iterations must be a positive integer")?;
                if options.iterations == 0 {
                    return Err("--iterations must be greater than zero".into());
                }
            }
            "--save-private-key" => {
                options.save_private_key = Some(
                    arguments
                        .next()
                        .ok_or("--save-private-key requires a file path")?,
                );
            }
            "--recover-public-key" => {
                options.recover_public_key = Some(
                    arguments
                        .next()
                        .ok_or("--recover-public-key requires a file path")?,
                );
            }
            _ => {
                return Err(format!(
                    "Unknown argument: {argument}. Use --help for usage."
                ))
            }
        }
    }
    if options.recover_public_key.is_some()
        && (experiment_options || options.save_private_key.is_some())
    {
        return Err("Recovery mode takes only --recover-public-key FILE".into());
    }
    Ok(Some(options))
}

fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000.0
}

fn microseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000_000.0
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn save_private_key(path: &str, private_key: &PrivateKey) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(|error| format!("Could not create private-key file {path:?}: {error}"))?;
    file.write_all(private_key.as_bytes())
        .map_err(|error| format!("Could not save private key: {error}"))
}

fn run() -> Result<(), String> {
    let Some(options) = options()? else {
        println!("{HELP}");
        return Ok(());
    };
    let sqisign = Sqisign::new();
    let sizes = sqisign.sizes();

    println!("Algorithm:      {}", sqisign.algorithm);
    println!(
        "Implementation: {} (native Release build)",
        sqisign.implementation
    );
    if let Some(path) = options.recover_public_key {
        let private_bytes = fs::read(&path)
            .map_err(|error| format!("Could not read private-key file {path:?}: {error}"))?;
        let private_key = sqisign.private_key_from_bytes(private_bytes)?;
        let start = Instant::now();
        let public_key = sqisign.public_key_from_private(&private_key);
        let recovery_time = start.elapsed();
        println!("Recovery input:  private key only ({path})");
        println!("Private key size: {} bytes", sizes.secret_key_bytes);
        println!("Public key size:  {} bytes", public_key.len());
        println!("Recovery time:    {:.3} us", microseconds(recovery_time));
        println!("Recovered public key: {}", hex(&public_key));
        println!(
            "Read the first {} bytes stored in the serialized private key.",
            sizes.public_key_bytes
        );
        return Ok(());
    }
    let message = options.message.as_bytes();
    println!("Message:        {:?}", options.message);
    println!("Iterations:     {}", options.iterations);
    println!();
    println!("Private key size:       {} bytes", sizes.secret_key_bytes);
    println!("Public key size:        {} bytes", sizes.public_key_bytes);
    println!("Message size:           {} bytes", message.len());
    println!(
        "Recovery input:         private key only (public key is stored in its first {} bytes)",
        sizes.public_key_bytes
    );
    println!(
        "Signature size:         {} bytes (detached)",
        sizes.signature_bytes
    );
    println!(
        "Message + signature:    {} bytes",
        message.len() + sizes.signature_bytes
    );
    println!();
    println!(
        "{:>6}  {:>13}  {:>13}  {:>13}  {:>13}  PK match  Verification",
        "Run", "Keygen (ms)", "Recover (us)", "Sign (ms)", "Verify (ms)"
    );

    let mut total_keygen = Duration::ZERO;
    let mut total_recovery = Duration::ZERO;
    let mut total_sign = Duration::ZERO;
    let mut total_verify = Duration::ZERO;
    let mut first_public_keys = None;
    for iteration in 1..=options.iterations {
        let start = Instant::now();
        let keys = sqisign.keypair()?;
        let keygen_time = start.elapsed();
        let start = Instant::now();
        let recovered_public = sqisign.public_key_from_private(&keys.private);
        let recovery_time = start.elapsed();
        if recovered_public != keys.public {
            return Err(format!(
                "Recovered public key did not match in run {iteration}"
            ));
        }
        let start = Instant::now();
        let signature = sqisign.sign(message, &keys.private)?;
        let sign_time = start.elapsed();
        let start = Instant::now();
        let valid = sqisign.verify(message, &signature, recovered_public)?;
        let verify_time = start.elapsed();
        println!(
            "{iteration:>6}  {:>13.3}  {:>13.3}  {:>13.3}  {:>13.3}  MATCH     {}",
            milliseconds(keygen_time),
            microseconds(recovery_time),
            milliseconds(sign_time),
            milliseconds(verify_time),
            if valid { "VALID" } else { "FAILED" }
        );
        if !valid {
            return Err(format!("Signature verification failed in run {iteration}"));
        }
        if iteration == 1 {
            if let Some(path) = &options.save_private_key {
                save_private_key(path, &keys.private)?;
            }
            first_public_keys = Some((keys.public, recovered_public.to_vec()));
        }
        total_keygen += keygen_time;
        total_recovery += recovery_time;
        total_sign += sign_time;
        total_verify += verify_time;
    }

    if options.iterations > 1 {
        let count = options.iterations as f64;
        println!(
            "{:>6}  {:>13.3}  {:>13.3}  {:>13.3}  {:>13.3}  MATCH     all VALID",
            "Mean",
            milliseconds(total_keygen) / count,
            microseconds(total_recovery) / count,
            milliseconds(total_sign) / count,
            milliseconds(total_verify) / count,
        );
    }
    if let Some((original, recovered)) = first_public_keys {
        println!();
        println!("Original public key (run 1):  {}", hex(&original));
        println!("Recovered public key (run 1): {}", hex(&recovered));
        println!("Public keys match: YES; signature verified with the recovered key.");
    }
    if let Some(path) = options.save_private_key {
        println!("First run's private key saved to: {path}");
    }
    println!();
    println!(
        "Times cover library calls and public-key prefix access; build time and I/O are excluded."
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
