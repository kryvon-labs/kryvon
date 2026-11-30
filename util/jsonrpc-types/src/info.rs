use crate::{AlertMessage, EpochNumberWithFraction, Timestamp};
use kryvon_types::U256;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Chain information.
#[derive(Deserialize, Serialize, Debug, JsonSchema)]
pub struct ChainInfo {
    /// The network name.
    ///
    /// Examples:
    ///
    /// * "kryvon" - Mirana the mainnet.
    /// * "kryvon_testnet" - Pudge the testnet.
    pub chain: String,
    /// The median time of the last 37 blocks, including the tip block.
    pub median_time: Timestamp,
    /// The epoch information of tip block in the chain.
    pub epoch: EpochNumberWithFraction,
    /// Current difficulty.
    ///
    /// Decoded from the epoch `compact_target`.
    #[schemars(schema_with = "crate::json_schema::u256_json_schema")]
    pub difficulty: U256,
    /// Whether the local node is in IBD, Initial Block Download.
    ///
    /// When a node starts and its chain tip timestamp is far behind the wall clock, it will enter
    /// the IBD until it catches up the synchronization.
    ///
    /// During IBD, the local node only synchronizes the chain with one selected remote node and
    /// stops responding the most P2P requests.
    pub is_initial_block_download: bool,
    /// Legacy alert list. Always empty because the alert protocol has been removed.
    pub alerts: Vec<AlertMessage>,
}
