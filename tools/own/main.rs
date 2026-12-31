//! `cgsk-own`: built-in `keynote.talk` timeline tool binary answering `facts` and
//! `build --plan <file> --out <dir>` over the shared `cgsk` library.

#![forbid(unsafe_code)]

use cgs::tools::program::Out;
use cgs::{Refusal, Result};
use cgsk::render::{ToolRenderPlan, ToolRenderResult, encode_timeline};
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    cgs::tools::program::main("cgsk-own", include_str!("tool.toml"), build)
}

fn build(plan: &[u8], _: &Path, out: &mut Out<'_>) -> Result<()> {
    let input: ToolRenderPlan = serde_json::from_slice(plan)
        .map_err(|e| Refusal::invalid(format!("invalid render plan JSON: {e}")))?;
    if input.contract != cgs::CONTRACT {
        return Err(Refusal::invalid(format!(
            "render plan contract {} != expected {}",
            input.contract,
            cgs::CONTRACT
        )));
    }
    if input.plan.contract != cgs::CONTRACT {
        return Err(Refusal::invalid(format!(
            "plan contract {} != expected {}",
            input.plan.contract,
            cgs::CONTRACT
        )));
    }

    let bytes = encode_timeline(&input.plan)
        .map_err(|e| Refusal::unavailable(format!("cannot encode timeline JSON: {e}")))?;

    let timeline_path = "timeline.json".to_owned();
    out.write(&timeline_path, &bytes)?;

    let result = ToolRenderResult {
        timeline_path,
        marks: input.marks,
    };
    out.result(&result)
}
