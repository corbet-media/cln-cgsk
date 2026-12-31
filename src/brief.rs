//! Brief types, JSON Schema, and all-faults-at-once validation for `keynote.talk`.

use std::collections::{BTreeMap, BTreeSet};

use cgs::noun::{Amount, Money, Rights, ThirdParty, is_plain_name};
use cgs::{Refusal, Result};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const KIND_KEYNOTE: &str = "keynote.talk";

/// Third-party rights entry declared on the brief.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BriefThirdParty {
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub what: String,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub license: String,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub source: String,
}

/// Rights carried into `CreationInfo.rights`, stated explicitly by whoever orders.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BriefRights {
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub holder: String,
    /// An SPDX licence expression.
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub license: String,
    /// ISO 3166-1 alpha-2 codes, or `001` for the world.
    #[schemars(length(min = 1))]
    pub territories: Vec<String>,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub audience: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub third_party: Vec<BriefThirdParty>,
}

impl BriefRights {
    fn collect_faults(&self, faults: &mut Vec<String>) {
        if self.holder.trim().is_empty() {
            faults.push("rights.holder: must not be blank (state the rights holder)".to_owned());
        }
        if self.license.trim().is_empty() {
            faults.push("rights.license: must not be blank (state an SPDX licence)".to_owned());
        }
        if self.audience.trim().is_empty() {
            faults.push("rights.audience: must not be blank (state intended audience)".to_owned());
        }
        if self.territories.is_empty() || self.territories.iter().any(|t| t.trim().is_empty()) {
            faults.push(
                "rights.territories: list at least one territory (e.g. [\"001\"])".to_owned(),
            );
        }
        for (i, tp) in self.third_party.iter().enumerate() {
            if tp.what.trim().is_empty() {
                faults.push(format!("rights.thirdParty[{i}].what: must not be blank"));
            }
            if tp.license.trim().is_empty() {
                faults.push(format!("rights.thirdParty[{i}].license: must not be blank"));
            }
            if tp.source.trim().is_empty() {
                faults.push(format!("rights.thirdParty[{i}].source: must not be blank"));
            }
        }
    }

    pub fn to_cgs_rights(&self) -> Rights {
        Rights {
            holder: self.holder.clone(),
            license: self.license.clone(),
            territories: self.territories.clone(),
            audience: self.audience.clone(),
            third_party: self
                .third_party
                .iter()
                .map(|tp| ThirdParty {
                    what: tp.what.clone(),
                    license: tp.license.clone(),
                    source: tp.source.clone(),
                })
                .collect(),
        }
    }
}

/// Optional spending share handed down to a contracted part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BriefMoney {
    #[schemars(regex(pattern = r"^(0|[1-9][0-9]*)(\.[0-9]+)?$"))]
    pub amount: String,
    #[schemars(regex(pattern = r"^[A-Z]{3}$"))]
    pub currency: String,
}

impl BriefMoney {
    fn to_cgs_money(&self) -> Result<Money> {
        let amount = Amount::parse(&self.amount)?;
        if self.currency.len() != 3 || !self.currency.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err(Refusal::invalid(format!(
                "currency {:?}: expected 3 uppercase ISO 4217 letters",
                self.currency
            )));
        }
        Ok(Money {
            amount,
            currency: self.currency.clone(),
        })
    }
}

/// Contracted child part (`story.arc`, `outline.plan`, `text.script`, `audio.voiceover`, `deck.slides`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PartSpec {
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub role: String,
    #[serde(default)]
    pub brief: Map<String, Value>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub entries: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share: Option<BriefMoney>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rough: Option<bool>,
    #[serde(default)]
    pub optional: bool,
}

impl PartSpec {
    pub fn share_money(&self) -> Result<Option<Money>> {
        self.share
            .as_ref()
            .map(BriefMoney::to_cgs_money)
            .transpose()
    }
}

