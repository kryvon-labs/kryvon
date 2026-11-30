//! KRYVON metrics configurations.
//!
//! This crate is used to configure the [KRYVON metrics service].
//!
//! [KRYVON metrics service]: ../kryvon_metrics_service/index.html

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// The whole KRYVON metrics configuration.
///
/// This struct is used to configure [KRYVON metrics service].
///
/// # An example which is used in `kryvon.toml`:
/// ```toml
/// [metrics.exporter.prometheus]
/// target = { type = "prometheus", listen_address = "127.0.0.1:8100" }
/// ```
///
/// [KRYVON metrics service]: ../kryvon_metrics_service/index.html
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Stores all exporters configurations.
    #[serde(default)]
    pub exporter: HashMap<String, Exporter>,
}

/// The configuration of an exporter.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Exporter {
    /// How to output the metrics data.
    pub target: Target,
}

/// The target to output the metrics data.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[serde(tag = "type")]
pub enum Target {
    /// Outputs the metrics data through Prometheus.
    Prometheus {
        /// The HTTP listen address.
        listen_address: String,
    },
}
