# midi-dojo — Architecture

This document describes the design of `midi-dojo`, a strict MIDI practice tool.
It is the authoritative reference for *why* the system is shaped the way it is.
Individual decisions are recorded as [ADRs](adr/).

- **Language:** Rust ([ADR-0001](adr/0001-language-rust.md))
- **Enforcement (v1):** Gating ([ADR-0002](adr/0002-enforcement-gating-first.md))
- **First interface:** Terminal UI / ratatui ([ADR-0003](adr/0003-interface-ratatui.md))
- **Target platform (v1):** macOS (CoreMIDI / CoreAudio); cross-platform by design
- **Reference hardware:** Casio CDP-S110 (88-key) over USB-MIDI

---

## 1. Goals and non-goals

### Goals
- Read a Standard MIDI File and turn it into a guided, note-by-note lesson.
- **Strictly enforce correctness:** the lesson will not advance past a note until
  the player plays it correctly; wrong notes produce an unmistakable buzzer.
- A Synthesia-style scrolling view of upcoming notes, in the terminal.
- Low, predictable input-to-feedback latency.
- Be a *teacher*: patient (wait mode), with practice aids (looping, slow-down).
- Clean, testable, well-documented code suitable for an open-source project and
  for learning Rust deeply.

### Non-goals (for now)
- Not a DAW, not a notation editor, not a transcription tool.
- Not a general MIDI router/sequencer (Logic Pro already does that).
- No cloud accounts, no telemetry, no network features in v1.
- Not aiming for sample-accurate musical timing in v1 — *correctness* first,
  *expressive timing scoring* later.

---

## 2. The core constraint: who makes the sound?

This single fact shapes the entire design.

When you press a key on the CDP-S110, **the piano generates the sound itself, in
hardware, instantly.** The computer is not in that path. Therefore software
*cannot* "refuse to play" a note you physically pressed — the bell is already
rung. There are exactly two ways to build a strict trainer around this:

### Model A — Gating (v1, default)
The piano always sounds whatever you press; we do not try to suppress it.
Instead the dojo gates **progress**:

- The lesson cursor advances **only** when the correct note(s) are played.
- A wrong note triggers a **buzzer** and does **not** advance the cursor.

Pros: works on *any* keyboard with zero configuration; no synth needed; no
latency added to the player's own sound. Cons: the player still hears their own
mistakes (which is arguably fine — and pedagogically honest).

### Model B — Sound-routing (later)
Set the piano to **Local Control Off** (MIDI CC 122 = 0) so pressing a key
produces **no internal sound** and only emits MIDI. The dojo then:

- Receives the note, decides correctness, and **only then** synthesizes it.
- A wrong note is simply **never sounded** — the player hears a buzzer instead.

