# cgsk

`cgsk` plans and synchronizes performed keynote talks (`keynote.talk`) deterministically in code (`Determinism::Repeatable`), joining `cds` staging/timing rules with contracted parts into a single timeline (`timeline`, `application/json`) with `slide` and `build-step` time marks.

## What `cgsk` makes

- **Kind**: `keynote.talk`
- **Output**: `timeline` (`application/json`) — ordered stage segments with exact millisecond clocks (`startMs`, `preWaitMs`, `activeStartMs`, `lengthMs`, `postWaitMs`, `endMs`), handoffs, speaker blocking/framing, screen states, presenter prompts, synchronized slide/build-step/sound/motion cues, and resolved design tokens.
- **Marks**: `slide` and `build-step` (`MarkKind::Time`) mapping spoken-word timestamps and cue triggers to slide IDs and incremental build steps.
- **Contracted parts (`make.parts`)**: `story.arc`, `outline.plan`, `text.script`, `audio.voiceover`, and `deck.slides`. Spoken-word marks from `audio.voiceover` (or line timings from `text.script`) drive the clock; slides, build steps, sound cues, and motion cues follow their marks. Single-part revisions (`order.part`) exchange only the changed part and keep all others byte-for-byte.
- **Rough wholes**: `rough: true` produces a complete timeline skeleton and time marks without spending money or requiring finished contracted parts.

## What `cgsk` does not make (border)

`cgsk` calls no model and renders no pixels, slides, or waveforms itself:

- Narrative arcs belong to `cgss` (`story.arc`).
- Structural outlines belong to `cgso` (`outline.plan`).
- Spoken scripts belong to `cgst` (`text.script`).
- Synthesized voiceovers and audio programmes belong to `cgsa` (`audio.voiceover`).
- Slide decks and slide layouts belong to `cgsd` (`deck.slides`).
- Non-voice sound effects and jingles belong to `cgsz` (`sound.*`).
- Video takes and animated sequences belong to `cgsf` (`film.take`) and `cgsm` (`motion.film`).
- Multi-clip video assembly belongs to `cgsl` (`longform.film`).
- Software product demos belong to `cgsu` (`demo.film`).

`cgsk` reads the nine timeline-active categories (`keynote`, `brand` text identity, `deck` line budgets and stepping, `outline`, `story`, `voice`, `sound`, `motion`, and `tone`) declared in `uses.toml`, falls back to `"cgsk-neutral-dark"` when no description is given, honours verbatim `words` over derived fields, and leaves `look` and other rendered-visual, acoustic, and prose-only fields in `notFollowed` while forwarding description names to contracted parts.
