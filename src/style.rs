//! Resolved `cds` descriptions (`keynote`, `brand`, `deck`, `outline`, `story`, `voice`,
//! `sound`, `motion`, `tone`) and `"cgsk-neutral-dark"` built-in default.
//!
//! The person's verbatim `words` win over derived `cds` fields whenever they disagree.

use std::collections::BTreeMap;

use cgs::descriptions::{EntryView, MadeNotFollowed, Uses};
use cgs::door::Usual;
use cgs::noun::{PersonNote, is_language};
use cgs_tone::{ExampleWordsRef, FieldInput, HeadingCase, Tone, ToneSetting, WordSwap};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::usual;

pub const NEUTRAL_DESCRIPTION: &str = "cgsk-neutral-dark";
const FOLLOWED_TONE_FIELDS: [&str; 3] = ["language-tag", "prefer-words", "heading-case"];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToneParams {
    pub entry: Option<String>,
    pub language_tag: Option<String>,
    pub prefer_words: Vec<WordSwap>,
    pub heading_case: String,
    pub words: Vec<String>,
    #[serde(skip)]
    pub spec: Tone,
}

impl Default for ToneParams {
    fn default() -> Self {
        Self {
            entry: None,
            language_tag: None,
            prefer_words: Vec::new(),
            heading_case: "sentence".to_owned(),
            words: Vec::new(),
            spec: Tone::default(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrandParams {
    pub display_name: Option<String>,
    pub slogan: Option<String>,
    pub short_name: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeynotePartGuidance {
    pub id: String,
    pub about: String,
    pub role: Option<String>,
    pub length_seconds: Option<f64>,
    pub pre_wait_seconds: Option<f64>,
    pub post_wait_seconds: Option<f64>,
    pub handoff: Option<String>,
    pub screen: Option<String>,
    pub part_speaker_place: Option<String>,
    pub part_framing: Option<String>,
    pub intensity: Option<String>,
    pub cue_sync: Option<String>,
    pub part_deck: Option<String>,
    pub part_story: Option<String>,
    pub part_motion: Option<String>,
    pub part_sound: Option<String>,
    pub part_voice: Option<String>,
    pub part_tone: Option<String>,
    pub trigger: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeynoteParams {
    pub character: Vec<String>,
    pub signature: Option<String>,
    pub never: Vec<String>,
    pub cast: String,
    pub duration_minutes: Option<f64>,
    pub speaker_place: String,
    pub framing: String,
    pub visual_channel: String,
    pub advance: String,
    pub turn_style: String,
    pub prompting: String,
    pub audience_turn: String,
    pub outline_ref: Option<String>,
    pub story_ref: Option<String>,
    pub deck_ref: Option<String>,
    pub motion_ref: Option<String>,
    pub sound_ref: Option<String>,
    pub voice_ref: Option<String>,
    pub tone_ref: Option<String>,
    pub parts: Vec<KeynotePartGuidance>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckParams {
    pub look_ref: Option<String>,
    pub character: Vec<String>,
    pub signature: Option<String>,
    pub never: Vec<String>,
    pub delivery: String,
    pub aspect: String,
    pub polarity: String,
    pub title_role: String,
    pub whitespace: f64,
    pub margin_x: f64,
    pub margin_y: f64,
    pub alignment: String,
    pub media_fit: String,
    pub accent_use: String,
    pub max_lines: u32,
    pub words_per_line: u32,
    pub max_text_run: u32,
    pub slide_focus: String,
    pub min_body_size: f64,
    pub title_to_body: f64,
    pub overflow: String,
    pub chrome: Vec<String>,
    pub bare_kinds: Vec<String>,
    pub mark_placement: String,
    pub slide_kinds: Vec<String>,
    pub list_style: String,
    pub stepping: String,
    pub notes: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutlinePartGuidance {
    pub id: String,
    pub about: String,
    pub role: Option<String>,
    pub mode: Option<String>,
    pub part_size: Option<[u32; 2]>,
    pub share: Option<[u32; 2]>,
    pub level: Option<u32>,
    pub transition: Option<String>,
    pub presence: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutlineParams {
    pub character: Vec<String>,
    pub signature: Option<String>,
    pub never: Vec<String>,
    pub aim: String,
    pub progression: Option<String>,
    pub flow: String,
    pub unit: String,
    pub size: Option<[u32; 2]>,
    pub parts: Vec<OutlinePartGuidance>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoryBeatGuidance {
    pub id: String,
    pub about: String,
    pub turn: Option<String>,
    pub feel: Option<String>,
    pub picture: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoryParams {
    pub character: Vec<String>,
    pub signature: Option<String>,
    pub never: Vec<String>,
    pub characters: Vec<String>,
    pub conflict: Option<String>,
    pub stakes: Option<String>,
    pub change: Option<String>,
    pub grounding: String,
    pub setting: Option<String>,
    pub audience: Option<String>,
    pub theme: Option<String>,
    pub genre: Vec<String>,
    pub motifs: Vec<String>,
    pub arc: String,
    pub opening: String,
    pub chronology: String,
    pub focalization: String,
    pub narrator: String,
    pub ending: String,
    pub parts: Vec<StoryBeatGuidance>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceParams {
    pub character: Vec<String>,
    pub signature: Option<String>,
    pub never: Vec<String>,
    pub languages: Vec<String>,
    pub pace_wpm: u32,
    pub pauses: String,
    pub effort: String,
    pub delivery_mode: String,
    pub mood: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundParams {
    pub character: Vec<String>,
    pub signature: Option<String>,
    pub never: Vec<String>,
    pub kind: String,
    pub duration_seconds: Option<[f64; 2]>,
    pub attack: String,
    pub release: String,
    pub tempo_bpm: Option<f64>,
    pub space: String,
    pub loudness_lufs: Option<f64>,
    pub dynamics: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MotionParams {
    pub character: Vec<String>,
    pub signature: Option<String>,
    pub never: Vec<String>,
    pub move_duration_ms: [u32; 2],
    pub motion_pace: String,
    pub easing: String,
    pub stillness: String,
    pub reveal: Vec<String>,
    pub stagger_ms: u32,
    pub shot_duration_seconds: Option<[f64; 2]>,
    pub cut_rhythm: String,
    pub transition: String,
    pub audio_sync: String,
}

#[derive(Clone, Debug)]
pub struct ResolvedKeynoteStyle {
    pub description_name: String,
    pub brand: BrandParams,
    pub keynote: KeynoteParams,
    pub deck: DeckParams,
    pub outline: OutlineParams,
    pub story: StoryParams,
    pub voice: VoiceParams,
    pub sound: SoundParams,
    pub motion: MotionParams,
    pub tone: ToneParams,
    pub entry_words: Vec<String>,
    pub person_words: Vec<String>,
    pub verbatim_overrides: Vec<String>,
    pub used_fields: BTreeMap<String, Vec<String>>,
    pub not_followed: Vec<MadeNotFollowed>,
}

impl ResolvedKeynoteStyle {
    /// Resolves all `cds` entries and applies verbatim person word overrides on top.
    pub fn resolve(entries: &BTreeMap<String, EntryView>, person_words: &[PersonNote]) -> Self {
        Self::resolve_with_options(entries, person_words, None, &BTreeMap::new(), usual::copy())
    }

    /// Resolves all `cds` entries with `order.language` and active tool `uses.less_far` context.
    ///
    /// `usual` is what the door says counts when nobody says anything.
    pub fn resolve_with_options(
        entries: &BTreeMap<String, EntryView>,
        person_words: &[PersonNote],
        order_language: Option<&str>,
        less_far: &BTreeMap<String, String>,
        usual: &Usual,
    ) -> Self {
        let mut used_fields: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut not_followed: Vec<MadeNotFollowed> = Vec::new();
        let mut entry_words = Vec::new();

        for ev in entries.values() {
            for w in &ev.words {
                if !w.text.trim().is_empty() {
                    entry_words.push(w.text.clone());
                }
            }
        }

        let mut keynote: KeynoteParams = usual.start(usual::copy(), "keynote", |entry, out| {
            resolve_keynote(entry, out, &BTreeMap::new(), &mut BTreeMap::new())
        });
        if let Some(k) = entries.get("keynote") {
            resolve_keynote(k, &mut keynote, less_far, &mut used_fields);
        }

        let mut brand = BrandParams::default();
        if let Some(b) = entries.get("brand") {
            resolve_brand(b, &mut brand, Some("brand"), less_far, &mut used_fields);
        }

        let mut deck: DeckParams = usual.start(usual::copy(), "deck", |entry, out| {
            resolve_deck(entry, out, None, &BTreeMap::new(), &mut BTreeMap::new())
        });
        if let Some(d) = entries.get("deck") {
            resolve_deck(d, &mut deck, Some("deck"), less_far, &mut used_fields);
        } else if let Some(k) = entries.get("keynote")
            && let Some(d_ref) = ref_entry(k, "deck")
        {
            resolve_deck(d_ref, &mut deck, None, less_far, &mut used_fields);
        }

        let mut outline: OutlineParams = usual.start(usual::copy(), "outline", |entry, out| {
            resolve_outline(
                entry,
                out,
                None,
                &BTreeMap::new(),
                &mut BTreeMap::new(),
                &mut Vec::new(),
            )
        });
        // Silence leaves this to the story.
        outline.progression = None;
        if let Some(o) = entries.get("outline") {
            resolve_outline(
                o,
                &mut outline,
                Some("outline"),
                less_far,
                &mut used_fields,
                &mut not_followed,
            );
        } else if let Some(k) = entries.get("keynote")
            && let Some(o_ref) = ref_entry(k, "outline")
        {
            resolve_outline(
                o_ref,
                &mut outline,
                None,
                less_far,
                &mut used_fields,
                &mut not_followed,
            );
        }

        let mut story: StoryParams = usual.start(usual::copy(), "story", |entry, out| {
            resolve_story(entry, out, None, &BTreeMap::new(), &mut BTreeMap::new())
        });
        if let Some(s) = entries.get("story") {
            resolve_story(s, &mut story, Some("story"), less_far, &mut used_fields);
        } else if let Some(k) = entries.get("keynote")
            && let Some(s_ref) = ref_entry(k, "story")
        {
            resolve_story(s_ref, &mut story, None, less_far, &mut used_fields);
        }

        let mut voice: VoiceParams = usual.start(usual::copy(), "voice", |entry, out| {
            resolve_voice(
                entry,
                out,
                None,
                &BTreeMap::new(),
                &mut BTreeMap::new(),
                &mut Vec::new(),
            )
        });
        if let Some(v) = entries.get("voice") {
            resolve_voice(
                v,
                &mut voice,
                Some("voice"),
                less_far,
                &mut used_fields,
                &mut not_followed,
            );
        } else if let Some(k) = entries.get("keynote")
            && let Some(v_ref) = ref_entry(k, "voice")
        {
            resolve_voice(
                v_ref,
                &mut voice,
                None,
                less_far,
                &mut used_fields,
                &mut not_followed,
            );
        }

        let mut sound: SoundParams = usual.start(usual::copy(), "sound", |entry, out| {
            resolve_sound(entry, out, None, &BTreeMap::new(), &mut BTreeMap::new())
        });
        if let Some(z) = entries.get("sound") {
            resolve_sound(z, &mut sound, Some("sound"), less_far, &mut used_fields);
        } else if let Some(k) = entries.get("keynote")
            && let Some(z_ref) = ref_entry(k, "sound")
        {
            resolve_sound(z_ref, &mut sound, None, less_far, &mut used_fields);
        }

        let mut motion: MotionParams = usual.start(usual::copy(), "motion", |entry, out| {
            resolve_motion(entry, out, None, &BTreeMap::new(), &mut BTreeMap::new())
        });
        // Silence leaves this to the talk.
        motion.shot_duration_seconds = None;
        if let Some(m) = entries.get("motion") {
            resolve_motion(m, &mut motion, Some("motion"), less_far, &mut used_fields);
        } else if let Some(k) = entries.get("keynote")
            && let Some(m_ref) = ref_entry(k, "motion")
        {
            resolve_motion(m_ref, &mut motion, None, less_far, &mut used_fields);
        }

        let tone = resolve_tone_entry(
            entries,
            order_language,
            less_far,
            &mut used_fields,
            &mut not_followed,
        );

        let description_name = entries
            .get("keynote")
            .or_else(|| entries.get("deck"))
            .or_else(|| entries.get("tone"))
            .or_else(|| entries.get("brand"))
            .map(|e| e.resolved.clone())
            .unwrap_or_else(|| NEUTRAL_DESCRIPTION.to_owned());

        let pw_strings: Vec<String> = person_words.iter().map(|n| n.text.clone()).collect();
        let mut style = Self {
            description_name,
            brand,
            keynote,
            deck,
            outline,
            story,
            voice,
            sound,
            motion,
            tone,
            entry_words,
            person_words: pw_strings,
            verbatim_overrides: Vec::new(),
            used_fields,
            not_followed,
        };
        style.apply_verbatim_overrides();
        style.finalize_field_accounting(entries, less_far);
        style
    }

    fn apply_verbatim_overrides(&mut self) {
        let words = self.person_words.clone();
        for raw in words {
            let lower = raw.to_ascii_lowercase();
            if lower.contains("no slides")
                || lower.contains("without slides")
                || lower.contains("no screen visuals")
            {
                self.keynote.visual_channel = "none".to_owned();
                self.verbatim_overrides
                    .push("keynote.visual-channel=none".to_owned());
            } else if lower.contains("full-screen") || lower.contains("full screen") {
                self.keynote.visual_channel = "full-screen".to_owned();
                self.verbatim_overrides
                    .push("keynote.visual-channel=full-screen".to_owned());
            } else if lower.contains("co-lead slides") {
                self.keynote.visual_channel = "co-lead".to_owned();
                self.verbatim_overrides
                    .push("keynote.visual-channel=co-lead".to_owned());
            }

            if lower.contains("off-camera") || lower.contains("off camera") {
                self.keynote.framing = "off-camera".to_owned();
                self.verbatim_overrides
                    .push("keynote.framing=off-camera".to_owned());
            } else if lower.contains("on-camera") || lower.contains("on camera") {
                self.keynote.framing = "on-camera".to_owned();
                self.verbatim_overrides
                    .push("keynote.framing=on-camera".to_owned());
            } else if lower.contains("picture-in-picture") {
                self.keynote.framing = "picture-in-picture".to_owned();
                self.verbatim_overrides
                    .push("keynote.framing=picture-in-picture".to_owned());
            }

            if lower.contains("cued advance") || lower.contains("manual advance") {
                self.keynote.advance = "cued".to_owned();
                self.verbatim_overrides
                    .push("keynote.advance=cued".to_owned());
            } else if lower.contains("timed advance") || lower.contains("auto-advance") {
                self.keynote.advance = "timed".to_owned();
                self.verbatim_overrides
                    .push("keynote.advance=timed".to_owned());
            }

            if lower.contains("no qa")
                || lower.contains("no q&a")
                || lower.contains("uninterrupted")
            {
                self.keynote.audience_turn = "none".to_owned();
                self.verbatim_overrides
                    .push("keynote.audience-turn=none".to_owned());
            } else if lower.contains("qa at the end") || lower.contains("q&a at the end") {
                self.keynote.audience_turn = "qa-end".to_owned();
                self.verbatim_overrides
                    .push("keynote.audience-turn=qa-end".to_owned());
            }
        }
    }

    fn finalize_field_accounting(
        &mut self,
        entries: &BTreeMap<String, EntryView>,
        less_far: &BTreeMap<String, String>,
    ) {
        if let Some(k) = entries.get("keynote") {
            let mut move_keynote_field = |field: &str, reason: String| {
                if let Some(used) = self.used_fields.get_mut("keynote") {
                    used.retain(|f| f != field);
                }
                if less_far_has(less_far, "keynote", field) {
                    return;
                }
                let raw_val = k
                    .value(field)
                    .filter(|v| !v.is_null())
                    .cloned()
                    .or_else(|| {
                        k.parts
                            .iter()
                            .flat_map(|p| p.fields.iter())
                            .find(|rf| rf.id == field)
                            .and_then(|rf| rf.value.as_ref())
                            .filter(|v| !v.is_null())
                            .cloned()
                    });
                if let Some(val) = raw_val
                    && !self
                        .not_followed
                        .iter()
                        .any(|nf| nf.category == "keynote" && nf.field == field)
                {
                    self.not_followed.push(MadeNotFollowed {
                        category: "keynote".to_owned(),
                        field: field.to_owned(),
                        value: val,
                        reason,
                    });
                }
            };

            if self.keynote.framing == "off-camera" {
                move_keynote_field(
                    "speaker-place",
                    "keynote.framing is \"off-camera\"".to_owned(),
                );
            }
            let mut place_parts = self
                .keynote
                .parts
                .iter()
                .filter(|p| p.part_speaker_place.is_some())
                .peekable();
            if place_parts.peek().is_some()
                && place_parts.all(|p| {
                    p.part_framing.as_deref().unwrap_or(&self.keynote.framing) == "off-camera"
                })
            {
                let reason = if self.keynote.framing == "off-camera" {
                    "keynote.framing is \"off-camera\"".to_owned()
                } else {
                    "every part setting part-speaker-place has part-framing \"off-camera\""
                        .to_owned()
                };
                move_keynote_field("part-speaker-place", reason);
            }
            if self.keynote.visual_channel == "none" {
                move_keynote_field("deck", "keynote.visual-channel is \"none\"".to_owned());
                move_keynote_field("part-deck", "keynote.visual-channel is \"none\"".to_owned());
            }
            for (field, final_val) in [
                ("visual-channel", self.keynote.visual_channel.as_str()),
                ("framing", self.keynote.framing.as_str()),
                ("advance", self.keynote.advance.as_str()),
                ("audience-turn", self.keynote.audience_turn.as_str()),
            ] {
                if let Some(raw) = k.value(field).and_then(Value::as_str)
                    && raw != final_val
                {
                    move_keynote_field(
                        field,
                        format!("overridden by person verbatim words to {final_val:?}"),
                    );
                }
            }
        }

        // Report example-backed fields in uses.toml lacking scalar values (deterministic code
        // cannot interpret examples; fields outside uses.toml are already reported by cgs).
        let uses = Uses::from_toml(crate::generator::USES_TOML).ok();
        for (cat, ev) in entries {
            let Some(declared) = uses.as_ref().and_then(|u| u.category.get(cat)) else {
                continue;
            };
            for rf in ev
                .fields
                .iter()
                .chain(ev.parts.iter().flat_map(|p| p.fields.iter()))
            {
                if less_far_has(less_far, cat, &rf.id) {
                    continue;
                }
                if declared.contains_key(&rf.id)
                    && rf.value.as_ref().is_none_or(Value::is_null)
                    && let Some(ex) = &rf.example
                {
                    if let Some(used) = self.used_fields.get_mut(cat) {
                        used.retain(|f| f != &rf.id);
                    }
                    if !self
                        .not_followed
                        .iter()
                        .any(|nf| nf.category == *cat && nf.field == rf.id)
                    {
                        self.not_followed.push(MadeNotFollowed {
                            category: cat.clone(),
                            field: rf.id.clone(),
                            value: Value::String(format!("example:{}", ex.id)),
                            reason: "code keynote planner cannot follow example-only field without scalar value".to_owned(),
                        });
                    }
                }
            }
        }
        // `cgs::kit` strips `tool.uses.less_far` fields from candidate uses and forbids reporting
        // them in either `used_fields` or `not_followed`.
        for (cat, fields) in &mut self.used_fields {
            fields.retain(|f| !less_far_has(less_far, cat, f));
        }
        self.used_fields.retain(|_, fields| !fields.is_empty());
        self.not_followed
            .retain(|nf| !less_far_has(less_far, &nf.category, &nf.field));
    }

    pub fn design_json(&self) -> Value {
        json!({
            "description": self.description_name,
            "keynote": self.keynote,
            "brand": self.brand,
            "deck": self.deck,
            "outline": self.outline,
            "story": self.story,
            "voice": self.voice,
            "sound": self.sound,
            "motion": self.motion,
            "tone": self.tone,
            "verbatimOverrides": self.verbatim_overrides,
        })
    }
}

pub(crate) fn ref_entry<'a>(ev: &'a EntryView, field: &str) -> Option<&'a EntryView> {
    let target = ev.value(field).and_then(Value::as_str)?;
    ev.references.get(target).or_else(|| {
        ev.references
            .iter()
            .find(|(k, _)| k.ends_with(&format!("/{target}")) || *k == target)
            .map(|(_, v)| v)
    })
}

fn resolve_tone_entry(
    entries: &BTreeMap<String, EntryView>,
    order_language: Option<&str>,
    less_far: &BTreeMap<String, String>,
    used_fields: &mut BTreeMap<String, Vec<String>>,
    not_followed: &mut Vec<MadeNotFollowed>,
) -> ToneParams {
    let mut out = ToneParams::default();
    let (entry, record_cat) = if let Some(t) = entries.get("tone") {
        (t, Some("tone"))
    } else if let Some(k) = entries.get("keynote")
        && let Some(t_ref) = ref_entry(k, "tone")
    {
        (t_ref, None)
    } else {
        return out;
    };
    out.entry = Some(entry.resolved.clone());
    for w in &entry.words {
        if !w.text.trim().is_empty() {
            out.words.push(w.text.clone());
        }
    }

    let is_suppressed = |id: &str| less_far.contains_key(&format!("tone.{id}"));
    let inputs = entry
        .fields
        .iter()
        .filter(|f| FOLLOWED_TONE_FIELDS.contains(&f.id.as_str()) && !is_suppressed(&f.id))
        .map(|f| FieldInput {
            id: &f.id,
            value: f.value.as_ref(),
            example: f.example.as_ref().map(|ex| ExampleWordsRef {
                id: &ex.id,
                level: &ex.level,
                note: &ex.note,
            }),
        });
    let mut read = Tone::read(inputs);
    if record_cat.is_some() {
        for nf in read.not_followed {
            not_followed.push(MadeNotFollowed {
                category: "tone".to_owned(),
                field: nf.field,
                value: nf.value,
                reason: nf.reason,
            });
        }
    }

    for f in &entry.fields {
        if !FOLLOWED_TONE_FIELDS.contains(&f.id.as_str()) || is_suppressed(&f.id) {
            continue;
        }
        if let Some(ex) = &f.example {
            if f.id == "language-tag" && order_language.is_some() {
                continue;
            }
            read.used_fields.retain(|u| u != &f.id);
            if record_cat.is_some() {
                not_followed.push(MadeNotFollowed {
                    category: "tone".to_owned(),
                    field: f.id.clone(),
                    value: json!({ "example": ex.id }),
                    reason: "code-only keynote planner cannot follow example-only tone field"
                        .to_owned(),
                });
            }
        }
    }

    if order_language.is_some() && read.tone.language_tag.is_some() {
        read.used_fields.retain(|f| f != "language-tag");
        let raw_val = entry
            .field("language-tag")
            .and_then(|f| {
                f.value
                    .clone()
                    .or_else(|| f.example.as_ref().map(|ex| json!({ "example": ex.id })))
            })
            .unwrap_or(Value::Null);
        if record_cat.is_some() {
            not_followed.push(MadeNotFollowed {
                category: "tone".to_owned(),
                field: "language-tag".to_owned(),
                value: raw_val,
                reason: "overridden by order.language".to_owned(),
            });
        }
    }

    if let Some(ToneSetting::Value(HeadingCase::Custom(custom))) = &read.tone.heading_case {
        let custom = custom.clone();
        read.used_fields.retain(|f| f != "heading-case");
        if record_cat.is_some() {
            not_followed.push(MadeNotFollowed {
                category: "tone".to_owned(),
                field: "heading-case".to_owned(),
                value: Value::String(custom.clone()),
                reason: format!("unsupported open heading-case value {custom:?}"),
            });
        }
        read.tone.heading_case = None;
    }

    out.language_tag = read
        .tone
        .language_tag
        .as_ref()
        .and_then(ToneSetting::as_value)
        .cloned();
    out.prefer_words = read
        .tone
        .prefer_words
        .as_ref()
        .and_then(ToneSetting::as_value)
        .cloned()
        .unwrap_or_default();
    out.heading_case = read
        .tone
        .heading_case
        .as_ref()
        .and_then(ToneSetting::as_value)
        .map(|hc| hc.label().to_owned())
        .unwrap_or_else(|| "sentence".to_owned());
    out.spec = read.tone;
    push_used(used_fields, record_cat, read.used_fields);
    out
}

fn less_far_has(less_far: &BTreeMap<String, String>, cat: &str, field: &str) -> bool {
    less_far.contains_key(&format!("{cat}.{field}"))
}

fn push_used(
    used_fields: &mut BTreeMap<String, Vec<String>>,
    cat: Option<&str>,
    fields: Vec<String>,
) {
    if let Some(c) = cat
        && !fields.is_empty()
    {
        used_fields.insert(c.to_owned(), fields);
    }
}

fn resolve_keynote(
    ev: &EntryView,
    out: &mut KeynoteParams,
    less_far: &BTreeMap<String, String>,
    used_fields: &mut BTreeMap<String, Vec<String>>,
) {
    let mut used = Vec::new();
    if !less_far_has(less_far, "keynote", "character")
        && let Some(v) = str_list(ev.value("character"))
    {
        out.character = v;
        used.push("character".to_owned());
    }
    if !less_far_has(less_far, "keynote", "signature")
        && let Some(v) = str_val(ev.value("signature"))
    {
        out.signature = Some(v);
        used.push("signature".to_owned());
    }
    if !less_far_has(less_far, "keynote", "never")
        && let Some(v) = str_list(ev.value("never"))
    {
        out.never = v;
        used.push("never".to_owned());
    }
    for (field, dst) in [
        ("cast", &mut out.cast),
        ("framing", &mut out.framing),
        ("visual-channel", &mut out.visual_channel),
        ("advance", &mut out.advance),
        ("turn-style", &mut out.turn_style),
        ("prompting", &mut out.prompting),
        ("audience-turn", &mut out.audience_turn),
    ] {
        if !less_far_has(less_far, "keynote", field)
            && let Some(v) = str_val(ev.value(field))
        {
            *dst = v;
            used.push(field.to_owned());
        }
    }
    if !less_far_has(less_far, "keynote", "duration")
        && let Some(v) = f64_val(ev.value("duration"))
    {
        out.duration_minutes = Some(v);
        used.push("duration".to_owned());
    }
    if !less_far_has(less_far, "keynote", "speaker-place")
        && let Some(raw_sp) = ev.value("speaker-place").filter(|v| !v.is_null())
        && let Some(v) = str_val(Some(raw_sp))
    {
        out.speaker_place = v;
        used.push("speaker-place".to_owned());
    }
    for (field, dst) in [
        ("outline", &mut out.outline_ref),
        ("story", &mut out.story_ref),
        ("motion", &mut out.motion_ref),
        ("sound", &mut out.sound_ref),
        ("voice", &mut out.voice_ref),
        ("tone", &mut out.tone_ref),
    ] {
        if !less_far_has(less_far, "keynote", field)
            && let Some(v) = str_val(ev.value(field))
        {
            *dst = Some(v);
            used.push(field.to_owned());
        }
    }
    if !less_far_has(less_far, "keynote", "deck")
        && let Some(raw_deck) = ev.value("deck").filter(|v| !v.is_null())
        && let Some(v) = str_val(Some(raw_deck))
    {
        out.deck_ref = Some(v);
        used.push("deck".to_owned());
    }

    const PART_FIELD_NAMES: [&str; 17] = [
        "role",
        "length",
        "pre-wait",
        "post-wait",
        "handoff",
        "screen",
        "part-speaker-place",
        "part-framing",
        "intensity",
        "cue-sync",
        "part-deck",
        "part-story",
        "part-motion",
        "part-sound",
        "part-voice",
        "part-tone",
        "trigger",
    ];
    let mut seen_parts = [false; 17];
    for part in &ev.parts {
        let pval = |id: &str| -> Option<&Value> {
            if less_far_has(less_far, "keynote", id) {
                return None;
            }
            part.fields
                .iter()
                .find(|f| f.id == id)
                .and_then(|f| f.value.as_ref())
        };
        let role = str_val(pval("role"));
        if role.is_some() {
            seen_parts[0] = true;
        }
        let length_seconds = f64_val(pval("length"));
        if length_seconds.is_some() {
            seen_parts[1] = true;
        }
        let pre_wait_seconds = f64_val(pval("pre-wait"));
        if pre_wait_seconds.is_some() {
            seen_parts[2] = true;
        }
        let post_wait_seconds = f64_val(pval("post-wait"));
        if post_wait_seconds.is_some() {
            seen_parts[3] = true;
        }
        let handoff = str_val(pval("handoff"));
        if handoff.is_some() {
            seen_parts[4] = true;
        }
        let screen = str_val(pval("screen"));
        if screen.is_some() {
            seen_parts[5] = true;
        }
        let part_speaker_place = str_val(pval("part-speaker-place"));
        if part_speaker_place.is_some() {
            seen_parts[6] = true;
        }
        let part_framing = str_val(pval("part-framing"));
        if part_framing.is_some() {
            seen_parts[7] = true;
        }
        let intensity = str_val(pval("intensity"));
        if intensity.is_some() {
            seen_parts[8] = true;
        }
        let cue_sync = str_val(pval("cue-sync"));
        if cue_sync.is_some() {
            seen_parts[9] = true;
        }
        let part_deck = str_val(pval("part-deck"));
        if part_deck.is_some() {
            seen_parts[10] = true;
        }
        let part_story = str_val(pval("part-story"));
        if part_story.is_some() {
            seen_parts[11] = true;
        }
        let part_motion = str_val(pval("part-motion"));
        if part_motion.is_some() {
            seen_parts[12] = true;
        }
        let part_sound = str_val(pval("part-sound"));
        if part_sound.is_some() {
            seen_parts[13] = true;
        }
        let part_voice = str_val(pval("part-voice"));
        if part_voice.is_some() {
            seen_parts[14] = true;
        }
        let part_tone = str_val(pval("part-tone"));
        if part_tone.is_some() {
            seen_parts[15] = true;
        }
        let trigger = str_val(pval("trigger"));
        if trigger.is_some() {
            seen_parts[16] = true;
        }
        out.parts.push(KeynotePartGuidance {
            id: part.id.clone(),
            about: part.about.clone(),
            role,
            length_seconds,
            pre_wait_seconds,
            post_wait_seconds,
            handoff,
            screen,
            part_speaker_place,
            part_framing,
            intensity,
            cue_sync,
            part_deck,
            part_story,
            part_motion,
            part_sound,
            part_voice,
            part_tone,
            trigger,
        });
    }
    for (flag, name) in seen_parts.iter().zip(PART_FIELD_NAMES) {
        if *flag {
            used.push(name.to_owned());
        }
    }
    push_used(used_fields, Some("keynote"), used);
}

fn resolve_brand(
    ev: &EntryView,
    out: &mut BrandParams,
    record_cat: Option<&str>,
    less_far: &BTreeMap<String, String>,
    used_fields: &mut BTreeMap<String, Vec<String>>,
) {
    let mut used = Vec::new();
    for (field, dst) in [
        ("display-name", &mut out.display_name),
        ("slogan", &mut out.slogan),
        ("short-name", &mut out.short_name),
    ] {
        if !less_far_has(less_far, "brand", field)
            && let Some(v) = str_val(ev.value(field))
        {
            *dst = Some(v);
            used.push(field.to_owned());
        }
    }
    push_used(used_fields, record_cat, used);
}

fn resolve_deck(
    ev: &EntryView,
    out: &mut DeckParams,
    record_cat: Option<&str>,
    less_far: &BTreeMap<String, String>,
    used_fields: &mut BTreeMap<String, Vec<String>>,
) {
    let mut used = Vec::new();
    if let Some(v) = str_val(ev.value("look")) {
        out.look_ref = Some(v);
    }
    if let Some(v) = str_list(ev.value("character")) {
        out.character = v;
    }
    if let Some(v) = str_val(ev.value("signature")) {
        out.signature = Some(v);
    }
    if let Some(v) = str_list(ev.value("never")) {
        out.never = v;
    }
    for (field, dst) in [
        ("delivery", &mut out.delivery),
        ("aspect", &mut out.aspect),
        ("polarity", &mut out.polarity),
        ("title-role", &mut out.title_role),
        ("alignment", &mut out.alignment),
        ("media-fit", &mut out.media_fit),
        ("accent-use", &mut out.accent_use),
        ("slide-focus", &mut out.slide_focus),
        ("overflow", &mut out.overflow),
        ("mark-placement", &mut out.mark_placement),
        ("list-style", &mut out.list_style),
        ("stepping", &mut out.stepping),
        ("notes", &mut out.notes),
    ] {
        if let Some(v) = str_val(ev.value(field)) {
            if field == "stepping" {
                if !less_far_has(less_far, "deck", field) {
                    *dst = v;
                    used.push(field.to_owned());
                }
            } else {
                *dst = v;
            }
        }
    }
    for (field, dst) in [
        ("whitespace", &mut out.whitespace),
        ("margin-x", &mut out.margin_x),
        ("margin-y", &mut out.margin_y),
        ("min-body-size", &mut out.min_body_size),
        ("title-to-body", &mut out.title_to_body),
    ] {
        if let Some(v) = f64_val(ev.value(field)) {
            *dst = v;
        }
    }
    for (field, dst) in [
        ("max-lines", &mut out.max_lines),
        ("words-per-line", &mut out.words_per_line),
        ("max-text-run", &mut out.max_text_run),
    ] {
        if !less_far_has(less_far, "deck", field)
            && let Some(v) = u32_val(ev.value(field))
        {
            *dst = v;
            used.push(field.to_owned());
        }
    }
    for (field, dst) in [
        ("chrome", &mut out.chrome),
        ("bare-kinds", &mut out.bare_kinds),
        ("slide-kinds", &mut out.slide_kinds),
    ] {
        if let Some(v) = str_list(ev.value(field)) {
            *dst = v;
        }
    }
    push_used(used_fields, record_cat, used);
}

fn resolve_outline(
    ev: &EntryView,
    out: &mut OutlineParams,
    record_cat: Option<&str>,
    less_far: &BTreeMap<String, String>,
    used_fields: &mut BTreeMap<String, Vec<String>>,
    not_followed: &mut Vec<MadeNotFollowed>,
) {
    let mut used = Vec::new();
    if let Some(v) = str_list(ev.value("character")) {
        out.character = v;
    }
    if let Some(v) = str_val(ev.value("signature")) {
        out.signature = Some(v);
    }
    if let Some(v) = str_list(ev.value("never")) {
        out.never = v;
    }
    if let Some(v) = str_val(ev.value("aim")) {
        out.aim = v;
    }
    if let Some(v) = str_val(ev.value("progression")) {
        out.progression = Some(v);
    }
    if let Some(v) = str_val(ev.value("flow")) {
        out.flow = v;
    }
    if !less_far_has(less_far, "outline", "unit")
        && let Some(v) = str_val(ev.value("unit"))
    {
        out.unit = v;
        used.push("unit".to_owned());
    }
    let supported_unit = matches!(out.unit.as_str(), "seconds" | "words" | "slides");
    if !less_far_has(less_far, "outline", "size")
        && let Some(raw_size) = ev.value("size").filter(|v| !v.is_null())
    {
        if !supported_unit {
            if record_cat.is_some() {
                not_followed.push(MadeNotFollowed {
                    category: "outline".to_owned(),
                    field: "size".to_owned(),
                    value: raw_size.clone(),
                    reason: format!(
                        "keynote.talk measures outline.size in seconds/words/slides, not {:?}",
                        out.unit
                    ),
                });
            }
        } else if let Some(v) = range_u32(Some(raw_size)) {
            out.size = Some(v);
            used.push("size".to_owned());
        }
    }

    let mut seen_part_fields = [false; 7];
    let mut unfollowed_part_size: Option<Value> = None;
    for part in &ev.parts {
        let pval = |id: &str| -> Option<&Value> {
            if less_far_has(less_far, "outline", id) {
                return None;
            }
            part.fields
                .iter()
                .find(|f| f.id == id)
                .and_then(|f| f.value.as_ref())
        };
        let role = str_val(pval("role"));
        if role.is_some() {
            seen_part_fields[0] = true;
        }
        let mode = str_val(pval("mode"));
        if mode.is_some() {
            seen_part_fields[1] = true;
        }
        let part_size = if let Some(raw_ps) = pval("part-size").filter(|v| !v.is_null()) {
            if !supported_unit {
                if unfollowed_part_size.is_none() {
                    unfollowed_part_size = Some(raw_ps.clone());
                }
                None
            } else if let Some(ps) = range_u32(Some(raw_ps)) {
                seen_part_fields[2] = true;
                Some(ps)
            } else {
                None
            }
        } else {
            None
        };
        let share = range_u32(pval("share"));
        if share.is_some() {
            seen_part_fields[3] = true;
        }
        let level = u32_val(pval("level"));
        if level.is_some() {
            seen_part_fields[4] = true;
        }
        let transition = str_val(pval("transition"));
        if transition.is_some() {
            seen_part_fields[5] = true;
        }
        let presence = str_val(pval("presence"));
        if presence.is_some() {
            seen_part_fields[6] = true;
        }
        out.parts.push(OutlinePartGuidance {
            id: part.id.clone(),
            about: part.about.clone(),
            role,
            mode,
            part_size,
            share,
            level,
            transition,
            presence,
        });
    }
    for (flag, name) in seen_part_fields.iter().zip([
        "role",
        "mode",
        "part-size",
        "share",
        "level",
        "transition",
        "presence",
    ]) {
        if *flag
            && matches!(
                name,
                "role" | "mode" | "part-size" | "share" | "level" | "transition"
            )
        {
            used.push(name.to_owned());
        }
    }
    if record_cat.is_some()
        && let Some(raw_ps) = unfollowed_part_size
    {
        not_followed.push(MadeNotFollowed {
            category: "outline".to_owned(),
            field: "part-size".to_owned(),
            value: raw_ps,
            reason: format!(
                "keynote.talk measures outline.part-size in seconds/words/slides, not {:?}",
                out.unit
            ),
        });
    }
    push_used(used_fields, record_cat, used);
}

fn resolve_story(
    ev: &EntryView,
    out: &mut StoryParams,
    record_cat: Option<&str>,
    less_far: &BTreeMap<String, String>,
    used_fields: &mut BTreeMap<String, Vec<String>>,
) {
    let mut used = Vec::new();
    for (field, dst) in [
        ("character", &mut out.character),
        ("never", &mut out.never),
        ("characters", &mut out.characters),
        ("genre", &mut out.genre),
        ("motifs", &mut out.motifs),
    ] {
        if let Some(v) = str_list(ev.value(field)) {
            *dst = v;
        }
    }
    for (field, dst) in [
        ("signature", &mut out.signature),
        ("conflict", &mut out.conflict),
        ("stakes", &mut out.stakes),
        ("change", &mut out.change),
        ("setting", &mut out.setting),
        ("audience", &mut out.audience),
        ("theme", &mut out.theme),
    ] {
        if let Some(v) = str_val(ev.value(field)) {
            *dst = Some(v);
        }
    }
    for (field, dst) in [
        ("grounding", &mut out.grounding),
        ("arc", &mut out.arc),
        ("opening", &mut out.opening),
        ("chronology", &mut out.chronology),
        ("focalization", &mut out.focalization),
        ("narrator", &mut out.narrator),
        ("ending", &mut out.ending),
    ] {
        if let Some(v) = str_val(ev.value(field)) {
            *dst = v;
        }
    }
    let mut seen_part = [false; 3];
    for part in &ev.parts {
        let pval = |id: &str| -> Option<&Value> {
            if less_far_has(less_far, "story", id) {
                return None;
            }
            part.fields
                .iter()
                .find(|f| f.id == id)
                .and_then(|f| f.value.as_ref())
        };
        let turn = str_val(pval("turn"));
        if turn.is_some() {
            seen_part[0] = true;
        }
        let feel = str_val(pval("feel"));
        if feel.is_some() {
            seen_part[1] = true;
        }
        let picture = str_val(pval("picture"));
        if picture.is_some() {
            seen_part[2] = true;
        }
        out.parts.push(StoryBeatGuidance {
            id: part.id.clone(),
            about: part.about.clone(),
            turn,
            feel,
            picture,
        });
    }
    for (flag, name) in seen_part.iter().zip(["turn", "feel", "picture"]) {
        if *flag && matches!(name, "turn" | "feel") {
            used.push(name.to_owned());
        }
    }
    push_used(used_fields, record_cat, used);
}

fn resolve_voice(
    ev: &EntryView,
    out: &mut VoiceParams,
    record_cat: Option<&str>,
    less_far: &BTreeMap<String, String>,
    used_fields: &mut BTreeMap<String, Vec<String>>,
    not_followed: &mut Vec<MadeNotFollowed>,
) {
    let mut used = Vec::new();
    for (field, dst) in [("character", &mut out.character), ("never", &mut out.never)] {
        if let Some(v) = str_list(ev.value(field)) {
            *dst = v;
        }
    }
    if !less_far_has(less_far, "voice", "languages")
        && let Some(langs) = str_list(ev.value("languages"))
    {
        let (valid, invalid): (Vec<_>, Vec<_>) = langs.into_iter().partition(|l| is_language(l));
        if !valid.is_empty() && invalid.is_empty() {
            out.languages = valid;
            used.push("languages".to_owned());
        } else if record_cat.is_some() {
            not_followed.push(MadeNotFollowed {
                category: "voice".to_owned(),
                field: "languages".to_owned(),
                value: Value::Array(invalid.into_iter().map(Value::String).collect()),
                reason: "voice.languages entries must be valid BCP 47 language tags".to_owned(),
            });
        }
    }
    if let Some(v) = str_val(ev.value("signature")) {
        out.signature = Some(v);
    }
    if !less_far_has(less_far, "voice", "pace")
        && let Some(raw_pace) = ev.value("pace").filter(|v| !v.is_null())
        && let Some(v) = raw_pace.as_f64()
    {
        if v >= 40.0 {
            out.pace_wpm = v.round() as u32;
            used.push("pace".to_owned());
        } else if record_cat.is_some() {
            not_followed.push(MadeNotFollowed {
                category: "voice".to_owned(),
                field: "pace".to_owned(),
                value: raw_pace.clone(),
                reason: "voice.pace < 40 WPM is below readable speech rate".to_owned(),
            });
        }
    }
    for (field, dst) in [
        ("pauses", &mut out.pauses),
        ("effort", &mut out.effort),
        ("delivery-mode", &mut out.delivery_mode),
        ("mood", &mut out.mood),
    ] {
        if let Some(v) = str_val(ev.value(field)) {
            if field == "pauses" {
                if !less_far_has(less_far, "voice", field) {
                    *dst = v;
                    used.push(field.to_owned());
                }
            } else {
                *dst = v;
            }
        }
    }
    push_used(used_fields, record_cat, used);
}

fn resolve_sound(
    ev: &EntryView,
    out: &mut SoundParams,
    record_cat: Option<&str>,
    less_far: &BTreeMap<String, String>,
    used_fields: &mut BTreeMap<String, Vec<String>>,
) {
    let mut used = Vec::new();
    if let Some(v) = str_list(ev.value("character")) {
        out.character = v;
    }
    if let Some(v) = str_val(ev.value("signature")) {
        out.signature = Some(v);
    }
    if let Some(v) = str_list(ev.value("never")) {
        out.never = v;
    }
    for (field, dst) in [
        ("kind", &mut out.kind),
        ("attack", &mut out.attack),
        ("release", &mut out.release),
        ("space", &mut out.space),
        ("dynamics", &mut out.dynamics),
    ] {
        if let Some(v) = str_val(ev.value(field)) {
            if field == "kind" {
                if !less_far_has(less_far, "sound", field) {
                    *dst = v;
                    used.push(field.to_owned());
                }
            } else {
                *dst = v;
            }
        }
    }
    if !less_far_has(less_far, "sound", "duration")
        && let Some(v) = range_f64(ev.value("duration"))
    {
        out.duration_seconds = Some(v);
        used.push("duration".to_owned());
    }
    if let Some(v) = f64_val(ev.value("tempo")) {
        out.tempo_bpm = Some(v);
    }
    if let Some(v) = f64_val(ev.value("loudness")) {
        out.loudness_lufs = Some(v);
    }
    push_used(used_fields, record_cat, used);
}

fn resolve_motion(
    ev: &EntryView,
    out: &mut MotionParams,
    record_cat: Option<&str>,
    less_far: &BTreeMap<String, String>,
    used_fields: &mut BTreeMap<String, Vec<String>>,
) {
    let mut used = Vec::new();
    if let Some(v) = str_list(ev.value("character")) {
        out.character = v;
    }
    if let Some(v) = str_val(ev.value("signature")) {
        out.signature = Some(v);
    }
    if let Some(v) = str_list(ev.value("never")) {
        out.never = v;
    }
    if let Some(v) = range_u32(ev.value("move-duration")) {
        out.move_duration_ms = v;
    }
    for (field, dst) in [
        ("motion-pace", &mut out.motion_pace),
        ("easing", &mut out.easing),
        ("stillness", &mut out.stillness),
        ("cut-rhythm", &mut out.cut_rhythm),
        ("transition", &mut out.transition),
        ("audio-sync", &mut out.audio_sync),
    ] {
        if let Some(v) = str_val(ev.value(field)) {
            if matches!(field, "transition" | "audio-sync") {
                if !less_far_has(less_far, "motion", field) {
                    *dst = v;
                    used.push(field.to_owned());
                }
            } else {
                *dst = v;
            }
        }
    }
    if !less_far_has(less_far, "motion", "reveal")
        && let Some(v) = str_list(ev.value("reveal"))
    {
        out.reveal = v;
        used.push("reveal".to_owned());
    }
    if !less_far_has(less_far, "motion", "stagger")
        && let Some(v) = u32_val(ev.value("stagger"))
    {
        out.stagger_ms = v;
        used.push("stagger".to_owned());
    }
    if let Some(v) = range_f64(ev.value("shot-duration")) {
        out.shot_duration_seconds = Some(v);
    }
    push_used(used_fields, record_cat, used);
}

fn str_val(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn str_list(v: Option<&Value>) -> Option<Vec<String>> {
    let arr = v?.as_array()?;
    let items: Vec<String> = arr
        .iter()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    (!items.is_empty()).then_some(items)
}

fn f64_val(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}

fn u32_val(v: Option<&Value>) -> Option<u32> {
    v.and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
}

fn range_u32(v: Option<&Value>) -> Option<[u32; 2]> {
    let arr = v?.as_array()?;
    if arr.len() != 2 {
        return None;
    }
    let a = arr[0].as_u64().and_then(|n| u32::try_from(n).ok())?;
    let b = arr[1].as_u64().and_then(|n| u32::try_from(n).ok())?;
    Some([a.min(b), a.max(b)])
}

fn range_f64(v: Option<&Value>) -> Option<[f64; 2]> {
    let arr = v?.as_array()?;
    if arr.len() != 2 {
        return None;
    }
    let a = arr[0].as_f64()?;
    let b = arr[1].as_f64()?;
    Some([a.min(b), a.max(b)])
}
