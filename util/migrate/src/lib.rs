//! KRYVON migrate.
//!
//! kryvon migrate help to migrate KRYVON's data on schema change.

// declare here for mute ./devtools/ci/check-cargotoml.sh error
extern crate num_cpus;

pub mod migrate;
mod migrations;
#[cfg(test)]
mod tests;
