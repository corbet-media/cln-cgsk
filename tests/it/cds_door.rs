use std::path::PathBuf;
use std::process::Command;

use cgs::cal::convention::agent::{Context, IdempotencyKey};
use cgs::cal::convention::envelope::{Actor, Cause};
use cgs::cal::convention::external::External;
use cgs::door::{Bundle, CommandDoor};
use cgs::kit::Env;
use cgs::noun::{Order, OrderId};
use cgs::sink::MemorySink;
use cgs::store::{FsStore, OrderState};
use cgsk::brief::KIND_KEYNOTE;
use cgsk::generator::Keynote;
use serde_json::json;

use crate::common::{default_parts, default_tools, temp_dir};

#[test]
fn real_cds_door_for_keynote_talk() {
    let Some(door_bin) = std::env::var_os("CDS_DOOR_BIN") else {
        eprintln!("skipping real_cds_door_for_keynote_talk: CDS_DOOR_BIN is not set");
        return;
    };
    let Some(pieces_dir) = std::env::var_os("CDS_PIECES_DIR") else {
        eprintln!("skipping real_cds_door_for_keynote_talk: CDS_PIECES_DIR is not set");
        return;
    };
    let door_path = PathBuf::from(door_bin);
    let pieces_path = PathBuf::from(pieces_dir);
    if !door_path.is_file() || !pieces_path.is_dir() {
        eprintln!(
            "skipping real_cds_door_for_keynote_talk: {} or {} missing",
            door_path.display(),
            pieces_path.display()
        );
        return;
    }

    let out = Command::new(&door_path)
        .args(["door", "--kind", KIND_KEYNOTE, "--pieces"])
        .arg(&pieces_path)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "cds door --kind {KIND_KEYNOTE} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let bundle = Bundle::from_json(&out.stdout)
        .unwrap_or_else(|e| panic!("cds door --kind {KIND_KEYNOTE} invalid JSON bundle: {e}"));
    assert!(
        !bundle.layers().is_empty(),
        "expected non-empty layers from real cds door"
    );

    let tmp = temp_dir("cgsk-real-cds");
    let store = FsStore::new(tmp.join("store"));
    let sink = MemorySink::default();
    let door = CommandDoor::new(&door_path).with_pieces(&pieces_path);
    let parts = default_parts(&tmp);
    let keynote = Keynote;

    let order: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": KIND_KEYNOTE,
        "brief": {
            "title": "Real door keynote talk",
            "summary": "Keynote timeline verified end-to-end through the real cds door.",
            "segments": [
                {
                    "id": "opening",
                    "title": "Overview",
                    "lengthSeconds": 60,
                    "screen": "slides",
                    "slideId": "slide-1"
                }
            ],
            "rights": {
                "holder": "The test",
                "license": "LicenseRef-Test",
                "territories": ["001"],
                "audience": "general"
            }
        },
        "requestedAt": "2027-01-04T09:00:00.000Z[Europe/Zurich]"
    }))
    .unwrap();
    let mut env = Env::new(
        &store,
        &sink,
        &door,
        Context {
            actor: Actor::rule("cgs.k.test"),
            cause: Cause::Outside(External::new("test", "cds-door", "keynote").unwrap()),
            run: None,
            key: IdempotencyKey::new("real-cds/keynote").unwrap(),
        },
    );
    let tools = default_tools();
    env.parts = Some(&parts);
    env.tools = Some(&tools);
    let cdsq_path = pieces_path.join("cdsq");
    if cdsq_path.is_dir() {
        env.cdsq = Some(cdsq_path.clone());
    }
    let outcome = cgs::kit::run(&keynote, &order, &env).unwrap();
    assert_eq!(outcome.state, OrderState::Made);

    // If CDS_PIECES_DIR contains any real entry directories (e.g. cdst/entries/<name>/entry.toml),
    // exercise a real entry order end-to-end so CommandDoor + cdsq checks execute on real entries.
    let mut real_entries = serde_json::Map::new();
    for (dir_name, cat) in [
        ("cdsk", "keynote"),
        ("cdsb", "brand"),
        ("cdst", "tone"),
        ("cdsd", "deck"),
        ("cdso", "outline"),
    ] {
        let entries_dir = pieces_path.join(dir_name).join("entries");
        if let Ok(rd) = std::fs::read_dir(&entries_dir) {
            for ent in rd.flatten() {
                let p = ent.path();
                if p.is_dir()
                    && p.join("entry.toml").is_file()
                    && let Some(name) = p.file_name().and_then(|s| s.to_str())
                {
                    real_entries.insert(cat.to_owned(), json!(name));
                    break;
                }
            }
        }
    }
    if !real_entries.is_empty() {
        let mut ord_entries: Order = serde_json::from_value(json!({
            "contract": 1,
            "order": OrderId::mint().unwrap(),
            "kind": KIND_KEYNOTE,
            "entries": real_entries,
            "brief": {
                "title": "Real door entry talk",
                "summary": "Verify real cds entries and cdsq checks end-to-end.",
                "segments": [
                    {
                        "id": "opening",
                        "title": "Overview",
                        "lengthSeconds": 60,
                        "screen": "slides",
                        "slideId": "slide-1"
                    }
                ],
                "rights": {
                    "holder": "The test",
                    "license": "LicenseRef-Test",
                    "territories": ["001"],
                    "audience": "general"
                }
            },
            "requestedAt": "2027-01-04T09:00:00.000Z[Europe/Zurich]"
        }))
        .unwrap();
        ord_entries.entries = real_entries
            .into_iter()
            .filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_owned())))
            .collect();
        let mut env2 = Env::new(
            &store,
            &sink,
            &door,
            Context {
                actor: Actor::rule("cgs.k.test"),
                cause: Cause::Outside(
                    External::new("test", "cds-door", "keynote-entries").unwrap(),
                ),
                run: None,
                key: IdempotencyKey::new("real-cds/keynote-entries").unwrap(),
            },
        );
        env2.parts = Some(&parts);
        env2.tools = Some(&tools);
        if cdsq_path.is_dir() {
            env2.cdsq = Some(cdsq_path);
        }
        let outcome2 = cgs::kit::run(&keynote, &ord_entries, &env2).unwrap();
        assert_eq!(outcome2.state, OrderState::Made);
    }
}
