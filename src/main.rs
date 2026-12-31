//! The `cgsk` command line: `run` and `declaration` via `cgs::cli`, root store/workflow
//! commands via `cgs::cli::run_root`, and `schema` for `keynote.talk`.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use cgsk::generator::Keynote;

fn print_usage() {
    eprintln!(
        "usage: cgsk <command> [options]

generator commands:
  declaration
  run --order <file> --store <dir> --door <cds or bundle>
  schema [--write | --check | <kind>]

store & workflow commands (forwarded to cgs):
  info | read | list | find | parts | note | offer | pick | plan | send | approve | manifest | reasons | propose | conform"
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["-h"] | ["--help"] | ["help"] => {
            print_usage();
            ExitCode::SUCCESS
        }
        ["schema", what] => cgs::cli::schema_command(what, cgsk::brief::schema_files, |kind| {
            cgsk::brief::schema_for(kind).map_err(|r| serde_json::to_string(&r).unwrap_or(r.reason))
        }),
        [
            "info" | "read" | "list" | "find" | "parts" | "note" | "offer" | "pick" | "plan"
            | "send" | "approve" | "manifest" | "reasons" | "propose" | "conform",
            ..,
        ] => ExitCode::from(cgs::cli::run_root(
            &args,
            &mut std::io::stdout(),
            &mut std::io::stderr(),
        )),
        _ => cgs::cli::main(Keynote),
    }
}
