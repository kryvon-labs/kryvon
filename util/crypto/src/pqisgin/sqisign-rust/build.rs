// SPDX-License-Identifier: Apache-2.0

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn run(command: &mut Command) {
    let output = command.output().unwrap_or_else(|error| {
        panic!("Could not run CMake: {error}. Install CMake and a C11 compiler.")
    });
    if !output.status.success() {
        panic!(
            "CMake failed ({}):\n{}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let repository = manifest.parent().unwrap();
    let native = manifest.join("native");
    let build = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("native");

    for path in [
        repository.join("CMakeLists.txt"),
        repository.join(".cmake"),
        repository.join("src"),
        repository.join("include"),
        repository.join("apps/CMakeLists.txt"),
        repository.join("test/CMakeLists.txt"),
        native.clone(),
    ] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    for name in [
        "SQISIGN_VARIANT",
        "SQISIGN_BUILD_TYPE",
        "CC",
        "CFLAGS",
        "CMAKE_GENERATOR",
        "AR",
    ] {
        println!("cargo:rerun-if-env-changed={name}");
    }

    let variant = env::var("SQISIGN_VARIANT").unwrap_or_else(|_| "p324_3".into());
    assert!(
        variant == "p324_3",
        "Kryvon pins SQISIGN_VARIANT to p324_3 (Level I)"
    );
    let implementation = env::var("SQISIGN_BUILD_TYPE").unwrap_or_else(|_| "ref".into());
    assert!(
        implementation == "ref",
        "Kryvon pins SQISIGN_BUILD_TYPE to ref"
    );
    assert_eq!(
        env::var("CARGO_CFG_TARGET_FAMILY").unwrap(),
        "unix",
        "This experiment currently supports macOS and Linux/Unix"
    );
    assert_eq!(
        env::var("HOST").unwrap(),
        env::var("TARGET").unwrap(),
        "Cross-compilation is not configured for this experiment"
    );

    run(Command::new("cmake")
        .arg("-S")
        .arg(&native)
        .arg("-B")
        .arg(&build)
        .arg("-DCMAKE_BUILD_TYPE=Release")
        .arg(format!("-DSQISIGN_RUST_VARIANT={variant}"))
        .arg(format!("-DSQISIGN_BUILD_TYPE={implementation}")));
    run(Command::new("cmake")
        .arg("--build")
        .arg(&build)
        .args([
            "--config",
            "Release",
            "--target",
            "sqisign_rust_bridge",
            "--parallel",
        ])
        .arg(env::var("NUM_JOBS").unwrap_or_else(|_| "1".into())));

    let archives = fs::read_to_string(build.join("archives.txt")).unwrap();
    let bundled = build.join("libkryvon_sqisign.a");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "macos" {
        run(Command::new("/usr/bin/libtool")
            .args(["-static", "-o"])
            .arg(&bundled)
            .args(archives.lines()));
    } else {
        let ar = env::var("AR").unwrap_or_else(|_| "ar".into());
        let mut objects = Vec::new();
        for (index, archive) in archives.lines().enumerate() {
            let directory = build.join(format!("objects-{index}"));
            if directory.exists() {
                fs::remove_dir_all(&directory).unwrap();
            }
            fs::create_dir_all(&directory).unwrap();
            run(Command::new(&ar)
                .current_dir(&directory)
                .args(["x", archive]));
            objects.extend(
                fs::read_dir(directory)
                    .unwrap()
                    .map(|entry| entry.unwrap().path()),
            );
        }
        objects.sort();
        if bundled.exists() {
            fs::remove_file(&bundled).unwrap();
        }
        run(Command::new(ar).arg("crs").arg(&bundled).args(objects));
    }
    println!("cargo:rustc-link-search=native={}", build.display());
    println!("cargo:rustc-link-lib=static=kryvon_sqisign");
}
