use std::collections::BTreeMap;

use cgs::reason::ReasonCode;
use cgs::store::{OrderState, Store as _};
use cgsk::generator::Keynote;
use serde_json::{Value, json};

use crate::common::{World, door_with_entries, load_bundle_door, make_order};

fn run_expect_abandoned(
    entries: BTreeMap<String, Value>,
    brief: Value,
    expected_code: ReasonCode,
    expected_check: &str,
) {
    let world = World::new("chk-fail");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let ord = make_order(brief);
    let out = cgs::kit::run(&Keynote, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Abandoned, "{out:#?}");
    assert!(
        out.reasons.iter().any(|r| r.code == expected_code),
        "expected {expected_code:?} failure in {:?}",
        out.reasons
    );
    let chain_file = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out.work.as_deref().unwrap())
            .join("versions/1/chain.toml"),
    )
    .unwrap();
    assert!(
        chain_file.contains(expected_check),
        "expected {expected_check} in chain.toml:\n{chain_file}"
    );
}

fn minimal_brief() -> Value {
    json!({
        "title": "Check verification keynote",
        "summary": "Verify that code checks reject failing timelines with actionable faults.",
        "segments": [
            {
                "id": "opening",
                "title": "Opening beat",
                "lengthSeconds": 60,
                "screen": "slides",
                "slideId": "slide-1"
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

#[test]
fn timing_check_rejects_duration_overrun() {
    let mut entries = BTreeMap::new();
    entries.insert(
        "keynote".to_owned(),
        json!({
            "piece": "cdsk",
            "commit": "3333333333333333333333333333333333333333",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000020",
            "asked": "short-talk",
            "resolved": "short-talk",
            "about": "Strict 10 minute talk",
            "state": "agreed",
            "fields": [{ "id": "duration", "value": 10 }],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    run_expect_abandoned(entries, minimal_brief(), ReasonCode::Duration, "k.timing");
}

#[test]
fn outline_size_check_rejects_out_of_budget_seconds() {
    let mut entries = BTreeMap::new();
    entries.insert(
        "outline".to_owned(),
        json!({
            "piece": "cdso",
            "commit": "5555555555555555555555555555555555555555",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000021",
            "asked": "long-talk",
            "resolved": "long-talk",
            "about": "Expects 300..600 seconds",
            "state": "agreed",
            "fields": [
                { "id": "unit", "value": "seconds" },
                { "id": "size", "value": [300, 600] }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    run_expect_abandoned(entries, minimal_brief(), ReasonCode::Size, "k.outline_size");
}

#[test]
fn look_fields_are_reported_unfollowed_since_no_pixels_are_rendered() {
    let mut entries = BTreeMap::new();
    entries.insert(
        "look".to_owned(),
        json!({
            "piece": "cdsl",
            "commit": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000022",
            "asked": "low-contrast",
            "resolved": "low-contrast",
            "about": "Visual look left unfollowed because cgsk renders no slides",
            "state": "agreed",
            "fields": [
                { "id": "polarity", "value": "light" },
                { "id": "ground", "value": "#FFFFFF" },
                { "id": "ink", "value": "#D1D5DB" },
                { "id": "contrast-min", "value": 4.5 },
                { "id": "type-base", "value": 9 }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let world = World::new("chk-look-nf");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let ord = make_order(minimal_brief());
    let out = cgs::kit::run(&Keynote, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made);
    for expected in ["polarity", "ground", "ink", "contrast-min", "type-base"] {
        assert!(
            out.not_followed
                .iter()
                .any(|nf| nf.category == "look" && nf.field == expected),
            "expected look.{expected} in not_followed: {:?}",
            out.not_followed
        );
    }
}

#[test]
fn deck_budget_unproven_without_slides_and_rejects_measured_slide_overrun() {
    use cgs::kit::{Check, Generator, Made, MadeOutput, Make};
    use cgs::noun::{By, Declaration, Input, Rights};
    use cgs::store::Store as _;

    let mut entries = BTreeMap::new();
    entries.insert(
        "deck".to_owned(),
        json!({
            "piece": "cdsd",
            "commit": "4444444444444444444444444444444444444444",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000025",
            "asked": "zero-lines",
            "resolved": "zero-lines",
            "about": "Strict 1-line slide budget",
            "state": "agreed",
            "fields": [{ "id": "max-lines", "value": 1 }],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );

    // 1. Without deckPart/deckInput, k.deck_budget stays Unproven rather than fabricating slide lines.
    let world = World::new("chk-deck-unproven");
    let door = load_bundle_door(&world.root, &door_with_entries(entries.clone()));
    let ord_no_slides = make_order(minimal_brief());
    let out_no_slides =
        cgs::kit::run(&Keynote, &ord_no_slides, &world.env(&ord_no_slides, &door)).unwrap();
    assert_eq!(out_no_slides.state, OrderState::Made);
    assert!(
        out_no_slides
            .unproven_checks
            .iter()
            .any(|u| u.check == "k.deck_budget"),
        "expected k.deck_budget to be Unproven without slide content: {:?}",
        out_no_slides.unproven_checks
    );

    // 2. With real slide content from deckInput exceeding deck.max-lines = 1, k.deck_budget abandons!
    struct DeckInputGen;
    impl Generator for DeckInputGen {
        fn declaration(&self) -> Declaration {
            Declaration {
                contract: cgs::CONTRACT,
                letter: "d".to_owned(),
                version: "0.1.0".to_owned(),
                kinds: vec![cgs::noun::KindDecl {
                    kind: "deck.slides".to_owned(),
                    brief: json!({"type": "object"}),
                    styles: cgs::noun::Styles::none(),
                    presets: BTreeMap::new(),
                    determinism: cgs::noun::Determinism::Repeatable,
                    needs: Vec::new(),
                    marks: Vec::new(),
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
                    bytes: br#"{"slides":[{"id":"slide-1","lines":["Line one ok","Line two over max-lines"],"textOnly":true}]}"#.to_vec(),
                    media_type: "application/json".to_owned(),
                    pixels: None,
                    duration_ms: None,
                }],
                alt: BTreeMap::new(),
                captions: Vec::new(),
                language: None,
                rights: Rights { holder: "House".to_owned(), license: "CC-BY-4.0".to_owned(), territories: vec!["001".to_owned()], audience: "general".to_owned(), third_party: Vec::new() },
                people: Vec::new(),
                settings: serde_json::Map::new(),
                prompt: None,
                seed: None,
                by: By::CODE,
                used_fields: BTreeMap::new(),
                not_followed: Vec::new(),
                adjustments: Vec::new(),
                check_results: Vec::new(),
                marks: Vec::new(),
            })
        }
    }
    let deck_ord: cgs::noun::Order = serde_json::from_value(json!({
        "contract": cgs::CONTRACT,
        "order": cgs::noun::OrderId::mint().unwrap(),
        "kind": "deck.slides",
        "brief": {},
        "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
    }))
    .unwrap();
    let deck_out = cgs::kit::run(&DeckInputGen, &deck_ord, &world.env(&deck_ord, &door)).unwrap();
    let mut brief_with_deck = minimal_brief();
    brief_with_deck
        .as_object_mut()
        .unwrap()
        .insert("deckInput".to_owned(), json!("in-deck"));
    let mut ord_with_deck = make_order(brief_with_deck);
    ord_with_deck.inputs = vec![Input::Creation {
        role: "in-deck".to_owned(),
        creation: deck_out.creations[0].creation,
        version: deck_out.creations[0].version,
    }];
    let out_with_deck =
        cgs::kit::run(&Keynote, &ord_with_deck, &world.env(&ord_with_deck, &door)).unwrap();
    assert_eq!(out_with_deck.state, OrderState::Abandoned);
    assert!(
        out_with_deck
            .reasons
            .iter()
            .any(|r| r.code == ReasonCode::OffStyle),
        "expected k.deck_budget OffStyle failure: {:?}",
        out_with_deck.reasons
    );
    let _ = world.store.approvals();
}

#[test]
fn cdsq_with_tone_entry_leaves_model_checks_open_without_failing() {
    let world = World::new("cdsq-tone");
    let cdsq_dir = world.root.join("cdsq");
    std::fs::create_dir_all(cdsq_dir.join("checks")).unwrap();
    std::fs::write(
        cdsq_dir.join("checks/tone.toml"),
        r#"
contract = 1
category = "tone"

[[check]]
field = "whole"
who = "model"
how = "Read representative passages of the text and compare overall voice and register against the tone entry."
ask = "Does the prose carry the tone voice?"
kept = "Overall prose temperament matches tone."
reason = "off_style"
"#,
    )
    .unwrap();
    let mut entries = BTreeMap::new();
    entries.insert(
        "tone".to_owned(),
        json!({
            "piece": "cdst",
            "commit": "7777777777777777777777777777777777777777",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000026",
            "asked": "plain",
            "resolved": "plain",
            "about": "Plain tone",
            "state": "agreed",
            "fields": [
                { "id": "character", "value": ["plain"] },
                { "id": "language-tag", "value": "en" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let ord = make_order(minimal_brief());
    let mut env = world.env(&ord, &door);
    env.cdsq = Some(cdsq_dir);
    let out = cgs::kit::run(&Keynote, &ord, &env).unwrap();
    assert_eq!(out.state, OrderState::Made);
    assert!(
        out.open_checks
            .iter()
            .any(|c| c.category == "tone" && c.field == "whole"),
        "expected open model check for tone.whole in out.open_checks: {:?}",
        out.open_checks
    );
}

#[test]
fn direct_output_checks_reject_corrupt_format_marks_and_brand_text() {
    use cgs::kit::{Check, Generator, Made, MadeOutput, Make};
    use cgs::noun::{By, Declaration, Mark, Rights};

    struct CorruptKeynote {
        bytes: Vec<u8>,
        marks: Vec<Mark>,
    }

    impl Generator for CorruptKeynote {
        fn declaration(&self) -> Declaration {
            Keynote.declaration()
        }
        fn corrects_itself(&self) -> bool {
            false
        }
        fn checks(&self) -> Vec<Box<dyn Check>> {
            Keynote.checks()
        }
        fn assemble(&self, _make: &Make<'_>) -> cgs::Result<Made> {
            Ok(Made {
                outputs: vec![MadeOutput {
                    role: "timeline".to_owned(),
                    bytes: self.bytes.clone(),
                    media_type: "application/json".to_owned(),
                    pixels: None,
                    duration_ms: Some(60_000),
                }],
                alt: BTreeMap::new(),
                captions: Vec::new(),
                language: Some("en".to_owned()),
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
                marks: self.marks.clone(),
            })
        }
    }

    let base_marks = vec![
        Mark {
            id: "slide".to_owned(),
            kind: cgs::noun::MarkKind::Time,
            position: cgs::noun::MarkPosition::Number(0),
            length: None,
            words: None,
        },
        Mark {
            id: "build-step".to_owned(),
            kind: cgs::noun::MarkKind::Time,
            position: cgs::noun::MarkPosition::Number(0),
            length: None,
            words: None,
        },
    ];
    let world = World::new("chk-direct");
    let door1 = load_bundle_door(&world.root, &door_with_entries(BTreeMap::new()));
    let ord1 = make_order(minimal_brief());
    let bad_json = CorruptKeynote {
        bytes: b"{not valid json".to_vec(),
        marks: base_marks.clone(),
    };
    let out1 = cgs::kit::run(&bad_json, &ord1, &world.env(&ord1, &door1)).unwrap();
    assert_eq!(out1.state, OrderState::Abandoned);
    assert!(
        out1.reasons.iter().any(|r| r.code == ReasonCode::Format),
        "k.format should fail with Format on bad JSON: {:?}",
        out1.reasons
    );

    // Produce a genuine TimelinePlan JSON baseline and corrupt only target fields cleanly.
    let base_ord = make_order(minimal_brief());
    let base_out = cgs::kit::run(&Keynote, &base_ord, &world.env(&base_ord, &door1)).unwrap();
    assert_eq!(base_out.state, OrderState::Made, "{base_out:#?}");
    use cgs::store::Store as _;
    let base_info = world
        .store
        .info(
            base_out.creations[0].creation,
            cgs::store::VersionQuery::Version(base_out.creations[0].version),
        )
        .unwrap();
    let base_plan_bytes = world
        .store
        .read_blob(&base_info.outputs[0].descriptor.digest, 0, None)
        .unwrap();
    let base_plan: Value = serde_json::from_slice(&base_plan_bytes).unwrap();
    assert!(base_plan.get("contract").is_some());

    let no_marks = CorruptKeynote {
        bytes: base_plan_bytes.clone(),
        marks: base_marks.clone(),
    };
    let ord2 = make_order(minimal_brief());
    let out2 = cgs::kit::run(&no_marks, &ord2, &world.env(&ord2, &door1)).unwrap();
    assert_eq!(out2.state, OrderState::Abandoned);
    assert!(
        out2.reasons.iter().any(|r| r.code == ReasonCode::Mark),
        "k.marks should fail with Mark when slide mark is missing: {:?}",
        out2.reasons
    );
    let chain2 = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out2.work.as_deref().unwrap())
            .join("versions/1/chain.toml"),
    )
    .unwrap();
    assert!(
        chain2.contains("missing slide time mark"),
        "expected k.marks validation fault in chain.toml:\n{chain2}"
    );

    let mut brand_entries = BTreeMap::new();
    brand_entries.insert(
        "brand".to_owned(),
        json!({
            "piece": "cdsb",
            "commit": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000027",
            "asked": "house",
            "resolved": "house",
            "about": "House brand",
            "state": "agreed",
            "fields": [{ "id": "display-name", "value": "Harbor House" }],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let sub = world.root.join("brand");
    std::fs::create_dir_all(&sub).unwrap();
    let brand_door = load_bundle_door(&sub, &door_with_entries(brand_entries));
    let mut wrong_plan = base_plan;
    wrong_plan["brandImprint"]["displayName"] = json!("Wrong Brand");
    let wrong_brand = CorruptKeynote {
        bytes: serde_json::to_vec(&wrong_plan).unwrap(),
        marks: vec![
            base_marks[0].clone(),
            base_marks[1].clone(),
            Mark {
                id: "slide:opening".to_owned(),
                kind: cgs::noun::MarkKind::Time,
                position: cgs::noun::MarkPosition::Number(0),
                length: Some(60_000),
                words: Some("Opening -> slide-1".to_owned()),
            },
        ],
    };
    let ord3 = make_order(minimal_brief());
    let out3 = cgs::kit::run(&wrong_brand, &ord3, &world.env(&ord3, &brand_door)).unwrap();
    assert_eq!(out3.state, OrderState::Abandoned);
    assert!(
        out3.reasons.iter().any(|r| r.code == ReasonCode::TextWrong),
        "k.brand_text should fail with TextWrong when brandImprint disagrees: {:?}",
        out3.reasons
    );
    let chain3 = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out3.work.as_deref().unwrap())
            .join("versions/1/chain.toml"),
    )
    .unwrap();
    assert!(
        chain3.contains("missing from brandImprint"),
        "expected k.brand_text validation fault in chain.toml:\n{chain3}"
    );
}

#[test]
fn tone_checks_answer_cdsq_via_cgs_tone() {
    use cgs::kit::{Check, Generator, Made, Make};
    use cgs::noun::Declaration;

    struct ForceUnchangedHeading;
    impl Generator for ForceUnchangedHeading {
        fn declaration(&self) -> Declaration {
            Keynote.declaration()
        }
        fn corrects_itself(&self) -> bool {
            false
        }
        fn checks(&self) -> Vec<Box<dyn Check>> {
            Keynote.checks()
        }
        fn uses(&self) -> cgs::Result<Option<cgs::descriptions::Uses>> {
            Keynote.uses()
        }
        fn tools(&self) -> cgs::Result<Option<cgs::tools::ToolCatalog>> {
            Keynote.tools()
        }
        fn assemble(&self, make: &Make<'_>) -> cgs::Result<Made> {
            let mut made = Keynote.assemble(make)?;
            let mut v: Value = serde_json::from_slice(&made.outputs[0].bytes).unwrap();
            v["title"] = json!("wrong case heading");
            made.outputs[0].bytes = serde_json::to_vec_pretty(&v).unwrap();
            Ok(made)
        }
    }

    let decl = Keynote.declaration();
    assert!(
        decl.checks.iter().any(|c| c.id == "k.tone_heading_case"
            && c.answers
                .iter()
                .any(|a| a.category == "tone" && a.field == "heading-case")),
        "Keynote declaration must answer cdsq.tone.heading-case via cgs-tone"
    );

    let mut entries = BTreeMap::new();
    entries.insert(
        "tone".to_owned(),
        json!({
            "piece": "cdst",
            "commit": "7777777777777777777777777777777777777777",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000051",
            "asked": "title-tone",
            "resolved": "title-tone",
            "about": "Title AP heading case",
            "state": "agreed",
            "fields": [{ "id": "heading-case", "value": "title-ap" }],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let world = World::new("chk-tone-cgs");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let ord = make_order(minimal_brief());
    let pass_out = cgs::kit::run(&Keynote, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(pass_out.state, OrderState::Made, "{pass_out:#?}");

    let ord_fail = make_order(minimal_brief());
    let fail_out = cgs::kit::run(
        &ForceUnchangedHeading,
        &ord_fail,
        &world.env(&ord_fail, &door),
    )
    .unwrap();
    assert_eq!(fail_out.state, OrderState::Abandoned);
    assert!(
        fail_out.reasons.iter().any(|r| r.code == ReasonCode::Type),
        "expected k.tone_heading_case ReasonCode::Type failure: {:?}",
        fail_out.reasons
    );

    // 2. sentence heading-case normalization: lowercase and ALL CAPS titles must be normalized cleanly.
    let mut sent_entries = BTreeMap::new();
    sent_entries.insert(
        "tone".to_owned(),
        json!({
            "piece": "cdst",
            "commit": "7777777777777777777777777777777777777777",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000052",
            "asked": "sentence-tone",
            "resolved": "sentence-tone",
            "about": "Sentence heading case, UK English, prefer-words",
            "state": "agreed",
            "fields": [
                { "id": "heading-case", "value": "sentence" },
                { "id": "language-tag", "value": "en-GB" },
                { "id": "prefer-words", "value": ["utilize -> use"] }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let mut bridge_entries = sent_entries.clone();
    bridge_entries.insert(
        "keynote".to_owned(),
        json!({
            "piece": "cdsk",
            "commit": "3333333333333333333333333333333333333333",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000053",
            "asked": "bridge-k",
            "resolved": "bridge-k",
            "about": "Spoken bridge turn style",
            "state": "agreed",
            "fields": [{ "id": "turn-style", "value": "spoken-bridge" }],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let s_sub = world.root.join("sent");
    std::fs::create_dir_all(&s_sub).unwrap();
    let s_door = load_bundle_door(&s_sub, &door_with_entries(bridge_entries));
    let mut s_brief = minimal_brief();
    s_brief["title"] = json!("lowercase title to normalize");
    s_brief["segments"] = json!([
        {
            "id": "opening",
            "title": "Opening slide",
            "lengthSeconds": 30,
            "screen": "slides",
            "slideId": "slide-1",
            "lines": [{ "speaker": "Ada", "text": "We utilize marks." }],
            "cues": [{ "id": "c1", "offsetMs": 0, "spokenCue": "We utilize marks in cues" }]
        },
        {
            "id": "closing",
            "title": "ALL CAPS SEGMENT ABOUT UTILIZE",
            "lengthSeconds": 30,
            "screen": "slides",
            "slideId": "slide-2"
        }
    ]);
    let s_ord = make_order(s_brief);
    let s_out = cgs::kit::run(&Keynote, &s_ord, &world.env(&s_ord, &s_door)).unwrap();
    assert_eq!(s_out.state, OrderState::Made, "{s_out:#?}");
    let s_info = world
        .store
        .info(
            s_out.creations[0].creation,
            cgs::store::VersionQuery::Version(s_out.creations[0].version),
        )
        .unwrap();
    let s_plan: Value = serde_json::from_slice(
        &world
            .store
            .read_blob(&s_info.outputs[0].descriptor.digest, 0, None)
            .unwrap(),
    )
    .unwrap();
    let all_spoken_cues: Vec<&str> = s_plan["segments"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|seg| seg["cues"].as_array().unwrap())
        .filter_map(|c| c["spokenCue"].as_str())
        .collect();
    assert!(
        all_spoken_cues
            .iter()
            .any(|c| c.contains("We use marks in cues")),
        "expected swapped explicit spokenCue in {all_spoken_cues:?}"
    );
    assert!(
        all_spoken_cues
            .iter()
            .any(|c| c.contains("Bridge to All caps segment about use")),
        "expected swapped spoken-bridge cue in {all_spoken_cues:?}"
    );
    assert!(
        all_spoken_cues
            .iter()
            .all(|c| !c.to_ascii_lowercase().contains("utilize")),
        "all spokenCue values must swap avoid term 'utilize': {all_spoken_cues:?}"
    );

    // 3. k.tone_language_tag fails with Language on US spelling when en-GB is required.
    let mut us_brief = minimal_brief();
    us_brief["summary"] = json!("Inspect color consistency across stage slides.");
    let us_ord = make_order(us_brief);
    let us_out = cgs::kit::run(&Keynote, &us_ord, &world.env(&us_ord, &s_door)).unwrap();
    assert_eq!(us_out.state, OrderState::Abandoned);
    assert!(
        us_out
            .reasons
            .iter()
            .any(|r| r.code == ReasonCode::Language),
        "expected k.tone_language_tag ReasonCode::Language failure: {:?}",
        us_out.reasons
    );

    // 4. k.tone_prefer_words fails with OffStyle when avoided word remains unswapped.
    struct ForceAvoidedWord;
    impl Generator for ForceAvoidedWord {
        fn declaration(&self) -> Declaration {
            Keynote.declaration()
        }
        fn corrects_itself(&self) -> bool {
            false
        }
        fn checks(&self) -> Vec<Box<dyn Check>> {
            Keynote.checks()
        }
        fn uses(&self) -> cgs::Result<Option<cgs::descriptions::Uses>> {
            Keynote.uses()
        }
        fn tools(&self) -> cgs::Result<Option<cgs::tools::ToolCatalog>> {
            Keynote.tools()
        }
        fn assemble(&self, make: &Make<'_>) -> cgs::Result<Made> {
            let mut made = Keynote.assemble(make)?;
            let mut v: Value = serde_json::from_slice(&made.outputs[0].bytes).unwrap();
            v["summary"] = json!("We should utilize plain cues.");
            made.outputs[0].bytes = serde_json::to_vec_pretty(&v).unwrap();
            Ok(made)
        }
    }
    let pw_ord = make_order(minimal_brief());
    let pw_out = cgs::kit::run(&ForceAvoidedWord, &pw_ord, &world.env(&pw_ord, &s_door)).unwrap();
    assert_eq!(pw_out.state, OrderState::Abandoned);
    assert!(
        pw_out
            .reasons
            .iter()
            .any(|r| r.code == ReasonCode::OffStyle),
        "expected k.tone_prefer_words ReasonCode::OffStyle failure: {:?}",
        pw_out.reasons
    );
}
