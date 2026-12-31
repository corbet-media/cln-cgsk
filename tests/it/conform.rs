use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use cgs::CONTRACT;
use cgs::middle::conform::{GeneratorRun, conform_generator};
use cgs::noun::{Declaration, Determinism, KindDecl, Styles};
use serde_json::{Value, json};

use crate::common::temp_dir;

struct Cleanup(std::path::PathBuf);
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn conform_generator_passes_ordinary_orders() {
    let bin = env!("CARGO_BIN_EXE_cgsk");
    let _own_bin = env!("CARGO_BIN_EXE_cgsk-own");
    let orders_dir = Path::new("orders");
    let door_path = Path::new("tests/it/fixtures/door.json");

    let count = std::fs::read_dir(orders_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .count();
    assert!(
        (8..=12).contains(&count),
        "expected 8..=12 orders in orders/, found {count}"
    );

    let work = Cleanup(temp_dir("conform-routes"));
    let needed = [
        "story.arc",
        "outline.plan",
        "text.script",
        "audio.voiceover",
        "deck.slides",
    ];
    let dummy_part = work.0.join("dummy-part");
    let decl = serde_json::to_string(&Declaration {
        contract: CONTRACT,
        letter: "t".to_owned(),
        version: "0.1.0".to_owned(),
        kinds: needed
            .iter()
            .map(|k| KindDecl {
                kind: (*k).to_owned(),
                brief: json!({ "type": "object" }),
                styles: Styles::none(),
                presets: BTreeMap::new(),
                determinism: Determinism::Repeatable,
                needs: Vec::new(),
                marks: Vec::new(),
                rough: true,
            })
            .collect(),
        checks: Vec::new(),
    })
    .unwrap();
    std::fs::write(
        &dummy_part,
        format!(
            "#!/bin/sh\ncase \"$1\" in\n  declaration) printf '%s\\n' '{}' ;;\n  *) exit 1 ;;\nesac\n",
            decl.replace('\'', "'\\''")
        ),
    )
    .unwrap();
    std::fs::set_permissions(&dummy_part, std::fs::Permissions::from_mode(0o755)).unwrap();

    let routes_path = work.0.join("routes.json");
    let route_entries: Vec<Value> = needed
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let st = work.0.join(format!("part-store-{i}"));
            std::fs::create_dir_all(&st).unwrap();
            json!({"kind": k, "program": dummy_part, "store": st})
        })
        .collect();
    std::fs::write(&routes_path, serde_json::to_vec(&route_entries).unwrap()).unwrap();

    let findings = conform_generator(&GeneratorRun {
        program: Path::new(bin),
        orders: orders_dir,
        door: door_path,
        pieces: None,
        clients: None,
        campaigns: None,
        routes: Some(&routes_path),
        cai: None,
        tools: Some(Path::new("tools")),
    })
    .unwrap();
    assert!(
        findings.is_empty(),
        "cgs conform --generator findings: {findings:#?}"
    );

    let out = Command::new(bin)
        .args([
            "conform",
            "--generator",
            bin,
            "--door",
            door_path.to_str().unwrap(),
            "--routes",
            routes_path.to_str().unwrap(),
            "--tools",
            "tools",
            orders_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "cgsk conform failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn kitchen_invented_second_tool_and_cgsk_own_binary_work() {
    use cgs::kit::{Check, Generator, Made, Make};
    use cgs::noun::{Declaration, PickBy};
    use cgs::operation;
    use cgs::store::{OrderState, Store as _, VersionQuery};
    use cgs::tools::{LocalTools, ToolBuilt, ToolCatalog, ToolFacts};
    use cgsk::generator::{Keynote, TOOL_OWN_TOML, TOOLS_DEFAULT_TOML};
    use cgsk::render::{ToolRenderPlan, encode_timeline};

    let catalog = Keynote
        .tools()
        .unwrap()
        .expect("Keynote::tools() must return ToolCatalog declared under tools/");
    assert!(
        catalog.tools.contains_key("own"),
        "tools/default.toml + tools/own/tool.toml must register `own`"
    );

    // 1. Verify the compiled `cgsk-own` binary answers `facts` and `build`, and refuses symlinks/bad args.
    let own_bin = env!("CARGO_BIN_EXE_cgsk-own");
    let facts_out = Command::new(own_bin).arg("facts").output().unwrap();
    assert!(
        facts_out.status.success(),
        "cgsk-own facts failed: {}",
        String::from_utf8_lossy(&facts_out.stderr)
    );
    let facts_json: Value = serde_json::from_slice(&facts_out.stdout).unwrap();
    assert_eq!(facts_json["name"], "own");

    {
        let cli_dir = temp_dir("cgsk-own-cli");
        let real_sub = cli_dir.join("real");
        let out_dir = cli_dir.join("out");
        std::fs::create_dir_all(&real_sub).unwrap();
        let door = crate::common::load_bundle_door(
            &cli_dir,
            &crate::common::door_with_entries(BTreeMap::new()),
        );
        let brief = json!({
            "title": "CLI check",
            "summary": "Verify cgsk-own build directly.",
            "segments": [{ "id": "s1", "title": "Intro", "lengthSeconds": 30 }],
            "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
        });
        let w = crate::common::World::new("cli-plan");
        let ord = crate::common::make_order(brief.clone());
        let run_out = cgs::kit::run(&Keynote, &ord, &w.env(&ord, &door)).unwrap();
        assert_eq!(run_out.state, OrderState::Made, "{run_out:#?}");
        let chain = w
            .store
            .chain_of(run_out.creations[0].creation, run_out.creations[0].version)
            .unwrap()
            .unwrap();
        let plan_val = chain
            .step
            .iter()
            .find_map(|s| match s {
                cgs::chain::Step::Make { settings, .. } => settings.get("timelinePlan").cloned(),
                _ => None,
            })
            .unwrap();
        let plan: cgsk::plan::TimelinePlan = serde_json::from_value(plan_val).unwrap();
        let valid_plan = ToolRenderPlan {
            contract: cgs::CONTRACT,
            plan,
            marks: vec![],
        };
        let plan_path = real_sub.join("plan.json");
        std::fs::write(&plan_path, serde_json::to_vec(&valid_plan).unwrap()).unwrap();

        let build_ok = Command::new(own_bin)
            .args([
                "build",
                "--plan",
                plan_path.to_str().unwrap(),
                "--out",
                out_dir.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            build_ok.status.success(),
            "cgsk-own build failed: {}",
            String::from_utf8_lossy(&build_ok.stderr)
        );
        assert!(out_dir.join("timeline.json").is_file());
        assert!(out_dir.join("result.json").is_file());

        // A link further up belongs to whoever runs the tool (a linked TMPDIR): the build is made.
        let link_plan_dir = cli_dir.join("link-plan-dir");
        std::os::unix::fs::symlink(&real_sub, &link_plan_dir).unwrap();
        let through = Command::new(own_bin)
            .args([
                "build",
                "--plan",
                link_plan_dir.join("plan.json").to_str().unwrap(),
                "--out",
                link_plan_dir.join("out2").to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            through.status.success(),
            "cgsk-own build through a linked folder failed: {}",
            String::from_utf8_lossy(&through.stderr)
        );

        let link_plan = cli_dir.join("link-plan.json");
        std::os::unix::fs::symlink(&plan_path, &link_plan).unwrap();
        let sym_plan = Command::new(own_bin)
            .args([
                "build",
                "--plan",
                link_plan.to_str().unwrap(),
                "--out",
                cli_dir.join("out4").to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            !sym_plan.status.success(),
            "cgsk-own must refuse symlinked --plan"
        );
        let sym_plan_refusal: cgs::Refusal = serde_json::from_slice(&sym_plan.stderr)
            .expect("valid refusal json for symlinked --plan");
        assert_eq!(sym_plan_refusal.code, cgs::Code::Conflict);

        let real_out_sub = cli_dir.join("real-out-sub");
        std::fs::create_dir_all(&real_out_sub).unwrap();
        let link_out_dir = cli_dir.join("link-out-dir");
        std::os::unix::fs::symlink(&real_out_sub, &link_out_dir).unwrap();
        let sym_out = Command::new(own_bin)
            .args([
                "build",
                "--plan",
                plan_path.to_str().unwrap(),
                "--out",
                link_out_dir.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            !sym_out.status.success(),
            "cgsk-own must refuse symlinked --out"
        );
        let sym_out_refusal: cgs::Refusal = serde_json::from_slice(&sym_out.stderr)
            .expect("valid refusal json for symlinked --out");
        assert_eq!(sym_out_refusal.code, cgs::Code::Conflict);

        let mut bad_contract_val = serde_json::to_value(&valid_plan).unwrap();
        bad_contract_val["contract"] = json!(99);
        let bad_plan_path = real_sub.join("bad-contract.json");
        std::fs::write(
            &bad_plan_path,
            serde_json::to_vec(&bad_contract_val).unwrap(),
        )
        .unwrap();
        let bad_contract = Command::new(own_bin)
            .args([
                "build",
                "--plan",
                bad_plan_path.to_str().unwrap(),
                "--out",
                cli_dir.join("out3").to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            !bad_contract.status.success(),
            "cgsk-own must refuse contract != 1"
        );
        let _ = std::fs::remove_dir_all(&cli_dir);
    }

    // 2. Second invented tool ("sketcher") via LocalTools + ToolCatalog shows `src/` knows no tool by name.
    struct SecondToolGen {
        catalog: ToolCatalog,
    }
    impl Generator for SecondToolGen {
        fn declaration(&self) -> Declaration {
            Keynote.declaration()
        }
        fn corrects_itself(&self) -> bool {
            false
        }
        fn uses(&self) -> cgs::Result<Option<cgs::descriptions::Uses>> {
            Keynote.uses()
        }
        fn tools(&self) -> cgs::Result<Option<ToolCatalog>> {
            Ok(Some(self.catalog.clone()))
        }
        fn checks(&self) -> Vec<Box<dyn Check>> {
            Keynote.checks()
        }
        fn assemble(&self, make: &Make<'_>) -> cgs::Result<Made> {
            Keynote.assemble(make)
        }
    }

    let invented_toml = r#"contract = 1
name = "sketcher"
version = "0.2.0"
license = "LGPL-3.0-only"
state = "ready"
needs = []
kinds = ["keynote.talk"]

[uses.further]

[uses.less_far]
"tone.heading-case" = "sketcher emits raw unformatted segment titles"
"brand.slogan" = "sketcher omits brand slogan"
"keynote.duration" = "sketcher omits target runtime"
"keynote.length" = "sketcher omits part lengths"
"outline.part-size" = "sketcher omits outline part sizes"
"#;
    let catalog2 = ToolCatalog::from_texts(
        TOOLS_DEFAULT_TOML,
        &[("own", TOOL_OWN_TOML), ("sketcher", invented_toml)],
    )
    .unwrap();
    let gen_multi = SecondToolGen { catalog: catalog2 };

    let tools = LocalTools::new()
        .register(
            "own",
            Ok(ToolFacts {
                name: "own".to_owned(),
                version: env!("CARGO_PKG_VERSION").to_owned(),
                extra: Default::default(),
            }),
            |plan_val, dir| {
                let input: ToolRenderPlan = serde_json::from_value(plan_val.clone()).unwrap();
                let bytes = encode_timeline(&input.plan).unwrap();
                std::fs::create_dir_all(dir).unwrap();
                std::fs::write(dir.join("timeline.json"), &bytes).unwrap();
                Ok(ToolBuilt {
                    result: json!({ "timelinePath": "timeline.json", "marks": input.marks }),
                    out_dir: dir.to_path_buf(),
                })
            },
        )
        .register(
            "sketcher",
            Ok(ToolFacts {
                name: "sketcher".to_owned(),
                version: "0.2.0".to_owned(),
                extra: Default::default(),
            }),
            |plan_val, dir| {
                let mut input: ToolRenderPlan = serde_json::from_value(plan_val.clone()).unwrap();
                input.plan.words.push("built-by-sketcher".to_owned());
                let bytes = encode_timeline(&input.plan).unwrap();
                std::fs::create_dir_all(dir).unwrap();
                std::fs::write(dir.join("sketch-timeline.json"), &bytes).unwrap();
                Ok(ToolBuilt {
                    result: json!({ "timelinePath": "sketch-timeline.json", "marks": input.marks }),
                    out_dir: dir.to_path_buf(),
                })
            },
        );

    let world = crate::common::World::new("kitchen-second-tool");
    let mut tone_entries = BTreeMap::new();
    tone_entries.insert(
        "tone".to_owned(),
        json!({
            "piece": "cdst",
            "commit": "7777777777777777777777777777777777777777",
            "digest": "sha256:00000000000000000000000000000000000000000000000000000000000000c1",
            "asked": "ap-title",
            "resolved": "ap-title",
            "about": "AP heading case",
            "fields": [{ "id": "heading-case", "value": "title-ap" }],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    tone_entries.insert(
        "brand".to_owned(),
        json!({
            "piece": "cdsb",
            "commit": "7777777777777777777777777777777777777777",
            "digest": "sha256:00000000000000000000000000000000000000000000000000000000000000c2",
            "asked": "house",
            "resolved": "house",
            "about": "House brand",
            "fields": [
                { "id": "display-name", "value": "Harbor House" },
                { "id": "slogan", "value": "Always omitted by sketcher" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let cand_entries = tone_entries.clone();
    tone_entries.insert(
        "keynote".to_owned(),
        json!({
            "piece": "cdsk",
            "commit": "7777777777777777777777777777777777777777",
            "digest": "sha256:00000000000000000000000000000000000000000000000000000000000000c3",
            "asked": "long-talk",
            "resolved": "long-talk",
            "about": "Long talk format",
            "state": "agreed",
            "fields": [{ "id": "duration", "value": 10 }],
            "parts": [{
                "id": "overview",
                "about": "Overview part",
                "fields": [{ "id": "length", "value": 300 }]
            }],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    tone_entries.insert(
        "outline".to_owned(),
        json!({
            "piece": "cdso",
            "commit": "7777777777777777777777777777777777777777",
            "digest": "sha256:00000000000000000000000000000000000000000000000000000000000000c4",
            "asked": "sec-outline",
            "resolved": "sec-outline",
            "about": "Seconds outline",
            "state": "agreed",
            "fields": [{ "id": "unit", "value": "seconds" }],
            "parts": [{
                "id": "overview",
                "about": "Overview outline part",
                "fields": [{ "id": "part-size", "value": [300, 600] }]
            }],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let door = crate::common::load_bundle_door(
        &world.root,
        &crate::common::door_with_entries(tone_entries),
    );
    let brief = json!({
        "title": "Two tools build one plan",
        "summary": "Harbor House verify cgsk dispatches through make.tool without knowing tool names.",
        "segments": [
            { "id": "overview", "title": "Overview", "lengthSeconds": 40 }
        ],
        "rights": {
            "holder": "House",
            "license": "CC-BY-4.0",
            "territories": ["001"],
            "audience": "general"
        }
    });

    let mut ord_single = crate::common::make_order(brief.clone());
    ord_single.tool = Some("sketcher".to_owned());
    ord_single.work = Some("sketcher-talk".to_owned());
    ord_single
        .entries
        .insert("tone".to_owned(), "ap-title".to_owned());
    ord_single
        .entries
        .insert("brand".to_owned(), "house".to_owned());
    ord_single
        .entries
        .insert("keynote".to_owned(), "long-talk".to_owned());
    ord_single
        .entries
        .insert("outline".to_owned(), "sec-outline".to_owned());
    let mut env_single = world.env(&ord_single, &door);
    env_single.tools = Some(&tools);
    let out_single = cgs::kit::run(&gen_multi, &ord_single, &env_single).unwrap();
    assert_eq!(out_single.state, OrderState::Made, "{out_single:#?}");
    assert_eq!(
        out_single.tool.as_ref().map(|t| t.name.as_str()),
        Some("sketcher")
    );
    assert!(
        out_single
            .not_followed
            .iter()
            .any(|nf| nf.category == "tone" && nf.field == "heading-case"),
        "expected sketcher uses.less_far for tone.heading-case: {:?}",
        out_single.not_followed
    );
    assert!(
        out_single
            .not_followed
            .iter()
            .any(|nf| nf.category == "brand" && nf.field == "slogan"),
        "expected sketcher uses.less_far for brand.slogan: {:?}",
        out_single.not_followed
    );
    assert!(
        out_single
            .unproven_checks
            .iter()
            .any(|u| u.check == "k.tone_heading_case"),
        "expected k.tone_heading_case in unproven_checks for sketcher: {:?}",
        out_single.unproven_checks
    );
    assert!(
        out_single
            .unproven_checks
            .iter()
            .any(|u| u.check == "k.brand_text"),
        "expected k.brand_text in unproven_checks when brand.slogan is less_far: {:?}",
        out_single.unproven_checks
    );
    assert!(
        out_single
            .unproven_checks
            .iter()
            .any(|u| u.check == "k.timing"),
        "expected k.timing in unproven_checks when keynote.duration/length are less_far: {:?}",
        out_single.unproven_checks
    );
    assert!(
        out_single
            .unproven_checks
            .iter()
            .any(|u| u.check == "k.outline_size"),
        "expected k.outline_size in unproven_checks when outline.part-size is less_far: {:?}",
        out_single.unproven_checks
    );

    // Brief targetDurationMinutes must STILL be enforced even when tool puts keynote.duration in less_far
    // and no keynote entry sets duration.
    let mut target_brief = brief.clone();
    target_brief["targetDurationMinutes"] = json!(10);
    let mut ord_brief_target = crate::common::make_order(target_brief);
    ord_brief_target.tool = Some("sketcher".to_owned());
    let mut env_brief_target = world.env(&ord_brief_target, &door);
    env_brief_target.tools = Some(&tools);
    let out_brief_target = cgs::kit::run(&gen_multi, &ord_brief_target, &env_brief_target).unwrap();
    assert_eq!(
        out_brief_target.state,
        OrderState::Abandoned,
        "brief targetDurationMinutes must still fail k.timing when cdsk.duration is absent: {out_brief_target:#?}"
    );
    let info = world
        .store
        .info(out_single.creations[0].creation, VersionQuery::Latest)
        .unwrap();
    let tl_bytes = world
        .store
        .read_blob(&info.outputs[0].descriptor.digest, 0, None)
        .unwrap();
    let tl: Value = serde_json::from_slice(&tl_bytes).unwrap();
    assert_eq!(
        tl["title"].as_str(),
        Some("Two tools build one plan"),
        "sketcher less_far on tone.heading-case must keep title unformatted: {tl}"
    );
    assert!(
        tl["words"]
            .as_array()
            .unwrap()
            .contains(&json!("built-by-sketcher")),
        "expected sketcher's output timeline JSON bytes: {tl}"
    );

    let mut ord_cand = crate::common::make_order(brief);
    ord_cand.work = Some("compare-tools-talk".to_owned());
    ord_cand.candidates = Some(2);
    ord_cand.tools = vec!["own".to_owned(), "sketcher".to_owned()];
    ord_cand.pick = Some(PickBy::Person);
    let cand_door_dir = world.root.join("cand-door");
    std::fs::create_dir_all(&cand_door_dir).unwrap();
    let cand_door = crate::common::load_bundle_door(
        &cand_door_dir,
        &crate::common::door_with_entries(cand_entries),
    );
    let mut env_cand = world.env(&ord_cand, &cand_door);
    env_cand.tools = Some(&tools);
    let outcome = cgs::kit::run(&gen_multi, &ord_cand, &env_cand).unwrap();
    assert_eq!(outcome.state, OrderState::NeedsChoice, "{outcome:#?}");
    let offer = operation::offer(&world.store, "compare-tools-talk").unwrap();
    assert_eq!(offer.candidates.len(), 2);
}
