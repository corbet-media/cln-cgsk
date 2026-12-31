//! Shared tool serialization structs and deterministic `timeline.json` encoding for `cgsk` and
//! `tools/*` binaries.

use cgs::noun::Mark;
use serde::{Deserialize, Serialize};

use crate::plan::TimelinePlan;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolRenderPlan {
    pub contract: u16,
    pub plan: TimelinePlan,
    pub marks: Vec<Mark>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolRenderResult {
    pub timeline_path: String,
    pub marks: Vec<Mark>,
}

/// Serializes a validated [`TimelinePlan`] as pretty UTF-8 JSON with trailing newline.
pub fn encode_timeline(plan: &TimelinePlan) -> Result<Vec<u8>, serde_json::Error> {
    let mut bytes = serde_json::to_vec_pretty(plan)?;
    bytes.push(b'\n');
    Ok(bytes)
}
