//! Compiles a `keynote.talk` brief + resolved `cds` descriptions + staged inputs + contracted
//! parts (`story.arc`, `outline.plan`, `text.script`, `audio.voiceover`, `deck.slides`) into a
//! deterministic [`TimelinePlan`] and `slide` / `build-step` `Time` marks.

use std::collections::BTreeMap;

use cgs::cal::convention::agent::ApprovalId;
use cgs::kit::{InputBlob, Make, PartsCall};
use cgs::noun::{Amount, Mark, MarkKind, MarkPosition, VersionRef};
use cgs::parts::{PartOrder, PartWork};
use cgs::{CONTRACT, Refusal, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::brief::{BriefRights, CueSyncMode, HandoffMode, KeynoteBrief, PartSpec, SegmentSpec};
use crate::style::{KeynotePartGuidance, ResolvedKeynoteStyle};
use cgs_tone::WordSwap;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanInput {
    pub role: String,
    pub media_type: String,
    pub digest: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachedPart {
    pub role: String,
    pub kind: String,
    pub work: String,
    pub version: u32,
    pub rough: bool,
    pub media_type: String,
    pub marks_count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OmittedPart {
    pub role: String,
    pub kind: String,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineSpokenLine {
    pub id: String,
    pub speaker: String,
    pub text: String,
    pub start_ms: u64,
    pub duration_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slide_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_step: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineCue {
    pub id: String,
    pub kind: String,
    pub at_ms: u64,
    pub duration_ms: u64,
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

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartOverrides {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresenterPrompt {
    pub mode: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cue_text: Option<String>,
    pub show_timer: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineSegment {
    pub id: String,
    pub title: String,
    pub role: String,
    pub level: u32,
    pub start_ms: u64,
    pub pre_wait_ms: u64,
    pub active_start_ms: u64,
    pub length_ms: u64,
    pub post_wait_ms: u64,
    pub end_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handoff: Option<String>,
    pub screen: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker_place: Option<String>,
    pub framing: String,
    pub intensity: String,
    pub cue_sync: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transition: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story_beat: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slide_id: Option<String>,
    pub build_steps: u32,
    #[serde(default)]
    pub has_slide_content: bool,
    pub slide_line_count: u32,
    pub slide_max_words_per_line: u32,
    pub is_text_only_slide: bool,
    pub share_percent: f64,
    pub word_count: u32,
    pub overrides: PartOverrides,
    pub presenter_prompt: PresenterPrompt,
    pub spoken_lines: Vec<TimelineSpokenLine>,
    pub cues: Vec<TimelineCue>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrandImprint {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slogan: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineStaging {
    pub cast: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker_place: Option<String>,
    pub framing: String,
    pub visual_channel: String,
    pub advance: String,
    pub turn_style: String,
    pub prompting: String,
    pub audience_turn: String,
    pub character: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub never: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelinePlan {
    pub contract: u16,
    pub kind: String,
    pub rough: bool,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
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
    pub language: Option<String>,
    pub total_duration_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_duration_ms: Option<u64>,
    pub total_words: u32,
    pub slide_count: u32,
    #[serde(default)]
    pub has_slide_content: bool,
    pub staging: TimelineStaging,
    pub brand_imprint: BrandImprint,
    pub segments: Vec<TimelineSegment>,
    pub parts: Vec<AttachedPart>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub omitted_parts: Vec<OmittedPart>,
    pub inputs: Vec<PlanInput>,
    pub design: Value,
    pub words: Vec<String>,
}

pub struct CompiledKeynote {
    pub plan: TimelinePlan,
    pub marks: Vec<Mark>,
    pub brief_alt: Option<BTreeMap<String, String>>,
    pub people: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParsedStoryBeat {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    turn: Option<String>,
    #[serde(default)]
    feel: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParsedStoryDoc {
    #[serde(default)]
    beats: Vec<ParsedStoryBeat>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParsedOutlinePart {
    #[serde(default)]
    id: String,
    #[serde(default)]
    about: String,
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    level: Option<u32>,
    #[serde(default)]
    size: Option<u32>,
    #[serde(default)]
    transition: Option<String>,
    #[serde(default)]
    beats: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParsedOutlineDoc {
    #[serde(default)]
    parts: Vec<ParsedOutlinePart>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParsedScriptLine {
    #[serde(default)]
    id: String,
    #[serde(default)]
    speaker: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    pause_before_ms: Option<u64>,
    #[serde(default)]
    pause_after_ms: Option<u64>,
    #[serde(default)]
    duration_ms: Option<u64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParsedScriptDoc {
    #[serde(default)]
    pace_wpm: Option<u32>,
    #[serde(default)]
    lines: Vec<ParsedScriptLine>,
}

#[derive(Clone, Debug, Default)]
struct VoiceClock {
    marks: Vec<Mark>,
    total_duration_ms: Option<u64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParsedSlideItem {
    #[serde(default)]
    id: String,
    #[serde(default)]
    lines: Vec<String>,
    #[serde(default)]
    build_steps: Option<u32>,
    #[serde(default)]
    text_only: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ParsedDeckDoc {
    #[serde(default)]
    slides: Vec<ParsedSlideItem>,
}

pub fn find_matching_part<'a, T>(
    parts: &'a [T],
    seg_id: &str,
    seg_role: Option<&str>,
    get_id: impl Fn(&T) -> &str,
    get_role: impl Fn(&T) -> Option<&str>,
) -> Option<&'a T> {
    parts
        .iter()
        .find(|p| get_id(p) == seg_id)
        .or_else(|| seg_role.and_then(|r| parts.iter().find(|p| get_role(p) == Some(r))))
}

fn select_input_blob<'a>(
    make: &'a Make<'_>,
    role: &str,
    preferred_output_roles: &[&str],
    context: &str,
) -> Result<&'a InputBlob> {
    let blobs = make
        .inputs
        .get(role)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| Refusal::invalid(format!("unknown {context} role {role:?}")))?;
    for wanted in preferred_output_roles {
        if let Some(json_hit) = blobs.iter().find(|b| {
            b.output.as_ref().is_some_and(|o| o.role == *wanted)
                && b.descriptor.media_type == "application/json"
        }) {
            return Ok(json_hit);
        }
        if let Some(role_hit) = blobs
            .iter()
            .find(|b| b.output.as_ref().is_some_and(|o| o.role == *wanted))
        {
            return Ok(role_hit);
        }
    }
    Ok(&blobs[0])
}

fn preflight_validate(make: &Make<'_>, brief: &KeynoteBrief) -> Result<()> {
    // 1. Validate every referenced staged input exists and decodes cleanly before contracting parts.
    if let Some(r) = &brief.story_input {
        let b = select_input_blob(make, r, &["story"], "storyInput")?;
        let _ = parse_story_bytes(&b.bytes, &b.descriptor.media_type)?;
    }
    if let Some(r) = &brief.outline_input {
        let b = select_input_blob(make, r, &["outline"], "outlineInput")?;
        let _ = parse_outline_bytes(&b.bytes, &b.descriptor.media_type)?;
    }
    if let Some(r) = &brief.script_input {
        let b = select_input_blob(make, r, &["script"], "scriptInput")?;
        let _ = parse_script_bytes(&b.bytes, &b.descriptor.media_type)?;
    }
    if let Some(r) = &brief.voice_input {
        let _ = select_input_blob(make, r, &["audio"], "voiceInput")?;
    }
    if let Some(r) = &brief.deck_input {
        let _ = select_input_blob(make, r, &["document", "deck"], "deckInput")?;
    }
    for seg in &brief.segments {
        if let Some(r) = &seg.script_input {
            let b = select_input_blob(
                make,
                r,
                &["script"],
                &format!("segments[{:?}].scriptInput", seg.id),
            )?;
            let _ = parse_script_bytes(&b.bytes, &b.descriptor.media_type)?;
        }
        if let Some(r) = &seg.voice_input {
            let _ = select_input_blob(
                make,
                r,
                &["audio"],
                &format!("segments[{:?}].voiceInput", seg.id),
            )?;
        }
        if let Some(r) = &seg.deck_input {
            let _ = select_input_blob(
                make,
                r,
                &["document", "deck"],
                &format!("segments[{:?}].deckInput", seg.id),
            )?;
        }
    }

    // 2. Verify parts host availability and total spending shares against order approval & cost limit.
    let mut part_specs: Vec<(&str, &PartSpec)> = Vec::new();
    for (name, spec) in [
        ("storyPart", &brief.story_part),
        ("outlinePart", &brief.outline_part),
        ("scriptPart", &brief.script_part),
        ("voicePart", &brief.voice_part),
        ("deckPart", &brief.deck_part),
    ] {
        if let Some(sp) = spec {
            part_specs.push((name, sp));
        }
    }
    for seg in &brief.segments {
        for (name, spec) in [
            ("scriptPart", &seg.script_part),
            ("voicePart", &seg.voice_part),
            ("deckPart", &seg.deck_part),
        ] {
            if let Some(sp) = spec {
                part_specs.push((name, sp));
            }
        }
    }
    if !part_specs.is_empty() {
        let _ = require_parts_call(make, "contracted parts")?;
    }
    let mut total_share = Amount::parse("0")?;
    let mut any_spend = false;
    for (label, sp) in part_specs {
        let part_rough = sp.rough.unwrap_or(make.order.rough);
        if let Some(money) = sp.share_money()?
            && !money.amount.is_zero()
        {
            if part_rough {
                return Err(Refusal::invalid(format!(
                    "{label}: rough part cannot have non-zero share"
                )));
            }
            if money.currency != "USD" {
                return Err(Refusal::invalid(format!(
                    "{label}: non-zero share must use \"USD\""
                )));
            }
            any_spend = true;
            total_share = total_share
                .checked_add(&money.amount)
                .ok_or_else(|| Refusal::invalid("total part shares overflowed"))?;
        }
        if sp.model.is_some() {
            if part_rough {
                return Err(Refusal::invalid(format!(
                    "{label}: rough part cannot request a model"
                )));
            }
            any_spend = true;
        }
    }
    if any_spend && make.order.approval.is_none() {
        return Err(Refusal::needs_approval(
            ApprovalId::mint()?,
            "paid or model-backed part requires parent order approval",
        ));
    }
    if let Some(limit) = &make.order.limits.cost_limit {
        if (!limit.amount.is_zero() || !total_share.is_zero()) && limit.currency != "USD" {
            return Err(Refusal::invalid(format!(
                "order costLimit must use \"USD\", got {:?}",
                limit.currency
            )));
        }
        if !total_share.is_zero() && limit.amount.minus(&total_share).is_none() {
            return Err(Refusal::needs_approval(
                ApprovalId::mint()?,
                format!(
                    "sum of declared part shares ({} USD) exceeds order costLimit ({} USD)",
                    total_share.as_str(),
                    limit.amount.as_str()
                ),
            ));
        }
    }
    Ok(())
}

pub fn compile(make: &Make<'_>, style: &ResolvedKeynoteStyle) -> Result<CompiledKeynote> {
    let brief = KeynoteBrief::from_map(&make.order.brief, make.order.rough)?;
    preflight_validate(make, &brief)?;

    let staged_inputs = collect_inputs(make.inputs);
    let mut words: Vec<String> = make.person_words.iter().map(|n| n.text.clone()).collect();
    words.extend(style.entry_words.iter().cloned());

    let mut attached_parts = Vec::new();
    let mut omitted_parts = Vec::new();
    let (story_beats, story_part_ref) =
        resolve_story(make, &brief, style, &mut attached_parts, &mut omitted_parts)?;
    let (outline_parts, outline_part_ref) = resolve_outline(
        make,
        &brief,
        style,
        story_part_ref.as_ref(),
        &mut attached_parts,
        &mut omitted_parts,
    )?;

    // Run text.script before deck.slides because cgsd internally contracts text.short (cgst);
    // running them sequentially avoids contending on the shared cgst store write lock, while
    // deck.slides batches cleanly alongside audio.voiceover (cgsa).
    let (script_doc, script_part_ref, input_deck_doc) = resolve_script(
        make,
        &brief,
        style,
        outline_part_ref.as_ref(),
        story_part_ref.as_ref(),
        &outline_parts,
        &mut attached_parts,
        &mut omitted_parts,
    )?;
    let (voice_clock, part_deck_doc) = resolve_voice_and_deck(
        make,
        &brief,
        style,
        script_part_ref.as_ref(),
        script_doc.as_ref(),
        outline_part_ref.as_ref(),
        &outline_parts,
        &mut attached_parts,
        &mut omitted_parts,
    )?;
    let deck_doc = part_deck_doc.or(input_deck_doc);

    let (seg_script_works, seg_voice_works, mut seg_deck_works) = resolve_segment_parts(
        make,
        &brief,
        style,
        &outline_parts,
        outline_part_ref.as_ref(),
        &mut attached_parts,
        &mut omitted_parts,
    )?;
    for seg in &brief.segments {
        if style.keynote.visual_channel != "none"
            && let Some(role) = &seg.deck_input
        {
            let blob = select_input_blob(make, role, &["document", "deck"], "deckInput")?;
            seg_deck_works.insert(seg.id.clone(), parse_deck_bytes(&blob.bytes, &[]));
        }
    }

    let built = build_timeline(
        make,
        &brief,
        style,
        &story_beats,
        &outline_parts,
        &script_doc,
        &voice_clock,
        &deck_doc,
        &seg_script_works,
        &seg_voice_works,
        &seg_deck_works,
    )?;
    let segments = built.segments;
    let marks = built.marks;
    let total_duration_ms = built.total_duration_ms;
    let total_words = built.total_words;
    let slide_count = built.slide_count;
    let has_slide_content = built.has_slide_content;

    let target_duration_ms = brief
        .target_duration_minutes
        .or(style.keynote.duration_minutes)
        .map(|m| (m * 60_000.0).round() as u64);

    let language = make
        .order
        .language
        .clone()
        .or_else(|| style.tone.language_tag.clone())
        .or_else(|| style.voice.languages.first().cloned());

    let staging = TimelineStaging {
        cast: style.keynote.cast.clone(),
        speaker_place: (style.keynote.framing != "off-camera")
            .then(|| style.keynote.speaker_place.clone()),
        framing: style.keynote.framing.clone(),
        visual_channel: style.keynote.visual_channel.clone(),
        advance: style.keynote.advance.clone(),
        turn_style: style.keynote.turn_style.clone(),
        prompting: style.keynote.prompting.clone(),
        audience_turn: style.keynote.audience_turn.clone(),
        character: style.keynote.character.clone(),
        signature: style.keynote.signature.clone(),
        never: style.keynote.never.clone(),
    };

    let brand_imprint = BrandImprint {
        display_name: style.brand.display_name.clone(),
        slogan: style.brand.slogan.clone(),
        short_name: style.brand.short_name.clone(),
    };

    let plan = TimelinePlan {
        contract: CONTRACT,
        kind: make.order.kind.clone(),
        rough: make.order.rough,
        title: format_text(&brief.title, style),
        subtitle: brief
            .subtitle
            .as_deref()
            .map(|s| apply_prefer_words(s, &style.tone.prefer_words)),
        summary: apply_prefer_words(&brief.summary, &style.tone.prefer_words),
        occasion: brief.occasion.clone(),
        venue: brief.venue.clone(),
        speaker: brief.speaker.clone(),
        date: brief.date.clone(),
        language,
        total_duration_ms,
        target_duration_ms,
        total_words,
        slide_count,
        has_slide_content,
        staging,
        brand_imprint,
        segments,
        parts: attached_parts,
        omitted_parts,
        inputs: staged_inputs,
        design: style.design_json(),
        words,
    };

    Ok(CompiledKeynote {
        plan,
        marks,
        brief_alt: brief.alt.clone(),
        people: brief.people.clone(),
    })
}

fn format_text(raw: &str, style: &ResolvedKeynoteStyle) -> String {
    let swapped = apply_prefer_words(raw, &style.tone.prefer_words);
    format_heading(&swapped, &style.tone.heading_case)
}

/// Applies case-insensitive whole-word `prefer-words` swaps to generated text, skipping tokens
/// already equal to `prefer`.
pub fn apply_prefer_words(text: &str, swaps: &[WordSwap]) -> String {
    let mut out = text.to_owned();
    for swap in swaps {
        if swap.avoid.is_empty() || swap.avoid.eq_ignore_ascii_case(&swap.prefer) {
            continue;
        }
        out = replace_whole_word_ci(&out, &swap.avoid, &swap.prefer);
    }
    out
}

fn replace_whole_word_ci(text: &str, needle: &str, replacement: &str) -> String {
    let needle_lower: Vec<char> = needle.chars().flat_map(char::to_lowercase).collect();
    if needle_lower.is_empty() {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut idx = 0usize;

    while idx < chars.len() {
        let (byte_start, ch) = chars[idx];
        let prev_is_word =
            idx > 0 && (chars[idx - 1].1.is_alphanumeric() || chars[idx - 1].1 == '_');
        if !prev_is_word && let Some(end_idx) = match_ci_at(&chars, idx, &needle_lower) {
            let next_is_word = end_idx < chars.len()
                && (chars[end_idx].1.is_alphanumeric() || chars[end_idx].1 == '_');
            if !next_is_word {
                let byte_end = if end_idx < chars.len() {
                    chars[end_idx].0
                } else {
                    text.len()
                };
                let matched = &text[byte_start..byte_end];
                if matched.eq_ignore_ascii_case(replacement) {
                    out.push_str(matched);
                } else {
                    out.push_str(replacement);
                }
                idx = end_idx;
                continue;
            }
        }
        out.push(ch);
        idx += 1;
    }
    out
}

fn match_ci_at(chars: &[(usize, char)], start: usize, needle_lower: &[char]) -> Option<usize> {
    let mut pos = start;
    let mut n_idx = 0usize;
    while n_idx < needle_lower.len() {
        let (_, ch) = *chars.get(pos)?;
        for lc in ch.to_lowercase() {
            if needle_lower.get(n_idx) != Some(&lc) {
                return None;
            }
            n_idx += 1;
        }
        pos += 1;
    }
    Some(pos)
}

const AP_MINOR_WORDS: [&str; 20] = [
    "a", "an", "and", "as", "at", "but", "by", "for", "in", "nor", "of", "on", "or", "per", "so",
    "the", "to", "up", "via", "yet",
];

const CHICAGO_MINOR_WORDS: [&str; 28] = [
    "a", "an", "and", "as", "at", "but", "by", "for", "from", "in", "into", "near", "nor", "of",
    "off", "on", "onto", "or", "over", "per", "so", "the", "through", "to", "under", "up", "upon",
    "with",
];

/// Formats a heading string according to `cdst.heading-case` aligned with `cgs-tone`.
pub fn format_heading(text: &str, heading_case: &str) -> String {
    match heading_case {
        "upper" => text.to_uppercase(),
        "title-ap" | "title-chicago" => {
            let minor: &[&str] = if heading_case == "title-ap" {
                &AP_MINOR_WORDS
            } else {
                &CHICAGO_MINOR_WORDS
            };
            let raw_tokens: Vec<&str> = text.split_whitespace().collect();
            let total = raw_tokens.len();
            let mut after_sep = false;
            raw_tokens
                .into_iter()
                .enumerate()
                .map(|(idx, tok)| {
                    let is_edge = idx == 0 || idx + 1 == total || after_sep;
                    after_sep = tok.trim_end().ends_with([':', '—', '–']);
                    let trimmed = tok.trim_matches(|c: char| !c.is_alphanumeric());
                    let lower = trimmed.to_ascii_lowercase();
                    if !is_edge && minor.contains(&lower.as_str()) {
                        tok.to_lowercase()
                    } else if tok.chars().all(|c| !c.is_alphabetic() || c.is_uppercase())
                        && trimmed.len() >= 2
                    {
                        tok.to_owned()
                    } else {
                        capitalize_word(tok)
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        }
        "sentence" => normalize_sentence_heading(text),
        _ => text.to_owned(),
    }
}

fn normalize_sentence_heading(text: &str) -> String {
    let raw_tokens: Vec<&str> = text.split_whitespace().collect();
    if raw_tokens.is_empty() {
        return String::new();
    }
    let has_mixed_case = raw_tokens
        .iter()
        .any(|w| w.chars().any(char::is_uppercase) && w.chars().any(char::is_lowercase));
    let upper_word_count = raw_tokens
        .iter()
        .filter(|w| {
            let alpha_count = w.chars().filter(|c| c.is_alphabetic()).count();
            alpha_count >= 2 && w.chars().all(|c| !c.is_alphabetic() || c.is_uppercase())
        })
        .count();
    let shout_heading = !has_mixed_case
        && (upper_word_count >= 2
            || (raw_tokens.len() == 1
                && upper_word_count == 1
                && raw_tokens[0].chars().filter(|c| c.is_alphabetic()).count() >= 5));

    raw_tokens
        .into_iter()
        .enumerate()
        .map(|(idx, tok)| {
            let trimmed = tok.trim_matches(|c: char| !c.is_alphanumeric());
            let is_acronym =
                tok.chars().all(|c| !c.is_alphabetic() || c.is_uppercase()) && trimmed.len() >= 2;
            if shout_heading {
                if idx == 0 {
                    capitalize_word(tok)
                } else {
                    tok.to_lowercase()
                }
            } else if idx == 0 {
                if is_acronym {
                    tok.to_owned()
                } else {
                    uppercase_first_alpha(tok)
                }
            } else {
                let lower = trimmed.to_ascii_lowercase();
                if CHICAGO_MINOR_WORDS.contains(&lower.as_str()) && !is_acronym {
                    tok.to_lowercase()
                } else {
                    tok.to_owned()
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn uppercase_first_alpha(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut seen_alpha = false;
    for ch in word.chars() {
        if !seen_alpha && ch.is_alphabetic() {
            seen_alpha = true;
            for uc in ch.to_uppercase() {
                out.push(uc);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn capitalize_word(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut seen_alpha = false;
    for ch in word.chars() {
        if !seen_alpha && ch.is_alphabetic() {
            seen_alpha = true;
            for uc in ch.to_uppercase() {
                out.push(uc);
            }
        } else {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
        }
    }
    out
}

fn collect_inputs(inputs: &BTreeMap<String, Vec<InputBlob>>) -> Vec<PlanInput> {
    let mut out = Vec::new();
    for (role, blobs) in inputs {
        for blob in blobs {
            out.push(PlanInput {
                role: blob
                    .output
                    .as_ref()
                    .map(|o| format!("{role}:{}", o.role))
                    .unwrap_or_else(|| role.clone()),
                media_type: blob.descriptor.media_type.clone(),
                digest: blob.descriptor.digest.to_string(),
            });
        }
    }
    out
}

fn ensure_rights(brief_map: &mut Map<String, Value>, rights: &BriefRights) {
    if !brief_map.contains_key("rights") {
        let r = json!({
            "holder": rights.holder,
            "license": rights.license,
            "territories": rights.territories,
            "audience": rights.audience,
        });
        brief_map.insert("rights".to_owned(), r);
    }
}

fn build_part_order(
    make: &Make<'_>,
    kind: &str,
    spec: &PartSpec,
    style: &ResolvedKeynoteStyle,
    seg_cdsk_part: Option<&KeynotePartGuidance>,
    mut brief_map: Map<String, Value>,
    rights: &BriefRights,
) -> Result<PartOrder> {
    ensure_rights(&mut brief_map, rights);

    let mut po = PartOrder::new(&spec.role, kind).with_brief(brief_map);

    let deck_ref = seg_cdsk_part
        .and_then(|p| p.part_deck.as_deref())
        .or(style.keynote.deck_ref.as_deref())
        .filter(|_| style.keynote.visual_channel != "none");
    let story_ref = seg_cdsk_part
        .and_then(|p| p.part_story.as_deref())
        .or(style.keynote.story_ref.as_deref());
    let motion_ref = seg_cdsk_part
        .and_then(|p| p.part_motion.as_deref())
        .or(style.keynote.motion_ref.as_deref());
    let sound_ref = seg_cdsk_part
        .and_then(|p| p.part_sound.as_deref())
        .or(style.keynote.sound_ref.as_deref());
    let voice_ref = seg_cdsk_part
        .and_then(|p| p.part_voice.as_deref())
        .or(style.keynote.voice_ref.as_deref());
    let tone_ref = seg_cdsk_part
        .and_then(|p| p.part_tone.as_deref())
        .or(style.keynote.tone_ref.as_deref());
    let outline_ref = style.keynote.outline_ref.as_deref();

    let relevant_refs: &[(&str, Option<&str>)] = match kind {
        "story.arc" => &[("story", story_ref), ("tone", tone_ref)],
        "outline.plan" => &[
            ("outline", outline_ref),
            ("story", story_ref),
            ("tone", tone_ref),
        ],
        "text.script" => &[
            ("tone", tone_ref),
            ("outline", outline_ref),
            ("story", story_ref),
            ("voice", voice_ref),
        ],
        "audio.voiceover" => &[
            ("voice", voice_ref),
            ("tone", tone_ref),
            ("sound", sound_ref),
        ],
        "deck.slides" => &[
            ("deck", deck_ref),
            ("motion", motion_ref),
            ("tone", tone_ref),
        ],
        _ => &[],
    };
    for &(cat, name_opt) in relevant_refs {
        if let Some(name) = name_opt
            && !spec.entries.contains_key(cat)
        {
            po = po.with_entry(cat, name);
        }
    }
    for (cat, expr) in &spec.entries {
        po = po.with_entry(cat, expr);
    }
    if let Some(w) = &spec.words {
        po = po.with_words(w);
    } else if let Some(w) = &make.order.words {
        po = po.with_words(w);
    }
    if let Some(share) = spec.share_money()? {
        po = po.with_share(share);
    }
    if let Some(m) = &spec.model {
        po = po.with_model(m);
    }
    if let Some(t) = &spec.tier {
        po = po.with_tier(t);
    }
    if spec.rough.unwrap_or(make.order.rough) {
        po = po.rough();
    }
    if spec.optional {
        po = po.optional();
    }
    Ok(po)
}

fn check_part_not_rough(make: &Make<'_>, pw: &PartWork, label: &str) -> Result<()> {
    if !make.order.rough && pw.info.rough {
        return Err(Refusal::invalid(format!(
            "finished keynote.talk cannot embed rough {label} part {:?}",
            pw.role
        )));
    }
    Ok(())
}

fn require_parts_call<'a>(make: &'a Make<'a>, what: &str) -> Result<&'a PartsCall<'a>> {
    make.parts.ok_or_else(|| {
        Refusal::unavailable(format!(
            "brief contracts {what} via make.parts, but host gave no route list (--routes)"
        ))
    })
}

type PartHandle = Option<(String, VersionRef)>;

struct BuiltTimeline {
    segments: Vec<TimelineSegment>,
    marks: Vec<Mark>,
    total_duration_ms: u64,
    total_words: u32,
    slide_count: u32,
    has_slide_content: bool,
}

fn record_missing_parts(
    missing: &BTreeMap<String, Refusal>,
    kind_lookup: impl Fn(&str) -> &'static str,
    omitted_parts: &mut Vec<OmittedPart>,
) {
    for (role, err) in missing {
        omitted_parts.push(OmittedPart {
            role: role.clone(),
            kind: kind_lookup(role).to_owned(),
            reason: err.reason.clone(),
        });
    }
}

fn resolve_story(
    make: &Make<'_>,
    brief: &KeynoteBrief,
    style: &ResolvedKeynoteStyle,
    attached_parts: &mut Vec<AttachedPart>,
    omitted_parts: &mut Vec<OmittedPart>,
) -> Result<(Vec<ParsedStoryBeat>, PartHandle)> {
    if let Some(sp) = &brief.story_part {
        let mut bm = sp.brief.clone();
        if !bm.contains_key("title") {
            bm.insert("title".to_owned(), json!(brief.title));
        }
        if !bm.contains_key("premise") {
            bm.insert("premise".to_owned(), json!(brief.summary));
        }
        let po = build_part_order(make, "story.arc", sp, style, None, bm, &brief.rights)?
            .with_need_mark("beat", Some(MarkKind::Place));
        let call = require_parts_call(make, "storyPart")?;
        let results = call.order(&[po])?;
        record_missing_parts(&results.missing, |_| "story.arc", omitted_parts);
        if let Some(pw) = results.works.get(&sp.role) {
            check_part_not_rough(make, pw, "story.arc")?;
            let out = pw
                .info
                .outputs
                .iter()
                .find(|o| o.role == "story")
                .or_else(|| pw.info.outputs.first())
                .ok_or_else(|| {
                    Refusal::unavailable(format!("story part {:?} produced no output", sp.role))
                })?;
            let bytes = pw.read_output(&out.role)?;
            attached_parts.push(AttachedPart {
                role: sp.role.clone(),
                kind: "story.arc".to_owned(),
                work: pw.work.clone(),
                version: pw.version,
                rough: pw.info.rough,
                media_type: out.descriptor.media_type.clone(),
                marks_count: pw.marks.len(),
            });
            let beats = parse_story_bytes(&bytes, &out.descriptor.media_type)?;
            return Ok((beats, Some((sp.role.clone(), pw.version_ref()))));
        }
    } else if let Some(role) = &brief.story_input {
        let blob = select_input_blob(make, role, &["story"], "storyInput")?;
        let beats = parse_story_bytes(&blob.bytes, &blob.descriptor.media_type)?;
        return Ok((beats, None));
    }
    Ok((Vec::new(), None))
}

fn parse_story_bytes(bytes: &[u8], media_type: &str) -> Result<Vec<ParsedStoryBeat>> {
    let text = std::str::from_utf8(bytes)
        .map_err(|e| Refusal::invalid(format!("story input is not UTF-8: {e}")))?;
    if media_type == "application/json" || text.trim_start().starts_with('{') {
        let doc: ParsedStoryDoc = serde_json::from_str(text)
            .map_err(|e| Refusal::invalid(format!("story JSON invalid: {e}")))?;
        return Ok(doc.beats);
    }
    let mut beats = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        if let Some(title) = line.trim().strip_prefix("## ") {
            beats.push(ParsedStoryBeat {
                id: format!("beat-{}", idx + 1),
                title: title.trim().to_owned(),
                turn: None,
                feel: None,
            });
        }
    }
    Ok(beats)
}

fn resolve_outline(
    make: &Make<'_>,
    brief: &KeynoteBrief,
    style: &ResolvedKeynoteStyle,
    story_part: Option<&(String, VersionRef)>,
    attached_parts: &mut Vec<AttachedPart>,
    omitted_parts: &mut Vec<OmittedPart>,
) -> Result<(Vec<ParsedOutlinePart>, PartHandle)> {
    if let Some(op) = &brief.outline_part {
        let mut bm = op.brief.clone();
        if !bm.contains_key("topic") {
            bm.insert("topic".to_owned(), json!(brief.summary));
        }
        if !bm.contains_key("title") {
            bm.insert("title".to_owned(), json!(brief.title));
        }
        let mut po = build_part_order(make, "outline.plan", op, style, None, bm, &brief.rights)?
            .with_need_mark("part", Some(MarkKind::Place));
        if let Some((s_role, _s_ref)) = story_part {
            po = po.with_mark_dep(Some(s_role), "beat");
        }
        let call = require_parts_call(make, "outlinePart")?;
        let results = call.order(&[po])?;
        record_missing_parts(&results.missing, |_| "outline.plan", omitted_parts);
        if let Some(pw) = results.works.get(&op.role) {
            check_part_not_rough(make, pw, "outline.plan")?;
            let out = pw
                .info
                .outputs
                .iter()
                .find(|o| o.role == "outline")
                .or_else(|| pw.info.outputs.first())
                .ok_or_else(|| {
                    Refusal::unavailable(format!("outline part {:?} produced no output", op.role))
                })?;
            let bytes = pw.read_output(&out.role)?;
            attached_parts.push(AttachedPart {
                role: op.role.clone(),
                kind: "outline.plan".to_owned(),
                work: pw.work.clone(),
                version: pw.version,
                rough: pw.info.rough,
                media_type: out.descriptor.media_type.clone(),
                marks_count: pw.marks.len(),
            });
            let parts = parse_outline_bytes(&bytes, &out.descriptor.media_type)?;
            return Ok((parts, Some((op.role.clone(), pw.version_ref()))));
        }
    } else if let Some(role) = &brief.outline_input {
        let blob = select_input_blob(make, role, &["outline"], "outlineInput")?;
        let parts = parse_outline_bytes(&blob.bytes, &blob.descriptor.media_type)?;
        return Ok((parts, None));
    }
    Ok((Vec::new(), None))
}

fn parse_outline_bytes(bytes: &[u8], media_type: &str) -> Result<Vec<ParsedOutlinePart>> {
    let text = std::str::from_utf8(bytes)
        .map_err(|e| Refusal::invalid(format!("outline input is not UTF-8: {e}")))?;
    if media_type == "application/json" || text.trim_start().starts_with('{') {
        let doc: ParsedOutlineDoc = serde_json::from_str(text)
            .map_err(|e| Refusal::invalid(format!("outline JSON invalid: {e}")))?;
        return Ok(doc.parts);
    }
    let mut parts = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix('#') {
            let hashes = 1 + rest.chars().take_while(|c| *c == '#').count();
            let title = rest.trim_start_matches('#').trim();
            if !title.is_empty() {
                parts.push(ParsedOutlinePart {
                    id: slug_or(title, format!("part-{}", idx + 1)),
                    about: title.to_owned(),
                    level: Some(u32::try_from(hashes.saturating_sub(1).max(1)).unwrap_or(1)),
                    ..ParsedOutlinePart::default()
                });
            }
        }
    }
    Ok(parts)
}

fn build_script_part_order(
    make: &Make<'_>,
    sp: &PartSpec,
    brief: &KeynoteBrief,
    style: &ResolvedKeynoteStyle,
    outline_part: Option<&(String, VersionRef)>,
    story_part: Option<&(String, VersionRef)>,
    outline_parts: &[ParsedOutlinePart],
) -> Result<PartOrder> {
    let mut bm = sp.brief.clone();
    if !bm.contains_key("topic") {
        bm.insert("topic".to_owned(), json!(brief.title));
    }
    if !outline_parts.is_empty() && !bm.contains_key("beats") {
        let beats: Vec<String> = outline_parts.iter().map(|p| p.about.clone()).collect();
        bm.insert("beats".to_owned(), json!(beats));
    }
    let mut po = build_part_order(make, "text.script", sp, style, None, bm, &brief.rights)?
        .with_need_mark("line", Some(MarkKind::Place));
    if let Some((o_role, _o_ref)) = outline_part {
        po = po.with_mark_dep(Some(o_role), "part");
    }
    if let Some((s_role, _)) = story_part {
        po = po.with_mark_dep(Some(s_role), "beat");
    }
    Ok(po)
}

fn default_deck_slides(brief: &KeynoteBrief, outline_parts: &[ParsedOutlinePart]) -> Value {
    let mut slides = Vec::new();
    if !brief.segments.is_empty() {
        for seg in &brief.segments {
            if seg.screen.as_deref() == Some("off") {
                continue;
            }
            slides.push(json!({
                "id": seg.slide_id.clone().unwrap_or_else(|| seg.id.clone()),
                "layout": "statement",
                "title": seg.title,
                "statement": { "text": seg.title }
            }));
        }
    } else if !outline_parts.is_empty() {
        for op in outline_parts {
            slides.push(json!({
                "id": op.id,
                "layout": "statement",
                "title": op.about,
                "statement": { "text": op.about }
            }));
        }
    }
    if slides.is_empty() {
        slides.push(json!({
            "id": "cover",
            "layout": "statement",
            "title": brief.title,
            "statement": { "text": brief.summary }
        }));
    }
    Value::Array(slides)
}

fn build_deck_part_order(
    make: &Make<'_>,
    dp: &PartSpec,
    brief: &KeynoteBrief,
    style: &ResolvedKeynoteStyle,
    outline_part: Option<&(String, VersionRef)>,
    outline_parts: &[ParsedOutlinePart],
) -> Result<PartOrder> {
    let mut bm = dp.brief.clone();
    if !bm.contains_key("title") {
        bm.insert("title".to_owned(), json!(brief.title));
    }
    if !bm.contains_key("summary") {
        bm.insert("summary".to_owned(), json!(brief.summary));
    }
    let part_rough = dp.rough.unwrap_or(make.order.rough);
    if !part_rough
        && !bm.contains_key("slides")
        && !bm.contains_key("outlinePart")
        && !bm.contains_key("documentPatch")
    {
        bm.insert(
            "slides".to_owned(),
            default_deck_slides(brief, outline_parts),
        );
    }
    let mut po = build_part_order(make, "deck.slides", dp, style, None, bm, &brief.rights)?
        .with_need_mark("slide", None);
    if let Some((o_role, _o_ref)) = outline_part {
        po = po.with_mark_dep(Some(o_role), "part");
    }
    Ok(po)
}

fn absorb_script_work(
    make: &Make<'_>,
    role: &str,
    pw: &PartWork,
    attached_parts: &mut Vec<AttachedPart>,
) -> Result<(ParsedScriptDoc, (String, VersionRef))> {
    check_part_not_rough(make, pw, "text.script")?;
    let out = pw
        .info
        .outputs
        .iter()
        .find(|o| o.role == "script")
        .or_else(|| pw.info.outputs.first())
        .ok_or_else(|| Refusal::unavailable(format!("script part {role:?} produced no output")))?;
    let bytes = pw.read_output(&out.role)?;
    attached_parts.push(AttachedPart {
        role: role.to_owned(),
        kind: "text.script".to_owned(),
        work: pw.work.clone(),
        version: pw.version,
        rough: pw.info.rough,
        media_type: out.descriptor.media_type.clone(),
        marks_count: pw.marks.len(),
    });
    let doc = parse_script_bytes(&bytes, &out.descriptor.media_type)?;
    Ok((doc, (role.to_owned(), pw.version_ref())))
}

fn absorb_deck_work(
    make: &Make<'_>,
    role: &str,
    pw: &PartWork,
    attached_parts: &mut Vec<AttachedPart>,
) -> Result<ParsedDeckDoc> {
    check_part_not_rough(make, pw, "deck.slides")?;
    let out = pw
        .info
        .outputs
        .iter()
        .find(|o| o.role == "document")
        .or_else(|| pw.info.outputs.iter().find(|o| o.role == "deck"))
        .or_else(|| pw.info.outputs.first())
        .ok_or_else(|| Refusal::unavailable(format!("deck part {role:?} produced no output")))?;
    let bytes = pw.read_output(&out.role)?;
    attached_parts.push(AttachedPart {
        role: role.to_owned(),
        kind: "deck.slides".to_owned(),
        work: pw.work.clone(),
        version: pw.version,
        rough: pw.info.rough,
        media_type: out.descriptor.media_type.clone(),
        marks_count: pw.marks.len(),
    });
    Ok(parse_deck_bytes(&bytes, &pw.marks))
}

#[allow(clippy::too_many_arguments)]
fn resolve_script(
    make: &Make<'_>,
    brief: &KeynoteBrief,
    style: &ResolvedKeynoteStyle,
    outline_part: Option<&(String, VersionRef)>,
    story_part: Option<&(String, VersionRef)>,
    outline_parts: &[ParsedOutlinePart],
    attached_parts: &mut Vec<AttachedPart>,
    omitted_parts: &mut Vec<OmittedPart>,
) -> Result<(Option<ParsedScriptDoc>, PartHandle, Option<ParsedDeckDoc>)> {
    let mut script_doc = None;
    let mut script_handle = None;
    let mut deck_doc = None;

    if let Some(role) = &brief.script_input {
        let blob = select_input_blob(make, role, &["script"], "scriptInput")?;
        script_doc = Some(parse_script_bytes(
            &blob.bytes,
            &blob.descriptor.media_type,
        )?);
    }
    if style.keynote.visual_channel != "none"
        && let Some(role) = &brief.deck_input
    {
        let blob = select_input_blob(make, role, &["document", "deck"], "deckInput")?;
        deck_doc = Some(parse_deck_bytes(&blob.bytes, &[]));
    }

    if let Some(sp) = &brief.script_part {
        let po = build_script_part_order(
            make,
            sp,
            brief,
            style,
            outline_part,
            story_part,
            outline_parts,
        )?;
        let call = require_parts_call(make, "scriptPart")?;
        let results = call.order(&[po])?;
        record_missing_parts(&results.missing, |_| "text.script", omitted_parts);
        if let Some(pw) = results.works.get(&sp.role) {
            let (doc, h) = absorb_script_work(make, &sp.role, pw, attached_parts)?;
            script_doc = Some(doc);
            script_handle = Some(h);
        }
    }
    Ok((script_doc, script_handle, deck_doc))
}

fn script_doc_text(doc: &ParsedScriptDoc) -> Option<String> {
    let s: String = doc
        .lines
        .iter()
        .map(|l| l.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    (!s.trim().is_empty()).then_some(s)
}

#[allow(clippy::too_many_arguments)]
fn resolve_voice_and_deck(
    make: &Make<'_>,
    brief: &KeynoteBrief,
    style: &ResolvedKeynoteStyle,
    script_part: Option<&(String, VersionRef)>,
    script_doc: Option<&ParsedScriptDoc>,
    outline_part: Option<&(String, VersionRef)>,
    outline_parts: &[ParsedOutlinePart],
    attached_parts: &mut Vec<AttachedPart>,
    omitted_parts: &mut Vec<OmittedPart>,
) -> Result<(Option<VoiceClock>, Option<ParsedDeckDoc>)> {
    let mut voice_clock = None;
    let mut deck_doc = None;

    if let Some(role) = &brief.voice_input {
        let blob = select_input_blob(make, role, &["audio"], "voiceInput")?;
        let dur = blob.output.as_ref().and_then(|o| o.duration_ms);
        voice_clock = Some(VoiceClock {
            marks: Vec::new(),
            total_duration_ms: dur,
        });
    }

    let mut orders = Vec::new();
    if let Some(vp) = &brief.voice_part {
        let mut bm = vp.brief.clone();
        if !bm.contains_key("title") {
            bm.insert("title".to_owned(), json!(brief.title));
        }
        if !bm.contains_key("text") {
            let from_script = script_doc.and_then(script_doc_text);
            if let Some(script_text) = from_script {
                bm.insert("text".to_owned(), json!(script_text));
            } else if script_part.is_none()
                && brief.script_input.is_none()
                && make.inputs.get("script").is_none()
            {
                let spoken: String = brief
                    .segments
                    .iter()
                    .flat_map(|s| s.lines.iter().map(|l| l.text.as_str()))
                    .collect::<Vec<_>>()
                    .join(" ");
                let text_fallback = if spoken.trim().is_empty() {
                    brief.summary.clone()
                } else {
                    spoken
                };
                bm.insert("text".to_owned(), json!(text_fallback));
            }
        }
        let mut po = build_part_order(make, "audio.voiceover", vp, style, None, bm, &brief.rights)?
            .with_need_mark("line", Some(MarkKind::Time));
        if let Some((sc_role, _sc_ref)) = script_part {
            po = po.with_mark_dep(Some(sc_role), "line");
        }
        orders.push(po);
    }
    if style.keynote.visual_channel == "none"
        && let Some(dp) = &brief.deck_part
    {
        omitted_parts.push(OmittedPart {
            role: dp.role.clone(),
            kind: "deck.slides".to_owned(),
            reason: "visual-channel is none".to_owned(),
        });
    } else if let Some(dp) = &brief.deck_part {
        orders.push(build_deck_part_order(
            make,
            dp,
            brief,
            style,
            outline_part,
            outline_parts,
        )?);
    }

    if !orders.is_empty() {
        let call = require_parts_call(make, "voicePart/deckPart")?;
        let results = call.order(&orders)?;
        record_missing_parts(
            &results.missing,
            |r| {
                if brief.voice_part.as_ref().is_some_and(|vp| vp.role == r) {
                    "audio.voiceover"
                } else {
                    "deck.slides"
                }
            },
            omitted_parts,
        );
        if let Some(vp) = &brief.voice_part
            && let Some(pw) = results.works.get(&vp.role)
        {
            check_part_not_rough(make, pw, "audio.voiceover")?;
            let out = pw
                .info
                .outputs
                .iter()
                .find(|o| o.role == "audio")
                .or_else(|| pw.info.outputs.first())
                .ok_or_else(|| {
                    Refusal::unavailable(format!("voice part {:?} produced no output", vp.role))
                })?;
            attached_parts.push(AttachedPart {
                role: vp.role.clone(),
                kind: "audio.voiceover".to_owned(),
                work: pw.work.clone(),
                version: pw.version,
                rough: pw.info.rough,
                media_type: out.descriptor.media_type.clone(),
                marks_count: pw.marks.len(),
            });
            voice_clock = Some(VoiceClock {
                marks: pw.marks.clone(),
                total_duration_ms: out.duration_ms,
            });
        }
        if style.keynote.visual_channel != "none"
            && let Some(dp) = &brief.deck_part
            && let Some(pw) = results.works.get(&dp.role)
        {
            deck_doc = Some(absorb_deck_work(make, &dp.role, pw, attached_parts)?);
        }
    }
    Ok((voice_clock, deck_doc))
}

fn parse_script_bytes(bytes: &[u8], media_type: &str) -> Result<ParsedScriptDoc> {
    let text = std::str::from_utf8(bytes)
        .map_err(|e| Refusal::invalid(format!("script input is not UTF-8: {e}")))?;
    if media_type == "application/json" || text.trim_start().starts_with('{') {
        let doc: ParsedScriptDoc = serde_json::from_str(text)
            .map_err(|e| Refusal::invalid(format!("script JSON invalid: {e}")))?;
        return Ok(doc);
    }
    let lines = text
        .lines()
        .enumerate()
        .filter_map(|(i, l)| {
            let trimmed = l.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(ParsedScriptLine {
                    id: format!("line-{}", i + 1),
                    speaker: "Speaker".to_owned(),
                    text: trimmed.to_owned(),
                    pause_before_ms: None,
                    pause_after_ms: None,
                    duration_ms: None,
                })
            }
        })
        .collect();
    Ok(ParsedScriptDoc {
        pace_wpm: None,
        lines,
    })
}

fn parse_deck_bytes(bytes: &[u8], marks: &[Mark]) -> ParsedDeckDoc {
    if let Ok(text) = std::str::from_utf8(bytes)
        && let Ok(doc) = serde_json::from_str::<ParsedDeckDoc>(text)
        && !doc.slides.is_empty()
    {
        return doc;
    }
    let has_named = marks
        .iter()
        .any(|m| m.id.starts_with("slide:") || m.id.starts_with("slide-"));
    let mut slides = Vec::new();
    for m in marks {
        let is_slide_mark = if has_named {
            m.id.starts_with("slide:") || m.id.starts_with("slide-")
        } else {
            m.id == "slide"
        };
        if is_slide_mark {
            let slide_id = m.id.strip_prefix("slide:").unwrap_or(&m.id).to_owned();
            let bs_exact = format!("build-step:{slide_id}");
            let bs_prefix = format!("build-step:{slide_id}:");
            let bs_count = u32::try_from(
                marks
                    .iter()
                    .filter(|bm| bm.id == bs_exact || bm.id.starts_with(&bs_prefix))
                    .count(),
            )
            .ok()
            .filter(|n| *n > 0);
            slides.push(ParsedSlideItem {
                id: slide_id,
                lines: Vec::new(),
                build_steps: bs_count.or_else(|| {
                    (!has_named)
                        .then(|| m.length.and_then(|n| u32::try_from(n).ok()))
                        .flatten()
                }),
                text_only: None,
            });
        }
    }
    ParsedDeckDoc { slides }
}

type SegPartMap<T> = BTreeMap<String, T>;

#[allow(clippy::too_many_arguments)]
fn resolve_segment_parts(
    make: &Make<'_>,
    brief: &KeynoteBrief,
    style: &ResolvedKeynoteStyle,
    outline_parts: &[ParsedOutlinePart],
    outline_part: Option<&(String, VersionRef)>,
    attached_parts: &mut Vec<AttachedPart>,
    omitted_parts: &mut Vec<OmittedPart>,
) -> Result<(
    SegPartMap<ParsedScriptDoc>,
    SegPartMap<VoiceClock>,
    SegPartMap<ParsedDeckDoc>,
)> {
    let mut orders = Vec::new();
    enum KindTag {
        Script(String),
        Voice(String),
        Deck(String),
    }
    let mut tags: BTreeMap<String, KindTag> = BTreeMap::new();

    for seg in &brief.segments {
        let seg_cdsk = find_matching_part(
            &style.keynote.parts,
            &seg.id,
            seg.role.as_deref(),
            |p| &p.id,
            |p| p.role.as_deref(),
        );
        let seg_outline = find_matching_part(
            outline_parts,
            &seg.id,
            seg.role.as_deref(),
            |p| &p.id,
            |p| p.role.as_deref(),
        );
        let attach_outline = |po: PartOrder| -> PartOrder {
            if let Some((o_role, _o_ref)) = outline_part {
                po.with_mark_dep(Some(o_role), "part")
            } else {
                po
            }
        };

        if let Some(sp) = &seg.script_part {
            let mut bm = sp.brief.clone();
            if !bm.contains_key("topic") {
                bm.insert("topic".to_owned(), json!(seg.title));
            }
            if let Some(op) = seg_outline
                && !op.beats.is_empty()
                && !bm.contains_key("beats")
            {
                bm.insert("beats".to_owned(), json!(op.beats));
            }
            let po = build_part_order(make, "text.script", sp, style, seg_cdsk, bm, &brief.rights)?
                .with_need_mark("line", Some(MarkKind::Place));
            let po = attach_outline(po);
            tags.insert(sp.role.clone(), KindTag::Script(seg.id.clone()));
            orders.push(po);
        }
        // Only batch segment voice_part immediately when there is no segment script_part on the
        // same segment; otherwise run voice_part in stage 2 with the script creation input attached.
        if seg.script_part.is_none()
            && let Some(vp) = &seg.voice_part
        {
            let mut bm = vp.brief.clone();
            if !bm.contains_key("title") {
                bm.insert("title".to_owned(), json!(seg.title));
            }
            if !bm.contains_key("text") {
                let from_script = if let Some(ir) = &seg.script_input {
                    let blob = select_input_blob(make, ir, &["script"], "segment scriptInput")?;
                    let doc = parse_script_bytes(&blob.bytes, &blob.descriptor.media_type)?;
                    script_doc_text(&doc)
                } else {
                    None
                };
                if let Some(script_text) = from_script {
                    bm.insert("text".to_owned(), json!(script_text));
                } else {
                    let spoken: String = seg
                        .lines
                        .iter()
                        .map(|l| l.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" ");
                    let text_fallback = if spoken.trim().is_empty() {
                        seg.title.clone()
                    } else {
                        spoken
                    };
                    bm.insert("text".to_owned(), json!(text_fallback));
                }
            }
            let po = build_part_order(
                make,
                "audio.voiceover",
                vp,
                style,
                seg_cdsk,
                bm,
                &brief.rights,
            )?
            .with_need_mark("line", Some(MarkKind::Time));
            let po = attach_outline(po);
            tags.insert(vp.role.clone(), KindTag::Voice(seg.id.clone()));
            orders.push(po);
        }
        if let Some(dp) = &seg.deck_part {
            if style.keynote.visual_channel == "none" {
                omitted_parts.push(OmittedPart {
                    role: dp.role.clone(),
                    kind: "deck.slides".to_owned(),
                    reason: "visual-channel is none".to_owned(),
                });
            } else {
                let mut bm = dp.brief.clone();
                if !bm.contains_key("title") {
                    bm.insert("title".to_owned(), json!(seg.title));
                }
                if !bm.contains_key("summary") {
                    bm.insert("summary".to_owned(), json!(seg.title));
                }
                if !dp.rough.unwrap_or(make.order.rough)
                    && !bm.contains_key("slides")
                    && !bm.contains_key("outlinePart")
                    && !bm.contains_key("documentPatch")
                {
                    bm.insert(
                        "slides".to_owned(),
                        json!([{
                            "id": seg.slide_id.clone().unwrap_or_else(|| seg.id.clone()),
                            "layout": "statement",
                            "title": seg.title,
                            "statement": { "text": seg.title }
                        }]),
                    );
                }
                let po =
                    build_part_order(make, "deck.slides", dp, style, seg_cdsk, bm, &brief.rights)?
                        .with_need_mark("slide", None);
                let po = attach_outline(po);
                tags.insert(dp.role.clone(), KindTag::Deck(seg.id.clone()));
                orders.push(po);
            }
        }
    }

    let mut scripts = BTreeMap::new();
    let mut voices = BTreeMap::new();
    let mut decks = BTreeMap::new();
    let mut seg_script_refs: BTreeMap<String, (String, VersionRef)> = BTreeMap::new();

    if !orders.is_empty() {
        let call = require_parts_call(make, "segment parts")?;
        let results = call.order(&orders)?;
        record_missing_parts(
            &results.missing,
            |role| match tags.get(role) {
                Some(KindTag::Script(_)) => "text.script",
                Some(KindTag::Voice(_)) => "audio.voiceover",
                Some(KindTag::Deck(_)) => "deck.slides",
                None => "unknown",
            },
            omitted_parts,
        );
        for (role, pw) in results.works {
            let Some(tag) = tags.get(&role) else {
                continue;
            };
            match tag {
                KindTag::Script(seg_id) => {
                    check_part_not_rough(make, &pw, "text.script")?;
                    let out = pw
                        .info
                        .outputs
                        .iter()
                        .find(|o| o.role == "script")
                        .or_else(|| pw.info.outputs.first())
                        .ok_or_else(|| {
                            Refusal::unavailable(format!("script part {role:?} produced no output"))
                        })?;
                    let bytes = pw.read_output(&out.role)?;
                    attached_parts.push(AttachedPart {
                        role: role.clone(),
                        kind: "text.script".to_owned(),
                        work: pw.work.clone(),
                        version: pw.version,
                        rough: pw.info.rough,
                        media_type: out.descriptor.media_type.clone(),
                        marks_count: pw.marks.len(),
                    });
                    seg_script_refs.insert(seg_id.clone(), (role.clone(), pw.version_ref()));
                    scripts.insert(
                        seg_id.clone(),
                        parse_script_bytes(&bytes, &out.descriptor.media_type)?,
                    );
                }
                KindTag::Voice(seg_id) => {
                    check_part_not_rough(make, &pw, "audio.voiceover")?;
                    let out = pw
                        .info
                        .outputs
                        .iter()
                        .find(|o| o.role == "audio")
                        .or_else(|| pw.info.outputs.first())
                        .ok_or_else(|| {
                            Refusal::unavailable(format!("voice part {role:?} produced no output"))
                        })?;
                    attached_parts.push(AttachedPart {
                        role: role.clone(),
                        kind: "audio.voiceover".to_owned(),
                        work: pw.work.clone(),
                        version: pw.version,
                        rough: pw.info.rough,
                        media_type: out.descriptor.media_type.clone(),
                        marks_count: pw.marks.len(),
                    });
                    voices.insert(
                        seg_id.clone(),
                        VoiceClock {
                            marks: pw.marks.clone(),
                            total_duration_ms: out.duration_ms,
                        },
                    );
                }
                KindTag::Deck(seg_id) => {
                    check_part_not_rough(make, &pw, "deck.slides")?;
                    let out = pw
                        .info
                        .outputs
                        .iter()
                        .find(|o| o.role == "document")
                        .or_else(|| pw.info.outputs.iter().find(|o| o.role == "deck"))
                        .or_else(|| pw.info.outputs.first())
                        .ok_or_else(|| {
                            Refusal::unavailable(format!("deck part {role:?} produced no output"))
                        })?;
                    let bytes = pw.read_output(&out.role)?;
                    attached_parts.push(AttachedPart {
                        role: role.clone(),
                        kind: "deck.slides".to_owned(),
                        work: pw.work.clone(),
                        version: pw.version,
                        rough: pw.info.rough,
                        media_type: out.descriptor.media_type.clone(),
                        marks_count: pw.marks.len(),
                    });
                    decks.insert(seg_id.clone(), parse_deck_bytes(&bytes, &pw.marks));
                }
            }
        }
    }

    // Stage 2: contract voice_part on segments that also declared script_part, wiring the
    // script creation + `line` mark dependency cleanly.
    let mut voice_stage2_orders = Vec::new();
    let mut voice_stage2_segs: BTreeMap<String, String> = BTreeMap::new();
    for seg in &brief.segments {
        if seg.script_part.is_none() {
            continue;
        }
        let Some(vp) = &seg.voice_part else {
            continue;
        };
        let seg_cdsk = find_matching_part(
            &style.keynote.parts,
            &seg.id,
            seg.role.as_deref(),
            |p| &p.id,
            |p| p.role.as_deref(),
        );
        let mut bm = vp.brief.clone();
        if !bm.contains_key("title") {
            bm.insert("title".to_owned(), json!(seg.title));
        }
        let script_ref = seg_script_refs.get(&seg.id);
        let seg_script_doc = scripts.get(&seg.id);
        if !bm.contains_key("text") {
            let from_script = seg_script_doc.and_then(script_doc_text);
            if let Some(script_text) = from_script {
                bm.insert("text".to_owned(), json!(script_text));
            } else if script_ref.is_none() && seg.script_input.is_none() {
                let spoken: String = seg
                    .lines
                    .iter()
                    .map(|l| l.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                let text_fallback = if spoken.trim().is_empty() {
                    seg.title.clone()
                } else {
                    spoken
                };
                bm.insert("text".to_owned(), json!(text_fallback));
            }
        }
        let mut po = build_part_order(
            make,
            "audio.voiceover",
            vp,
            style,
            seg_cdsk,
            bm,
            &brief.rights,
        )?
        .with_need_mark("line", Some(MarkKind::Time));
        if let Some((o_role, _o_ref)) = outline_part {
            po = po.with_mark_dep(Some(o_role), "part");
        }
        if let Some((sc_role, _sc_ref)) = script_ref {
            po = po.with_mark_dep(Some(sc_role), "line");
        }
        voice_stage2_segs.insert(vp.role.clone(), seg.id.clone());
        voice_stage2_orders.push(po);
    }

    if !voice_stage2_orders.is_empty() {
        let call = require_parts_call(make, "segment voice parts")?;
        let results = call.order(&voice_stage2_orders)?;
        record_missing_parts(&results.missing, |_| "audio.voiceover", omitted_parts);
        for (role, pw) in results.works {
            let Some(seg_id) = voice_stage2_segs.get(&role) else {
                continue;
            };
            check_part_not_rough(make, &pw, "audio.voiceover")?;
            let out = pw
                .info
                .outputs
                .iter()
                .find(|o| o.role == "audio")
                .or_else(|| pw.info.outputs.first())
                .ok_or_else(|| {
                    Refusal::unavailable(format!("voice part {role:?} produced no output"))
                })?;
            attached_parts.push(AttachedPart {
                role: role.clone(),
                kind: "audio.voiceover".to_owned(),
                work: pw.work.clone(),
                version: pw.version,
                rough: pw.info.rough,
                media_type: out.descriptor.media_type.clone(),
                marks_count: pw.marks.len(),
            });
            voices.insert(
                seg_id.clone(),
                VoiceClock {
                    marks: pw.marks.clone(),
                    total_duration_ms: out.duration_ms,
                },
            );
        }
    }

    Ok((scripts, voices, decks))
}

#[allow(clippy::too_many_arguments)]
fn build_timeline(
    make: &Make<'_>,
    brief: &KeynoteBrief,
    style: &ResolvedKeynoteStyle,
    story_beats: &[ParsedStoryBeat],
    outline_parts: &[ParsedOutlinePart],
    top_script: &Option<ParsedScriptDoc>,
    top_voice: &Option<VoiceClock>,
    top_deck: &Option<ParsedDeckDoc>,
    seg_scripts: &SegPartMap<ParsedScriptDoc>,
    seg_voices: &SegPartMap<VoiceClock>,
    seg_decks: &SegPartMap<ParsedDeckDoc>,
) -> Result<BuiltTimeline> {
    let seg_specs = derive_segment_specs(
        make,
        brief,
        style,
        story_beats,
        outline_parts,
        top_script,
        top_voice,
    );

    let default_pause_ms = match style.voice.pauses.as_str() {
        "tight" => 150u64,
        "natural" => 300,
        "measured" => 500,
        "long" => 800,
        _ => 400,
    };
    let pace_wpm = top_script
        .as_ref()
        .and_then(|s| s.pace_wpm)
        .unwrap_or(style.voice.pace_wpm)
        .max(40);

    let top_voice_line_marks: Vec<&Mark> = top_voice
        .as_ref()
        .map(|vc| {
            vc.marks
                .iter()
                .filter(|m| {
                    m.kind == MarkKind::Time && (m.id == "line" || m.id.starts_with("line-"))
                })
                .collect()
        })
        .unwrap_or_default();

    let total_segments = seg_specs.len();
    let mut segments = Vec::with_capacity(total_segments);
    let mut marks = Vec::new();
    let mut prev_end_ms = 0u64;
    let mut max_end_ms = 0u64;
    let mut prev_auto_continue: Option<(u64, u64)> = None;
    let mut script_cursor = 0usize;
    let mut voice_cursor = 0usize;
    let mut total_words = 0u32;
    let mut slide_count = 0u32;
    let mut any_slide_content = false;
    let mut first_slide_mark: Option<(u64, u64, String)> = None;
    let mut first_build_mark: Option<(u64, u64, String)> = None;

    let top_voice_line_ms = (!top_voice_line_marks
        .iter()
        .any(|m| m.id.starts_with("line-")))
    .then(|| {
        top_voice
            .as_ref()
            .and_then(|v| v.total_duration_ms)
            .map(|ms| (ms / total_segments.max(1) as u64).max(1))
    })
    .flatten();

    for (idx, seg) in seg_specs.iter().enumerate() {
        let cdsk_part = find_matching_part(
            &style.keynote.parts,
            &seg.id,
            seg.role.as_deref(),
            |p| &p.id,
            |p| p.role.as_deref(),
        );
        let cdso_part = find_matching_part(
            &style.outline.parts,
            &seg.id,
            seg.role.as_deref(),
            |p| &p.id,
            |p| p.role.as_deref(),
        );
        let part_outline = find_matching_part(
            outline_parts,
            &seg.id,
            seg.role.as_deref(),
            |p| &p.id,
            |p| p.role.as_deref(),
        );
        let story_beat = story_beats
            .get(idx)
            .map(|b| b.id.clone())
            .or_else(|| style.story.parts.get(idx).map(|b| b.id.clone()));

        let start_ms = match prev_auto_continue.take() {
            Some((active_start, post_wait)) => active_start.saturating_add(post_wait),
            None => prev_end_ms,
        };
        let pre_wait_ms = seg
            .pre_wait_seconds
            .or_else(|| cdsk_part.and_then(|p| p.pre_wait_seconds))
            .map(secs_to_ms)
            .unwrap_or(0);
        let active_start_ms = start_ms.saturating_add(pre_wait_ms);

        let framing = seg
            .framing
            .clone()
            .or_else(|| cdsk_part.and_then(|p| p.part_framing.clone()))
            .unwrap_or_else(|| style.keynote.framing.clone());
        let speaker_place = if framing == "off-camera" {
            None
        } else {
            Some(
                seg.speaker_place
                    .clone()
                    .or_else(|| cdsk_part.and_then(|p| p.part_speaker_place.clone()))
                    .unwrap_or_else(|| style.keynote.speaker_place.clone()),
            )
        };
        let role = seg
            .role
            .clone()
            .or_else(|| cdsk_part.and_then(|p| p.role.clone()))
            .or_else(|| cdso_part.and_then(|p| p.role.clone()))
            .unwrap_or_else(|| "segment".to_owned());
        let screen = if style.keynote.visual_channel == "none" {
            "off".to_owned()
        } else {
            seg.screen
                .clone()
                .or_else(|| cdsk_part.and_then(|p| p.screen.clone()))
                .or_else(|| {
                    cdso_part.and_then(|p| match p.mode.as_deref() {
                        Some("break") => Some("off".to_owned()),
                        Some("demo") => Some("demo".to_owned()),
                        _ => None,
                    })
                })
                .unwrap_or_else(|| "slides".to_owned())
        };
        let handoff = if idx + 1 == total_segments {
            None
        } else {
            seg.handoff
                .map(|h| h.as_str().to_owned())
                .or_else(|| cdsk_part.and_then(|p| p.handoff.clone()))
                .or_else(|| match style.keynote.advance.as_str() {
                    "cued" => Some(HandoffMode::WaitCue.as_str().to_owned()),
                    "timed" => Some(HandoffMode::AutoFollow.as_str().to_owned()),
                    _ => Some(HandoffMode::WaitCue.as_str().to_owned()),
                })
        };
        let intensity = seg
            .intensity
            .clone()
            .or_else(|| cdsk_part.and_then(|p| p.intensity.clone()))
            .or_else(|| {
                story_beats
                    .get(idx)
                    .and_then(|b| b.turn.as_deref())
                    .or_else(|| style.story.parts.get(idx).and_then(|b| b.turn.as_deref()))
                    .and_then(|t| (t == "climax").then(|| "peak".to_owned()))
            })
            .unwrap_or_else(|| "steady".to_owned());
        let cue_sync = seg
            .cue_sync
            .map(|c| c.as_str().to_owned())
            .or_else(|| cdsk_part.and_then(|p| p.cue_sync.clone()))
            .unwrap_or_else(|| CueSyncMode::Parallel.as_str().to_owned());

        let has_slide = style.keynote.visual_channel != "none" && screen != "off";
        let slide_info = if has_slide {
            seg_decks
                .get(&seg.id)
                .and_then(|d| {
                    d.slides
                        .iter()
                        .find(|s| seg.slide_id.as_deref() == Some(s.id.as_str()) || s.id == seg.id)
                        .or_else(|| d.slides.first())
                })
                .or_else(|| {
                    top_deck.as_ref().and_then(|d| {
                        d.slides
                            .iter()
                            .find(|s| {
                                seg.slide_id.as_deref() == Some(s.id.as_str()) || s.id == seg.id
                            })
                            .or_else(|| d.slides.get(idx))
                    })
                })
        } else {
            None
        };
        let slide_id = has_slide.then(|| {
            seg.slide_id
                .clone()
                .or_else(|| slide_info.map(|s| s.id.clone()))
                .unwrap_or_else(|| format!("slide-{}", idx + 1))
        });

        let seg_script = seg_scripts.get(&seg.id);
        let seg_voice = seg_voices.get(&seg.id);
        let mut spoken_lines = build_segment_spoken_lines(
            seg,
            idx,
            total_segments,
            active_start_ms,
            pace_wpm,
            default_pause_ms,
            brief.speaker.as_deref(),
            slide_id.as_deref(),
            seg_script,
            seg_voice,
            top_script.as_ref(),
            &top_voice_line_marks,
            &mut script_cursor,
            &mut voice_cursor,
            make,
        )?;

        let seg_words: u32 = spoken_lines
            .iter()
            .map(|l| count_words(&l.text))
            .sum::<u32>()
            .max(if spoken_lines.is_empty() { 0 } else { 1 });
        total_words += seg_words;

        let spoken_span_ms = spoken_lines
            .last()
            .map(|l| {
                l.start_ms
                    .saturating_add(l.duration_ms)
                    .saturating_sub(active_start_ms)
            })
            .unwrap_or(0);

        let voice_input_dur = seg
            .voice_input
            .as_deref()
            .and_then(|r| select_input_blob(make, r, &["audio"], "voiceInput").ok())
            .and_then(|b| b.output.as_ref())
            .and_then(|o| o.duration_ms);

        let target_seg_ms = brief
            .target_duration_minutes
            .or(style.keynote.duration_minutes)
            .map(|mins| ((mins * 60_000.0) / total_segments.max(1) as f64).round() as u64);

        let outline_secs_ms = (style.outline.unit == "seconds")
            .then(|| {
                part_outline
                    .and_then(|p| p.size)
                    .map(|s| u64::from(s) * 1000)
            })
            .flatten();

        let length_ms = seg
            .length_seconds
            .or_else(|| cdsk_part.and_then(|p| p.length_seconds))
            .map(secs_to_ms)
            .or_else(|| seg_voice.and_then(|v| v.total_duration_ms))
            .or(voice_input_dur)
            .or(top_voice_line_ms)
            .or_else(|| (spoken_span_ms > 0).then_some(spoken_span_ms))
            .or(outline_secs_ms)
            .or(target_seg_ms)
            .unwrap_or(if make.order.rough { 15_000 } else { 30_000 });

        let end_ms = active_start_ms.saturating_add(length_ms);
        let post_wait_ms = if handoff.as_deref() == Some("auto-continue") {
            seg.post_wait_seconds
                .or_else(|| cdsk_part.and_then(|p| p.post_wait_seconds))
                .map(secs_to_ms)
                .unwrap_or(0)
        } else {
            0
        };
        if handoff.as_deref() == Some("auto-continue") {
            prev_auto_continue = Some((active_start_ms, post_wait_ms));
        }
        prev_end_ms = end_ms;
        max_end_ms = max_end_ms.max(end_ms);

        let build_steps = if !has_slide {
            0
        } else if let Some(bs) = seg.build_steps {
            bs
        } else if let Some(bs) = slide_info.and_then(|s| s.build_steps) {
            bs
        } else if style.deck.stepping == "whole" {
            1
        } else {
            let cue_count = u32::try_from(seg.cues.len()).unwrap_or(0);
            cue_count
                .max(u32::try_from(spoken_lines.len()).unwrap_or(0))
                .clamp(1, 4)
        };
        if has_slide {
            slide_count += 1;
        }

        let trigger = seg
            .trigger
            .clone()
            .or_else(|| cdsk_part.and_then(|p| p.trigger.clone()))
            .or_else(|| spoken_lines.first().map(|l| l.text.clone()));

        let transition = part_outline
            .and_then(|p| p.transition.clone())
            .or_else(|| cdso_part.and_then(|p| p.transition.clone()));

        let seg_title_formatted = format_text(&seg.title, style);
        let cues = build_segment_cues(
            seg,
            &seg_title_formatted,
            idx,
            &role,
            style,
            active_start_ms,
            length_ms,
            slide_id.as_deref(),
            build_steps,
            trigger.as_deref(),
            transition.as_deref(),
            &mut spoken_lines,
        );

        let mut slide_cue_seq = 0u32;
        let mut build_step_counts: BTreeMap<u32, u32> = BTreeMap::new();
        for cue in &cues {
            if cue.kind == "slide"
                && let Some(sid) = &cue.slide_id
            {
                slide_cue_seq += 1;
                let mark_id = if slide_cue_seq == 1 {
                    format!("slide:{}", seg.id)
                } else {
                    format!("slide:{}:{}", seg.id, slide_cue_seq)
                };
                let words = format!(
                    "{} -> {}",
                    cue.spoken_cue.as_deref().unwrap_or(&seg_title_formatted),
                    sid
                );
                if first_slide_mark.is_none() {
                    first_slide_mark = Some((cue.at_ms, cue.duration_ms, words.clone()));
                }
                marks.push(Mark {
                    id: mark_id,
                    kind: MarkKind::Time,
                    position: MarkPosition::Number(i64::try_from(cue.at_ms).unwrap_or(0)),
                    length: Some(cue.duration_ms),
                    words: Some(words),
                });
            } else if cue.kind == "build-step"
                && let (Some(sid), Some(step)) = (&cue.slide_id, cue.build_step)
            {
                let count = build_step_counts.entry(step).or_insert(0);
                *count += 1;
                let base_id = format!("build-step:{}:{}", seg.id, step);
                let mark_id = if *count == 1 {
                    base_id
                } else {
                    format!("{base_id}-{count}")
                };
                let words = format!(
                    "{} -> {} step {}",
                    cue.spoken_cue.as_deref().unwrap_or(&seg.title),
                    sid,
                    step
                );
                if first_build_mark.is_none() {
                    first_build_mark = Some((cue.at_ms, cue.duration_ms, words.clone()));
                }
                marks.push(Mark {
                    id: mark_id,
                    kind: MarkKind::Time,
                    position: MarkPosition::Number(i64::try_from(cue.at_ms).unwrap_or(0)),
                    length: Some(cue.duration_ms),
                    words: Some(words),
                });
            }
        }

        let (seg_has_slide_content, slide_line_count, slide_max_words_per_line, is_text_only_slide) =
            if !has_slide {
                (false, 0, 0, false)
            } else if let Some(s) = slide_info
                && (!s.lines.is_empty() || s.text_only.is_some())
            {
                let lc = u32::try_from(s.lines.len()).unwrap_or(0);
                let mw = s.lines.iter().map(|l| count_words(l)).max().unwrap_or(0);
                let text_only = s.text_only.unwrap_or(screen == "slides" && lc > 0);
                any_slide_content = true;
                (true, lc, mw, text_only)
            } else {
                (false, 0, 0, false)
            };

        let story_feel = story_beats
            .get(idx)
            .and_then(|b| b.feel.as_deref())
            .or_else(|| style.story.parts.get(idx).and_then(|b| b.feel.as_deref()));
        let presenter_prompt =
            build_presenter_prompt(seg, &style.keynote.prompting, &spoken_lines, story_feel);
        let overrides = PartOverrides {
            deck: cdsk_part.and_then(|p| p.part_deck.clone()),
            story: cdsk_part.and_then(|p| p.part_story.clone()),
            motion: cdsk_part.and_then(|p| p.part_motion.clone()),
            sound: cdsk_part.and_then(|p| p.part_sound.clone()),
            voice: cdsk_part.and_then(|p| p.part_voice.clone()),
            tone: cdsk_part.and_then(|p| p.part_tone.clone()),
        };

        let level = part_outline
            .and_then(|p| p.level)
            .or_else(|| cdso_part.and_then(|p| p.level))
            .unwrap_or(1);

        segments.push(TimelineSegment {
            id: seg.id.clone(),
            title: seg_title_formatted,
            role,
            level,
            start_ms,
            pre_wait_ms,
            active_start_ms,
            length_ms,
            post_wait_ms,
            end_ms,
            handoff,
            screen,
            speaker_place,
            framing,
            intensity,
            cue_sync,
            trigger,
            transition,
            story_beat,
            slide_id,
            build_steps,
            has_slide_content: seg_has_slide_content,
            slide_line_count,
            slide_max_words_per_line,
            is_text_only_slide,
            share_percent: 0.0,
            word_count: seg_words,
            overrides,
            presenter_prompt,
            spoken_lines,
            cues,
        });
    }

    let total_duration_ms = max_end_ms;
    if total_duration_ms > 0 {
        for seg in &mut segments {
            let pct = (seg.length_ms as f64 / total_duration_ms as f64) * 100.0;
            seg.share_percent = (pct * 100.0).round() / 100.0;
        }
    }

    let mut ordered_marks = Vec::new();
    let (s_pos, s_len, s_words) = first_slide_mark.unwrap_or_else(|| {
        (
            0,
            0,
            "no slides projected (visual-channel is none or screens off)".to_owned(),
        )
    });
    ordered_marks.push(Mark {
        id: "slide".to_owned(),
        kind: MarkKind::Time,
        position: MarkPosition::Number(i64::try_from(s_pos).unwrap_or(0)),
        length: Some(s_len),
        words: Some(s_words),
    });
    let (b_pos, b_len, b_words) = first_build_mark
        .unwrap_or_else(|| (0, 0, "no incremental build steps in keynote".to_owned()));
    ordered_marks.push(Mark {
        id: "build-step".to_owned(),
        kind: MarkKind::Time,
        position: MarkPosition::Number(i64::try_from(b_pos).unwrap_or(0)),
        length: Some(b_len),
        words: Some(b_words),
    });
    ordered_marks.extend(marks);

    Ok(BuiltTimeline {
        segments,
        marks: ordered_marks,
        total_duration_ms,
        total_words,
        slide_count,
        has_slide_content: any_slide_content,
    })
}

fn derive_segment_specs(
    make: &Make<'_>,
    brief: &KeynoteBrief,
    style: &ResolvedKeynoteStyle,
    story_beats: &[ParsedStoryBeat],
    outline_parts: &[ParsedOutlinePart],
    top_script: &Option<ParsedScriptDoc>,
    top_voice: &Option<VoiceClock>,
) -> Vec<SegmentSpec> {
    let mut specs = if !brief.segments.is_empty() {
        brief.segments.clone()
    } else {
        let mut derived = Vec::new();
        if !outline_parts.is_empty() {
            for (idx, op) in outline_parts.iter().enumerate() {
                let role = match op.role.as_deref() {
                    Some("hook" | "context") if idx == 0 => "opening",
                    Some("action" | "summary") if idx + 1 == outline_parts.len() => "close",
                    _ => match op.mode.as_deref() {
                        Some("demo") => "demo",
                        Some("break") => "interlude",
                        _ => "segment",
                    },
                };
                let screen = if op.mode.as_deref() == Some("break") {
                    Some("off".to_owned())
                } else if op.mode.as_deref() == Some("demo") {
                    Some("demo".to_owned())
                } else {
                    None
                };
                derived.push(SegmentSpec {
                    id: slug_or(&op.id, format!("part-{}", idx + 1)),
                    title: op.about.clone(),
                    role: Some(role.to_owned()),
                    length_seconds: None,
                    pre_wait_seconds: None,
                    post_wait_seconds: None,
                    handoff: None,
                    screen,
                    speaker_place: None,
                    framing: None,
                    intensity: None,
                    cue_sync: None,
                    trigger: op.beats.first().cloned(),
                    slide_id: None,
                    build_steps: None,
                    speaker: brief.speaker.clone(),
                    notes: (!op.beats.is_empty()).then(|| op.beats.join("; ")),
                    lines: Vec::new(),
                    cues: Vec::new(),
                    script_input: None,
                    voice_input: None,
                    deck_input: None,
                    script_part: None,
                    voice_part: None,
                    deck_part: None,
                });
            }
        } else if !style.keynote.parts.is_empty() {
            for kp in &style.keynote.parts {
                derived.push(SegmentSpec {
                    id: slug_or(&kp.id, "segment".to_owned()),
                    title: kp.about.clone(),
                    role: kp.role.clone(),
                    length_seconds: kp.length_seconds,
                    pre_wait_seconds: kp.pre_wait_seconds,
                    post_wait_seconds: kp.post_wait_seconds,
                    handoff: None,
                    screen: kp.screen.clone(),
                    speaker_place: kp.part_speaker_place.clone(),
                    framing: kp.part_framing.clone(),
                    intensity: kp.intensity.clone(),
                    cue_sync: None,
                    trigger: kp.trigger.clone(),
                    slide_id: None,
                    build_steps: None,
                    speaker: brief.speaker.clone(),
                    notes: None,
                    lines: Vec::new(),
                    cues: Vec::new(),
                    script_input: None,
                    voice_input: None,
                    deck_input: None,
                    script_part: None,
                    voice_part: None,
                    deck_part: None,
                });
            }
        } else if !story_beats.is_empty() {
            for (idx, beat) in story_beats.iter().enumerate() {
                derived.push(SegmentSpec {
                    id: slug_or(&beat.id, format!("beat-{}", idx + 1)),
                    title: beat.title.clone(),
                    role: Some(
                        if idx == 0 {
                            "opening"
                        } else if idx + 1 == story_beats.len() {
                            "close"
                        } else {
                            "segment"
                        }
                        .to_owned(),
                    ),
                    length_seconds: None,
                    pre_wait_seconds: None,
                    post_wait_seconds: None,
                    handoff: None,
                    screen: None,
                    speaker_place: None,
                    framing: None,
                    intensity: None,
                    cue_sync: None,
                    trigger: None,
                    slide_id: None,
                    build_steps: None,
                    speaker: brief.speaker.clone(),
                    notes: beat.feel.clone(),
                    lines: Vec::new(),
                    cues: Vec::new(),
                    script_input: None,
                    voice_input: None,
                    deck_input: None,
                    script_part: None,
                    voice_part: None,
                    deck_part: None,
                });
            }
        } else if top_script.is_some() || top_voice.is_some() {
            derived.push(SegmentSpec {
                id: "main-talk".to_owned(),
                title: brief.title.clone(),
                role: Some("segment".to_owned()),
                length_seconds: None,
                pre_wait_seconds: None,
                post_wait_seconds: None,
                handoff: None,
                screen: None,
                speaker_place: None,
                framing: None,
                intensity: None,
                cue_sync: None,
                trigger: None,
                slide_id: None,
                build_steps: None,
                speaker: brief.speaker.clone(),
                notes: None,
                lines: Vec::new(),
                cues: Vec::new(),
                script_input: None,
                voice_input: None,
                deck_input: None,
                script_part: None,
                voice_part: None,
                deck_part: None,
            });
        } else if make.order.rough {
            for (id, title, role) in [
                ("opening", "Opening hook", "opening"),
                ("main", brief.title.as_str(), "segment"),
                ("close", "Closing takeaway", "close"),
            ] {
                derived.push(SegmentSpec {
                    id: id.to_owned(),
                    title: title.to_owned(),
                    role: Some(role.to_owned()),
                    length_seconds: None,
                    pre_wait_seconds: None,
                    post_wait_seconds: None,
                    handoff: None,
                    screen: None,
                    speaker_place: None,
                    framing: None,
                    intensity: None,
                    cue_sync: None,
                    trigger: None,
                    slide_id: None,
                    build_steps: None,
                    speaker: brief.speaker.clone(),
                    notes: None,
                    lines: Vec::new(),
                    cues: Vec::new(),
                    script_input: None,
                    voice_input: None,
                    deck_input: None,
                    script_part: None,
                    voice_part: None,
                    deck_part: None,
                });
            }
        }
        derived
    };

    if style.keynote.audience_turn == "qa-end"
        && !specs.is_empty()
        && !specs.iter().any(|s| s.role.as_deref() == Some("qa"))
    {
        specs.push(SegmentSpec {
            id: "qa".to_owned(),
            title: "Questions and answers".to_owned(),
            role: Some("qa".to_owned()),
            length_seconds: Some(60.0),
            pre_wait_seconds: None,
            post_wait_seconds: None,
            handoff: None,
            screen: Some("off".to_owned()),
            speaker_place: None,
            framing: None,
            intensity: Some("steady".to_owned()),
            cue_sync: None,
            trigger: None,
            slide_id: None,
            build_steps: None,
            speaker: brief.speaker.clone(),
            notes: Some("Scheduled audience Q&A after close".to_owned()),
            lines: Vec::new(),
            cues: Vec::new(),
            script_input: None,
            voice_input: None,
            deck_input: None,
            script_part: None,
            voice_part: None,
            deck_part: None,
        });
    }
    specs
}

#[allow(clippy::too_many_arguments)]
fn build_segment_spoken_lines(
    seg: &SegmentSpec,
    seg_idx: usize,
    total_segments: usize,
    active_start_ms: u64,
    pace_wpm: u32,
    default_pause_ms: u64,
    default_speaker: Option<&str>,
    default_slide: Option<&str>,
    seg_script: Option<&ParsedScriptDoc>,
    seg_voice: Option<&VoiceClock>,
    top_script: Option<&ParsedScriptDoc>,
    top_voice_marks: &[&Mark],
    script_cursor: &mut usize,
    voice_cursor: &mut usize,
    make: &Make<'_>,
) -> Result<Vec<TimelineSpokenLine>> {
    let mut lines_out = Vec::new();
    let mut t = active_start_ms;

    if let Some(vc) = seg_voice {
        for (i, m) in vc
            .marks
            .iter()
            .filter(|m| m.kind == MarkKind::Time && (m.id == "line" || m.id.starts_with("line-")))
            .enumerate()
        {
            if m.id == "line" && vc.marks.iter().any(|x| x.id.starts_with("line-")) {
                continue;
            }
            let rel_ms = match m.position {
                MarkPosition::Number(n) if n >= 0 => n as u64,
                _ => 0,
            };
            let dur = m.length.unwrap_or(1000);
            let txt = m.words.clone().unwrap_or_else(|| seg.title.clone());
            lines_out.push(TimelineSpokenLine {
                id: format!("{}-line-{}", seg.id, i + 1),
                speaker: seg
                    .speaker
                    .clone()
                    .or_else(|| default_speaker.map(str::to_owned))
                    .unwrap_or_else(|| "Speaker".to_owned()),
                text: txt,
                start_ms: active_start_ms.saturating_add(rel_ms),
                duration_ms: dur,
                slide_id: default_slide.map(str::to_owned),
                build_step: None,
            });
        }
        return Ok(lines_out);
    }

    if !seg.lines.is_empty() {
        for (i, l) in seg.lines.iter().enumerate() {
            let pb = l.pause_before_ms.unwrap_or(0);
            let pa = l.pause_after_ms.unwrap_or(default_pause_ms);
            let dur = l
                .duration_ms
                .unwrap_or_else(|| estimate_line_ms(&l.text, pace_wpm));
            t = t.saturating_add(pb);
            lines_out.push(TimelineSpokenLine {
                id: format!("{}-line-{}", seg.id, i + 1),
                speaker: l.speaker.clone(),
                text: l.text.clone(),
                start_ms: t,
                duration_ms: dur,
                slide_id: l
                    .slide_id
                    .clone()
                    .or_else(|| default_slide.map(str::to_owned)),
                build_step: l.build_step,
            });
            t = t.saturating_add(dur).saturating_add(pa);
        }
        return Ok(lines_out);
    }

    if let Some(ir) = &seg.script_input {
        let blob = select_input_blob(
            make,
            ir,
            &["script"],
            &format!("segment {:?} scriptInput", seg.id),
        )?;
        let doc = parse_script_bytes(&blob.bytes, &blob.descriptor.media_type)?;
        for (i, l) in doc.lines.iter().enumerate() {
            let pb = l.pause_before_ms.unwrap_or(0);
            let pa = l.pause_after_ms.unwrap_or(default_pause_ms);
            let dur = l
                .duration_ms
                .unwrap_or_else(|| estimate_line_ms(&l.text, pace_wpm));
            t = t.saturating_add(pb);
            lines_out.push(TimelineSpokenLine {
                id: format!("{}-line-{}", seg.id, i + 1),
                speaker: l.speaker.clone(),
                text: l.text.clone(),
                start_ms: t,
                duration_ms: dur,
                slide_id: default_slide.map(str::to_owned),
                build_step: None,
            });
            t = t.saturating_add(dur).saturating_add(pa);
        }
        return Ok(lines_out);
    }

    if let Some(ss) = seg_script {
        for (i, l) in ss.lines.iter().enumerate() {
            let pb = l.pause_before_ms.unwrap_or(0);
            let pa = l.pause_after_ms.unwrap_or(default_pause_ms);
            let dur = l
                .duration_ms
                .unwrap_or_else(|| estimate_line_ms(&l.text, pace_wpm));
            t = t.saturating_add(pb);
            lines_out.push(TimelineSpokenLine {
                id: format!("{}-line-{}", seg.id, i + 1),
                speaker: l.speaker.clone(),
                text: l.text.clone(),
                start_ms: t,
                duration_ms: dur,
                slide_id: default_slide.map(str::to_owned),
                build_step: None,
            });
            t = t.saturating_add(dur).saturating_add(pa);
        }
        return Ok(lines_out);
    }

    let numbered_voice: Vec<&Mark> = top_voice_marks
        .iter()
        .copied()
        .filter(|m| m.id.starts_with("line-"))
        .collect();
    if !numbered_voice.is_empty() && *voice_cursor < numbered_voice.len() {
        let rem_segs = total_segments.saturating_sub(seg_idx).max(1);
        let rem_items = numbered_voice.len().saturating_sub(*voice_cursor);
        let take = rem_items.div_ceil(rem_segs).max(1);
        let slice =
            &numbered_voice[*voice_cursor..(*voice_cursor + take).min(numbered_voice.len())];
        *voice_cursor += slice.len();
        let base_rel = slice
            .first()
            .and_then(|m| match m.position {
                MarkPosition::Number(n) if n >= 0 => Some(n as u64),
                _ => None,
            })
            .unwrap_or(0);
        for (i, m) in slice.iter().enumerate() {
            let rel_ms = match m.position {
                MarkPosition::Number(n) if n >= 0 => (n as u64).saturating_sub(base_rel),
                _ => 0,
            };
            let dur = m.length.unwrap_or(1000);
            lines_out.push(TimelineSpokenLine {
                id: format!("{}-line-{}", seg.id, i + 1),
                speaker: seg
                    .speaker
                    .clone()
                    .or_else(|| default_speaker.map(str::to_owned))
                    .unwrap_or_else(|| "Speaker".to_owned()),
                text: m.words.clone().unwrap_or_else(|| seg.title.clone()),
                start_ms: active_start_ms.saturating_add(rel_ms),
                duration_ms: dur,
                slide_id: default_slide.map(str::to_owned),
                build_step: None,
            });
        }
        return Ok(lines_out);
    }

    if let Some(ts) = top_script
        && *script_cursor < ts.lines.len()
    {
        let rem_segs = total_segments.saturating_sub(seg_idx).max(1);
        let rem_items = ts.lines.len().saturating_sub(*script_cursor);
        let take = rem_items.div_ceil(rem_segs).max(1);
        let slice = &ts.lines[*script_cursor..(*script_cursor + take).min(ts.lines.len())];
        *script_cursor += slice.len();
        for l in slice {
            let pb = l.pause_before_ms.unwrap_or(0);
            let pa = l.pause_after_ms.unwrap_or(default_pause_ms);
            let dur = l
                .duration_ms
                .unwrap_or_else(|| estimate_line_ms(&l.text, pace_wpm));
            t = t.saturating_add(pb);
            lines_out.push(TimelineSpokenLine {
                id: if l.id.is_empty() {
                    format!("{}-line", seg.id)
                } else {
                    l.id.clone()
                },
                speaker: l.speaker.clone(),
                text: l.text.clone(),
                start_ms: t,
                duration_ms: dur,
                slide_id: default_slide.map(str::to_owned),
                build_step: None,
            });
            t = t.saturating_add(dur).saturating_add(pa);
        }
    }
    Ok(lines_out)
}

#[allow(clippy::too_many_arguments)]
fn build_segment_cues(
    seg: &SegmentSpec,
    seg_title: &str,
    seg_idx: usize,
    seg_role: &str,
    style: &ResolvedKeynoteStyle,
    active_start_ms: u64,
    length_ms: u64,
    slide_id: Option<&str>,
    build_steps: u32,
    trigger: Option<&str>,
    transition: Option<&str>,
    spoken_lines: &mut [TimelineSpokenLine],
) -> Vec<TimelineCue> {
    let seg_end_ms = active_start_ms.saturating_add(length_ms);
    let clamp_at = |ms: u64| ms.clamp(active_start_ms, seg_end_ms);
    let swap_cue = |raw: String| apply_prefer_words(&raw, &style.tone.prefer_words);
    let mut cues = Vec::new();
    if seg_idx > 0 {
        match style.keynote.turn_style.as_str() {
            "sting" => cues.push(TimelineCue {
                id: format!("{}-turn-sting", seg.id),
                kind: "sound".to_owned(),
                at_ms: active_start_ms,
                duration_ms: style
                    .sound
                    .duration_seconds
                    .map(|[lo, _]| secs_to_ms(lo))
                    .unwrap_or(800)
                    .min(length_ms),
                slide_id: None,
                build_step: None,
                spoken_cue: trigger.map(|t| swap_cue(t.to_owned())),
                sound_cue: Some(style.sound.kind.clone()),
                motion_cue: None,
                note: Some("turn-style=sting".to_owned()),
            }),
            "beat-pause" => cues.push(TimelineCue {
                id: format!("{}-turn-beat-pause", seg.id),
                kind: "pause".to_owned(),
                at_ms: active_start_ms,
                duration_ms: 400u64.min(length_ms),
                slide_id: None,
                build_step: None,
                spoken_cue: None,
                sound_cue: Some("silence".to_owned()),
                motion_cue: None,
                note: Some("turn-style=beat-pause".to_owned()),
            }),
            "spoken-bridge" => cues.push(TimelineCue {
                id: format!("{}-turn-bridge", seg.id),
                kind: "bridge".to_owned(),
                at_ms: active_start_ms,
                duration_ms: 500u64.min(length_ms),
                slide_id: None,
                build_step: None,
                spoken_cue: Some(swap_cue(
                    transition
                        .map(|t| format!("{t}: {seg_title}"))
                        .unwrap_or_else(|| format!("Bridge to {seg_title}")),
                )),
                sound_cue: None,
                motion_cue: None,
                note: Some("turn-style=spoken-bridge".to_owned()),
            }),
            _ => {}
        }
    }

    if style.keynote.audience_turn == "woven" && seg_role == "segment" {
        cues.push(TimelineCue {
            id: format!("{}-woven-qa", seg.id),
            kind: "stage".to_owned(),
            at_ms: seg_end_ms,
            duration_ms: 0,
            slide_id: None,
            build_step: None,
            spoken_cue: Some("Invite inline audience questions".to_owned()),
            sound_cue: None,
            motion_cue: None,
            note: Some("audience-turn=woven".to_owned()),
        });
    }

    if !seg.cues.is_empty() {
        let mut has_explicit_slide = false;
        for c in &seg.cues {
            let offset = c.offset_ms.unwrap_or(0).min(length_ms);
            let at_ms = clamp_at(active_start_ms.saturating_add(offset));
            let kind = if c.build_step.is_some() {
                "build-step"
            } else if c.slide_id.is_some() {
                has_explicit_slide = true;
                "slide"
            } else if c.sound_cue.is_some() {
                "sound"
            } else if c.motion_cue.is_some() {
                "motion"
            } else {
                "stage"
            };
            cues.push(TimelineCue {
                id: c.id.clone(),
                kind: kind.to_owned(),
                at_ms,
                duration_ms: seg_end_ms.saturating_sub(at_ms),
                slide_id: c.slide_id.clone().or_else(|| slide_id.map(str::to_owned)),
                build_step: c.build_step,
                spoken_cue: c.spoken_cue.clone().or_else(|| trigger.map(str::to_owned)),
                sound_cue: c.sound_cue.clone(),
                motion_cue: c.motion_cue.clone(),
                note: c.note.clone(),
            });
        }
        if let Some(sid) = slide_id
            && !has_explicit_slide
        {
            cues.push(TimelineCue {
                id: format!("{}-slide", seg.id),
                kind: "slide".to_owned(),
                at_ms: active_start_ms,
                duration_ms: length_ms,
                slide_id: Some(sid.to_owned()),
                build_step: None,
                spoken_cue: trigger.map(str::to_owned),
                sound_cue: None,
                motion_cue: Some(style.motion.transition.clone()),
                note: None,
            });
        }
    } else if let Some(sid) = slide_id {
        let first_spoken = spoken_lines
            .first()
            .map(|l| (clamp_at(l.start_ms), l.text.clone()));
        let (slide_at, spoken_cue) = match first_spoken {
            Some((ms, txt)) if style.motion.audio_sync == "speech-paced" => (ms, Some(txt)),
            _ => (active_start_ms, trigger.map(str::to_owned)),
        };
        cues.push(TimelineCue {
            id: format!("{}-slide", seg.id),
            kind: "slide".to_owned(),
            at_ms: slide_at,
            duration_ms: seg_end_ms.saturating_sub(slide_at),
            slide_id: Some(sid.to_owned()),
            build_step: None,
            spoken_cue: spoken_cue.clone(),
            sound_cue: None,
            motion_cue: Some(style.motion.transition.clone()),
            note: None,
        });

        let steps = build_steps.max(1);
        let base_step_span = (length_ms / u64::from(steps)).max(1);
        let stagger = u64::from(style.motion.stagger_ms);
        for step in 1..=steps {
            let line_hit = spoken_lines.get((step - 1) as usize);
            let at_ms = match line_hit {
                Some(l) if style.motion.audio_sync == "speech-paced" => {
                    clamp_at(l.start_ms.saturating_add(stagger))
                }
                _ => {
                    let offset = u64::from(step - 1)
                        .saturating_mul(base_step_span)
                        .saturating_add(stagger);
                    clamp_at(active_start_ms.saturating_add(offset))
                }
            };
            let cue_words = line_hit
                .map(|l| l.text.clone())
                .or_else(|| spoken_cue.clone());
            if let Some(l) = spoken_lines.get_mut((step - 1) as usize) {
                l.build_step = Some(step);
            }
            let remaining = seg_end_ms.saturating_sub(at_ms);
            cues.push(TimelineCue {
                id: format!("{}-step-{}", seg.id, step),
                kind: "build-step".to_owned(),
                at_ms,
                duration_ms: base_step_span.min(remaining),
                slide_id: Some(sid.to_owned()),
                build_step: Some(step),
                spoken_cue: cue_words,
                sound_cue: None,
                motion_cue: style.motion.reveal.first().cloned(),
                note: None,
            });
        }
    }
    for cue in &mut cues {
        if let Some(sc) = cue.spoken_cue.as_mut() {
            *sc = swap_cue(std::mem::take(sc));
        }
    }
    cues
}

fn build_presenter_prompt(
    seg: &SegmentSpec,
    prompting: &str,
    spoken_lines: &[TimelineSpokenLine],
    story_feel: Option<&str>,
) -> PresenterPrompt {
    let show_timer = !matches!(prompting, "none");
    let feel_fallback = || {
        Some(match story_feel {
            Some(f) => format!("{} [feel: {f}]", seg.title),
            None => seg.title.clone(),
        })
    };
    let cue_text = match prompting {
        "none" | "timer-only" => None,
        "scripted" => {
            if spoken_lines.is_empty() {
                seg.notes.clone().or_else(feel_fallback)
            } else {
                Some(
                    spoken_lines
                        .iter()
                        .map(|l| format!("{}: {}", l.speaker, l.text))
                        .collect::<Vec<_>>()
                        .join("\n"),
                )
            }
        }
        "speaker-notes" => seg
            .notes
            .clone()
            .or_else(|| seg.trigger.clone())
            .or_else(feel_fallback),
        _ => seg
            .trigger
            .clone()
            .or_else(|| seg.notes.clone())
            .or_else(feel_fallback),
    };
    PresenterPrompt {
        mode: prompting.to_owned(),
        cue_text,
        show_timer,
    }
}

fn estimate_line_ms(text: &str, pace_wpm: u32) -> u64 {
    let words = count_words(text).max(1) as f64;
    ((words / f64::from(pace_wpm.max(40))) * 60_000.0)
        .round()
        .max(250.0) as u64
}

fn count_words(text: &str) -> u32 {
    text.split_whitespace()
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .count() as u32
}

fn secs_to_ms(s: f64) -> u64 {
    (s.max(0.0) * 1000.0).round() as u64
}

fn slug_or(raw: &str, fallback: String) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_owned();
    if trimmed.is_empty() {
        fallback
    } else {
        trimmed
    }
}