/// How one timeline segment hands control to the next segment (`cdsk.handoff`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum HandoffMode {
    WaitCue,
    AutoFollow,
    AutoContinue,
}

impl HandoffMode {
    pub fn as_str(self) -> &'static str {
        match self {
            HandoffMode::WaitCue => "wait-cue",
            HandoffMode::AutoFollow => "auto-follow",
            HandoffMode::AutoContinue => "auto-continue",
        }
    }
}

/// How cues synchronize inside a segment (`cdsk.cue-sync`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum CueSyncMode {
    Parallel,
    Stepped,
    Timed,
}

impl CueSyncMode {
    pub fn as_str(self) -> &'static str {
        match self {
            CueSyncMode::Parallel => "parallel",
            CueSyncMode::Stepped => "stepped",
            CueSyncMode::Timed => "timed",
        }
    }
}

/// Spoken line carried inline on a segment when not using a `scriptPart` or `voicePart`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpokenLineSpec {
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub speaker: String,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pause_before_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pause_after_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slide_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_step: Option<u32>,
}

/// Explicit stage, slide, build-step, sound, or motion cue inside a segment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CueSpec {
    #[schemars(length(min = 1), regex(pattern = r"^[a-z0-9]+(-[a-z0-9]+)*$"))]
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slide_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_step: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spoken_cue: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound_cue: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motion_cue: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// One segment or cue group on the keynote timeline.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SegmentSpec {
    #[schemars(length(min = 1), regex(pattern = r"^[a-z0-9]+(-[a-z0-9]+)*$"))]
    pub id: String,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_seconds: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pre_wait_seconds: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post_wait_seconds: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handoff: Option<HandoffMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker_place: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub framing: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intensity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cue_sync: Option<CueSyncMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slide_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_steps: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<SpokenLineSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cues: Vec<CueSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script_input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck_input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script_part: Option<PartSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_part: Option<PartSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck_part: Option<PartSpec>,
}

/// Order brief for `keynote.talk`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeynoteBrief {
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occasion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_duration_minutes: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story_part: Option<PartSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outline_part: Option<PartSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script_part: Option<PartSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_part: Option<PartSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck_part: Option<PartSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story_input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outline_input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script_input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck_input: Option<String>,
    #[serde(default)]
    pub segments: Vec<SegmentSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub people: Vec<String>,
    pub rights: BriefRights,
}

fn is_plain_id(s: &str) -> bool {
    is_plain_name(s)
}

fn validate_part_spec(
    spec: &PartSpec,
    prefix: &str,
    rough: bool,
    seen_part_roles: &mut BTreeSet<String>,
    faults: &mut Vec<String>,
) {
    if spec.role.trim().is_empty() {
        faults.push(format!("{prefix}.role: must not be blank"));
    } else if !seen_part_roles.insert(spec.role.clone()) {
        faults.push(format!(
            "{prefix}.role: duplicate part role {:?}",
            spec.role
        ));
    }
    if !rough && spec.rough == Some(true) {
        faults.push(format!(
            "{prefix}.rough: finished keynote.talk cannot request a rough part"
        ));
    }
    if rough && spec.rough == Some(false) {
        faults.push(format!(
            "{prefix}.rough: rough keynote.talk cannot request a finished part"
        ));
    }
    let part_is_rough = spec.rough.unwrap_or(rough);
    if let Some(share) = &spec.share {
        match share.to_cgs_money() {
            Err(r) => faults.push(format!("{prefix}.share: {}", r.reason)),
            Ok(money) => {
                if !money.amount.is_zero() && money.currency != "USD" {
                    faults.push(format!(
                        "{prefix}.share: non-zero share must use \"USD\" currency"
                    ));
                }
                if part_is_rough && !money.amount.is_zero() {
                    faults.push(format!(
                        "{prefix}.share: rough part cannot have a non-zero spending share"
                    ));
                }
            }
        }
    }
    if part_is_rough && spec.model.is_some() {
        faults.push(format!("{prefix}.model: rough part cannot name a model"));
    }
    if let Some(w) = &spec.words
        && w.trim().is_empty()
    {
        faults.push(format!("{prefix}.words: must not be blank when set"));
    }
}

