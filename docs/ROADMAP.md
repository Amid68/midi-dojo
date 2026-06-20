# midi-dojo — Roadmap

Milestones are vertical slices: each one ends with something you can *run* and a
clear acceptance test. Decisions in effect: Rust · Gating-first · ratatui.

Legend: ☐ todo · ◐ in progress · ☑ done

---

## M0 — Scaffolding & "the piano talks to us"
*Goal: a healthy Rust workspace and proof that the CDP-S110 reaches our code.*

- ☐ Cargo workspace with empty `dojo-core`, `dojo-smf`, `dojo-midi`, `dojo-tui`.
- ☐ `LICENSE-GPLv3`, license headers policy, `CONTRIBUTING.md`.
- ☐ CI: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` (macOS+Linux).
- ☐ `dojo-midi`: list MIDI input devices.
- ☐ `cargo run` subcommand that prints live note-on/off from the piano.

**Acceptance:** plugging in the CDP-S110 and pressing keys prints timestamped
note events in the terminal. CI is green on a trivial test.

---

## M1 — The Synthesia view (no enforcement yet)
*Goal: see the lesson scroll by at tempo.*

- ☐ `dojo-smf`: parse a `.mid` into the `Lesson` model (Steps, tempo map, hands).
- ☐ `dojo-core`: lesson model + a clock that advances by tempo.
- ☐ `dojo-tui`: scrolling/falling-notes view with a play cursor; piano-keyboard
  strip showing the current expected note(s).
- ☐ PlayAlong mode (time-driven, non-blocking) wired end to end.

**Acceptance:** load a public-domain `.mid` and watch notes scroll past a cursor
at the correct tempo, hands color-coded.

---

## M2 — The strict teacher (Gating) ★ headline feature
*Goal: the dojo refuses to advance until you play the right note.*

- ☐ `dojo-core`: matcher state machine (`pending`/`held`/`cursor`) + **Wait mode**.
- ☐ Buzzer feedback on wrong note (simple tone via `dojo-audio` or terminal bell).
- ☐ Live MIDI input → matcher → UI: cursor advances only on correct note(s);
  wrong notes buzz and the cursor holds.
- ☐ Chord handling (order-independent), legato/repeat edge cases, with unit tests.
- ☐ Visual feedback: highlight required notes, flash on correct/wrong.

**Acceptance:** play a lesson in Wait mode; a wrong note buzzes and does not
advance; the correct note advances; chords require all notes. Core matcher tests
pass for chords, wrong notes, legato, and repeats.

---

## M3 — Practice aids & true sound-routing (Gating → Routing)
*Goal: make it a real practice tool, and add Model B if the hardware allows.*

- ☐ Section looping, tempo scaling (e.g. 60%), hands-separate/together.
- ☐ Scoring & stats (accuracy, streak, timing in PlayAlong); local persistence.
- ☐ **Verify Local Control Off (CC 122) on the CDP-S110.**
- ☐ If supported: `dojo-audio` SoundFont synth; route correct notes, suppress
  wrong ones (Model B). Measure key-to-sound latency (target < 15 ms).
- ☐ Config file (device, split point, default mode, buzzer).

**Acceptance:** loop a hard bar at 60% tempo; left-hand-only practice works; in
Model B (if available) wrong notes are silent and only correct notes sound, with
no perceptible lag.

---

## M4 — Polish & release
*Goal: something other beginners can install and use.*

- ☐ First-run UX: device picker, download-on-demand SoundFont (no bundled `.sf2`).
- ☐ A small set of public-domain sample lessons in `assets/lessons/`.
- ☐ Docs: user guide, "set up Local Control Off on Casio" how-to.
- ☐ Packaging / release builds; tagged release; apply chosen license.
- ☐ (Optional, deferred) desktop GUI front-end reusing `dojo-core`.

**Acceptance:** a new user can clone, build, plug in a keyboard, load a sample
lesson, and practice in Wait mode following the README alone.

---

## Deferred / someday
- MusicXML or notation rendering.
- Expressive/velocity scoring; pedal-aware practice.
- Recording & playback of practice sessions.
- Windows/Linux polish and CI parity.
