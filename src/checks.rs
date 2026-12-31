//! Output-measured quality checks for `cgsk` and offered `cdsq` entry checks.

use cgs::kit::{Check, Fault, Finding, Made, MadeOutput, Make};
use cgs::noun::{CdsqAnswer, CheckDecl, MarkKind, MarkPosition};
use cgs::reason::ReasonCode;

use crate::plan::{TimelinePlan, find_matching_part};
use crate::style::ResolvedKeynoteStyle;

pub const CHECKS: [(&str, ReasonCode); 9] = [
    ("k.format", ReasonCode::Format),
    ("k.marks", ReasonCode::Mark),
    ("k.timing", ReasonCode::Duration),
    ("k.outline_size", ReasonCode::Size),
    ("k.brand_text", ReasonCode::TextWrong),
    ("k.deck_budget", ReasonCode::OffStyle),
    ("k.tone_language_tag", ReasonCode::Language),
    ("k.tone_prefer_words", ReasonCode::OffStyle),
    ("k.tone_heading_case", ReasonCode::Type),
];

fn ans(category: &str, field: &str, measure: &str) -> CdsqAnswer {
    CdsqAnswer {
        category: category.to_owned(),
        field: field.to_owned(),
        measure: Some(measure.to_owned()),
    }
}

fn tone_cdsq_id(id: &str) -> Option<&'static str> {
    match id {
        "k.tone_language_tag" => Some("cdsq.tone.language-tag"),
        "k.tone_prefer_words" => Some("cdsq.tone.prefer-words"),
        "k.tone_heading_case" => Some("cdsq.tone.heading-case"),
        _ => None,
    }
}

pub fn cdsq_answers(id: &str) -> Vec<CdsqAnswer> {
    if let Some(cdsq_id) = tone_cdsq_id(id)
        && let Some(info) = cgs_tone::CODE_CHECKS.iter().find(|c| c.id == cdsq_id)
    {
        return vec![ans("tone", info.field, info.measure)];
    }
    match id {
        "k.timing" => vec![
            ans("keynote", "duration", "timeline.duration"),
            ans("keynote", "length", "timeline.duration"),
            ans("keynote", "pre-wait", "timeline.pre_wait"),
            ans("keynote", "post-wait", "timeline.post_wait"),
        ],
        "k.outline_size" => vec![
            ans("outline", "unit", "structure.unit"),
            ans("outline", "size", "structure.total_size"),
            ans("outline", "part-size", "structure.part_size"),
            ans("outline", "share", "structure.part_share"),
            ans("outline", "level", "structure.part_level"),
        ],
        "k.brand_text" => vec![
            ans("brand", "display-name", "text.exact_match"),
            ans("brand", "slogan", "text.exact_match"),
            ans("brand", "short-name", "text.exact_match"),
        ],
        "k.deck_budget" => vec![
            ans("deck", "max-lines", "text.max_lines"),
            ans("deck", "words-per-line", "text.words_per_line"),
            ans("deck", "max-text-run", "deck.max_text_run"),
        ],
        _ => Vec::new(),
    }
}

pub fn declared() -> Vec<CheckDecl> {
    CHECKS
        .iter()
        .map(|&(id, code)| CheckDecl {
            id: id.to_owned(),
            code,
            answers: cdsq_answers(id),
        })
        .collect()
}

