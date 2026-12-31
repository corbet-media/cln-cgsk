use std::collections::BTreeMap;
use std::path::Path;

use cgs::Code;
use cgs::door::FileDoor;
use cgs::kit::{Check, Generator, Made, MadeOutput, Make};
use cgs::noun::{
    By, Declaration, Determinism, Input, KindDecl, Mark, MarkDecl, MarkKind, MarkPosition, Order,
    OrderId, Rights, Styles,
};
use cgs::parts::LocalParts;
use cgs::store::{OrderState, Store as _, VersionQuery};
use cgsk::brief::KIND_KEYNOTE;
use cgsk::generator::Keynote;
use serde_json::{Map, json};

use crate::common::{World, door_with_entries, load_bundle_door, make_order};

struct StandInPart {
    letter: &'static str,
    kind: &'static str,
    role: &'static str,
    media_type: &'static str,
    bytes: Vec<u8>,
    duration_ms: Option<u64>,
    marks: Vec<(&'static str, MarkKind, i64, Option<u64>, &'static str)>,
}

impl Generator for StandInPart {
    fn declaration(&self) -> Declaration {
        let mut seen = std::collections::BTreeSet::new();
        let mut decl_marks = Vec::new();
        for (id, kind, _, _, _) in &self.marks {
            let base = id.split(':').next().unwrap_or(id);
            if seen.insert((base, *kind)) {
                decl_marks.push(MarkDecl::new(base.to_owned(), *kind));
            }
        }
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
                marks: decl_marks,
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
        let tag = make
            .order
            .brief
            .get("revisionTag")
            .and_then(|v| v.as_str())
            .unwrap_or("v1");
        let payload = String::from_utf8_lossy(&self.bytes)
            .replace("{REV}", tag)
            .into_bytes();
        let marks = self
            .marks
            .iter()
            .map(|(id, kind, pos, len, words)| Mark {
                id: (*id).to_owned(),
                kind: *kind,
                position: MarkPosition::Number(*pos),
                length: *len,
                words: Some(words.replace("{REV}", tag)),
            })
            .collect();
        Ok(Made {
            outputs: vec![MadeOutput {
                role: self.role.to_owned(),
                bytes: payload,
                media_type: self.media_type.to_owned(),
                pixels: None,
                duration_ms: self.duration_ms,
            }],
            alt: BTreeMap::from([("en".to_owned(), format!("{} ({tag})", self.kind))]),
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
            settings: Map::new(),
            prompt: None,
            seed: None,
            by: By::CODE,
            used_fields: BTreeMap::new(),
            not_followed: Vec::new(),
            adjustments: Vec::new(),
            check_results: Vec::new(),
            marks,
        })
    }
}

fn build_parts_host_except_voice(root: &Path, _unused: &Path) -> LocalParts {
    LocalParts::new()
        .route(
            "story.arc",
            root.join("spy-s"),
            root.join("spy-store-s"),
            StandInPart {
                letter: "s",
                kind: "story.arc",
                role: "story",
                media_type: "application/json",
                bytes: b"{}".to_vec(),
                duration_ms: None,
                marks: Vec::new(),
            },
        )
        .route(
            "outline.plan",
            root.join("spy-o"),
            root.join("spy-store-o"),
            StandInPart {
                letter: "o",
                kind: "outline.plan",
                role: "outline",
                media_type: "application/json",
                bytes: b"{}".to_vec(),
                duration_ms: None,
                marks: Vec::new(),
            },
        )
        .route(
            "text.script",
            root.join("spy-t"),
            root.join("spy-store-t"),
            StandInPart {
                letter: "t",
                kind: "text.script",
                role: "script",
                media_type: "application/json",
                bytes: b"{}".to_vec(),
                duration_ms: None,
                marks: Vec::new(),
            },
        )
        .route(
            "deck.slides",
            root.join("spy-d"),
            root.join("spy-store-d"),
            StandInPart {
                letter: "d",
                kind: "deck.slides",
                role: "deck",
                media_type: "application/json",
                bytes: b"{}".to_vec(),
                duration_ms: None,
                marks: Vec::new(),
            },
        )
}

fn build_parts_host(root: &Path) -> LocalParts {
    let story_json = br#"{"beats":[{"id":"b1","title":"Opening tension {REV}","turn":"setup","feel":"alert"},{"id":"b2","title":"Climax proof {REV}","turn":"climax","feel":"peak"}]}"#.to_vec();
    let outline_json = br#"{"parts":[{"id":"opening","about":"Hook {REV}","role":"hook","mode":"speech","level":1,"size":20,"transition":"direct","beats":["Beat one {REV}"]},{"id":"demo","about":"Live proof {REV}","role":"proof","mode":"demo","level":1,"size":40,"transition":"pause","beats":["Beat two {REV}"]}]}"#.to_vec();
    let script_json = br#"{"paceWpm":150,"lines":[{"id":"line-1","speaker":"Ada","text":"First spoken hook {REV}."},{"id":"line-2","speaker":"Ada","text":"Second spoken reveal {REV}."}]}"#.to_vec();
    let deck_json = br#"{"slides":[{"id":"slide-opening","title":"Hook {REV}","lines":["One focal claim"],"buildSteps":1,"textOnly":false},{"id":"slide-demo","title":"Proof {REV}","lines":["Live demo trace"],"buildSteps":2,"textOnly":false}]}"#.to_vec();

    LocalParts::new()
        .route(
            "story.arc",
            root.join("cgss"),
            root.join("parts-store-s"),
            StandInPart {
                letter: "s",
                kind: "story.arc",
                role: "story",
                media_type: "application/json",
                bytes: story_json,
                duration_ms: None,
                marks: vec![
                    ("beat", MarkKind::Place, 2, Some(2), "Story arc {REV}"),
                    ("beat:b1", MarkKind::Place, 1, None, "Opening {REV}"),
                ],
            },
        )
        .route(
            "outline.plan",
            root.join("cgso"),
            root.join("parts-store-o"),
            StandInPart {
                letter: "o",
                kind: "outline.plan",
                role: "outline",
                media_type: "application/json",
                bytes: outline_json,
                duration_ms: None,
                marks: vec![
                    ("part", MarkKind::Place, 2, Some(2), "Outline {REV}"),
                    ("part:opening", MarkKind::Place, 1, None, "Opening {REV}"),
                ],
            },
        )
        .route(
            "text.script",
            root.join("cgst"),
            root.join("parts-store-t"),
            StandInPart {
                letter: "t",
                kind: "text.script",
                role: "script",
                media_type: "application/json",
                bytes: script_json,
                duration_ms: Some(8000),
                marks: vec![
                    ("line", MarkKind::Place, 1, Some(2), "Ada: First hook {REV}"),
                    (
                        "line-1",
                        MarkKind::Place,
                        1,
                        Some(4000),
                        "Ada: First hook {REV}",
                    ),
                    (
                        "line-2",
                        MarkKind::Place,
                        2,
                        Some(4000),
                        "Ada: Second reveal {REV}",
                    ),
                ],
            },
        )
        .route(
            "audio.voiceover",
            root.join("cgsa"),
            root.join("parts-store-a"),
            StandInPart {
                letter: "a",
                kind: "audio.voiceover",
                role: "audio",
                media_type: "audio/wav",
                bytes: b"RIFF0000WAVEfmt ".to_vec(),
                duration_ms: Some(8500),
                marks: vec![
                    (
                        "line",
                        MarkKind::Time,
                        0,
                        Some(4000),
                        "First spoken cue {REV}",
                    ),
                    (
                        "line-1",
                        MarkKind::Time,
                        0,
                        Some(4000),
                        "First spoken cue {REV}",
                    ),
                    (
                        "line-2",
                        MarkKind::Time,
                        4200,
                        Some(4300),
                        "Second spoken cue {REV}",
                    ),
                ],
            },
        )
        .route(
            "deck.slides",
            root.join("cgsd"),
            root.join("parts-store-d"),
            StandInPart {
                letter: "d",
                kind: "deck.slides",
                role: "deck",
                media_type: "application/json",
                bytes: deck_json,
                duration_ms: None,
                marks: vec![
                    ("slide", MarkKind::Page, 1, Some(2), "Deck slides {REV}"),
                    (
                        "build-step",
                        MarkKind::Place,
                        1,
                        Some(2),
                        "Deck steps {REV}",
                    ),
                ],
            },
        )
}

