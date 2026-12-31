use std::collections::{BTreeMap, BTreeSet};

use cgs::descriptions::Uses;
use cgs::store::{OrderState, Store as _};
use cgsk::generator::{Keynote, USES_TOML};
use cgsk::style::NEUTRAL_DESCRIPTION;
use serde_json::{Value, json};

use crate::common::{World, door_with_entries, load_bundle_door, make_order, run_with_door};

fn full_entries() -> BTreeMap<String, Value> {
    let mut m = BTreeMap::new();
    m.insert(
        "keynote".to_owned(),
        json!({
            "piece": "cdsk",
            "commit": "3333333333333333333333333333333333333333",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000001",
            "asked": "launch-stage",
            "resolved": "launch-stage",
            "about": "Stage keynote format",
            "state": "agreed",
            "fields": [
                { "id": "character", "value": ["taut", "theatrical"] },
                { "id": "signature", "value": "two-second blackout before demo" },
                { "id": "never", "value": ["read slides aloud"] },
                { "id": "cast", "value": "solo" },
                { "id": "duration", "value": 2.0 },
                { "id": "speaker-place", "value": "open-stage" },
                { "id": "framing", "value": "stage-view" },
                { "id": "visual-channel", "value": "backdrop" },
                { "id": "advance", "value": "hybrid" },
                { "id": "turn-style", "value": "sting" },
                { "id": "prompting", "value": "cue-card" },
                { "id": "audience-turn", "value": "none" },
                { "id": "outline", "value": "talk-arc" },
                { "id": "story", "value": "product-story" },
                { "id": "deck", "value": "stage-dark" },
                { "id": "motion", "value": "restrained" },
                { "id": "sound", "value": "warm-sting" },
                { "id": "voice", "value": "ada" },
                { "id": "tone", "value": "house-spoken" }
            ],
            "parts": [
                {
                    "id": "opening",
                    "about": "Opening hook",
                    "fields": [
                        { "id": "role", "value": "opening" },
                        { "id": "length", "value": 50 },
                        { "id": "pre-wait", "value": 2 },
                        { "id": "post-wait", "value": 45 },
                        { "id": "handoff", "value": "auto-continue" },
                        { "id": "screen", "value": "off" },
                        { "id": "part-speaker-place", "value": "anchored" },
                        { "id": "part-framing", "value": "stage-view" },
                        { "id": "intensity", "value": "steady" },
                        { "id": "cue-sync", "value": "parallel" },
                        { "id": "part-deck", "value": "title-card" },
                        { "id": "part-story", "value": "hook-beat" },
                        { "id": "part-motion", "value": "crisp-fade" },
                        { "id": "part-sound", "value": "chime-hit" },
                        { "id": "part-voice", "value": "ada" },
                        { "id": "part-tone", "value": "direct-hook" },
                        { "id": "trigger", "value": "house lights down" }
                    ]
                },
                {
                    "id": "main",
                    "about": "Main segment",
                    "fields": [
                        { "id": "role", "value": "segment" },
                        { "id": "length", "value": 68 },
                        { "id": "screen", "value": "slides" }
                    ]
                }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "brand".to_owned(),
        json!({
            "piece": "cdsb",
            "commit": "2222222222222222222222222222222222222222",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000002",
            "asked": "house",
            "resolved": "house",
            "about": "House brand",
            "state": "agreed",
            "fields": [
                { "id": "character", "value": ["crisp", "factual"] },
                { "id": "signature", "value": "cobalt rule" },
                { "id": "never", "value": ["neon"] },
                { "id": "accent", "value": "#38BDF8" },
                { "id": "ground", "value": "#0F172A" },
                { "id": "ink", "value": "#F8FAFC" },
                { "id": "palette", "value": ["#38BDF8", "#34D399"] },
                { "id": "polarity", "value": "dark" },
                { "id": "mark-form", "value": "wordmark" },
                { "id": "clear-space", "value": 1.5 },
                { "id": "min-size-px", "value": 24 },
                { "id": "min-size-mm", "value": 8 },
                { "id": "display-face", "value": ["Inter"] },
                { "id": "body-face", "value": ["Inter"] },
                { "id": "mono-face", "value": ["JetBrains Mono"] },
                { "id": "display-name", "value": "Harbor House" },
                { "id": "slogan", "value": "Built to trace" },
                { "id": "short-name", "value": "Harbor" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "look".to_owned(),
        json!({
            "piece": "cdsl",
            "commit": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000003",
            "asked": "stage-dark",
            "resolved": "stage-dark",
            "about": "Stage dark look",
            "state": "agreed",
            "fields": [
                { "id": "brand", "value": "house" },
                { "id": "character", "value": ["focused", "stage-legible"] },
                { "id": "signature", "value": "slate ground with sky accent" },
                { "id": "never", "value": ["glare"] },
                { "id": "polarity", "value": "dark" },
                { "id": "ground", "value": "#0F172A" },
                { "id": "surface", "value": "#1E293B" },
                { "id": "surface-alt", "value": "#334155" },
                { "id": "ink", "value": "#F8FAFC" },
                { "id": "ink-muted", "value": "#CBD5E1" },
                { "id": "accent", "value": "#38BDF8" },
                { "id": "accent-ink", "value": "#0F172A" },
                { "id": "border", "value": "#475569" },
                { "id": "palette", "value": ["#38BDF8", "#F59E0B"] },
                { "id": "info", "value": "#38BDF8" },
                { "id": "success", "value": "#34D399" },
                { "id": "warning", "value": "#F59E0B" },
                { "id": "danger", "value": "#F87171" },
                { "id": "contrast-min", "value": 4.5 },
                { "id": "display-face", "value": ["Inter", "sans-serif"] },
                { "id": "body-face", "value": ["Inter", "sans-serif"] },
                { "id": "mono-face", "value": ["JetBrains Mono", "monospace"] },
                { "id": "type-base", "value": 20 },
                { "id": "type-ratio", "value": 1.25 },
                { "id": "type-steps", "value": [16, 20, 28, 40] },
                { "id": "weight-display", "value": 700 },
                { "id": "weight-body", "value": 400 },
                { "id": "line-height", "value": 1.4 },
                { "id": "line-height-display", "value": 1.15 },
                { "id": "tracking-display", "value": -0.02 },
                { "id": "radius", "value": 6 },
                { "id": "border-width", "value": 1 },
                { "id": "border-style", "value": "solid" },
                { "id": "pattern", "value": "none" },
                { "id": "elevation", "value": "tonal" },
                { "id": "shadow", "value": "none" },
                { "id": "space-base", "value": 8 },
                { "id": "space-steps", "value": [1, 2, 4] }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "deck".to_owned(),
        json!({
            "piece": "cdsd",
            "commit": "4444444444444444444444444444444444444444",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000004",
            "asked": "stage-dark",
            "resolved": "stage-dark",
            "about": "Sparse dark stage slides",
            "state": "agreed",
            "fields": [
                { "id": "look", "value": "stage-dark" },
                { "id": "character", "value": ["sparse", "visual"] },
                { "id": "signature", "value": "single focal word on dark slate" },
                { "id": "never", "value": ["dense bullets"] },
                { "id": "delivery", "value": "performed" },
                { "id": "aspect", "value": "16:9" },
                { "id": "polarity", "value": "dark" },
                { "id": "title-role", "value": "cue" },
                { "id": "whitespace", "value": 40 },
                { "id": "margin-x", "value": 6 },
                { "id": "margin-y", "value": 6 },
                { "id": "alignment", "value": "by-kind" },
                { "id": "media-fit", "value": "mixed" },
                { "id": "accent-use", "value": "focal-only" },
                { "id": "max-lines", "value": 5 },
                { "id": "words-per-line", "value": 6 },
                { "id": "max-text-run", "value": 2 },
                { "id": "slide-focus", "value": "strict" },
                { "id": "min-body-size", "value": 2.5 },
                { "id": "title-to-body", "value": 1.8 },
                { "id": "overflow", "value": "refuse" },
                { "id": "chrome", "value": ["slide-number"] },
                { "id": "bare-kinds", "value": ["cover", "end"] },
                { "id": "mark-placement", "value": "bookends" },
                { "id": "slide-kinds", "value": ["cover", "statement", "end"] },
                { "id": "list-style", "value": "plain" },
                { "id": "stepping", "value": "fixed-steps" },
                { "id": "notes", "value": "cues" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "outline".to_owned(),
        json!({
            "piece": "cdso",
            "commit": "5555555555555555555555555555555555555555",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000005",
            "asked": "talk-arc",
            "resolved": "talk-arc",
            "about": "Timed talk outline",
            "state": "agreed",
            "fields": [
                { "id": "character", "value": ["brisk"] },
                { "id": "signature", "value": "problem then live proof" },
                { "id": "never", "value": ["long preamble"] },
                { "id": "aim", "value": "showcase" },
                { "id": "progression", "value": "problem-solution" },
                { "id": "flow", "value": "linear" },
                { "id": "unit", "value": "seconds" },
                { "id": "size", "value": [90, 150] }
            ],
            "parts": [
                {
                    "id": "opening",
                    "about": "Opening hook",
                    "fields": [
                        { "id": "role", "value": "hook" },
                        { "id": "mode", "value": "speech" },
                        { "id": "part-size", "value": [40, 60] },
                        { "id": "share", "value": [30, 55] },
                        { "id": "level", "value": 1 },
                        { "id": "transition", "value": "direct" },
                        { "id": "presence", "value": "required" }
                    ]
                }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "story".to_owned(),
        json!({
            "piece": "cdss",
            "commit": "9999999999999999999999999999999999999999",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000006",
            "asked": "product-story",
            "resolved": "product-story",
            "about": "Grounded case story",
            "state": "agreed",
            "fields": [
                { "id": "character", "value": ["concrete"] },
                { "id": "signature", "value": "single dropped reply" },
                { "id": "never", "value": ["invented metrics"] },
                { "id": "characters", "value": ["Ada"] },
                { "id": "conflict", "value": "silent retry corruption" },
                { "id": "stakes", "value": "lost lineage" },
                { "id": "change", "value": "pinned versions" },
                { "id": "grounding", "value": "factual" },
                { "id": "setting", "value": "build floor" },
                { "id": "audience", "value": "systems engineers" },
                { "id": "theme", "value": "traceability" },
                { "id": "genre", "value": ["case-study"] },
                { "id": "motifs", "value": ["chain"] },
                { "id": "arc", "value": "problem-transformation" },
                { "id": "opening", "value": "inside-action" },
                { "id": "chronology", "value": "linear" },
                { "id": "focalization", "value": "external" },
                { "id": "narrator", "value": "outside" },
                { "id": "ending", "value": "resolved" }
            ],
            "parts": [
                {
                    "id": "b1",
                    "about": "Hook beat",
                    "fields": [
                        { "id": "turn", "value": "setup" },
                        { "id": "feel", "value": "alert" },
                        { "id": "picture", "value": "dim stage lights" }
                    ]
                }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "voice".to_owned(),
        json!({
            "piece": "cdsv",
            "commit": "6666666666666666666666666666666666666666",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000007",
            "asked": "ada",
            "resolved": "ada",
            "about": "Calm narrator",
            "state": "agreed",
            "fields": [
                { "id": "character", "value": ["calm", "grounded"] },
                { "id": "signature", "value": "downward endings" },
                { "id": "never", "value": ["hype"] },
                { "id": "languages", "value": ["en"] },
                { "id": "pitch", "value": 180 },
                { "id": "pace", "value": 145 },
                { "id": "pauses", "value": "measured" },
                { "id": "effort", "value": "projected" },
                { "id": "delivery-mode", "value": "presentation" },
                { "id": "mood", "value": "calm" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "sound".to_owned(),
        json!({
            "piece": "cdsz",
            "commit": "7777777777777777777777777777777777777777",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000008",
            "asked": "warm-sting",
            "resolved": "warm-sting",
            "about": "Warm stage sting",
            "state": "agreed",
            "fields": [
                { "id": "character", "value": ["warm"] },
                { "id": "signature", "value": "low felt mallet" },
                { "id": "never", "value": ["airhorn"] },
                { "id": "kind", "value": "stinger" },
                { "id": "duration", "value": [0.8, 1.5] },
                { "id": "attack", "value": "gentle" },
                { "id": "release", "value": "ring-out" },
                { "id": "tempo", "value": 92 },
                { "id": "register", "value": ["low", "mid"] },
                { "id": "space", "value": "hall" },
                { "id": "loudness", "value": -20.0 },
                { "id": "dynamics", "value": "controlled" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "motion".to_owned(),
        json!({
            "piece": "cdsm",
            "commit": "8888888888888888888888888888888888888888",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000009",
            "asked": "restrained",
            "resolved": "restrained",
            "about": "Restrained reveals",
            "state": "agreed",
            "fields": [
                { "id": "character", "value": ["restrained"] },
                { "id": "signature", "value": "crisp ease-out" },
                { "id": "never", "value": ["elastic bounce"] },
                { "id": "move-duration", "value": [180, 280] },
                { "id": "motion-pace", "value": "measured" },
                { "id": "easing", "value": "ease-out" },
                { "id": "stillness", "value": "dominant" },
                { "id": "reveal", "value": ["fade"] },
                { "id": "stagger", "value": 120 },
                { "id": "shot-duration", "value": [4.0, 12.0] },
                { "id": "cut-rhythm", "value": "varied" },
                { "id": "transition", "value": "cut" },
                { "id": "audio-sync", "value": "speech-paced" },
                { "id": "camera-move", "value": ["static"] }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "tone".to_owned(),
        json!({
            "piece": "cdst",
            "commit": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "digest": "sha256:000000000000000000000000000000000000000000000000000000000000000a",
            "asked": "house-spoken",
            "resolved": "house-spoken",
            "about": "Direct spoken prose",
            "state": "agreed",
            "fields": [
                { "id": "character", "value": ["plain", "direct"] },
                { "id": "signature", "value": "concrete verbs" },
                { "id": "never", "value": ["hype"] },
                { "id": "formality", "value": "neutral" },
                { "id": "warmth", "value": "neutral" },
                { "id": "enthusiasm", "value": "matter-of-fact" },
                { "id": "respect", "value": "candid" },
                { "id": "directness", "value": "direct" },
                { "id": "certainty", "value": "balanced" },
                { "id": "speaker", "value": "first-plural" },
                { "id": "reader", "value": "second-person" },
                { "id": "address-form", "value": "familiar" },
                { "id": "language-tag", "value": "en" },
                { "id": "written-for", "value": "spoken" },
                { "id": "sentence-structure", "value": "paratactic" },
                { "id": "sentence-rhythm", "value": "steady" },
                { "id": "sentence-length", "value": 14 },
                { "id": "paragraph-length", "value": 3 },
                { "id": "line-syllables", "value": [6, 10] },
                { "id": "rhyme", "value": "none" },
                { "id": "grammatical-voice", "value": "active" },
                { "id": "tense", "value": "present" },
                { "id": "vocabulary", "value": "technical" },
                { "id": "concreteness", "value": "concrete" },
                { "id": "figurative-language", "value": "literal" },
                { "id": "contractions", "value": "allowed" },
                { "id": "prefer-words", "value": ["utilize -> use"] },
                { "id": "aside-marks", "value": ["parentheses"] },
                { "id": "heading-case", "value": "sentence" },
                { "id": "list-use", "value": "selective" },
                { "id": "emphasis", "value": ["bold"] },
                { "id": "exclamation-marks", "value": "never" },
                { "id": "emoji", "value": "never" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m
}

fn sample_brief() -> Value {
    json!({
        "title": "How we utilize timeline marks",
        "subtitle": "Syncing stage cues",
        "summary": "Show how every followed design field alters the keynote timeline.",
        "speaker": "Ada",
        "segments": [
            {
                "id": "opening",
                "title": "Direct opening",
                "lines": [
                    { "speaker": "Ada", "text": "Start with a two-second hold before any slide." }
                ]
            },
            {
                "id": "main",
                "title": "Slide synced to speech",
                "slideId": "slide-main",
                "lines": [
                    { "speaker": "Ada", "text": "First spoken slide bullet." },
                    { "speaker": "Ada", "text": "Second spoken slide bullet." }
                ]
            }
        ],
        "rights": {
            "holder": "House",
            "license": "CC-BY-4.0",
            "territories": ["001"],
            "audience": "general"
        }
    })
}

fn set_field_in_entry(
    entries: &mut BTreeMap<String, Value>,
    cat: &str,
    field: &str,
    new_val: Value,
) {
    let entry = entries.get_mut(cat).unwrap().as_object_mut().unwrap();
    if let Some(fields) = entry.get_mut("fields").and_then(Value::as_array_mut)
        && let Some(item) = fields
            .iter_mut()
            .find(|f| f.get("id").and_then(Value::as_str) == Some(field))
    {
        item.as_object_mut()
            .unwrap()
            .insert("value".to_owned(), new_val);
        return;
    }
    if let Some(parts) = entry.get_mut("parts").and_then(Value::as_array_mut) {
        for part in parts {
            if let Some(pfields) = part.get_mut("fields").and_then(Value::as_array_mut)
                && let Some(item) = pfields
                    .iter_mut()
                    .find(|f| f.get("id").and_then(Value::as_str) == Some(field))
            {
                item.as_object_mut()
                    .unwrap()
                    .insert("value".to_owned(), new_val);
                return;
            }
        }
    }
    panic!("field {cat}.{field} not found in test fixture");
}

#[test]
fn uses_toml_validates_and_neutral_fallback_works() {
    let uses = Uses::from_toml(USES_TOML).expect("uses.toml must parse cleanly");
    assert_eq!(uses.contract, cgs::CONTRACT);
    for cat in [
        "keynote", "brand", "deck", "outline", "story", "voice", "sound", "motion", "tone",
    ] {
        assert!(uses.category.contains_key(cat), "missing category {cat}");
    }
    assert!(
        !uses.category.contains_key("look"),
        "unrendered visual category `look` must not be listed in uses.toml"
    );

    let world = World::new("neutral");
    let door = load_bundle_door(&world.root, &door_with_entries(BTreeMap::new()));
    let ord = make_order(sample_brief());
    let plan = run_with_door(&ord, &door);
    assert_eq!(
        plan["design"]["description"].as_str(),
        Some(NEUTRAL_DESCRIPTION)
    );
    assert_eq!(
        plan["title"].as_str(),
        Some("How we utilize timeline marks")
    );
}

#[test]
fn unfollowed_fields_are_reported_never_dropped_in_silence() {
    let world = World::new("not-followed");
    let door = load_bundle_door(&world.root, &door_with_entries(full_entries()));
    let ord = make_order(sample_brief());
    let outcome = cgs::kit::run(&Keynote, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(outcome.state, OrderState::Made, "{outcome:#?}");

    let pairs: BTreeSet<(String, String)> = outcome
        .not_followed
        .iter()
        .map(|nf| (nf.category.clone(), nf.field.clone()))
        .collect();
    for expected in [
        ("brand", "mark-form"),
        ("brand", "min-size-mm"),
        ("voice", "pitch"),
        ("sound", "register"),
        ("motion", "camera-move"),
    ] {
        assert!(
            pairs.contains(&(expected.0.to_owned(), expected.1.to_owned())),
            "expected unfollowed field {expected:?} in {pairs:?}"
        );
    }
}

#[test]
fn made_not_followed_reports_conditional_unfollowed_fields() {
    let mut entries = full_entries();
    set_field_in_entry(&mut entries, "keynote", "framing", json!("off-camera"));
    set_field_in_entry(&mut entries, "keynote", "visual-channel", json!("none"));
    set_field_in_entry(&mut entries, "outline", "unit", json!("pages"));

    let world = World::new("cond-nf");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let ord = make_order(sample_brief());
    let outcome = cgs::kit::run(&Keynote, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(outcome.state, OrderState::Made, "{outcome:#?}");

    assert!(
        outcome
            .not_followed
            .iter()
            .any(|nf| nf.category == "keynote" && nf.field == "speaker-place"),
        "expected keynote.speaker-place in {:?}",
        outcome.not_followed
    );
    assert!(
        outcome
            .not_followed
            .iter()
            .any(|nf| nf.category == "keynote" && nf.field == "deck"),
        "expected keynote.deck in {:?}",
        outcome.not_followed
    );
    assert!(
        outcome
            .not_followed
            .iter()
            .any(|nf| nf.category == "outline" && nf.field == "size"),
        "expected outline.size in {:?}",
        outcome.not_followed
    );
}

fn strip_design(plan: &mut Value) {
    plan.as_object_mut().unwrap().remove("design");
}

#[test]
fn every_followed_field_in_uses_toml_changes_timeline_plan() {
    use cgs::kit::{Check, Generator, Made, MadeOutput, Make};
    use cgs::noun::{
        By, Declaration, Determinism, KindDecl, Mark, MarkDecl, MarkKind, MarkPosition, OrderId,
        Rights, Styles,
    };
    use cgs::parts::LocalParts;

    let uses = Uses::from_toml(USES_TOML).unwrap();
    let world = World::new("all-fields");
    let base_entries = full_entries();
    let base_door = load_bundle_door(&world.root, &door_with_entries(base_entries.clone()));
    let mut base_plan = run_with_door(&make_order(sample_brief()), &base_door);
    strip_design(&mut base_plan);

    // 1. Operational TimelinePlan fields (compared strictly with `design` removed).
    let plan_mutations: Vec<(&str, &str, Value)> = vec![
        ("keynote", "character", json!(["calm", "precise"])),
        ("keynote", "signature", json!("three-second hold")),
        ("keynote", "never", json!(["wander"])),
        ("keynote", "cast", json!("dialogue")),
        ("keynote", "duration", json!(2.1)),
        ("keynote", "speaker-place", json!("anchored")),
        ("keynote", "framing", json!("on-camera")),
        ("keynote", "visual-channel", json!("co-lead")),
        ("keynote", "advance", json!("cued")),
        ("keynote", "turn-style", json!("spoken-bridge")),
        ("keynote", "prompting", json!("scripted")),
        ("keynote", "audience-turn", json!("woven")),
        ("keynote", "role", json!("reveal")),
        ("keynote", "length", json!(52)),
        ("keynote", "pre-wait", json!(2.5)),
        ("keynote", "post-wait", json!(48)),
        ("keynote", "handoff", json!("auto-follow")),
        ("keynote", "screen", json!("demo")),
        ("keynote", "part-speaker-place", json!("seated")),
        ("keynote", "part-framing", json!("picture-in-picture")),
        ("keynote", "intensity", json!("peak")),
        ("keynote", "cue-sync", json!("timed")),
        ("keynote", "part-deck", json!("alt-deck")),
        ("keynote", "part-story", json!("alt-story")),
        ("keynote", "part-motion", json!("alt-motion")),
        ("keynote", "part-sound", json!("alt-sound")),
        ("keynote", "part-voice", json!("claudia")),
        ("keynote", "part-tone", json!("alt-tone")),
        ("keynote", "trigger", json!("on cue word")),
        ("brand", "display-name", json!("Acme Stage")),
        ("brand", "slogan", json!("Measured on stage")),
        ("brand", "short-name", json!("ACME")),
        ("deck", "stepping", json!("whole")),
        ("outline", "level", json!(2)),
        ("outline", "transition", json!("signpost")),
        ("voice", "pace", json!(160)),
        ("voice", "pauses", json!("tight")),
        ("sound", "kind", json!("bed")),
        ("sound", "duration", json!([1.0, 2.0])),
        ("motion", "reveal", json!(["slide"])),
        ("motion", "stagger", json!(80)),
        ("motion", "transition", json!("dissolve")),
        ("motion", "audio-sync", json!("hard-sync")),
        ("tone", "language-tag", json!("de")),
        ("tone", "prefer-words", json!(["utilize -> apply"])),
        ("tone", "heading-case", json!("upper")),
    ];

    let mut tested = BTreeSet::new();
    for (idx, (cat, field, new_val)) in plan_mutations.into_iter().enumerate() {
        tested.insert((cat, field));
        let mut mutated = base_entries.clone();
        if cat == "keynote"
            && let Some(entry_obj) = mutated.get_mut(field).and_then(Value::as_object_mut)
        {
            entry_obj.insert("asked".to_owned(), new_val.clone());
            entry_obj.insert("resolved".to_owned(), new_val.clone());
        }
        set_field_in_entry(&mut mutated, cat, field, new_val);
        let sub = world.root.join(format!("m-{idx}"));
        std::fs::create_dir_all(&sub).unwrap();
        let door = load_bundle_door(&sub, &door_with_entries(mutated));
        let mut plan = run_with_door(&make_order(sample_brief()), &door);
        strip_design(&mut plan);
        assert_ne!(
            plan, base_plan,
            "mutating followed field {cat}.{field} produced identical operational TimelinePlan (without design)!"
        );
    }

    // 2. voice.languages (when tone.language-tag is unset).
    tested.insert(("voice", "languages"));
    {
        let mut e1 = base_entries.clone();
        e1.remove("tone");
        e1.get_mut("keynote")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("references".to_owned(), json!({}));
        let mut e2 = e1.clone();
        set_field_in_entry(&mut e2, "voice", "languages", json!(["fr-CH"]));
        let d1 = world.root.join("vl1");
        let d2 = world.root.join("vl2");
        std::fs::create_dir_all(&d1).unwrap();
        std::fs::create_dir_all(&d2).unwrap();
        let mut p1 = run_with_door(
            &make_order(sample_brief()),
            &load_bundle_door(&d1, &door_with_entries(e1)),
        );
        let mut p2 = run_with_door(
            &make_order(sample_brief()),
            &load_bundle_door(&d2, &door_with_entries(e2)),
        );
        strip_design(&mut p1);
        strip_design(&mut p2);
        assert_ne!(p1, p2, "voice.languages must affect operational language");
    }

    // 3. Part-order ref forwarding & deck constraint forwarding (keynote refs + deck budgets + story.feel + outline.{role,mode}).
    type CapturedOrders = std::sync::Arc<std::sync::Mutex<Vec<(BTreeMap<String, String>, Value)>>>;
    #[derive(Clone)]
    struct CaptureGen {
        letter: &'static str,
        kind: &'static str,
        role: &'static str,
        seen: CapturedOrders,
    }
    impl Generator for CaptureGen {
        fn declaration(&self) -> Declaration {
            let mut marks = Vec::new();
            let (id, kind) = match self.kind {
                "story.arc" => ("beat", MarkKind::Place),
                "outline.plan" => ("part", MarkKind::Place),
                "text.script" => ("line", MarkKind::Place),
                "audio.voiceover" => ("line", MarkKind::Time),
                _ => ("slide", MarkKind::Page),
            };
            marks.push(MarkDecl::new(id, kind));
            Declaration {
                contract: cgs::CONTRACT,
                letter: self.letter.to_owned(),
                version: "0.1.0".to_owned(),
                kinds: vec![KindDecl {
                    kind: self.kind.to_owned(),
                    brief: json!({ "type": "object" }),
                    styles: Styles::none(),
                    presets: BTreeMap::new(),
                    determinism: Determinism::Repeatable,
                    needs: Vec::new(),
                    marks,
                    rough: true,
                }],
                checks: Vec::new(),
            }
        }
        fn corrects_itself(&self) -> bool {
            false
        }
        fn checks(&self) -> Vec<Box<dyn Check>> {
            Vec::new()
        }
        fn assemble(&self, make: &Make<'_>) -> cgs::Result<Made> {
            self.seen.lock().unwrap().push((
                make.order.entries.clone(),
                Value::Object(make.order.brief.clone()),
            ));
            let (mark_id, mk) = match self.kind {
                "story.arc" => ("beat", MarkKind::Place),
                "outline.plan" => ("part", MarkKind::Place),
                "text.script" => ("line", MarkKind::Place),
                "audio.voiceover" => ("line", MarkKind::Time),
                _ => ("slide", MarkKind::Page),
            };
            let bytes = match self.kind {
                "story.arc" => br#"{"beats":[{"id":"opening","title":"Beat 1","turn":"climax","feel":"tense"}]}"#.to_vec(),
                "outline.plan" => br#"{"parts":[{"id":"opening","about":"Part 1","role":"hook","mode":"speech","level":1,"size":60,"beats":["B1"]}]}"#.to_vec(),
                "text.script" => br#"{"paceWpm":140,"lines":[{"id":"l1","speaker":"Ada","text":"Line one."}]}"#.to_vec(),
                "deck.slides" => br#"{"slides":[{"id":"slide-1","lines":["Word one two three four"],"textOnly":true}]}"#.to_vec(),
                _ => b"RIFF0000".to_vec(),
            };
            Ok(Made {
                outputs: vec![MadeOutput {
                    role: self.role.to_owned(),
                    bytes,
                    media_type: if self.kind == "audio.voiceover" {
                        "audio/wav"
                    } else {
                        "application/json"
                    }
                    .to_owned(),
                    pixels: None,
                    duration_ms: Some(5000),
                }],
                alt: BTreeMap::new(),
                captions: Vec::new(),
                language: None,
                rights: Rights {
                    holder: "House".to_owned(),
                    license: "CC-BY-4.0".to_owned(),
                    territories: vec!["001".to_owned()],
                    audience: "general".to_owned(),
                    third_party: Vec::new(),
                },
                people: Vec::new(),
                settings: serde_json::Map::new(),
                prompt: None,
                seed: None,
                by: By::CODE,
                used_fields: BTreeMap::new(),
                not_followed: Vec::new(),
                adjustments: Vec::new(),
                check_results: Vec::new(),
                marks: vec![Mark {
                    id: mark_id.to_owned(),
                    kind: mk,
                    position: MarkPosition::Number(1),
                    length: Some(1000),
                    words: Some("Cue".to_owned()),
                }],
            })
        }
    }

    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let store_dir = world.root.join("cap-store");
    let parts = LocalParts::new()
        .route(
            "story.arc",
            world.root.join("cs"),
            store_dir.clone(),
            CaptureGen {
                letter: "s",
                kind: "story.arc",
                role: "story",
                seen: seen.clone(),
            },
        )
        .route(
            "outline.plan",
            world.root.join("co"),
            store_dir.clone(),
            CaptureGen {
                letter: "o",
                kind: "outline.plan",
                role: "outline",
                seen: seen.clone(),
            },
        )
        .route(
            "text.script",
            world.root.join("ct"),
            store_dir.clone(),
            CaptureGen {
                letter: "t",
                kind: "text.script",
                role: "script",
                seen: seen.clone(),
            },
        )
        .route(
            "audio.voiceover",
            world.root.join("ca"),
            store_dir.clone(),
            CaptureGen {
                letter: "a",
                kind: "audio.voiceover",
                role: "audio",
                seen: seen.clone(),
            },
        )
        .route(
            "deck.slides",
            world.root.join("cd"),
            store_dir,
            CaptureGen {
                letter: "d",
                kind: "deck.slides",
                role: "deck",
                seen: seen.clone(),
            },
        );

    let parts_brief = || {
        json!({
            "title": "Parts forwarding",
            "summary": "Check PartOrder forwarding for style fields.",
            "storyPart": { "role": "story", "brief": {} },
            "outlinePart": { "role": "outline", "brief": {} },
            "scriptPart": { "role": "script", "brief": {} },
            "voicePart": { "role": "voice", "brief": {} },
            "deckPart": { "role": "deck", "brief": {} },
            "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
        })
    };
    let run_capture = |subdir: &str,
                       entries: BTreeMap<String, Value>|
     -> Vec<(BTreeMap<String, String>, Value)> {
        seen.lock().unwrap().clear();
        let d = world.root.join(subdir);
        std::fs::create_dir_all(&d).unwrap();
        let door = load_bundle_door(&d, &door_with_entries(entries));
        let ord = make_order(parts_brief());
        let _ = cgs::kit::run(&Keynote, &ord, &world.env_with_parts(&ord, &door, &parts)).unwrap();
        seen.lock().unwrap().clone()
    };
    let base_cap = run_capture("cap-base", base_entries.clone());
    for (cat, field, new_val) in [
        ("keynote", "outline", json!("other-outline")),
        ("keynote", "story", json!("other-story")),
        ("keynote", "deck", json!("other-deck")),
        ("keynote", "motion", json!("other-motion")),
        ("keynote", "sound", json!("other-sound")),
        ("keynote", "voice", json!("berta")),
        ("keynote", "tone", json!("other-tone")),
    ] {
        tested.insert((cat, field));
        let mut mutated = base_entries.clone();
        if cat == "keynote"
            && let Some(entry_obj) = mutated.get_mut(field).and_then(Value::as_object_mut)
        {
            entry_obj.insert("asked".to_owned(), new_val.clone());
            entry_obj.insert("resolved".to_owned(), new_val.clone());
        }
        set_field_in_entry(&mut mutated, cat, field, new_val);
        let cap = run_capture(&format!("cap-{cat}-{field}"), mutated);
        assert_ne!(
            cap, base_cap,
            "mutating {cat}.{field} produced identical PartOrder entries/briefs!"
        );
    }

    // 3b. deck.{max-lines, words-per-line, max-text-run} govern k.deck_budget pass/abandon on deckInput slides.
    {
        struct DeckGen;
        impl Generator for DeckGen {
            fn declaration(&self) -> Declaration {
                Declaration {
                    contract: cgs::CONTRACT,
                    letter: "d".to_owned(),
                    version: "0.1.0".to_owned(),
                    kinds: vec![KindDecl {
                        kind: "deck.slides".to_owned(),
                        brief: json!({ "type": "object" }),
                        styles: Styles::none(),
                        presets: BTreeMap::new(),
                        determinism: Determinism::Repeatable,
                        needs: Vec::new(),
                        marks: vec![MarkDecl::new("slide", MarkKind::Page)],
                        rough: true,
                    }],
                    checks: Vec::new(),
                }
            }
            fn corrects_itself(&self) -> bool {
                false
            }
            fn checks(&self) -> Vec<Box<dyn Check>> {
                Vec::new()
            }
            fn assemble(&self, _make: &Make<'_>) -> cgs::Result<Made> {
                Ok(Made {
                    outputs: vec![MadeOutput {
                        role: "deck".to_owned(),
                        bytes: br#"{"slides":[
                            {"id":"slide-1","lines":["One two three four","Five six","Seven eight"],"textOnly":true},
                            {"id":"slide-2","lines":["Nine ten"],"textOnly":true},
                            {"id":"slide-3","lines":["Eleven twelve"],"textOnly":true}
                        ]}"#.to_vec(),
                        media_type: "application/json".to_owned(),
                        pixels: None,
                        duration_ms: None,
                    }],
                    alt: BTreeMap::new(),
                    captions: Vec::new(),
                    language: None,
                    rights: Rights {
                        holder: "House".to_owned(),
                        license: "CC-BY-4.0".to_owned(),
                        territories: vec!["001".to_owned()],
                        audience: "general".to_owned(),
                        third_party: Vec::new(),
                    },
                    people: Vec::new(),
                    settings: serde_json::Map::new(),
                    prompt: None,
                    seed: None,
                    by: By::CODE,
                    used_fields: BTreeMap::new(),
                    not_followed: Vec::new(),
                    adjustments: Vec::new(),
                    check_results: Vec::new(),
                    marks: vec![
                        Mark {
                            id: "slide".to_owned(),
                            kind: MarkKind::Page,
                            position: MarkPosition::Number(1),
                            length: None,
                            words: None,
                        },
                        Mark {
                            id: "slide:1".to_owned(),
                            kind: MarkKind::Page,
                            position: MarkPosition::Number(1),
                            length: None,
                            words: None,
                        },
                    ],
                })
            }
        }
        let d_ord: cgs::noun::Order = serde_json::from_value(json!({
            "contract": 1,
            "order": OrderId::mint().unwrap(),
            "kind": "deck.slides",
            "brief": {
                "title": "Deck",
                "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
            },
            "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
        }))
        .unwrap();
        let d_door = load_bundle_door(&world.root, &door_with_entries(BTreeMap::new()));
        let d_out = cgs::kit::run(&DeckGen, &d_ord, &world.env(&d_ord, &d_door)).unwrap();
        let d_ref = cgs::noun::Input::Creation {
            role: "deck-in".to_owned(),
            creation: d_out.creations[0].creation,
            version: d_out.creations[0].version,
        };
        let mut gen_entries = BTreeMap::from([("deck".to_owned(), base_entries["deck"].clone())]);
        set_field_in_entry(&mut gen_entries, "deck", "max-lines", json!(5));
        set_field_in_entry(&mut gen_entries, "deck", "words-per-line", json!(6));
        set_field_in_entry(&mut gen_entries, "deck", "max-text-run", json!(4));
        let b = json!({
            "title": "Deck budget check",
            "summary": "Verify deck.max-lines, words-per-line, and max-text-run enforce k.deck_budget.",
            "targetDurationMinutes": 2.0,
            "deckInput": "deck-in",
            "segments": [
                { "id": "s1", "title": "S1", "lengthSeconds": 40, "screen": "slides", "slideId": "slide-1" },
                { "id": "s2", "title": "S2", "lengthSeconds": 40, "screen": "slides", "slideId": "slide-2" },
                { "id": "s3", "title": "S3", "lengthSeconds": 40, "screen": "slides", "slideId": "slide-3" }
            ],
            "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
        });

        let d_pass = world.root.join("deck-pass");
        std::fs::create_dir_all(&d_pass).unwrap();
        let mut ord_pass = make_order(b.clone());
        ord_pass.inputs = vec![d_ref.clone()];
        let out_pass = cgs::kit::run(
            &Keynote,
            &ord_pass,
            &world.env(
                &ord_pass,
                &load_bundle_door(&d_pass, &door_with_entries(gen_entries.clone())),
            ),
        )
        .unwrap();
        assert_eq!(out_pass.state, OrderState::Made, "{out_pass:#?}");

        for (field, strict_val) in [
            ("max-lines", json!(2)),
            ("words-per-line", json!(3)),
            ("max-text-run", json!(2)),
        ] {
            tested.insert(("deck", field));
            let mut m = gen_entries.clone();
            set_field_in_entry(&mut m, "deck", field, strict_val);
            let sub = world.root.join(format!("deck-fail-{field}"));
            std::fs::create_dir_all(&sub).unwrap();
            let mut ord_fail = make_order(b.clone());
            ord_fail.inputs = vec![d_ref.clone()];
            let out_fail = cgs::kit::run(
                &Keynote,
                &ord_fail,
                &world.env(&ord_fail, &load_bundle_door(&sub, &door_with_entries(m))),
            )
            .unwrap();
            assert_eq!(
                out_fail.state,
                OrderState::Abandoned,
                "deck.{field} strict budget must abandon via k.deck_budget"
            );
        }
    }

    // 4. story.feel and outline.{unit, size, role, mode, part-size, share} change derived segments or k.outline_size check outcomes.
    let story_derived_ord = |entries: BTreeMap<String, Value>, subdir: &str, brief: Value| {
        let d = world.root.join(subdir);
        std::fs::create_dir_all(&d).unwrap();
        let door = load_bundle_door(&d, &door_with_entries(entries));
        let mut b = brief;
        b.as_object_mut().unwrap().insert(
            "rights".to_owned(),
            json!({ "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }),
        );
        let ord: cgs::noun::Order = serde_json::from_value(json!({
            "contract": 1,
            "order": OrderId::mint().unwrap(),
            "kind": "keynote.talk",
            "brief": b,
            "rough": true,
            "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
        }))
        .unwrap();
        let out = cgs::kit::run(&Keynote, &ord, &world.env(&ord, &door)).unwrap();
        (out.state, d)
    };
    let _ = &story_derived_ord;

    // Verify story.turn and story.feel directly via derived story segment plan (when brief has no segments and rough=true).
    tested.insert(("story", "turn"));
    tested.insert(("story", "feel"));
    {
        let mut s1 = BTreeMap::new();
        s1.insert("story".to_owned(), base_entries["story"].clone());
        let mut s2 = s1.clone();
        set_field_in_entry(&mut s2, "story", "turn", json!("climax"));
        let mut s3 = s1.clone();
        set_field_in_entry(&mut s3, "story", "feel", json!("urgent alarm"));
        let make_rough = || {
            let mut o = make_order(json!({
                "title": "Story derived",
                "summary": "Tests story.turn and story.feel.",
                "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
            }));
            o.rough = true;
            o
        };
        let d1 = world.root.join("sf1");
        let d2 = world.root.join("sf2");
        let d3 = world.root.join("sf3");
        std::fs::create_dir_all(&d1).unwrap();
        std::fs::create_dir_all(&d2).unwrap();
        std::fs::create_dir_all(&d3).unwrap();
        let mut p1 = run_with_door(
            &make_rough(),
            &load_bundle_door(&d1, &door_with_entries(s1)),
        );
        let mut p2 = run_with_door(
            &make_rough(),
            &load_bundle_door(&d2, &door_with_entries(s2)),
        );
        let mut p3 = run_with_door(
            &make_rough(),
            &load_bundle_door(&d3, &door_with_entries(s3)),
        );
        strip_design(&mut p1);
        strip_design(&mut p2);
        strip_design(&mut p3);
        assert_ne!(p1, p2, "story.turn must change segment intensity");
        assert_ne!(
            p1, p3,
            "story.feel must change derived segment notes/prompt"
        );
    }

    // Verify outline.{unit, size, role, mode, part-size, share} change derived plans or k.outline_size enforcement.
    for (field, new_val, expected_abandon) in [
        ("unit", json!("pages"), false),
        ("size", json!([500, 600]), true),
        ("part-size", json!([500, 600]), true),
        ("share", json!([90, 100]), true),
    ] {
        tested.insert(("outline", field));
        let mut mutated = base_entries.clone();
        set_field_in_entry(&mut mutated, "outline", field, new_val);
        let d = world.root.join(format!("ol-{field}"));
        std::fs::create_dir_all(&d).unwrap();
        let door = load_bundle_door(&d, &door_with_entries(mutated));
        let ord = make_order(sample_brief());
        let out = cgs::kit::run(&Keynote, &ord, &world.env(&ord, &door)).unwrap();
        if expected_abandon {
            assert_eq!(
                out.state,
                OrderState::Abandoned,
                "outline.{field} should abandon via k.outline_size"
            );
        } else {
            assert!(
                out.not_followed
                    .iter()
                    .any(|nf| nf.category == "outline" && nf.field == "size")
            );
        }
    }
    tested.insert(("outline", "role"));
    tested.insert(("outline", "mode"));
    {
        let mut o1 = BTreeMap::new();
        o1.insert("outline".to_owned(), base_entries["outline"].clone());
        let mut o2 = o1.clone();
        set_field_in_entry(&mut o2, "outline", "role", json!("action"));
        let mut o3 = o1.clone();
        set_field_in_entry(&mut o3, "outline", "mode", json!("break"));
        let brief_no_screen = || {
            json!({
                "title": "Outline role/mode",
                "summary": "Verifies cdso role and mode affect timeline segments.",
                "segments": [
                    { "id": "opening", "title": "Opening", "lengthSeconds": 50 },
                    { "id": "main", "title": "Main", "lengthSeconds": 68 }
                ],
                "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
            })
        };
        let d1 = world.root.join("or1");
        let d2 = world.root.join("or2");
        let d3 = world.root.join("or3");
        std::fs::create_dir_all(&d1).unwrap();
        std::fs::create_dir_all(&d2).unwrap();
        std::fs::create_dir_all(&d3).unwrap();
        let mut p1 = run_with_door(
            &make_order(brief_no_screen()),
            &load_bundle_door(&d1, &door_with_entries(o1)),
        );
        let mut p2 = run_with_door(
            &make_order(brief_no_screen()),
            &load_bundle_door(&d2, &door_with_entries(o2)),
        );
        let mut p3 = run_with_door(
            &make_order(brief_no_screen()),
            &load_bundle_door(&d3, &door_with_entries(o3)),
        );
        strip_design(&mut p1);
        strip_design(&mut p2);
        strip_design(&mut p3);
        assert_ne!(
            p1, p2,
            "outline.role must change operational TimelinePlan segment.role"
        );
        assert_ne!(
            p1, p3,
            "outline.mode must change operational TimelinePlan segment.screen"
        );
    }

    for (cat, fields) in &uses.category {
        for field in fields.keys() {
            assert!(
                tested.contains(&(cat.as_str(), field.as_str())),
                "uses.toml field {cat}.{field} missing from operational mutation test"
            );
        }
    }
}

#[test]
fn person_verbatim_words_win_over_derived_cds_fields() {
    let mut entries = full_entries();
    entries.remove("outline");
    entries
        .get_mut("keynote")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .insert("references".to_owned(), json!({}));
    set_field_in_entry(&mut entries, "keynote", "duration", json!(3.0));
    let world = World::new("words-win");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));

    let mut ord = make_order(sample_brief());
    ord.words = Some("Use no slides, off-camera, cued advance, and qa at the end.".to_owned());

    let plan = run_with_door(&ord, &door);
    assert_eq!(plan["staging"]["visualChannel"].as_str(), Some("none"));
    assert_eq!(plan["staging"]["framing"].as_str(), Some("off-camera"));
    assert_eq!(plan["staging"]["advance"].as_str(), Some("cued"));
    assert_eq!(plan["staging"]["audienceTurn"].as_str(), Some("qa-end"));
    assert_eq!(plan["slideCount"].as_u64(), Some(0));
    assert_eq!(plan["segments"].as_array().unwrap().len(), 3);
    assert_eq!(plan["segments"][2]["role"].as_str(), Some("qa"));
}

#[test]
fn resolved_keynote_style_resolves_real_tone_entry() {
    let mut entries = full_entries();
    set_field_in_entry(&mut entries, "tone", "language-tag", json!("en-GB"));
    let world = World::new("real-tone-res");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let mut ord = make_order(sample_brief());
    ord.language = None;
    let out = cgs::kit::run(&Keynote, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");
    let info = world
        .store
        .info(
            out.creations[0].creation,
            cgs::store::VersionQuery::Version(out.creations[0].version),
        )
        .unwrap();
    let plan: Value = serde_json::from_slice(
        &world
            .store
            .read_blob(&info.outputs[0].descriptor.digest, 0, None)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        plan["design"]["tone"]["entry"].as_str(),
        Some("house-spoken")
    );
    assert_eq!(
        plan["design"]["tone"]["languageTag"].as_str(),
        Some("en-GB")
    );
    assert_eq!(
        plan["design"]["tone"]["headingCase"].as_str(),
        Some("sentence")
    );
    assert!(
        !plan["design"]["tone"]["preferWords"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn words_md_prose_does_not_override_and_person_words_moves_field_to_not_followed() {
    let mut entries = full_entries();
    // Descriptive words.md mentions "no slides" in prose — must NOT disable slides.
    entries
        .get_mut("keynote")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .insert(
            "words".to_owned(),
            json!([{
                "level": "entry",
                "path": "words.md",
                "text": "Unlike talks with no slides, keep slide visuals bold."
            }]),
        );
    let world = World::new("words-scope");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));

    let base_ord = make_order(sample_brief());
    let base_plan = run_with_door(&base_ord, &door);
    assert_ne!(
        base_plan["staging"]["visualChannel"].as_str(),
        Some("none"),
        "entry words.md prose erroneously triggered 'no slides'!"
    );

    let mut person_ord = make_order(sample_brief());
    person_ord.words = Some("Use no slides, off-camera, cued advance.".to_owned());
    let out = cgs::kit::run(&Keynote, &person_ord, &world.env(&person_ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made);
    use cgs::store::Store as _;
    let info = world
        .store
        .info(
            out.creations[0].creation,
            cgs::store::VersionQuery::Version(out.creations[0].version),
        )
        .unwrap();
    let plan_bytes = world
        .store
        .read_blob(&info.outputs[0].descriptor.digest, 0, None)
        .unwrap();
    let plan: Value = serde_json::from_slice(&plan_bytes).unwrap();
    assert_eq!(plan["staging"]["visualChannel"].as_str(), Some("none"));
    assert_eq!(plan["staging"]["framing"].as_str(), Some("off-camera"));
    assert_eq!(plan["staging"]["advance"].as_str(), Some("cued"));
    let nf_fields: BTreeSet<(&str, &str)> = out
        .not_followed
        .iter()
        .map(|nf| (nf.category.as_str(), nf.field.as_str()))
        .collect();
    for expected in [
        ("keynote", "visual-channel"),
        ("keynote", "framing"),
        ("keynote", "speaker-place"),
        ("keynote", "deck"),
    ] {
        assert!(
            nf_fields.contains(&expected),
            "expected {expected:?} in notFollowed: {nf_fields:?}"
        );
    }
    let chain_file = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out.work.as_deref().unwrap())
            .join("versions/1/chain.toml"),
    )
    .unwrap();
    assert!(
        chain_file.contains("field = \"speaker-place\""),
        "expected speaker-place in chain.toml not_followed when off-camera overrides it:\n{chain_file}"
    );
}

#[test]
fn round2_tone_prefer_words_mixed_and_example_not_followed_and_part_off_camera() {
    let mut entries = BTreeMap::new();
    entries.insert(
        "tone".to_owned(),
        json!({
            "piece": "cdst",
            "commit": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000040",
            "asked": "mixed",
            "resolved": "mixed",
            "about": "Mixed valid and malformed prefer-words",
            "state": "agreed",
            "fields": [
                { "id": "prefer-words", "value": ["utilize -> use", "not-a-swap"] }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    entries.insert(
        "brand".to_owned(),
        json!({
            "piece": "cdsb",
            "commit": "2222222222222222222222222222222222222222",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000041",
            "asked": "house",
            "resolved": "house",
            "about": "Unfollowed brand field with example override",
            "state": "agreed",
            "fields": [
                {
                    "id": "character",
                    "value": null,
                    "example": { "id": "ex1", "level": "house", "note": "like example" }
                },
                { "id": "display-name", "value": "Harbor House" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    entries.insert(
        "keynote".to_owned(),
        json!({
            "piece": "cdsk",
            "commit": "3333333333333333333333333333333333333333",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000042",
            "asked": "part-offcam",
            "resolved": "part-offcam",
            "about": "Stage view overall, off-camera opening with speaker place plus visible main part",
            "state": "agreed",
            "fields": [{ "id": "framing", "value": "stage-view" }],
            "parts": [
                {
                    "id": "opening",
                    "about": "Off-camera opening",
                    "fields": [
                        { "id": "part-framing", "value": "off-camera" },
                        { "id": "part-speaker-place", "value": "lectern" }
                    ]
                },
                {
                    "id": "main",
                    "about": "Visible main segment",
                    "fields": []
                }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let world = World::new("r2-style");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let mut ord = make_order(sample_brief());
    ord.language = None;
    let out = cgs::kit::run(&Keynote, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");
    assert!(
        out.not_followed
            .iter()
            .any(|nf| nf.category == "tone" && nf.field == "prefer-words"),
        "expected tone.prefer-words in notFollowed: {:?}",
        out.not_followed
    );
    assert!(
        out.not_followed
            .iter()
            .any(|nf| nf.category == "keynote" && nf.field == "part-speaker-place"),
        "expected keynote.part-speaker-place in notFollowed when every setting part is off-camera: {:?}",
        out.not_followed
    );
}
