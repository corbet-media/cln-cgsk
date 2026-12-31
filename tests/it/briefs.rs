use std::path::Path;

use cgs::Code;
use cgsk::brief::{KIND_KEYNOTE, KeynoteBrief, schema_files, schema_for};
use serde_json::json;

#[test]
fn schema_file_matches_code() {
    for (name, expected) in schema_files() {
        let path = Path::new("schema").join(name);
        let actual = std::fs::read_to_string(&path).unwrap_or_else(|e| {
            panic!(
                "missing schema file {}: {e} (run `cgsk schema --write`)",
                path.display()
            )
        });
        assert_eq!(actual, expected, "stale schema {}", path.display());
    }
}

#[test]
fn schema_accepts_valid_brief_and_rejects_unknown_fields() {
    let schema_val = schema_for(KIND_KEYNOTE).unwrap();
    let validator = jsonschema::validator_for(&schema_val).unwrap();
    let valid = json!({
        "title": "Deterministic keynotes",
        "summary": "Explain how cgsk joins story, outline, script, voice, and slides.",
        "segments": [
            {
                "id": "intro",
                "title": "Opening",
                "lengthSeconds": 60,
                "screen": "slides"
            }
        ],
        "rights": {
            "holder": "House",
            "license": "CC-BY-4.0",
            "territories": ["001"],
            "audience": "general"
        }
    });
    assert!(validator.validate(&valid).is_ok());

    let mut bad = valid.clone();
    bad.as_object_mut()
        .unwrap()
        .insert("extraBogus".to_owned(), json!(true));
    assert!(validator.validate(&bad).is_err());
    let err = KeynoteBrief::from_map(bad.as_object().unwrap(), false).unwrap_err();
    assert_eq!(err.code, Code::Invalid);
}

#[test]
fn collects_all_validation_faults_at_once() {
    let bad = json!({
        "title": "   ",
        "summary": "",
        "targetDurationMinutes": 0,
        "segments": [
            {
                "id": "-Bad-",
                "title": " ",
                "lengthSeconds": -5,
                "preWaitSeconds": -1,
                "postWaitSeconds": 2,
                "handoff": "wait-cue",
                "lines": [{ "speaker": "", "text": " " }],
                "cues": [
                    { "id": "c1" },
                    { "id": "c1" }
                ]
            }
        ],
        "rights": {
            "holder": "",
            "license": "",
            "territories": [],
            "audience": ""
        }
    });
    let err = KeynoteBrief::from_map(bad.as_object().unwrap(), false).unwrap_err();
    assert_eq!(err.code, Code::Invalid);
    for expected in [
        "title:",
        "summary:",
        "targetDurationMinutes:",
        "segments[0].id:",
        "segments[0].title:",
        "segments[0].lengthSeconds:",
        "segments[0].preWaitSeconds:",
        "segments[0].postWaitSeconds:",
        "segments[0].lines[0].speaker:",
        "segments[0].lines[0].text:",
        "segments[0].cues[1].id:",
        "rights.holder:",
        "rights.license:",
        "rights.audience:",
        "rights.territories:",
    ] {
        assert!(
            err.reason.contains(expected),
            "expected fault {expected:?} in {:?}",
            err.reason
        );
    }
}

#[test]
fn rejects_double_hyphen_id_and_rough_contradiction() {
    let bad_id = json!({
        "title": "Double hyphen check",
        "summary": "Matches JSON Schema plain name pattern.",
        "segments": [
            {
                "id": "a--b",
                "title": "Opening",
                "lengthSeconds": 60,
                "screen": "slides"
            }
        ],
        "rights": {
            "holder": "House",
            "license": "CC-BY-4.0",
            "territories": ["001"],
            "audience": "general"
        }
    });
    let err = KeynoteBrief::from_map(bad_id.as_object().unwrap(), false).unwrap_err();
    assert_eq!(err.code, Code::Invalid);

    let rough_contradiction = json!({
        "title": "Rough contradiction",
        "summary": "Rough parent cannot commission finished parts.",
        "voicePart": {
            "role": "voice",
            "rough": false,
            "brief": {
                "rights": {
                    "holder": "House",
                    "license": "CC-BY-4.0",
                    "territories": ["001"],
                    "audience": "general"
                }
            }
        },
        "rights": {
            "holder": "House",
            "license": "CC-BY-4.0",
            "territories": ["001"],
            "audience": "general"
        }
    });
    let err2 = KeynoteBrief::from_map(rough_contradiction.as_object().unwrap(), true).unwrap_err();
    assert_eq!(err2.code, Code::Invalid);
}