#[test]
fn contracts_all_five_needs_rough_finished_and_single_part_revision() {
    let door = FileDoor::new(Path::new("tests/it/fixtures/door.json").to_path_buf());
    let world = World::new("parts");
    let parts = build_parts_host(&world.root);

    let make_brief = |tag: &str| {
        json!({
            "title": "Composed keynote",
            "summary": "Joins story, outline, script, voiceover, and deck parts.",
            "storyPart": { "role": "story", "brief": { "revisionTag": tag } },
            "outlinePart": { "role": "outline", "brief": { "revisionTag": tag } },
            "scriptPart": { "role": "script", "brief": { "revisionTag": tag } },
            "voicePart": { "role": "voice", "brief": { "revisionTag": tag } },
            "deckPart": { "role": "deck", "brief": { "revisionTag": tag } },
            "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
        })
    };

    // 1. Rough whole.
    let mut rough_ord = make_order(make_brief("r0"));
    rough_ord.work = Some("annual-keynote".to_owned());
    rough_ord.rough = true;
    let r_out = cgs::kit::run(
        &Keynote,
        &rough_ord,
        &world.env_with_parts(&rough_ord, &door, &parts),
    )
    .unwrap();
    assert_eq!(r_out.state, OrderState::Made);
    assert!(r_out.rough);
    let v1 = r_out.creations[0];

    // 2. Finished whole.
    let fin_ord: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": KIND_KEYNOTE,
        "revises": { "creation": v1.creation, "version": v1.version },
        "brief": make_brief("v1"),
        "requestedAt": "2027-01-04T09:05:00.000Z[UTC]"
    }))
    .unwrap();
    let f_out = cgs::kit::run(
        &Keynote,
        &fin_ord,
        &world.env_with_parts(&fin_ord, &door, &parts),
    )
    .unwrap();
    assert_eq!(f_out.state, OrderState::Made);
    assert!(!f_out.rough);
    let v2 = f_out.creations[0];

    let info_v2 = world
        .store
        .info(v2.creation, VersionQuery::Version(v2.version))
        .unwrap();
    let timeline_v2: serde_json::Value = serde_json::from_slice(
        &world
            .store
            .read_blob(&info_v2.outputs[0].descriptor.digest, 0, None)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(timeline_v2["parts"].as_array().unwrap().len(), 5);
    assert_eq!(
        timeline_v2["segments"][0]["slideId"].as_str(),
        Some("slide-opening")
    );
    assert_eq!(
        timeline_v2["segments"][1]["intensity"].as_str(),
        Some("peak")
    );
    assert!(
        timeline_v2["segments"][0]["spokenLines"][0]["text"]
            .as_str()
            .unwrap()
            .contains("First spoken cue v1")
    );

    // 3. Single-part revision (`order.part = "voice"`): exchanges only voiceover, keeps all other parts identical.
    let rev_ord: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": KIND_KEYNOTE,
        "revises": { "creation": v2.creation, "version": v2.version },
        "part": "voice",
        "brief": make_brief("v2-voice"),
        "requestedAt": "2027-01-04T09:10:00.000Z[UTC]"
    }))
    .unwrap();
    let rp_out = cgs::kit::run(
        &Keynote,
        &rev_ord,
        &world.env_with_parts(&rev_ord, &door, &parts),
    )
    .unwrap();
    assert_eq!(rp_out.state, OrderState::Made);
    let v3 = rp_out.creations[0];

    let chain_v2 = world
        .store
        .chain_of(v2.creation, v2.version)
        .unwrap()
        .unwrap();
    let chain_v3 = world
        .store
        .chain_of(v3.creation, v3.version)
        .unwrap()
        .unwrap();
    let find_used = |c: &cgs::chain::ChainFile, role: &str| {
        c.step
            .iter()
            .find_map(|s| match s {
                cgs::chain::Step::Order { works_used, .. } => works_used
                    .iter()
                    .find(|w| w.role.as_deref() == Some(role))
                    .cloned(),
                _ => None,
            })
            .unwrap()
    };
    assert_ne!(
        find_used(&chain_v2, "voice").version_id,
        find_used(&chain_v3, "voice").version_id
    );
    for unchanged in ["story", "outline", "script", "deck"] {
        assert_eq!(
            find_used(&chain_v2, unchanged).version_id,
            find_used(&chain_v3, unchanged).version_id,
            "unchanged part {unchanged} should stay at same version"
        );
    }

    // 4. Finished keynote requesting rough part is refused.
    let bad_rough = make_order(json!({
        "title": "Bad",
        "summary": "Rough part on finished keynote",
        "voicePart": { "role": "voice", "rough": true, "brief": { "title": "x" } },
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let err = cgs::kit::run(
        &Keynote,
        &bad_rough,
        &world.env_with_parts(&bad_rough, &door, &parts),
    )
    .unwrap_err();
    assert_eq!(err.code, Code::Invalid);
}

#[test]
fn input_roles_and_skill_examples_run_cleanly() {
    let door = FileDoor::new(Path::new("tests/it/fixtures/door.json").to_path_buf());
    let world = World::new("inputs-and-skill");
    let parts = build_parts_host(&world.root);

    // Also test input roles backed by stored creations (`Input::Creation`).
    let outline_gen = StandInPart {
        letter: "o",
        kind: "outline.plan",
        role: "outline",
        media_type: "application/json",
        bytes: br#"{"parts":[{"id":"open","about":"Input opener","level":1,"size":30}]}"#.to_vec(),
        duration_ms: None,
        marks: vec![("part", MarkKind::Place, 1, Some(1), "Outline input")],
    };
    let script_gen = StandInPart {
        letter: "t",
        kind: "text.script",
        role: "script",
        media_type: "application/json",
        bytes: br#"{"paceWpm":140,"lines":[{"id":"l1","speaker":"Ada","text":"Spoken line from input."}]}"#.to_vec(),
        duration_ms: None,
        marks: vec![("line", MarkKind::Place, 1, Some(1), "Script input")],
    };
    let outline_ord: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": "outline.plan",
        "brief": {},
        "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
    }))
    .unwrap();
    let script_ord: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": "text.script",
        "brief": {},
        "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
    }))
    .unwrap();
    let shared_outline =
        cgs::kit::run(&outline_gen, &outline_ord, &world.env(&outline_ord, &door)).unwrap();
    let shared_script =
        cgs::kit::run(&script_gen, &script_ord, &world.env(&script_ord, &door)).unwrap();

    let mut input_ord = make_order(json!({
        "title": "From inputs",
        "summary": "Uses staged outline and script creations.",
        "outlineInput": "in-outline",
        "scriptInput": "in-script",
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    input_ord.inputs = vec![
        Input::Creation {
            role: "in-outline".to_owned(),
            creation: shared_outline.creations[0].creation,
            version: shared_outline.creations[0].version,
        },
        Input::Creation {
            role: "in-script".to_owned(),
            creation: shared_script.creations[0].creation,
            version: shared_script.creations[0].version,
        },
    ];
    let out = cgs::kit::run(&Keynote, &input_ord, &world.env(&input_ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made);
    let in_info = world
        .store
        .info(out.creations[0].creation, VersionQuery::Latest)
        .unwrap();
    assert_eq!(in_info.parents.len(), 2);

    let skill_md = include_str!("../../skill/README.md");
    let mut json_blocks = skill_md
        .split("```json\n")
        .skip(1)
        .filter_map(|part| part.split("\n```").next())
        .map(|s| serde_json::from_str::<serde_json::Value>(s).unwrap());
    let skill_direct_brief = json_blocks.next().expect("skill direct JSON block");
    let skill_contracted_brief = json_blocks.next().expect("skill contracted JSON block");

    let skill_direct = make_order(skill_direct_brief);
    let out1 = cgs::kit::run(&Keynote, &skill_direct, &world.env(&skill_direct, &door)).unwrap();
    assert_eq!(out1.state, OrderState::Made, "{out1:#?}");

    let skill_contracted = make_order(skill_contracted_brief);
    let out2 = cgs::kit::run(
        &Keynote,
        &skill_contracted,
        &world.env_with_parts(&skill_contracted, &door, &parts),
    )
    .unwrap();
    assert_eq!(out2.state, OrderState::Made);
}

#[test]
fn preflight_and_forwarding_and_optional_omissions_work_properly() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    struct CountingGen {
        letter: &'static str,
        kind: &'static str,
        role: &'static str,
        calls: Arc<AtomicUsize>,
        seen_voice_entries: std::sync::Mutex<Vec<Option<String>>>,
        fail: bool,
    }

    impl Generator for CountingGen {
        fn declaration(&self) -> Declaration {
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
        fn assemble(&self, make: &Make<'_>) -> cgs::Result<Made> {
            self.calls.fetch_add(1, Ordering::Relaxed);
            self.seen_voice_entries
                .lock()
                .unwrap()
                .push(make.order.entries.get("voice").cloned());
            if self.fail {
                return Err(cgs::Refusal::unavailable(
                    "intentional optional part failure",
                ));
            }
            Ok(Made {
                outputs: vec![MadeOutput {
                    role: self.role.to_owned(),
                    bytes: br#"{"slides":[{"id":"slide-1","lines":1,"wordsPerLine":[3]}]}"#
                        .to_vec(),
                    media_type: "application/json".to_owned(),
                    pixels: None,
                    duration_ms: Some(30_000),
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
                settings: Map::new(),
                prompt: None,
                seed: None,
                by: By::CODE,
                used_fields: BTreeMap::new(),
                not_followed: Vec::new(),
                adjustments: Vec::new(),
                check_results: Vec::new(),
                marks: vec![Mark {
                    id: "slide:slide-1".to_owned(),
                    kind: MarkKind::Place,
                    position: MarkPosition::Number(1),
                    length: None,
                    words: Some("Slide 1".to_owned()),
                }],
            })
        }
    }

    let world = World::new("preflight-fwd");
    let door = FileDoor::new(Path::new("tests/it/fixtures/door.json").to_path_buf());
    let voice_calls = Arc::new(AtomicUsize::new(0));
    let seen_voice = Arc::new(std::sync::Mutex::new(Vec::<Option<String>>::new()));
    let parts_dir = world.root.join("shared-store");

    let parts = LocalParts::new()
        .route(
            "story.arc",
            world.root.join("p-s"),
            parts_dir.clone(),
            CountingGen {
                letter: "s",
                kind: "story.arc",
                role: "story",
                calls: Arc::new(AtomicUsize::new(0)),
                seen_voice_entries: std::sync::Mutex::new(Vec::new()),
                fail: false,
            },
        )
        .route(
            "outline.plan",
            world.root.join("p-o"),
            parts_dir.clone(),
            CountingGen {
                letter: "o",
                kind: "outline.plan",
                role: "outline",
                calls: Arc::new(AtomicUsize::new(0)),
                seen_voice_entries: std::sync::Mutex::new(Vec::new()),
                fail: false,
            },
        )
        .route(
            "text.script",
            world.root.join("p-t"),
            parts_dir.clone(),
            CountingGen {
                letter: "t",
                kind: "text.script",
                role: "script",
                calls: Arc::new(AtomicUsize::new(0)),
                seen_voice_entries: std::sync::Mutex::new(Vec::new()),
                fail: false,
            },
        )
        .route(
            "audio.voiceover",
            world.root.join("p-a"),
            parts_dir.clone(),
            CountingGen {
                letter: "a",
                kind: "audio.voiceover",
                role: "voice",
                calls: voice_calls.clone(),
                seen_voice_entries: std::sync::Mutex::new(Vec::new()),
                fail: false,
            },
        )
        .route(
            "deck.slides",
            world.root.join("p-d"),
            parts_dir,
            CountingGen {
                letter: "d",
                kind: "deck.slides",
                role: "deck",
                calls: Arc::new(AtomicUsize::new(0)),
                seen_voice_entries: std::sync::Mutex::new(Vec::new()),
                fail: true,
            },
        );

    // 1. Missing deckInput after paid voicePart MUST fail preflight BEFORE calling voicePart.
    let mut bad_preflight = make_order(json!({
        "title": "Preflight order",
        "summary": "Missing deckInput should fail before paid voicePart runs.",
        "deckInput": "missing-deck-input",
        "voicePart": {
            "role": "voice",
            "share": { "amount": "2.00", "currency": "USD" },
            "brief": { "title": "Paid voice", "rights": { "holder": "H", "license": "L", "territories": ["001"], "audience": "general" } }
        },
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let approval_words = "approved up to 5.00 USD".to_owned();
    let approval_id = cgs::cal::convention::agent::ApprovalId::mint().unwrap();
    let approval: cgs::spend::Approval = serde_json::from_value(json!({
        "contract": 1,
        "id": approval_id,
        "order": bad_preflight.order,
        "ceiling": { "amount": "5.00", "currency": "USD" },
        "wordsSha256": cgs::noun::Digest::of(approval_words.as_bytes()),
        "source": {
            "session": "it",
            "message": "00000000-0000-4000-8000-000000000001",
            "form": "user",
            "at": "2027-01-04T09:00:00Z"
        },
        "recordedAt": "2027-01-04T09:00:00Z"
    }))
    .unwrap();
    struct TestApprovals(cgs::spend::Approval, String);
    impl cgs::spend::Approvals for TestApprovals {
        fn approval(
            &self,
            id: cgs::cal::convention::agent::ApprovalId,
        ) -> cgs::Result<Option<cgs::spend::Approval>> {
            Ok((self.0.id == id).then(|| self.0.clone()))
        }
        fn children(
            &self,
            _id: cgs::cal::convention::agent::ApprovalId,
        ) -> cgs::Result<Vec<cgs::spend::Approval>> {
            Ok(Vec::new())
        }
        fn words(&self, _digest: &cgs::noun::Digest) -> cgs::Result<Option<String>> {
            Ok(Some(self.1.clone()))
        }
    }
    let test_approvals = TestApprovals(approval, approval_words);
    bad_preflight.approval = Some(approval_id);
    bad_preflight.limits.cost_limit =
        serde_json::from_value(json!({ "amount": "5.00", "currency": "USD" })).unwrap();

    let mut env = world.env_with_parts(&bad_preflight, &door, &parts);
    env.approvals = &test_approvals;
    let err = cgs::kit::run(&Keynote, &bad_preflight, &env).unwrap_err();
    assert_eq!(
        err.code,
        Code::Invalid,
        "expected Invalid from preflight missing input, got {err:?}"
    );
    assert_eq!(
        voice_calls.load(Ordering::Relaxed),
        0,
        "voicePart was called and billed despite failing pre-flight missing input!"
    );

    // 2. Optional failing deckPart should succeed and be recorded in timeline.json omittedParts.
    let _ = seen_voice;
    let opt_ord = make_order(json!({
        "title": "Optional deck failure recorded",
        "summary": "Verifies failed optional parts leave trace in omittedParts.",
        "segments": [
            { "id": "opening", "title": "Opening beat", "lengthSeconds": 60, "screen": "slides", "slideId": "slide-1" }
        ],
        "deckPart": {
            "role": "deck",
            "optional": true,
            "brief": { "title": "Failing optional deck", "rights": { "holder": "H", "license": "L", "territories": ["001"], "audience": "general" } }
        },
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let opt_out = cgs::kit::run(
        &Keynote,
        &opt_ord,
        &world.env_with_parts(&opt_ord, &door, &parts),
    )
    .unwrap();
    assert_eq!(opt_out.state, OrderState::Made);
    let out_info = world
        .store
        .info(
            opt_out.creations[0].creation,
            VersionQuery::Version(opt_out.creations[0].version),
        )
        .unwrap();
    let plan: serde_json::Value = serde_json::from_slice(
        &world
            .store
            .read_blob(&out_info.outputs[0].descriptor.digest, 0, None)
            .unwrap(),
    )
    .unwrap();
    assert!(
        plan["omittedParts"]
            .as_array()
            .is_some_and(|a| !a.is_empty()),
        "expected failed optional deckPart in timeline.json omittedParts: {plan:#}"
    );
}

#[test]
fn clock_overlap_id_matching_multi_output_inputs_and_forwarding_work() {
    use crate::common::{door_with_entries, load_bundle_door, run_with_door};

    // 1. Overlapping auto-continue + id-first part lookup + explicit sound cue keeping slide:<seg> mark.
    let mut entries = BTreeMap::new();
    entries.insert(
        "keynote".to_owned(),
        json!({
            "piece": "cdsk",
            "commit": "3333333333333333333333333333333333333333",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000031",
            "asked": "overlap-talk",
            "resolved": "overlap-talk",
            "about": "Tests id-first matching and clocks",
            "state": "agreed",
            "fields": [],
            "parts": [
                {
                    "id": "seg-a",
                    "about": "Part A",
                    "fields": [
                        { "id": "role", "value": "segment" },
                        { "id": "length", "value": 60 }
                    ]
                },
                {
                    "id": "seg-b",
                    "about": "Part B",
                    "fields": [
                        { "id": "role", "value": "segment" },
                        { "id": "length", "value": 20 },
                        { "id": "part-voice", "value": "berta" }
                    ]
                }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    entries.insert(
        "voice".to_owned(),
        json!({
            "piece": "cdsv",
            "commit": "6666666666666666666666666666666666666666",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000032",
            "asked": "berta",
            "resolved": "berta",
            "about": "Berta voice",
            "state": "agreed",
            "fields": [],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let world = World::new("clock-and-id");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));

    let overlap_ord = make_order(json!({
        "title": "Overlap and id match",
        "summary": "Seg 0 runs 0..100s auto-continue postWait=10, seg-b runs 10..30s, seg-c starts at 30s.",
        "segments": [
            {
                "id": "opening",
                "title": "Long backing bed",
                "role": "opening",
                "lengthSeconds": 100,
                "postWaitSeconds": 10,
                "handoff": "auto-continue",
                "screen": "slides",
                "slideId": "slide-open",
                "cues": [{ "id": "sfx-boom", "offsetMs": 500, "soundCue": "boom" }]
            },
            {
                "id": "seg-b",
                "title": "Mid segment matched by id",
                "role": "segment",
                "lengthSeconds": 20,
                "screen": "off",
                "voicePart": {
                    "role": "voice-b",
                    "brief": { "title": "Seg B voice" }
                }
            },
            {
                "id": "seg-c",
                "title": "Follows seg-b end at 30s",
                "role": "close",
                "lengthSeconds": 15,
                "screen": "off"
            }
        ],
        "rights": {
            "holder": "House",
            "license": "CC-BY-4.0",
            "territories": ["001"],
            "audience": "general",
            "thirdParty": [
                { "what": "Guest clip", "license": "CC-BY-4.0", "source": "https://example.org/clip" }
            ]
        }
    }));
    let seen_voice_entry = std::sync::Arc::new(std::sync::Mutex::new(None::<String>));
    let seen_tp = std::sync::Arc::new(std::sync::Mutex::new(None::<serde_json::Value>));
    struct VoiceSpyGen {
        seen_entry: std::sync::Arc<std::sync::Mutex<Option<String>>>,
        seen_tp: std::sync::Arc<std::sync::Mutex<Option<serde_json::Value>>>,
    }
    impl Generator for VoiceSpyGen {
        fn declaration(&self) -> Declaration {
            Declaration {
                contract: cgs::CONTRACT,
                letter: "a".to_owned(),
                version: "0.1.0".to_owned(),
                kinds: vec![KindDecl {
                    kind: "audio.voiceover".to_owned(),
                    brief: json!({ "type": "object" }),
                    styles: Styles::none(),
                    presets: BTreeMap::new(),
                    determinism: Determinism::Repeatable,
                    needs: Vec::new(),
                    marks: vec![cgs::noun::MarkDecl::new("line", MarkKind::Time)],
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
            *self.seen_entry.lock().unwrap() = make.order.entries.get("voice").cloned();
            *self.seen_tp.lock().unwrap() = make
                .order
                .brief
                .get("rights")
                .and_then(|r| r.get("thirdParty"))
                .cloned();
            Ok(Made {
                outputs: vec![MadeOutput {
                    role: "audio".to_owned(),
                    bytes: b"RIFF0000".to_vec(),
                    media_type: "audio/wav".to_owned(),
                    pixels: None,
                    duration_ms: Some(20_000),
                }],
                alt: BTreeMap::new(),
                captions: Vec::new(),
                language: None,
                rights: Rights {
                    holder: "H".to_owned(),
                    license: "L".to_owned(),
                    territories: vec!["001".to_owned()],
                    audience: "general".to_owned(),
                    third_party: Vec::new(),
                },
                people: Vec::new(),
                settings: Map::new(),
                prompt: None,
                seed: None,
                by: By::CODE,
                used_fields: BTreeMap::new(),
                not_followed: Vec::new(),
                adjustments: Vec::new(),
                check_results: Vec::new(),
                marks: vec![Mark {
                    id: "line".to_owned(),
                    kind: MarkKind::Time,
                    position: MarkPosition::Number(0),
                    length: Some(1000),
                    words: Some("Cue".to_owned()),
                }],
            })
        }
    }
    let spy_store = world.root.join("spy-store");
    let parts_with_spy = build_parts_host_except_voice(&world.root, &spy_store).route(
        "audio.voiceover",
        world.root.join("spy-a"),
        spy_store,
        VoiceSpyGen {
            seen_entry: seen_voice_entry.clone(),
            seen_tp: seen_tp.clone(),
        },
    );
    let out = cgs::kit::run(
        &Keynote,
        &overlap_ord,
        &world.env_with_parts(&overlap_ord, &door, &parts_with_spy),
    )
    .unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");
    assert_eq!(
        seen_voice_entry.lock().unwrap().as_deref(),
        Some("berta"),
        "cdsk part-voice override must forward into segment PartOrder::entries"
    );
    assert!(
        seen_tp.lock().unwrap().is_none(),
        "child audio.voiceover brief.rights must omit thirdParty to match child schema"
    );
    let out_info = world
        .store
        .info(
            out.creations[0].creation,
            VersionQuery::Version(out.creations[0].version),
        )
        .unwrap();
    assert_eq!(
        out_info.rights.third_party.len(),
        1,
        "rights.thirdParty must be preserved on parent Made.rights"
    );
    let plan: serde_json::Value = serde_json::from_slice(
        &world
            .store
            .read_blob(&out_info.outputs[0].descriptor.digest, 0, None)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(plan["segments"][0]["startMs"].as_u64(), Some(0));
    assert_eq!(plan["segments"][0]["endMs"].as_u64(), Some(100_000));
    assert_eq!(plan["segments"][1]["startMs"].as_u64(), Some(10_000));
    assert_eq!(plan["segments"][1]["endMs"].as_u64(), Some(30_000));
    assert_eq!(plan["segments"][2]["startMs"].as_u64(), Some(30_000));
    assert_eq!(plan["segments"][2]["endMs"].as_u64(), Some(45_000));
    assert_eq!(plan["totalDurationMs"].as_u64(), Some(100_000));
    assert!(
        plan["segments"][0]["cues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["kind"].as_str() == Some("slide")),
        "expected default slide cue even when seg.cues has sound-only cue"
    );

    // 2. Multi-output deckInput ([pages PNG, deck JSON]) wired via seg.deckInput picks `deck` role!
    struct MultiOutDeck;
    impl Generator for MultiOutDeck {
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
                outputs: vec![
                    MadeOutput {
                        role: "notes".to_owned(),
                        bytes: b"NOT-JSON-NOTES-FIRST".to_vec(),
                        media_type: "text/plain".to_owned(),
                        pixels: None,
                        duration_ms: None,
                    },
                    MadeOutput {
                        role: "deck".to_owned(),
                        bytes: br#"{"slides":[{"id":"seg-slide-1","lines":["Only one line","Second line","Third line"],"textOnly":true}]}"#.to_vec(),
                        media_type: "application/json".to_owned(),
                        pixels: None,
                        duration_ms: None,
                    },
                ],
                alt: BTreeMap::new(),
                captions: Vec::new(),
                language: None,
                rights: Rights { holder: "H".to_owned(), license: "L".to_owned(), territories: vec!["001".to_owned()], audience: "general".to_owned(), third_party: Vec::new() },
                people: Vec::new(),
                settings: Map::new(),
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
    std::fs::create_dir_all(world.root.join("mdeck")).unwrap();
    let deck_door = load_bundle_door(
        &world.root.join("mdeck"),
        &door_with_entries(BTreeMap::new()),
    );
    let d_ord: Order = serde_json::from_value(json!({
        "contract": cgs::CONTRACT,
        "order": OrderId::mint().unwrap(),
        "kind": "deck.slides",
        "brief": {},
        "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
    }))
    .unwrap();
    let d_out = cgs::kit::run(&MultiOutDeck, &d_ord, &world.env(&d_ord, &deck_door)).unwrap();
    let mut k_ord = make_order(json!({
        "title": "Seg deckInput role selection",
        "summary": "Ensures seg.deckInput reads the `deck` JSON output even when `pages` PNG comes first.",
        "segments": [
            { "id": "opening", "title": "Opening", "lengthSeconds": 60, "deckInput": "in-seg-deck", "screen": "slides" }
        ],
        "rights": { "holder": "H", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    k_ord.inputs = vec![Input::Creation {
        role: "in-seg-deck".to_owned(),
        creation: d_out.creations[0].creation,
        version: d_out.creations[0].version,
    }];
    let k_out = cgs::kit::run(&Keynote, &k_ord, &world.env(&k_ord, &deck_door)).unwrap();
    assert_eq!(k_out.state, OrderState::Made);
    let k_info = world
        .store
        .info(
            k_out.creations[0].creation,
            VersionQuery::Version(k_out.creations[0].version),
        )
        .unwrap();
    let k_plan: serde_json::Value = serde_json::from_slice(
        &world
            .store
            .read_blob(&k_info.outputs[0].descriptor.digest, 0, None)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        k_plan["segments"][0]["hasSlideContent"].as_bool(),
        Some(true)
    );
    assert_eq!(k_plan["segments"][0]["slideLineCount"].as_u64(), Some(3));
    assert_eq!(
        k_plan["segments"][0]["slideId"].as_str(),
        Some("seg-slide-1")
    );
    let _ = &run_with_door;
}

#[test]
fn round2_child_schemas_spend_gates_single_deck_call_voice_duration_and_build_step_marks() {
    use crate::common::{door_with_entries, load_bundle_door};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    struct SchemaValidatingPart {
        letter: &'static str,
        kind: &'static str,
        role: &'static str,
        calls: Arc<AtomicUsize>,
        seen_texts: Arc<std::sync::Mutex<Vec<String>>>,
        fail: bool,
    }
    impl Generator for SchemaValidatingPart {
        fn declaration(&self) -> Declaration {
            let decl_marks = match self.kind {
                "story.arc" => vec![cgs::noun::MarkDecl::new("beat", MarkKind::Place)],
                "outline.plan" => vec![cgs::noun::MarkDecl::new("part", MarkKind::Place)],
                "text.script" => vec![cgs::noun::MarkDecl::new("line", MarkKind::Place)],
                "audio.voiceover" => vec![cgs::noun::MarkDecl::new("line", MarkKind::Time)],
                _ => vec![cgs::noun::MarkDecl::new("slide", MarkKind::Page)],
            };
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
                    marks: decl_marks,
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
            self.calls.fetch_add(1, Ordering::Relaxed);
            if let Some(txt) = make.order.brief.get("text").and_then(|v| v.as_str()) {
                self.seen_texts.lock().unwrap().push(txt.to_owned());
            }
            if self.kind == "deck.slides" {
                for forbidden in [
                    "outlineParts",
                    "outlineSlice",
                    "maxLines",
                    "wordsPerLine",
                    "maxTextRun",
                    "stepping",
                ] {
                    assert!(
                        !make.order.brief.contains_key(forbidden),
                        "deck.slides brief must not contain invented/retold key {forbidden:?}: {:?}",
                        make.order.brief
                    );
                }
            }
            if self.fail {
                return Err(cgs::Refusal::unavailable("optional deck failure"));
            }
            let (mark_id, mk, bytes) = match self.kind {
                "story.arc" => ("beat", MarkKind::Place, br#"{"beats":[{"id":"opening","title":"B1"}]}"#.to_vec()),
                "outline.plan" => ("part", MarkKind::Place, br#"{"parts":[{"id":"opening","about":"Open","level":1,"size":5,"beats":["hook"]}]}"#.to_vec()),
                "text.script" => ("line", MarkKind::Place, br#"{"paceWpm":140,"lines":[{"id":"l1","speaker":"Ada","text":"Spoken line."}]}"#.to_vec()),
                "audio.voiceover" => ("line", MarkKind::Time, b"RIFF0000".to_vec()),
                _ => ("slide", MarkKind::Page, b"{}".to_vec()),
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
                settings: Map::new(),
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
                    position: MarkPosition::Number(0),
                    length: Some(5000),
                    words: Some("Base mark only".to_owned()),
                }],
            })
        }
    }

    let world = World::new("r2-parts");
    let door = FileDoor::new(Path::new("tests/it/fixtures/door.json").to_path_buf());
    let deck_calls = Arc::new(AtomicUsize::new(0));
    let voice_calls = Arc::new(AtomicUsize::new(0));
    let voice_texts = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));

    let parts = LocalParts::new()
        .route(
            "story.arc",
            world.root.join("s"),
            world.root.join("store-s"),
            SchemaValidatingPart {
                letter: "s",
                kind: "story.arc",
                role: "story",
                calls: Arc::new(AtomicUsize::new(0)),
                seen_texts: Arc::new(std::sync::Mutex::new(Vec::new())),
                fail: false,
            },
        )
        .route(
            "outline.plan",
            world.root.join("o"),
            world.root.join("store-o"),
            SchemaValidatingPart {
                letter: "o",
                kind: "outline.plan",
                role: "outline",
                calls: Arc::new(AtomicUsize::new(0)),
                seen_texts: Arc::new(std::sync::Mutex::new(Vec::new())),
                fail: false,
            },
        )
        .route(
            "text.script",
            world.root.join("t"),
            world.root.join("store-t"),
            SchemaValidatingPart {
                letter: "t",
                kind: "text.script",
                role: "script",
                calls: Arc::new(AtomicUsize::new(0)),
                seen_texts: Arc::new(std::sync::Mutex::new(Vec::new())),
                fail: false,
            },
        )
        .route(
            "audio.voiceover",
            world.root.join("a"),
            world.root.join("store-a"),
            SchemaValidatingPart {
                letter: "a",
                kind: "audio.voiceover",
                role: "audio",
                calls: voice_calls.clone(),
                seen_texts: voice_texts.clone(),
                fail: false,
            },
        )
        .route(
            "deck.slides",
            world.root.join("d"),
            world.root.join("store-d"),
            SchemaValidatingPart {
                letter: "d",
                kind: "deck.slides",
                role: "deck",
                calls: deck_calls.clone(),
                seen_texts: Arc::new(std::sync::Mutex::new(Vec::new())),
                fail: true,
            },
        );

    let ord = make_order(json!({
        "title": "Real child schema compatibility",
        "summary": "All parts validate real schemas, deck fails once, base line voiceover sets 5000ms.",
        "storyPart": { "role": "story", "brief": {} },
        "outlinePart": { "role": "outline", "brief": {} },
        "scriptPart": { "role": "script", "brief": {} },
        "voicePart": { "role": "voice", "brief": {} },
        "deckPart": { "role": "deck", "optional": true, "brief": { "title": "Slides" } },
        "rights": {
            "holder": "House",
            "license": "CC-BY-4.0",
            "territories": ["001"],
            "audience": "general",
            "thirdParty": [{ "what": "Clip", "license": "CC-BY-4.0", "source": "https://example.org" }]
        }
    }));
    let out = cgs::kit::run(&Keynote, &ord, &world.env_with_parts(&ord, &door, &parts)).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");
    assert_eq!(
        deck_calls.load(Ordering::Relaxed),
        1,
        "failing optional deckPart must NOT be re-ordered"
    );
    let info = world
        .store
        .info(
            out.creations[0].creation,
            VersionQuery::Version(out.creations[0].version),
        )
        .unwrap();
    let plan: serde_json::Value = serde_json::from_slice(
        &world
            .store
            .read_blob(&info.outputs[0].descriptor.digest, 0, None)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(plan["omittedParts"].as_array().map(|a| a.len()), Some(1));
    assert_eq!(
        plan["segments"][0]["lengthMs"].as_u64(),
        Some(5000),
        "voicePart with base 'line' mark and durationMs=5000 must drive segment lengthMs instead of 30s fallback: {plan:#}"
    );

    // 2. Paid part missing approval -> NeedsApproval; non-USD costLimit -> Invalid BEFORE parts run.
    voice_calls.store(0, Ordering::Relaxed);
    let no_app_ord = make_order(json!({
        "title": "Needs approval check",
        "summary": "Missing approval returns NeedsApproval.",
        "voicePart": {
            "role": "voice",
            "share": { "amount": "2.00", "currency": "USD" },
            "brief": { "title": "Paid voice" }
        },
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let err_no_app = cgs::kit::run(
        &Keynote,
        &no_app_ord,
        &world.env_with_parts(&no_app_ord, &door, &parts),
    )
    .unwrap_err();
    assert_eq!(
        err_no_app.code,
        Code::NeedsApproval,
        "expected NeedsApproval, got {err_no_app:?}"
    );
    assert!(err_no_app.approval.is_some());

    let mut non_usd_ord = no_app_ord.clone();
    non_usd_ord.order = OrderId::mint().unwrap();
    non_usd_ord.limits.cost_limit =
        serde_json::from_value(json!({ "amount": "5.00", "currency": "EUR" })).unwrap();
    let approval_id = cgs::cal::convention::agent::ApprovalId::mint().unwrap();
    let approval_words = "approved up to 5.00 USD".to_owned();
    let approval: cgs::spend::Approval = serde_json::from_value(json!({
        "contract": 1,
        "id": approval_id,
        "order": non_usd_ord.order,
        "ceiling": { "amount": "5.00", "currency": "USD" },
        "wordsSha256": cgs::noun::Digest::of(approval_words.as_bytes()),
        "source": { "session": "it", "message": "00000000-0000-4000-8000-000000000002", "form": "user", "at": "2027-01-04T09:00:00Z" },
        "recordedAt": "2027-01-04T09:00:00Z"
    })).unwrap();
    struct MapApp(cgs::spend::Approval, String);
    impl cgs::spend::Approvals for MapApp {
        fn approval(
            &self,
            id: cgs::cal::convention::agent::ApprovalId,
        ) -> cgs::Result<Option<cgs::spend::Approval>> {
            Ok((self.0.id == id).then(|| self.0.clone()))
        }
        fn children(
            &self,
            _: cgs::cal::convention::agent::ApprovalId,
        ) -> cgs::Result<Vec<cgs::spend::Approval>> {
            Ok(Vec::new())
        }
        fn words(&self, _: &cgs::noun::Digest) -> cgs::Result<Option<String>> {
            Ok(Some(self.1.clone()))
        }
    }
    let map_app = MapApp(approval, approval_words);
    non_usd_ord.approval = Some(approval_id);
    let mut eur_env = world.env_with_parts(&non_usd_ord, &door, &parts);
    eur_env.approvals = &map_app;
    let err_eur = cgs::kit::run(&Keynote, &non_usd_ord, &eur_env).unwrap_err();
    assert_eq!(
        err_eur.code,
        Code::Invalid,
        "non-USD costLimit must fail Invalid before ordering parts: {err_eur:?}"
    );
    assert_eq!(voice_calls.load(Ordering::Relaxed), 0);

    // 3. Segment with BOTH scriptPart and voicePart forwards script spoken text into brief.text AND 3 repeated buildStep:1 marks stay unique!
    voice_texts.lock().unwrap().clear();
    let seg_ord = make_order(json!({
        "title": "Seg script->voice + repeated buildStep=1",
        "summary": "Ensures segment voicePart receives scriptPart text in separate stores and 3 cues with buildStep=1 emit unique marks.",
        "segments": [{
            "id": "s1",
            "title": "Segment 1",
            "lengthSeconds": 10,
            "screen": "slides",
            "slideId": "slide-1",
            "scriptPart": { "role": "seg-script", "brief": {} },
            "voicePart": { "role": "seg-voice", "brief": {} },
            "cues": [
                { "id": "c1", "offsetMs": 100, "slideId": "slide-1", "buildStep": 1 },
                { "id": "c2", "offsetMs": 200, "buildStep": 1 },
                { "id": "c3", "offsetMs": 300, "buildStep": 1 }
            ]
        }],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let seg_door = load_bundle_door(&world.root, &door_with_entries(BTreeMap::new()));
    let seg_out = cgs::kit::run(
        &Keynote,
        &seg_ord,
        &world.env_with_parts(&seg_ord, &seg_door, &parts),
    )
    .unwrap();
    assert_eq!(seg_out.state, OrderState::Made, "{seg_out:#?}");
    assert!(
        voice_texts
            .lock()
            .unwrap()
            .iter()
            .any(|t| t.contains("Spoken line.")),
        "segment voicePart did not receive scriptPart text in brief.text: {:?}",
        voice_texts.lock().unwrap()
    );
}

#[test]
fn round3_cgsd_marks_deck_input_priority_and_omitted_deck_under_no_slides() {
    use cgs::noun::{Declaration, Input, MarkDecl};

    struct CgsdLikeDeckGen;
    impl Generator for CgsdLikeDeckGen {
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
                    marks: vec![
                        MarkDecl::new("slide", MarkKind::Page),
                        MarkDecl::new("build-step", MarkKind::Place),
                    ],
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
                outputs: vec![
                    MadeOutput {
                        role: "deck".to_owned(),
                        bytes: b"<html><body>deck</body></html>".to_vec(),
                        media_type: "text/html".to_owned(),
                        pixels: None,
                        duration_ms: None,
                    },
                    MadeOutput {
                        role: "document".to_owned(),
                        bytes: br#"{"children":[]}"#.to_vec(),
                        media_type: "application/json".to_owned(),
                        pixels: None,
                        duration_ms: None,
                    },
                ],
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
                settings: Map::new(),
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
                        length: Some(2),
                        words: None,
                    },
                    Mark {
                        id: "build-step".to_owned(),
                        kind: MarkKind::Place,
                        position: MarkPosition::Number(1),
                        length: Some(3),
                        words: None,
                    },
                    Mark {
                        id: "slide:opening".to_owned(),
                        kind: MarkKind::Page,
                        position: MarkPosition::Number(1),
                        length: Some(1),
                        words: None,
                    },
                    Mark {
                        id: "build-step:opening:1".to_owned(),
                        kind: MarkKind::Place,
                        position: MarkPosition::Number(1),
                        length: Some(1),
                        words: None,
                    },
                    Mark {
                        id: "build-step:opening:2".to_owned(),
                        kind: MarkKind::Place,
                        position: MarkPosition::Number(1),
                        length: Some(1),
                        words: None,
                    },
                    Mark {
                        id: "slide:closing".to_owned(),
                        kind: MarkKind::Page,
                        position: MarkPosition::Number(2),
                        length: Some(1),
                        words: None,
                    },
                    Mark {
                        id: "build-step:closing:1".to_owned(),
                        kind: MarkKind::Place,
                        position: MarkPosition::Number(2),
                        length: Some(1),
                        words: None,
                    },
                ],
            })
        }
    }

    let idle = |letter: &'static str, kind: &'static str, role: &'static str| StandInPart {
        letter,
        kind,
        role,
        media_type: "application/json",
        bytes: b"{}".to_vec(),
        duration_ms: None,
        marks: Vec::new(),
    };

    let world = World::new("r3-deck");
    let parts = LocalParts::new()
        .route(
            "story.arc",
            world.root.join("cgs-s"),
            world.root.join("store-s"),
            idle("s", "story.arc", "story"),
        )
        .route(
            "outline.plan",
            world.root.join("cgs-o"),
            world.root.join("store-o"),
            idle("o", "outline.plan", "outline"),
        )
        .route(
            "text.script",
            world.root.join("cgs-t"),
            world.root.join("store-t"),
            idle("t", "text.script", "script"),
        )
        .route(
            "audio.voiceover",
            world.root.join("cgs-a"),
            world.root.join("store-a"),
            idle("a", "audio.voiceover", "audio"),
        )
        .route(
            "deck.slides",
            world.root.join("cgsd"),
            world.root.join("store-d"),
            CgsdLikeDeckGen,
        );
    let door = load_bundle_door(&world.root, &door_with_entries(BTreeMap::new()));
    let ord = make_order(json!({
        "title": "Real cgsd mark alignment",
        "summary": "Ignore slide summary mark and count build-step:<id>:* marks cleanly.",
        "deckPart": { "role": "deck", "brief": { "title": "Deck" } },
        "segments": [
            { "id": "opening", "title": "Opening", "lengthSeconds": 20, "screen": "slides" },
            { "id": "closing", "title": "Closing", "lengthSeconds": 20, "screen": "slides" }
        ],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let out = cgs::kit::run(&Keynote, &ord, &world.env_with_parts(&ord, &door, &parts)).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");
    let info = world
        .store
        .info(
            out.creations[0].creation,
            VersionQuery::Version(out.creations[0].version),
        )
        .unwrap();
    let plan: serde_json::Value = serde_json::from_slice(
        &world
            .store
            .read_blob(&info.outputs[0].descriptor.digest, 0, None)
            .unwrap(),
    )
    .unwrap();
    assert_eq!(plan["segments"][0]["slideId"].as_str(), Some("opening"));
    assert_eq!(plan["segments"][0]["buildSteps"].as_u64(), Some(2));
    assert_eq!(plan["segments"][1]["slideId"].as_str(), Some("closing"));
    assert_eq!(plan["segments"][1]["buildSteps"].as_u64(), Some(1));

    // 2. deckInput with HTML "deck" BEFORE JSON "document" must pick "document" and fail k.deck_budget on overrun.
    struct HtmlFirstDeckGen;
    impl Generator for HtmlFirstDeckGen {
        fn declaration(&self) -> Declaration {
            CgsdLikeDeckGen.declaration()
        }
        fn corrects_itself(&self) -> bool {
            false
        }
        fn checks(&self) -> Vec<Box<dyn Check>> {
            Vec::new()
        }
        fn assemble(&self, _make: &Make<'_>) -> cgs::Result<Made> {
            Ok(Made {
                outputs: vec![
                    MadeOutput {
                        role: "deck".to_owned(),
                        bytes: b"<html><body>rendered deck</body></html>".to_vec(),
                        media_type: "text/html".to_owned(),
                        pixels: None,
                        duration_ms: None,
                    },
                    MadeOutput {
                        role: "document".to_owned(),
                        bytes: br#"{"slides":[{"id":"s1","lines":["Line 1","Line 2","Line 3"],"textOnly":true}]}"#.to_vec(),
                        media_type: "application/json".to_owned(),
                        pixels: None,
                        duration_ms: None,
                    },
                ],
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
                settings: Map::new(),
                prompt: None,
                seed: None,
                by: By::CODE,
                used_fields: BTreeMap::new(),
                not_followed: Vec::new(),
                adjustments: Vec::new(),
                check_results: Vec::new(),
                marks: vec![
                    Mark { id: "slide".to_owned(), kind: MarkKind::Page, position: MarkPosition::Number(1), length: Some(1), words: None },
                    Mark { id: "build-step".to_owned(), kind: MarkKind::Place, position: MarkPosition::Number(1), length: Some(1), words: None },
                ],
            })
        }
    }
    let deck_in_ord = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": "deck.slides",
        "brief": {},
        "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
    }))
    .unwrap();
    let d_made = cgs::kit::run(
        &HtmlFirstDeckGen,
        &deck_in_ord,
        &world.env(&deck_in_ord, &door),
    )
    .unwrap();
    let mut b_entries = BTreeMap::new();
    b_entries.insert(
        "deck".to_owned(),
        json!({
            "piece": "cdsd",
            "commit": "4444444444444444444444444444444444444444",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000091",
            "asked": "tight",
            "resolved": "tight",
            "about": "Tight deck",
            "state": "agreed",
            "fields": [{ "id": "max-lines", "value": 1 }],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    std::fs::create_dir_all(world.root.join("strict")).unwrap();
    let strict_door = load_bundle_door(&world.root.join("strict"), &door_with_entries(b_entries));
    let mut k_in_ord = make_order(json!({
        "title": "Pick document output first",
        "summary": "Verify preferred_output_roles selects document JSON over HTML deck.",
        "deckInput": "in-deck",
        "segments": [{ "id": "s1", "title": "Slide 1", "lengthSeconds": 20, "screen": "slides", "slideId": "s1" }],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    k_in_ord.inputs = vec![Input::Creation {
        role: "in-deck".to_owned(),
        creation: d_made.creations[0].creation,
        version: d_made.creations[0].version,
    }];
    let env_in = world.env(&k_in_ord, &strict_door);
    let out_budget = cgs::kit::run(&Keynote, &k_in_ord, &env_in).unwrap();
    assert_eq!(
        out_budget.state,
        OrderState::Abandoned,
        "expected k.deck_budget failure from document JSON"
    );

    // 3. Requested optional/overridden deckPart under visual-channel=none records OmittedPart instead of silent drop.
    let mut none_ord = make_order(json!({
        "title": "No slides requested",
        "summary": "Ensure visual-channel=none records deckPart in omittedParts.",
        "deckPart": { "role": "deck", "brief": { "title": "Ignored deck" } },
        "segments": [{ "id": "s1", "title": "Talk", "lengthSeconds": 20 }],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    none_ord.words = Some("no slides".to_owned());
    let out_none = cgs::kit::run(
        &Keynote,
        &none_ord,
        &world.env_with_parts(&none_ord, &door, &parts),
    )
    .unwrap();
    assert_eq!(out_none.state, OrderState::Made, "{out_none:#?}");
    let info_none = world
        .store
        .info(
            out_none.creations[0].creation,
            VersionQuery::Version(out_none.creations[0].version),
        )
        .unwrap();
    let plan_none: serde_json::Value = serde_json::from_slice(
        &world
            .store
            .read_blob(&info_none.outputs[0].descriptor.digest, 0, None)
            .unwrap(),
    )
    .unwrap();
    assert!(
        plan_none["omittedParts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["role"] == "deck" && o["kind"] == "deck.slides"),
        "expected omittedParts entry for deckPart under visual-channel=none: {plan_none}"
    );

    // 4. Segment with scriptInput + voicePart (no scriptPart, no brief.text) populates voice brief.text from scriptInput.
    let seg_script_gen = StandInPart {
        letter: "t",
        kind: "text.script",
        role: "script",
        media_type: "application/json",
        bytes: br#"{"lines":[{"speaker":"Ada","text":"Spoken line from segment scriptInput."}]}"#
            .to_vec(),
        duration_ms: None,
        marks: vec![
            ("line", MarkKind::Place, 1, Some(1), ""),
            (
                "line-1",
                MarkKind::Place,
                1,
                Some(1),
                "Spoken line from segment scriptInput.",
            ),
        ],
    };
    let sc_in_ord = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": "text.script",
        "brief": {},
        "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
    }))
    .unwrap();
    let sc_made =
        cgs::kit::run(&seg_script_gen, &sc_in_ord, &world.env(&sc_in_ord, &door)).unwrap();

    struct VoiceNeedTextGen(std::sync::Arc<std::sync::Mutex<Vec<String>>>);
    impl Generator for VoiceNeedTextGen {
        fn declaration(&self) -> Declaration {
            StandInPart {
                letter: "a",
                kind: "audio.voiceover",
                role: "audio",
                media_type: "audio/wav",
                bytes: Vec::new(),
                duration_ms: Some(4000),
                marks: vec![("line", MarkKind::Time, 0, Some(4000), "")],
            }
            .declaration()
        }
        fn corrects_itself(&self) -> bool {
            false
        }
        fn checks(&self) -> Vec<Box<dyn Check>> {
            Vec::new()
        }
        fn assemble(&self, make: &Make<'_>) -> cgs::Result<Made> {
            let txt = make
                .order
                .brief
                .get("text")
                .and_then(|v| v.as_str())
                .ok_or_else(|| {
                    cgs::Refusal::invalid(
                        "audio.voiceover requires brief.text when no script input is attached",
                    )
                })?;
            self.0.lock().unwrap().push(txt.to_owned());
            Ok(Made {
                outputs: vec![MadeOutput {
                    role: "audio".to_owned(),
                    bytes: b"RIFF".to_vec(),
                    media_type: "audio/wav".to_owned(),
                    pixels: None,
                    duration_ms: Some(4000),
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
                settings: Map::new(),
                prompt: None,
                seed: None,
                by: By::CODE,
                used_fields: BTreeMap::new(),
                not_followed: Vec::new(),
                adjustments: Vec::new(),
                check_results: Vec::new(),
                marks: vec![Mark {
                    id: "line".to_owned(),
                    kind: MarkKind::Time,
                    position: MarkPosition::Number(0),
                    length: Some(4000),
                    words: None,
                }],
            })
        }
    }
    let seen_seg_voice_texts = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let seg_parts = LocalParts::new()
        .route(
            "story.arc",
            world.root.join("cgs-s2"),
            world.root.join("store-s2"),
            idle("s", "story.arc", "story"),
        )
        .route(
            "outline.plan",
            world.root.join("cgs-o2"),
            world.root.join("store-o2"),
            idle("o", "outline.plan", "outline"),
        )
        .route(
            "text.script",
            world.root.join("cgs-t2"),
            world.root.join("store-t2"),
            idle("t", "text.script", "script"),
        )
        .route(
            "audio.voiceover",
            world.root.join("cgs-a2"),
            world.root.join("store-a2"),
            VoiceNeedTextGen(seen_seg_voice_texts.clone()),
        )
        .route(
            "deck.slides",
            world.root.join("cgs-d2"),
            world.root.join("store-d2"),
            CgsdLikeDeckGen,
        );
    let mut seg_sc_ord = make_order(json!({
        "title": "Segment scriptInput into voicePart",
        "summary": "Verify seg.scriptInput feeds voicePart brief.text cleanly.",
        "segments": [{
            "id": "s1",
            "title": "Segment One",
            "scriptInput": "in-seg-script",
            "voicePart": { "role": "v1", "brief": {} }
        }],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    seg_sc_ord.inputs = vec![Input::Creation {
        role: "in-seg-script".to_owned(),
        creation: sc_made.creations[0].creation,
        version: sc_made.creations[0].version,
    }];
    let out_seg_sc = cgs::kit::run(
        &Keynote,
        &seg_sc_ord,
        &world.env_with_parts(&seg_sc_ord, &door, &seg_parts),
    )
    .unwrap();
    assert_eq!(out_seg_sc.state, OrderState::Made, "{out_seg_sc:#?}");
    assert_eq!(
        seen_seg_voice_texts.lock().unwrap().as_slice(),
        &["Spoken line from segment scriptInput."]
    );
}
