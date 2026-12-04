use serde::{Deserialize, Serialize};
use std::fmt;

/// Pool verification control commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChunkCommand {
    Suspend,
    Resume,
    Stop,
}

/// Location of an invalid authorization field in the retained cell serialization.
#[derive(Copy, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ScriptGroupType {
    Lock,
    Type,
}

impl fmt::Display for ScriptGroupType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Lock => "Lock",
            Self::Type => "Type",
        })
    }
}
