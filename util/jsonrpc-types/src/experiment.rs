use crate::Cycle;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Response result of the RPC method `estimate_cycles`.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Eq, Hash, Debug, JsonSchema)]
pub struct EstimateCycles {
    /// The count of cycles that the VM has consumed to verify this transaction.
    pub cycles: Cycle,
}