Pros: the true "refuses to play wrong notes" experience. Cons: depends on the
CDP-S110 honoring Local Control Off (**must be verified on the unit** — see
[Risks](#9-risks--open-questions)); requires a built-in synth; adds a
key-to-sound latency budget that must be kept tight.

**Crucially, the matching engine is identical for both models.** Only the
*output side* differs: Model A emits `{Advance | Buzz}`; Model B additionally
emits `{PlaySound | SuppressSound}`. We build the engine model-agnostic and
select behavior with a flag. This is why we can ship A now and add B with no
rewrite of the core.

---

## 3. Architectural style: functional core, imperative shell

The hard, interesting part — deciding whether a note is right and what should
happen — is implemented as a **pure, deterministic core** with **no I/O, no
threads, no clock of its own**. Everything device- and platform-specific lives
in thin **adapters** around it.

```
                          ┌──────────────────────────────────────────┐
   Casio CDP-S110         │                midi-dojo                  │
   ┌──────────┐  USB-MIDI │  ┌────────────────────────────────────┐  │
   │  keys    │──note on──┼─▶│  midi-in adapter (midir)            │  │
   │          │   /off    │  │  RT thread: timestamp + enqueue    │  │
   └──────────┘           │  └───────────────┬────────────────────┘  │
        ▲                 │       lock-free channel (crossbeam)       │
        │ (Model B only)  │                   ▼                       │
        │  sound routed   │  ┌────────────────────────────────────┐  │
        │  via synth      │  │       ENGINE  (pure core)          │  │
        │                 │  │  ─────────────────────────────     │  │
   .mid lesson file       │  │  • clock / scheduler (tempo)       │  │
   ┌──────────┐  parse    │  │  • lesson model (steps / chords)   │  │
   │ song.mid │──midly───▶│  │  • Matcher state machine           │  │
   └──────────┘           │  │  in:  Input (MidiEvent | Tick)     │  │
                          │  │  out: Vec<Command>                 │  │
                          │  └───────┬───────────────┬────────────┘  │
                          │   Commands│               │Commands       │
                          │           ▼               ▼               │
                          │  ┌─────────────────┐ ┌──────────────────┐ │
                          │  │ audio adapter   │ │ ui adapter       │ │
                          │  │ cpal + synth +  │ │ ratatui (TUI):   │ │
                          │  │ buzzer          │ │ falling notes,   │ │
                          │  └─────────────────┘ │ score, cursor    │ │
                          │                      └──────────────────┘ │
                          └──────────────────────────────────────────┘
```

The core is, in essence, one function:

```
fn step(state: &mut SessionState, input: Input) -> Vec<Command>
```

Deterministic in, deterministic out. That makes the teacher logic **fully unit
testable** without any hardware: feed it a scripted sequence of note events and
assert on the emitted commands.

---

## 4. Module breakdown (Cargo workspace)

A workspace keeps the pure core physically separate from anything that does I/O.

```
midi-dojo/
├── Cargo.toml                 # workspace manifest
├── Cargo.lock                 # committed (this is an application)
├── crates/
│   ├── dojo-core/             # pure engine — NO I/O, NO threads
│   │   ├── lesson model (Step, Note, Hand, Lesson)
│   │   ├── matcher state machine
│   │   ├── practice modes (Wait, PlayAlong, Loop, ...)
│   │   └── clock / scheduler logic
│   ├── dojo-smf/              # Standard MIDI File parsing (midly) → Lesson
│   ├── dojo-midi/             # midir adapter: device discovery, in/out,
│   │                          #   Local Control Off (CC 122) for Model B
│   ├── dojo-audio/            # cpal output: SoundFont synth + buzzer (Model B)
│   └── dojo-tui/              # ratatui front-end + the main binary
├── docs/                      # this design + ADRs
├── assets/lessons/            # ONLY redistributable / public-domain samples
└── .github/workflows/         # CI
```

**Dependency direction is strictly inward.** `dojo-core` depends on *nothing*
project-specific. Adapters depend on `dojo-core`. `dojo-tui` wires everything
together. The core never learns that `midir`, `cpal`, or a terminal exist.

| Crate | Responsibility | Key external deps |
|-------|----------------|-------------------|
| `dojo-core` | Lesson model, matcher, modes, clock — pure logic | none (maybe `thiserror`) |
| `dojo-smf` | Parse `.mid` → `Lesson` | `midly` |
| `dojo-midi` | Enumerate devices, read input, send output, local-off | `midir` |
| `dojo-audio` | Synthesize correct notes + buzzer (Model B) | `cpal`, a SoundFont synth (`rustysynth`/`oxisynth`) |
| `dojo-tui` | Render, input loop, glue, config | `ratatui`, `crossterm`, `crossbeam-channel` |

---

## 5. The matching engine (the heart)

### 5.1 Compiling a lesson

A `.mid` file is parsed and compiled into an ordered list of **Steps**. A Step is
the set of notes that must sound *together* before the lesson advances — a single
note or a chord — tagged with hand and timing.

```
Note  { key: u8 /* MIDI 0–127 */, velocity: u8 }
Step  { id: usize, notes: SmallSet<Note>, hand: Hand, t_start, t_end }
Lesson{ steps: Vec<Step>, ticks_per_beat, tempo_map }
```

Compilation rules (notes near-simultaneous → one Step) and hand assignment
(by MIDI track/channel, or by a split point) are documented inline in
`dojo-core`. They are deliberately data-driven so they can be tuned.

### 5.2 Matcher state

```
SessionState {
    cursor:  usize,        // index of the current Step
    pending: SmallSet<u8>, // notes of current Step not yet correctly played
    held:    SmallSet<u8>, // keys physically down right now
    mode:    Box<dyn Mode>,// strategy: Wait / PlayAlong / ...
    stats:   Stats,        // correct / wrong / streak / timing
}
```

### 5.3 Strict rules (model-agnostic core)

| Input | Condition | Commands emitted |
|-------|-----------|------------------|
| `NoteOn(k)` | `k ∈ pending` | `Correct(k)` → remove from `pending`; if now empty → `AdvanceCursor` (+ Model B `PlaySound(k)`) |
| `NoteOn(k)` | `k ∉ pending` | `Wrong(k)` → `Buzz` (+ Model B `SuppressSound(k)`); cursor unchanged |
| `NoteOff(k)` | — | update `held`; feeds legato/repeat handling |
| `Tick(t)` | mode-dependent | Wait mode: no auto-advance. PlayAlong: advance/score by time. |

The **Mode** is a strategy object so the rule set is swappable without touching
the matcher's bookkeeping:

- **Wait mode** (the headline feature): the clock is paused; advance happens
  *only* on correct input. The patient teacher.
- **PlayAlong mode**: clock runs at tempo; notes are scored for timing accuracy;
  the lesson never blocks.
- **Loop**: restrict to a Step range (e.g. bars 9–16) and repeat.
- **Tempo scale**: play the lesson at a fraction of tempo (e.g. 60%).
- **Hands**: left-only / right-only / together (filter Steps by `Hand`).

### 5.4 Decisions to pin down (defaults chosen, revisitable)
- **Chords**: order-independent; all required notes before advancing.
- **Velocity**: ignored for correctness in v1 (later: an "expressive" mode).
- **Octave errors**: counted as wrong (strict).
- **Sustain pedal** (SP-3): ignored in v1; later a pedal-aware mode.
- **Extra/early notes** in Wait mode: treated as wrong → buzz, no advance.
- **Repeated & legato notes** across Steps: handled via `held` so a key held
  from the previous Step is not falsely required to be re-struck. This is the
  trickiest edge set and gets dedicated tests.

---

## 6. Concurrency & real-time model

Three execution contexts, communicating only by **lock-free channels**. The
golden rule: **never take a lock inside a real-time callback** (MIDI or audio).

1. **MIDI-in callback thread** (owned by `midir`): timestamp each event and push
   it to a channel. No allocation, no decision logic.
2. **Engine + UI thread**: drains MIDI events and clock ticks, runs the pure
   matcher, renders the TUI (~60 fps). This is where all the logic lives.
3. **Audio callback thread** (owned by `cpal`, Model B only): pulls note/buzzer
   commands from a queue and synthesizes. Allocation-free, lock-free.

```
midir cb ──(crossbeam ch)──▶ engine/ui thread ──(crossbeam ch)──▶ cpal cb
 (RT)                          (logic + render)                     (RT)
```

**Latency budget:**
- Model A: only the *buzzer* path matters; the player's own piano sound is
  immediate. Target buzzer + visual feedback < ~30 ms (perceived as instant).
- Model B: full key-to-sound path must stay **< 15 ms** or playing feels laggy.
  This is the number to protect and to benchmark.

---

## 7. Data & configuration

- **Lessons:** `.mid` files chosen by the user at runtime. Bundled samples must
  be public-domain only (see hygiene below).
- **Config:** a small TOML file (selected MIDI device, split point, default
  mode, buzzer choice) in the OS config dir. No secrets.
- **Progress/stats:** stored locally in the OS data dir (`/data/` is git-ignored
  for in-tree dev). Private to each player; never committed.

---

## 8. Testing & quality strategy

- **Core is golden-path testable** without hardware: scripted `Input` sequences
  → asserted `Vec<Command>`. Cover chords, wrong notes, legato, repeats,
  mode switches, looping.
- **`dojo-smf`** tested against small hand-built `.mid` fixtures (public domain).
- **Adapters** kept thin enough to verify manually + with smoke tests; a fake
  MIDI source allows integration tests without a physical piano.
- **CI** (GitHub Actions): `cargo fmt --check`, `cargo clippy -D warnings`,
  `cargo test` on macOS + Linux (+ Windows once supported).
- **Benchmarks** for the Model-B latency path once it exists.

---

## 9. Risks & open questions

1. **Does the CDP-S110 honor Local Control Off (CC 122)?** Gates Model B.
   Verify early by sending CC 122 = 0 and checking the internal voice silences.
   If not supported, Model B falls back to "headphones in the piano, route audio
   through the dojo" or stays Model-A only.
2. **Model-B round-trip latency** on macem/CoreAudio — must be measured, not
   assumed.
3. **SoundFont choice & license** for the built-in synth (Model B) — must be
   redistributable or download-on-first-run.
4. **Matcher edge cases** (legato, repeated notes, grace notes) — the main
   correctness risk in the core; mitigated by heavy unit testing.
5. **Lesson hand/chord compilation** heuristics — may need per-file tuning.

---

## 10. Open-source hygiene — no sensitive data

This project has no API keys, but MIDI tools have real legal/data traps. These
are enforced by [`.gitignore`](../.gitignore) and called out in contribution
guidelines:

- **Copyrighted MIDI files** — never commit `.mid` lessons you didn't create or
  that aren't clearly licensed. All `*.mid`/`*.midi` are ignored by default; a
  short allowlist under `assets/lessons/` carries only public-domain samples.
- **SoundFonts** (`.sf2`/`.sf3`) — often large and non-redistributable; ignored.
  Ship a download script, not the file.
- **Player data** — progress, stats, and any recording of *you* playing live in
  the OS data dir / git-ignored `/data/`; never committed.
- Standard ignores: `/target`, `.DS_Store`, `*.log`, `.env*`.
- `Cargo.lock` **is** committed (this is an application, not a library).

---

## 11. Roadmap

See [`ROADMAP.md`](ROADMAP.md) for the milestone plan (M0–M4) with concrete
acceptance criteria.
