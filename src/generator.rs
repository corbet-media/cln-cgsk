//! The `cgsk` implementation of `cgs::kit::Generator`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use cgs::descriptions::Uses;
use cgs::kit::{Check, Generator, Made, MadeOutput, Make};
use cgs::noun::{By, Declaration, Determinism, KindDecl, MarkDecl, MarkKind, Styles};
use cgs::tools::ToolCatalog;
use cgs::{CONTRACT, Refusal, Result};
use serde_json::{Map, json};

use crate::brief::{self, KIND_KEYNOTE};
use crate::checks;
use crate::plan;
use crate::render::{ToolRenderPlan, ToolRenderResult};
use crate::style::ResolvedKeynoteStyle;

pub const USES_TOML: &str = include_str!("../uses.toml");
pub const MISTAKES_MD: &str = include_str!("../skill/mistakes.md");
pub const TOOLS_DEFAULT_TOML: &str = include_str!("../tools/default.toml");
pub const TOOL_OWN_TOML: &str = include_str!("../tools/own/tool.toml");

struct TempWorkDir(PathBuf);

impl TempWorkDir {
    fn new(label: &str) -> Result<Self> {
        #[cfg(unix)]
        use std::os::unix::fs::DirBuilderExt as _;

        static NEXT: AtomicU64 = AtomicU64::new(0);
        let base = std::env::temp_dir();
        loop {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = base.join(format!("cgsk-{label}-{}-{id}", std::process::id()));
            let mut builder = std::fs::DirBuilder::new();
            #[cfg(unix)]
            builder.mode(0o700);
            match builder.create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => {
                    return Err(Refusal::unavailable(format!("{}: {e}", path.display())));
                }
            }
        }
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempWorkDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Code-joining keynote talk generator (`keynote.talk`).
pub struct Keynote;

impl Generator for Keynote {
    fn declaration(&self) -> Declaration {
        Declaration {
            contract: CONTRACT,
            letter: "k".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            kinds: vec![KindDecl {
                kind: KIND_KEYNOTE.to_owned(),
                brief: brief::schema_for(KIND_KEYNOTE).expect("valid keynote brief schema"),
                styles: Styles::none(),
                presets: BTreeMap::new(),
                determinism: Determinism::Repeatable,
                needs: vec![
                    "story.arc".to_owned(),
                    "outline.plan".to_owned(),
                    "text.script".to_owned(),
                    "audio.voiceover".to_owned(),
                    "deck.slides".to_owned(),
                ],
                marks: vec![
                    MarkDecl::new("slide", MarkKind::Time),
                    MarkDecl::new("build-step", MarkKind::Time),
                ],
                rough: true,
            }],
            checks: checks::declared(),
        }
    }

    fn corrects_itself(&self) -> bool {
        false
    }

    fn uses(&self) -> Result<Option<Uses>> {
        Uses::from_toml(USES_TOML).map(Some)
    }

    fn tools(&self) -> Result<Option<ToolCatalog>> {
        ToolCatalog::from_texts(TOOLS_DEFAULT_TOML, &[("own", TOOL_OWN_TOML)]).map(Some)
    }

    fn mistakes(&self) -> Result<Option<String>> {
        Ok(Some(MISTAKES_MD.to_owned()))
    }

    fn build_commit(&self) -> Option<&'static str> {
        option_env!("CGS_BUILD_COMMIT")
    }

    fn checks(&self) -> Vec<Box<dyn Check>> {
        checks::all()
    }

    fn assemble(&self, make: &Make<'_>) -> Result<Made> {
        if make.order.kind != KIND_KEYNOTE {
            return Err(Refusal::invalid(format!(
                "cgsk makes no kind {:?}",
                make.order.kind
            )));
        }

        let tc = make
            .tool
            .ok_or_else(|| Refusal::unavailable("no tool selected for keynote.talk assembly"))?;
        let style = ResolvedKeynoteStyle::resolve_with_options(
            make.entries,
            make.person_words,
            make.order.language.as_deref(),
            &tc.spec().uses.less_far,
            make.design.usual(),
        );
        let brief = brief::KeynoteBrief::from_map(&make.order.brief, make.order.rough)?;
        let rights = brief.rights.to_cgs_rights();

        let compiled = plan::compile(make, &style)?;
        let work_dir = TempWorkDir::new("tool")?;
        let tool_plan = ToolRenderPlan {
            contract: CONTRACT,
            plan: compiled.plan.clone(),
            marks: compiled.marks,
        };
        let built = tc.build(&tool_plan, work_dir.path())?;
        let res: ToolRenderResult = built.parse_result()?;
        let timeline_json = built.read_file(&res.timeline_path)?;
        let lang = compiled
            .plan
            .language
            .clone()
            .unwrap_or_else(|| "und".to_owned());

        let alt = match compiled.brief_alt {
            Some(map) if !map.is_empty() => map,
            _ => BTreeMap::from([(
                lang,
                format!("{}: {}", compiled.plan.title, compiled.plan.summary),
            )]),
        };

        let mut settings = Map::new();
        settings.insert("rough".to_owned(), json!(make.order.rough));
        settings.insert("description".to_owned(), json!(style.description_name));
        settings.insert("parts".to_owned(), json!(compiled.plan.parts));
        settings.insert("timelinePlan".to_owned(), json!(compiled.plan));
        if !style.person_words.is_empty() {
            settings.insert("personWords".to_owned(), json!(style.person_words));
        }

        let check_results = Vec::new();

        Ok(Made {
            outputs: vec![MadeOutput {
                role: "timeline".to_owned(),
                bytes: timeline_json,
                media_type: "application/json".to_owned(),
                pixels: None,
                duration_ms: Some(compiled.plan.total_duration_ms),
            }],
            alt,
            captions: Vec::new(),
            language: compiled.plan.language.clone(),
            rights,
            people: compiled.people,
            settings,
            prompt: None,
            seed: None,
            by: By::CODE,
            used_fields: style.used_fields,
            not_followed: style.not_followed,
            adjustments: Vec::new(),
            check_results,
            marks: res.marks,
        })
    }
}