struct KCheck(&'static str, ReasonCode);

impl Check for KCheck {
    fn id(&self) -> &str {
        self.0
    }

    fn code(&self) -> ReasonCode {
        self.1
    }

    fn commit(&self) -> Option<String> {
        option_env!("CGS_BUILD_COMMIT").map(str::to_owned)
    }

    fn run(&self, made: &Made, make: &Make<'_>) -> Finding {
        run_check(self.0, made, make)
    }
}

pub fn all() -> Vec<Box<dyn Check>> {
    CHECKS
        .iter()
        .map(|&(id, code)| Box::new(KCheck(id, code)) as Box<dyn Check>)
        .collect()
}

fn find_timeline(outputs: &[MadeOutput]) -> Option<&MadeOutput> {
    outputs.iter().find(|o| o.role == "timeline")
}

fn extract_timeline(made: &Made) -> Result<TimelinePlan, Finding> {
    let Some(out) = find_timeline(&made.outputs) else {
        return Err(Finding::Faults(vec![Fault::new(
            "missing output with role \"timeline\"",
            "emit a timeline output in Made::outputs",
        )]));
    };
    if out.media_type != "application/json" {
        return Err(Finding::Faults(vec![Fault::new(
            format!(
                "timeline output has media type {:?}, expected \"application/json\"",
                out.media_type
            ),
            "set timeline output media_type to \"application/json\"",
        )]));
    }
    let text = std::str::from_utf8(&out.bytes).map_err(|e| {
        Finding::Faults(vec![Fault::new(
            format!("timeline output is not valid UTF-8: {e}"),
            "emit valid UTF-8 JSON bytes",
        )])
    })?;
    serde_json::from_str::<TimelinePlan>(text).map_err(|e| {
        Finding::Faults(vec![Fault::new(
            format!("timeline output is not valid TimelinePlan JSON: {e}"),
            "emit well-formed TimelinePlan JSON",
        )])
    })
}

fn is_tool_less_far(make: &Make<'_>, category: &str, field: &str) -> bool {
    make.tool.is_some_and(|tc| {
        tc.spec()
            .uses
            .less_far
            .contains_key(&format!("{category}.{field}"))
    })
}

fn run_check(id: &str, made: &Made, make: &Make<'_>) -> Finding {
    let empty_lf = std::collections::BTreeMap::new();
    let less_far = make
        .tool
        .map(|tc| &tc.spec().uses.less_far)
        .unwrap_or(&empty_lf);
    let style = ResolvedKeynoteStyle::resolve_with_options(
        make.entries,
        make.person_words,
        make.order.language.as_deref(),
        less_far,
        make.design.usual(),
    );
    if let Some(cdsq_id) = tone_cdsq_id(id) {
        return check_tone(cdsq_id, made, make, &style);
    }
    match id {
        "k.format" => check_format(made),
        "k.marks" => check_marks(made, make),
        "k.timing" => check_timing(made, make, &style),
        "k.outline_size" => check_outline_size(made, make, &style),
        "k.brand_text" => check_brand_text(made, make, &style),
        "k.deck_budget" => check_deck_budget(made, make, &style),
        other => Finding::fail(format!("unknown check {other}")),
    }
}

fn check_tone(
    cdsq_id: &str,
    made: &Made,
    make: &Make<'_>,
    style: &ResolvedKeynoteStyle,
) -> Finding {
    let Some(field) = cdsq_id.strip_prefix("cdsq.tone.") else {
        return Finding::fail(format!("unknown tone check {cdsq_id:?}"));
    };
    let not_followed = made
        .not_followed
        .iter()
        .any(|nf| nf.category == "tone" && nf.field == field)
        || is_tool_less_far(make, "tone", field);
    if not_followed
        && !(field == "language-tag"
            && make.order.language.is_some()
            && !is_tool_less_far(make, "tone", field))
    {
        return Finding::Unproven {
            note: format!("tone.{field} was not followed"),
        };
    }
    let plan = match extract_timeline(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let mut md_lines = vec![
        format!("# {}", plan.title),
        String::new(),
        plan.summary.clone(),
    ];
    if let Some(sub) = &plan.subtitle {
        md_lines.push(sub.clone());
    }
    for seg in &plan.segments {
        md_lines.push(String::new());
        md_lines.push(format!("## {}", seg.title));
        for cue in &seg.cues {
            if let Some(sc) = &cue.spoken_cue
                && sc != &seg.title
            {
                md_lines.push(sc.clone());
            }
        }
    }
    let md = md_lines.join("\n");
    let known_proper: Vec<&str> = [
        style.brand.display_name.as_deref(),
        style.brand.short_name.as_deref(),
    ]
    .into_iter()
    .flatten()
    .flat_map(|s| s.split_whitespace())
    .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
    .filter(|w| !w.is_empty())
    .collect();
    let opts = cgs_tone::CheckOptions {
        language_override: make.order.language.as_deref(),
        bare_title: false,
        is_sung: false,
        known_proper_nouns: &known_proper,
    };
    match cgs_tone::check(cdsq_id, &style.tone.spec, &md, &opts) {
        cgs_tone::CheckOutcome::Pass => Finding::Pass,
        cgs_tone::CheckOutcome::Fail(faults) => Finding::Faults(
            faults
                .into_iter()
                .map(|f| Fault::new(f.note, f.fix).with_place(f.place))
                .collect(),
        ),
        cgs_tone::CheckOutcome::Unproven { reason } => Finding::Unproven { note: reason },
    }
}

fn faults_or_pass(faults: Vec<Fault>) -> Finding {
    if faults.is_empty() {
        Finding::Pass
    } else {
        Finding::Faults(faults)
    }
}

fn check_format(made: &Made) -> Finding {
    let plan = match extract_timeline(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let mut faults = Vec::new();
    if plan.title.trim().is_empty() {
        faults.push(Fault::new(
            "timeline title is empty",
            "populate non-empty title in TimelinePlan",
        ));
    }
    if plan.segments.is_empty() {
        faults.push(Fault::new(
            "timeline has zero segments",
            "populate at least one segment in TimelinePlan.segments",
        ));
    }
    for seg in &plan.segments {
        if seg.active_start_ms != seg.start_ms.saturating_add(seg.pre_wait_ms) {
            faults.push(
                Fault::new(
                    format!("segment {:?} activeStartMs != startMs + preWaitMs", seg.id),
                    "compute activeStartMs = startMs + preWaitMs",
                )
                .with_place(seg.id.clone()),
            );
        }
        if seg.end_ms != seg.active_start_ms.saturating_add(seg.length_ms) {
            faults.push(
                Fault::new(
                    format!("segment {:?} endMs != activeStartMs + lengthMs", seg.id),
                    "compute endMs = activeStartMs + lengthMs",
                )
                .with_place(seg.id.clone()),
            );
        }
        if seg.end_ms > plan.total_duration_ms {
            faults.push(
                Fault::new(
                    format!(
                        "segment {:?} endMs ({}) exceeds totalDurationMs ({})",
                        seg.id, seg.end_ms, plan.total_duration_ms
                    ),
                    "set totalDurationMs >= max segment endMs",
                )
                .with_place(seg.id.clone()),
            );
        }
        for cue in &seg.cues {
            if cue.at_ms > plan.total_duration_ms {
                faults.push(
                    Fault::new(
                        format!(
                            "cue {:?} atMs ({}) exceeds totalDurationMs ({})",
                            cue.id, cue.at_ms, plan.total_duration_ms
                        ),
                        "clamp cue offsets inside the segment timeline",
                    )
                    .with_place(seg.id.clone())
                    .with_time_ms(cue.at_ms),
                );
            }
        }
    }
    faults_or_pass(faults)
}

fn check_marks(made: &Made, make: &Make<'_>) -> Finding {
    let plan = match extract_timeline(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let mut faults = Vec::new();
    for base in ["slide", "build-step"] {
        if !made
            .marks
            .iter()
            .any(|m| m.id == base && m.kind == MarkKind::Time)
        {
            faults.push(Fault::new(
                format!("missing base Time mark {base:?}"),
                format!("emit a Time mark with id {base:?}"),
            ));
        }
    }
    for m in &made.marks {
        if m.kind == MarkKind::Time
            && let MarkPosition::Number(ms) = m.position
            && (ms < 0 || (ms as u64) > plan.total_duration_ms)
        {
            faults.push(
                Fault::new(
                    format!(
                        "mark {:?} timestamp {ms} ms is outside [0, {}]",
                        m.id, plan.total_duration_ms
                    ),
                    "keep all time marks within [0, totalDurationMs]",
                )
                .with_place(m.id.clone()),
            );
        }
    }
    if plan.staging.visual_channel != "none" {
        for seg in &plan.segments {
            if seg.screen != "off" && seg.slide_id.is_some() {
                let sid = format!("slide:{}", seg.id);
                if !made
                    .marks
                    .iter()
                    .any(|m| m.id == sid && m.kind == MarkKind::Time)
                {
                    faults.push(
                        Fault::new(
                            format!("missing slide time mark {sid:?}"),
                            "emit slide:<segment> Time mark for every visible slide segment",
                        )
                        .with_place(seg.id.clone()),
                    );
                }
            }
        }
    }
    if !make.order.rough {
        for part in &plan.parts {
            if part.rough {
                faults.push(
                    Fault::new(
                        format!(
                            "finished keynote.talk embeds rough part {:?} ({} v{})",
                            part.role, part.work, part.version
                        ),
                        "re-order finished versions of rough parts before finishing the keynote",
                    )
                    .with_place(part.role.clone()),
                );
            }
        }
    }
    faults_or_pass(faults)
}

fn entry_has_field(make: &Make<'_>, cat: &str, field: &str) -> bool {
    make.entries
        .get(cat)
        .and_then(|ev| ev.value(field))
        .is_some_and(|v| !v.is_null())
}

fn entry_has_part_field(
    make: &Make<'_>,
    cat: &str,
    seg_id: &str,
    seg_role: &str,
    field: &str,
) -> bool {
    let Some(ev) = make.entries.get(cat) else {
        return false;
    };
    let part = ev.parts.iter().find(|p| p.id == seg_id).or_else(|| {
        ev.parts.iter().find(|p| {
            p.fields
                .iter()
                .find(|f| f.id == "role")
                .and_then(|f| f.value.as_ref())
                .and_then(|v| v.as_str())
                == Some(seg_role)
        })
    });
    part.is_some_and(|p| {
        p.fields
            .iter()
            .find(|f| f.id == field)
            .and_then(|f| f.value.as_ref())
            .is_some_and(|v| !v.is_null())
    })
}

fn check_timing(made: &Made, make: &Make<'_>, style: &ResolvedKeynoteStyle) -> Finding {
    let plan = match extract_timeline(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    if make.order.rough {
        return Finding::Unproven {
            note: "rough skeleton omits final runtime budget check".to_owned(),
        };
    }
    let mut faults = Vec::new();
    let mut suppressed = is_tool_less_far(make, "keynote", "duration")
        && entry_has_field(make, "keynote", "duration");
    if let Some(target_ms) = plan.target_duration_ms
        && target_ms > 0
    {
        let lo = (target_ms as f64 * 0.9).floor() as u64;
        let hi = (target_ms as f64 * 1.1).ceil() as u64;
        if plan.total_duration_ms < lo || plan.total_duration_ms > hi {
            faults.push(
                Fault::new(
                    format!(
                        "total runtime {} ms is outside target {} ms (+/-10%: {lo}..={hi} ms)",
                        plan.total_duration_ms, target_ms
                    ),
                    "adjust segment lengths or target duration to stay within +/-10%",
                )
                .with_place("keynote.duration"),
            );
        }
    }

    let lf_len = is_tool_less_far(make, "keynote", "length");
    let lf_pre = is_tool_less_far(make, "keynote", "pre-wait");
    let lf_post = is_tool_less_far(make, "keynote", "post-wait");
    for (idx, seg) in plan.segments.iter().enumerate() {
        if lf_len && entry_has_part_field(make, "keynote", &seg.id, &seg.role, "length") {
            suppressed = true;
        }
        if lf_pre && entry_has_part_field(make, "keynote", &seg.id, &seg.role, "pre-wait") {
            suppressed = true;
        }
        if lf_post
            && seg.handoff.as_deref() == Some("auto-continue")
            && plan.segments.get(idx + 1).is_some()
            && entry_has_part_field(make, "keynote", &seg.id, &seg.role, "post-wait")
        {
            suppressed = true;
        }
        let Some(kp) = find_matching_part(
            &style.keynote.parts,
            &seg.id,
            Some(&seg.role),
            |p| &p.id,
            |p| p.role.as_deref(),
        ) else {
            continue;
        };
        if let Some(exp_len) = kp.length_seconds {
            let exp_ms = (exp_len.max(0.0) * 1000.0).round() as u64;
            let lo = (exp_ms as f64 * 0.9).floor() as u64;
            let hi = (exp_ms as f64 * 1.1).ceil() as u64;
            if seg.length_ms < lo || seg.length_ms > hi {
                faults.push(
                    Fault::new(
                        format!(
                            "segment {:?} length {} ms is outside cdsk length {} ms (+/-10%)",
                            seg.id, seg.length_ms, exp_ms
                        ),
                        "match segment lengthSeconds to cdsk part length",
                    )
                    .with_place(seg.id.clone()),
                );
            }
        }
        if let Some(exp_pre) = kp.pre_wait_seconds {
            let exp_ms = (exp_pre.max(0.0) * 1000.0).round() as u64;
            if seg.pre_wait_ms.abs_diff(exp_ms) > 200 {
                faults.push(
                    Fault::new(
                        format!(
                            "segment {:?} pre-wait {} ms differs from cdsk pre-wait {} ms by > 200 ms",
                            seg.id, seg.pre_wait_ms, exp_ms
                        ),
                        "match segment preWaitSeconds to cdsk part pre-wait",
                    )
                    .with_place(seg.id.clone()),
                );
            }
        }
        if seg.handoff.as_deref() == Some("auto-continue")
            && let Some(exp_post) = kp.post_wait_seconds
            && let Some(next_seg) = plan.segments.get(idx + 1)
        {
            let exp_ms = (exp_post.max(0.0) * 1000.0).round() as u64;
            let actual_delay = next_seg.start_ms.saturating_sub(seg.active_start_ms);
            if actual_delay.abs_diff(exp_ms) > 200 {
                faults.push(
                    Fault::new(
                        format!(
                            "segment {:?} post-wait delay {} ms differs from cdsk post-wait {} ms by > 200 ms",
                            seg.id, actual_delay, exp_ms
                        ),
                        "match postWaitSeconds to cdsk part post-wait",
                    )
                    .with_place(seg.id.clone()),
                );
            }
        }
    }
    if faults.is_empty() && suppressed {
        return Finding::Unproven {
            note: "timing field omitted by tool uses.less_far".to_owned(),
        };
    }
    faults_or_pass(faults)
}

fn check_outline_size(made: &Made, make: &Make<'_>, style: &ResolvedKeynoteStyle) -> Finding {
    let plan = match extract_timeline(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    if make.order.rough {
        return Finding::Unproven {
            note: "rough skeleton omits final outline budget check".to_owned(),
        };
    }
    if is_tool_less_far(make, "outline", "unit") && entry_has_field(make, "outline", "unit") {
        return Finding::Unproven {
            note: "outline.unit omitted by tool uses.less_far".to_owned(),
        };
    }
    let unit = style.outline.unit.as_str();
    let total_measured = match unit {
        "seconds" => (plan.total_duration_ms as f64 / 1000.0).round() as u32,
        "words" => plan.total_words,
        "slides" => plan.slide_count,
        other => {
            return Finding::Unproven {
                note: format!("outline unit {other:?} is not measured on keynote timelines"),
            };
        }
    };
    let mut faults = Vec::new();
    let mut suppressed =
        is_tool_less_far(make, "outline", "size") && entry_has_field(make, "outline", "size");
    if !suppressed
        && let Some([min_v, max_v]) = style.outline.size
        && (total_measured < min_v || total_measured > max_v)
    {
        faults.push(
            Fault::new(
                format!(
                    "keynote total {total_measured} {unit} is outside outline.size [{min_v}, {max_v}]"
                ),
                format!("adjust segments to stay within {min_v}..={max_v} {unit}"),
            )
            .with_place("outline.size"),
        );
    }
    let lf_ps = is_tool_less_far(make, "outline", "part-size");
    let lf_sh = is_tool_less_far(make, "outline", "share");
    let lf_lv = is_tool_less_far(make, "outline", "level");
    for seg in &plan.segments {
        if lf_ps && entry_has_part_field(make, "outline", &seg.id, &seg.role, "part-size") {
            suppressed = true;
        }
        if lf_sh && entry_has_part_field(make, "outline", &seg.id, &seg.role, "share") {
            suppressed = true;
        }
        if lf_lv && entry_has_part_field(make, "outline", &seg.id, &seg.role, "level") {
            suppressed = true;
        }
        let Some(op) = find_matching_part(
            &style.outline.parts,
            &seg.id,
            Some(&seg.role),
            |p| &p.id,
            |p| p.role.as_deref(),
        ) else {
            continue;
        };
        if let Some([min_p, max_p]) = op.part_size {
            let part_val = match unit {
                "seconds" => (seg.length_ms as f64 / 1000.0).round() as u32,
                "words" => seg.word_count,
                "slides" => u32::from(seg.slide_id.is_some()),
                _ => 0,
            };
            if part_val < min_p || part_val > max_p {
                faults.push(
                    Fault::new(
                        format!(
                            "segment {:?} ({part_val} {unit}) is outside outline part-size [{min_p}, {max_p}]",
                            seg.id
                        ),
                        format!("adjust segment {:?} to {min_p}..={max_p} {unit}", seg.id),
                    )
                    .with_place(seg.id.clone()),
                );
            }
        }
        if let Some([min_s, max_s]) = op.share
            && (seg.share_percent < f64::from(min_s) || seg.share_percent > f64::from(max_s))
        {
            faults.push(
                Fault::new(
                    format!(
                        "segment {:?} share {:.1}% is outside outline share [{min_s}, {max_s}]%",
                        seg.id, seg.share_percent
                    ),
                    format!("adjust segment {:?} duration share", seg.id),
                )
                .with_place(seg.id.clone()),
            );
        }
        if let Some(exp_level) = op.level
            && seg.level != exp_level
        {
            faults.push(
                Fault::new(
                    format!(
                        "segment {:?} level {} != outline level {exp_level}",
                        seg.id, seg.level
                    ),
                    "align segment nesting level with outline.level",
                )
                .with_place(seg.id.clone()),
            );
        }
    }
    if faults.is_empty() && suppressed {
        return Finding::Unproven {
            note: "outline budget field omitted by tool uses.less_far".to_owned(),
        };
    }
    faults_or_pass(faults)
}

fn check_brand_text(made: &Made, make: &Make<'_>, style: &ResolvedKeynoteStyle) -> Finding {
    let plan = match extract_timeline(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let mut faults = Vec::new();
    let mut suppressed = false;
    let brand_has = |field: &str| {
        make.entries
            .get("brand")
            .and_then(|b| b.value(field))
            .is_some_and(|v| !v.is_null())
    };
    if is_tool_less_far(make, "brand", "display-name") {
        if brand_has("display-name") {
            suppressed = true;
        }
    } else if let Some(dn) = &style.brand.display_name
        && plan.brand_imprint.display_name.as_deref() != Some(dn.as_str())
    {
        faults.push(
            Fault::new(
                format!("brand display-name {dn:?} missing from brandImprint"),
                "carry brand.display-name into TimelinePlan.brandImprint",
            )
            .with_place("brand.display-name"),
        );
    }
    if is_tool_less_far(make, "brand", "slogan") {
        if brand_has("slogan") {
            suppressed = true;
        }
    } else if let Some(sl) = &style.brand.slogan
        && plan.brand_imprint.slogan.as_deref() != Some(sl.as_str())
    {
        faults.push(
            Fault::new(
                format!("brand slogan {sl:?} missing from brandImprint"),
                "carry brand.slogan into TimelinePlan.brandImprint",
            )
            .with_place("brand.slogan"),
        );
    }
    if is_tool_less_far(make, "brand", "short-name") {
        if brand_has("short-name") {
            suppressed = true;
        }
    } else if let Some(sn) = &style.brand.short_name
        && plan.brand_imprint.short_name.as_deref() != Some(sn.as_str())
    {
        faults.push(
            Fault::new(
                format!("brand short-name {sn:?} missing from brandImprint"),
                "carry brand.short-name into TimelinePlan.brandImprint",
            )
            .with_place("brand.short-name"),
        );
    }
    if faults.is_empty() && suppressed {
        return Finding::Unproven {
            note: "brand field omitted by tool uses.less_far".to_owned(),
        };
    }
    faults_or_pass(faults)
}

fn check_deck_budget(made: &Made, make: &Make<'_>, style: &ResolvedKeynoteStyle) -> Finding {
    let plan = match extract_timeline(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    if make.order.rough {
        return Finding::Unproven {
            note: "rough skeleton omits final deck text budget check".to_owned(),
        };
    }
    if plan.staging.visual_channel == "none" {
        return Finding::Unproven {
            note: "visual-channel is none; no slide cues projected".to_owned(),
        };
    }
    if !plan.has_slide_content {
        return Finding::Unproven {
            note: "no measured slide content from deck.slides; deck budgets remain unproven"
                .to_owned(),
        };
    }
    let lf_lines = is_tool_less_far(make, "deck", "max-lines");
    let lf_words = is_tool_less_far(make, "deck", "words-per-line");
    let lf_run = is_tool_less_far(make, "deck", "max-text-run");
    let mut faults = Vec::new();
    let mut text_run = 0u32;
    for seg in &plan.segments {
        if seg.slide_id.is_none() || !seg.has_slide_content {
            text_run = 0;
            continue;
        }
        if !lf_lines && seg.slide_line_count > style.deck.max_lines {
            faults.push(
                Fault::new(
                    format!(
                        "segment {:?} slide has {} lines, exceeding deck.max-lines {}",
                        seg.id, seg.slide_line_count, style.deck.max_lines
                    ),
                    "trim slide lines or raise deck.max-lines",
                )
                .with_place(seg.id.clone()),
            );
        }
        if !lf_words
            && seg.slide_line_count > 0
            && seg.slide_max_words_per_line > style.deck.words_per_line
        {
            faults.push(
                Fault::new(
                    format!(
                        "segment {:?} slide line has {} words, exceeding deck.words-per-line {}",
                        seg.id, seg.slide_max_words_per_line, style.deck.words_per_line
                    ),
                    "shorten slide lines to fit deck.words-per-line",
                )
                .with_place(seg.id.clone()),
            );
        }
        if seg.is_text_only_slide {
            text_run += 1;
            if !lf_run && text_run > style.deck.max_text_run {
                faults.push(
                    Fault::new(
                        format!(
                            "consecutive text-only slides ({text_run}) exceed deck.max-text-run {}",
                            style.deck.max_text_run
                        ),
                        "insert a visual, chart, demo, or off-screen beat to break the run",
                    )
                    .with_place(seg.id.clone()),
                );
            }
        } else {
            text_run = 0;
        }
    }
    if faults.is_empty() && (lf_lines || lf_words || lf_run) {
        return Finding::Unproven {
            note: "deck budget field omitted by tool uses.less_far".to_owned(),
        };
    }
    faults_or_pass(faults)
}
