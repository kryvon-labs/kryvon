#![allow(missing_docs)]

use std::env;
use std::path::Path;

fn main() {
    // Check if working directory is in test/ by looking for template/kryvon.toml
    if !Path::new("template/kryvon.toml").exists() {
        // Try test/template/kryvon.toml
        if Path::new("test/template/kryvon.toml").exists() {
            env::set_current_dir("test").expect("Failed to change directory to test/");
        } else {
            eprintln!("Error: Cannot find template/kryvon.toml in current or test/ directory");
            std::process::exit(1);
        }
    }

    kryvon_test::main_test();
}