fn check_nonneg_secs(val: Option<f64>, label: &str, faults: &mut Vec<String>) {
    if let Some(v) = val
        && (!v.is_finite() || v < 0.0)
    {
        faults.push(format!("{label}: must be a finite number >= 0"));
    }
}

impl KeynoteBrief {
    /// Parses `brief` and collects all validation faults at once.
    pub fn from_map(map: &Map<String, Value>, rough: bool) -> Result<Self> {
        let parsed: Self = serde_json::from_value(Value::Object(map.clone()))
            .map_err(|e| Refusal::invalid(format!("brief: {e}")))?;

        let mut faults = Vec::new();
        if parsed.title.trim().is_empty() {
            faults.push("title: must not be blank (provide a clear keynote title)".to_owned());
        }
        if parsed.summary.trim().is_empty() {
            faults.push("summary: must not be blank (state a concise keynote summary)".to_owned());
        }
        if let Some(mins) = parsed.target_duration_minutes
            && (!mins.is_finite() || mins <= 0.0)
        {
            faults.push("targetDurationMinutes: must be a finite number > 0".to_owned());
        }

        let mut seen_part_roles = BTreeSet::new();
        for (name, part_opt, input_opt) in [
            ("story", &parsed.story_part, &parsed.story_input),
            ("outline", &parsed.outline_part, &parsed.outline_input),
            ("script", &parsed.script_part, &parsed.script_input),
            ("voice", &parsed.voice_part, &parsed.voice_input),
            ("deck", &parsed.deck_part, &parsed.deck_input),
        ] {
            if part_opt.is_some() && input_opt.is_some() {
                faults.push(format!(
                    "specify either {name}Part or {name}Input, not both"
                ));
            }
            if let Some(ir) = input_opt
                && ir.trim().is_empty()
            {
                faults.push(format!("{name}Input: must not be blank"));
            }
            if let Some(part) = part_opt {
                validate_part_spec(
                    part,
                    &format!("{name}Part"),
                    rough,
                    &mut seen_part_roles,
                    &mut faults,
                );
            }
        }

        let has_top_source = parsed.story_part.is_some()
            || parsed.story_input.is_some()
            || parsed.outline_part.is_some()
            || parsed.outline_input.is_some()
            || parsed.script_part.is_some()
            || parsed.script_input.is_some()
            || parsed.voice_part.is_some()
            || parsed.voice_input.is_some()
            || parsed.deck_part.is_some()
            || parsed.deck_input.is_some();

        if parsed.segments.is_empty() && !has_top_source && !rough {
            faults.push(
                "segments: supply at least one segment, contracted part, input role, or rough=true"
                    .to_owned(),
            );
        }

        let mut seen_seg_ids = BTreeSet::new();
        for (si, seg) in parsed.segments.iter().enumerate() {
            if !is_plain_id(&seg.id) {
                faults.push(format!("segments[{si}].id: must be lowercase [a-z0-9-]"));
            } else if !seen_seg_ids.insert(seg.id.clone()) {
                faults.push(format!(
                    "segments[{si}].id: duplicate segment id {:?}",
                    seg.id
                ));
            }
            if seg.title.trim().is_empty() {
                faults.push(format!("segments[{si}].title: must not be blank"));
            }
            check_nonneg_secs(
                seg.length_seconds,
                &format!("segments[{si}].lengthSeconds"),
                &mut faults,
            );
            check_nonneg_secs(
                seg.pre_wait_seconds,
                &format!("segments[{si}].preWaitSeconds"),
                &mut faults,
            );
            check_nonneg_secs(
                seg.post_wait_seconds,
                &format!("segments[{si}].postWaitSeconds"),
                &mut faults,
            );
            if seg.post_wait_seconds.is_some()
                && seg.handoff.is_some_and(|h| h != HandoffMode::AutoContinue)
            {
                faults.push(format!(
                    "segments[{si}].postWaitSeconds: only applies when handoff is \"auto-continue\""
                ));
            }

            for (name, part_opt, input_opt) in [
                ("script", &seg.script_part, &seg.script_input),
                ("voice", &seg.voice_part, &seg.voice_input),
                ("deck", &seg.deck_part, &seg.deck_input),
            ] {
                if part_opt.is_some() && input_opt.is_some() {
                    faults.push(format!(
                        "segments[{si}]: specify either {name}Part or {name}Input, not both"
                    ));
                }
                if let Some(ir) = input_opt
                    && ir.trim().is_empty()
                {
                    faults.push(format!("segments[{si}].{name}Input: must not be blank"));
                }
                if let Some(part) = part_opt {
                    validate_part_spec(
                        part,
                        &format!("segments[{si}].{name}Part"),
                        rough,
                        &mut seen_part_roles,
                        &mut faults,
                    );
                }
            }

            for (li, line) in seg.lines.iter().enumerate() {
                if line.speaker.trim().is_empty() {
                    faults.push(format!(
                        "segments[{si}].lines[{li}].speaker: must not be blank"
                    ));
                }
                if line.text.trim().is_empty() {
                    faults.push(format!(
                        "segments[{si}].lines[{li}].text: must not be blank"
                    ));
                }
            }

            let mut seen_cue_ids = BTreeSet::new();
            for (ci, cue) in seg.cues.iter().enumerate() {
                if !is_plain_id(&cue.id) {
                    faults.push(format!(
                        "segments[{si}].cues[{ci}].id: must be lowercase [a-z0-9-]"
                    ));
                } else if !seen_cue_ids.insert(cue.id.clone()) {
                    faults.push(format!(
                        "segments[{si}].cues[{ci}].id: duplicate cue id {:?}",
                        cue.id
                    ));
                }
            }
        }

        if let Some(alt_map) = &parsed.alt {
            for (lang, txt) in alt_map {
                if lang.trim().is_empty() || txt.trim().is_empty() {
                    faults.push("alt: language tags and alt texts must not be blank".to_owned());
                    break;
                }
            }
        }
        for (i, p) in parsed.people.iter().enumerate() {
            if p.trim().is_empty() {
                faults.push(format!("people[{i}]: consent reference must not be blank"));
            }
        }
        parsed.rights.collect_faults(&mut faults);

        if !faults.is_empty() {
            return Err(Refusal::invalid(faults.join("; ")));
        }
        Ok(parsed)
    }
}

/// Returns the JSON Schema (draft 2020-12) for `kind`.
pub fn schema_for(kind: &str) -> Result<Value> {
    if kind != KIND_KEYNOTE {
        return Err(Refusal::invalid(format!("cgsk has no schema for {kind:?}")));
    }
    let schema = schemars::schema_for!(KeynoteBrief);
    let mut val = serde_json::to_value(schema)
        .map_err(|e| Refusal::unavailable(format!("cannot serialize schema: {e}")))?;
    if let Some(obj) = val.as_object_mut() {
        obj.insert(
            "$schema".to_owned(),
            Value::String("https://json-schema.org/draft/2020-12/schema".to_owned()),
        );
    }
    Ok(val)
}

/// Returns `(filename, pretty_json)` pairs for `schema --write` / `schema --check`.
pub fn schema_files() -> Vec<(&'static str, String)> {
    let val = schema_for(KIND_KEYNOTE).expect("valid keynote brief schema");
    let mut txt = serde_json::to_string_pretty(&val).expect("serialize schema");
    txt.push('\n');
    vec![("keynote.talk.brief.json", txt)]
}
