//! The `cgsk` command line: `run` and `declaration` via `cgs::cli`, root store/workflow
//! commands via `cgs::cli::run_root`, and `schema` for `keynote.talk`.

#![forbid(unsafe_code)]

use std::path::Path;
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
        ["schema", "--write"] => {
            if let Err(e) = std::fs::create_dir_all("schema") {
                eprintln!("schema: {e}");
                return ExitCode::FAILURE;
            }
            for (name, text) in cgsk::brief::schema_files() {
                let path = Path::new("schema").join(name);
                if let Err(e) = std::fs::write(&path, text) {
                    eprintln!("{}: {e}", path.display());
                    return ExitCode::FAILURE;
                }
            }
            ExitCode::SUCCESS
        }
        ["schema", "--check"] => {
            for (name, expected) in cgsk::brief::schema_files() {
                let path = Path::new("schema").join(name);
                match std::fs::read_to_string(&path) {
                    Ok(actual) if actual == expected => {}
                    Ok(_) => {
                        eprintln!("stale schema: {}", path.display());
                        return ExitCode::from(3);
                    }
                    Err(e) => {
                        eprintln!("{}: {e}", path.display());
                        return ExitCode::FAILURE;
                    }
                }
            }
            ExitCode::SUCCESS
        }
        ["schema", kind] => match cgsk::brief::schema_for(kind) {
            Ok(val) => {
                println!("{val:#}");
                ExitCode::SUCCESS
            }
            Err(r) => {
                eprintln!("{}", serde_json::to_string(&r).unwrap_or(r.reason));
                ExitCode::FAILURE
            }
        },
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
