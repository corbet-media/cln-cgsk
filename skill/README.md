---
name: cgsk
description: Plan and synchronize keynote talks (`keynote.talk`) deterministically in code as JSON timelines (`timeline`) with `cds` staging/timing rules, contracted parts (`story.arc`, `outline.plan`, `text.script`, `audio.voiceover`, `deck.slides`), and `slide` / `build-step` marks.
---

# cgsk: keynote talks

1. **Look at `works/` first.** Run `cgsk list --store .` and `cgsk find --store . <words>` to inspect earlier keynotes and `works/<name>/notes.md`. Where derived `cds` entry fields disagree with the person's verbatim `words`, the person's words win.
2. **Code plans and joins.** `cgsk` computes clocks, cues, presenter prompts, and marks deterministically (`Determinism::Repeatable`). It calls no model itself. Contract `cgss` (`story.arc`), `cgso` (`outline.plan`), `cgst` (`text.script`), `cgsa` (`audio.voiceover`), and `cgsd` (`deck.slides`) via `make.parts` when parts need to be made; pass description names (`entries`) and verbatim `words`, never retellings.

## Kind & borders

| Use `cgsk` (`keynote.talk`) when | Does not belong here |
|---|---|
| Output is a synchronized talk timeline (`timeline`, `application/json`) driving spoken cues, slides, build steps, sound stings, and presenter prompts (`slide` and `build-step` marks) | Standalone slide decks (`cgsd`), narrative arcs (`cgss`), outlines (`cgso`), scripts (`cgst`), voiceovers (`cgsa`), sound effects (`cgsz`), motion/longform/demo films (`cgsm`, `cgsl`, `cgsu`) |

## Brief, `cds`, parts, and `rough`

- **Schema**: `schema/keynote.talk.brief.json` (`cgsk schema keynote.talk`).
- **Required fields**: `title`, `summary`, `rights` (`holder`, SPDX `license`, `territories`, `audience`), plus at least one `segments` entry, contracted part, input role, or `"rough": true` on the order.
- **`cds` categories (`uses.toml`)**: Reads `keynote`, `brand` (text identity), `deck` (text budgets & stepping), `outline` (seconds/words/slides sizing), `story` (`turn`, `feel`), `voice` (`languages`, `pace`, `pauses`), `sound` (`kind`, `duration`), `motion` (`reveal`, `stagger`, `transition`, `audio-sync`), and `tone` (`language-tag`, `prefer-words`, `heading-case`). Visual/pixel/typography/acoustic fields (`look`, palettes, margins, contrast, room acoustics, etc.) are forwarded to contracted parts and reported in `notFollowed`. Without entries, `cgsk` falls back to `cgsk-neutral-dark` (solo open-stage, `stage-view`, `backdrop`, `hybrid` advance, `cue-card` prompting).
- **Sync clock**: Spoken word `Time` marks from `audio.voiceover` drive the clock; without audio, `text.script` or inline lines estimate duration from `voice.pace` (WPM) and `voice.pauses`. Slide and build-step cues attach to those timestamps (`slide`, `build-step` marks).
- **Single-part revisions & rough wholes**: Set `"rough": true` for a complete timeline skeleton and time marks without spending. Revise one part via `order.part` (e.g. `"voice"` or `"deck"`) so unaffected parts keep their exact recorded versions byte-for-byte.

## Examples (`brief` payloads)

### Direct keynote timeline brief

```json
{
  "title": "Why safe repeats keep the same order id",
  "summary": "Three-minute engineering keynote on idempotent orchestration and recovery.",
  "speaker": "Ada",
  "targetDurationMinutes": 3,
  "segments": [
    {
      "id": "opening",
      "title": "The dropped reply problem",
      "role": "opening",
      "lengthSeconds": 90,
      "preWaitSeconds": 2,
      "handoff": "wait-cue",
      "screen": "off",
      "intensity": "steady",
      "cueSync": "parallel",
      "trigger": "house lights drop; speaker steps onto mark",
      "lines": [
        { "speaker": "Ada", "text": "When a reply drops, retrying blind doubles the damage." }
      ]
    },
    {
      "id": "close",
      "title": "One rule for every retry",
      "role": "close",
      "lengthSeconds": 88,
      "screen": "slides",
      "slideId": "slide-takeaway",
      "intensity": "falling",
      "cueSync": "parallel"
    }
  ],
  "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
}
```

### Contracting story, outline, script, voiceover, and deck parts

```json
{
  "title": "Deterministic factories from parts",
  "summary": "Synchronized keynote combining contracted story, outline, script, voiceover, and deck.",
  "storyPart": { "role": "story", "brief": { "title": "Factory composition", "premise": "Build small verified parts into a timeline", "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" } } },
  "outlinePart": { "role": "outline", "brief": { "topic": "Factory composition", "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" } } },
  "scriptPart": { "role": "script", "brief": { "topic": "Factory composition", "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" } } },
  "voicePart": { "role": "voice", "brief": { "title": "Main narration", "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" } } },
  "deckPart": { "role": "deck", "brief": { "title": "Factory slides", "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" } } },
  "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
}
```
