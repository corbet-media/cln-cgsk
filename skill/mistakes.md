# Typical mistakes with keynotes

Handed to a fresh blind critic only (`cgs` `docs/LAYOUT.md`). Every entry reports what goes wrong, how to spot it, and what to do.

## 1. Runtime overrun or pacing whiplash
- **what goes wrong**: Total keynote runtime exceeds `keynote.duration`, or segment `length` plus `pre-wait` / `post-wait` holds clash with rapid auto-advancing slides (`cdsk/guide.md`, `cdsq/checks/keynote.toml`).
- **how to spot it**: Compare `totalDurationMs` against `keynote.duration` (+/-10%) and check each segment's `preWaitMs`, `lengthMs`, and `postWaitMs` against `cdsk` part expectations.
- **what to do**: Adjust segment `lengthSeconds`, trim spoken word count at `voice.pace` WPM, or remove unmotivated `pre-wait` holds.

## 2. Desynchronized spoken-word-to-slide cues
- **what goes wrong**: Slide or build-step cues fire before the spoken trigger, lack `slide` / `build-step` `Time` marks, or fall outside `[0, totalDurationMs]` (`CONCEPT.md`, `KINDS.md`).
- **how to spot it**: Check every `slide` and `build-step` mark in `chain.toml` against `timeline.json` segment timestamps and `voicePart`/`scriptPart` line windows.
- **what to do**: Anchor slide and build-step transitions directly to spoken-word `Time` marks from `audio.voiceover` or `text.script`.

## 3. Channel competition and reading slides aloud
- **what goes wrong**: Speakers read dense bullet slides word-for-word, or `visual-channel = "none"` still schedules projected slide cues (`cdsk/guide.md`, `cdsd/form.toml`).
- **how to spot it**: Compare spoken lines against slide cues and `never` rules, and check `visual-channel` vs segment `screen` states and `notFollowed`.
- **what to do**: Keep slide cues sparse under `performed` / `backdrop`, honour `never` rules, and suppress slide cues when `visual-channel = "none"`.

## 4. Broken handoff, advance, or post-wait contracts
- **what goes wrong**: `advance = "cued"` mixes in `auto-continue` handoffs without `hybrid`, the final segment declares a `handoff`, or `post-wait` exceeds or contradicts segment duration (`cdsk/form.toml`).
- **how to spot it**: Inspect `staging.advance` and every segment's `handoff`, `preWaitMs`, and `postWaitMs` in `timeline.json`.
- **what to do**: Align segment `handoff` modes with `advance` (`cued` -> `wait-cue`, `timed` -> `auto-follow`/`auto-continue`, `hybrid` -> per-part), omit `handoff` on the closing segment, and keep `post-wait` within segment timing.

## 5. Prompting or stage-blocking mismatch
- **what goes wrong**: `speaker-place` is applied when `framing = "off-camera"`, `prompting = "scripted"` has no spoken lines, or `cue-card` / `speaker-notes` segments carry blank presenter cues (`cdsk/form.toml`).
- **how to spot it**: Check `speakerPlace` vs `framing` and inspect each segment's `presenterPrompt` against `staging.prompting`.
- **what to do**: Report `keynote.speaker-place` in `notFollowed` when `off-camera`, and populate `presenterPrompt` strictly according to `prompting`.

## 6. Rough parts in finished keynotes or deck/outline drift
- **what goes wrong**: A finished (`rough: false`) keynote embeds a `rough: true` story, outline, script, voiceover, or deck part, or violates `outline.size` / `deck.max-lines` / `deck.words-per-line` / `deck.max-text-run` (`CONCEPT.md`, `cdsd/form.toml`).
- **how to spot it**: Inspect `works_used` rough flags in `chain.toml` and check slide line counts, consecutive text-only slides, and `outline` budgets.
- **what to do**: Refuse rough contracted parts on finished orders and enforce `outline` and `deck` numeric bounds in `k.outline_size` and `k.deck_budget`.

## 7. Missing brand identity or tone violations in headings and cues
- **what goes wrong**: `brand.display-name` / `short-name` / `slogan` are dropped from `brandImprint`, `prefer-words` swaps are missed on cue labels or titles, or headings/language tags disagree with `cdst` (`cdsb/form.toml`, `cdst/form.toml`).
- **how to spot it**: Run `k.brand_text`, `k.tone_language_tag`, `k.tone_prefer_words`, and `k.tone_heading_case` against `timeline.json`.
- **what to do**: Carry all resolved brand imprint fields into `brandImprint` and apply `prefer-words` and `heading-case` uniformly across titles and spoken cues.
