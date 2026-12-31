# `own` tool (`cgsk-own`)

Built-in deterministic Rust timeline joiner for `keynote.talk` (`timeline.json`). Requires no external executables on `PATH`.

## Strengths

- Emits deterministic pretty-printed UTF-8 JSON (`timeline.json`) and synchronized `slide` and `build-step` `MarkKind::Time` marks.
- Projects millisecond clocks across sequential, timed overlapping (`auto-continue`), and `waited` handoffs without drifting past `totalDurationMs`.
- Encodes staging cues, speaker blocking, sound triggers, motion reveals, and tone-adjusted headings cleanly.

## Traps and rules

- **Timeline only:** Visual rendering of slide decks (`deck.slides`), waveforms (`audio.voiceover`), and spoken scripts (`text.script`) belong to contracted parts; pixel, colour, and typography fields stay in `notFollowed`.
- **No symlinks:** `--plan` and `--out` reject symbolic links anywhere along their path (`Refusal::conflict`).
