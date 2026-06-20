# ADR-0001: Use Rust as the implementation language

- **Status:** Accepted
- **Date:** 2026-06-19

## Context

`midi-dojo` is a real-time-ish desktop application: it reads USB-MIDI input,
parses Standard MIDI Files, runs matching logic, and (eventually) synthesizes
audio with a tight latency budget. The author wants to **master a systems
language** (C/C++ or Rust) and the project is **open source**, so build ergonomics
and contributor friction matter.

Both Rust and C++ are fully capable here. The realtime + concurrent nature of the
code (MIDI callback thread, audio callback thread, UI thread) is exactly where
memory-safety and data-race classes of bug are easy to introduce and painful to
debug.

## Decision

Build `midi-dojo` in **Rust**.

Concrete stack: `midir` (MIDI I/O), `midly` (SMF parsing), `ratatui` + `crossterm`
(TUI), `crossbeam-channel` (lock-free messaging), and later `cpal` + a SoundFont
synth (`rustysynth`/`oxisynth`) for audio.

## Rationale

- Best-in-class, well-maintained crates for every piece we need.
- Compile-time prevention of data races and memory errors in the concurrent,
  realtime code — the riskiest part of this project.
- `cargo` gives one-command builds, tests, formatting, and lint, lowering the
  barrier for open-source contributors and for the author's own learning.
- Strong cross-platform story (CoreMIDI/CoreAudio, ALSA, WinMM) without manual
  dependency wrangling.

## Consequences

- A learning curve around ownership/borrowing, especially passing data into the
  realtime callbacks. Mitigated by the channel-based, lock-free design.
- C++-specific ecosystem knowledge (RtMidi, PortAudio, FluidSynth) is not used.
- If a future need demands C/C++ libraries, Rust's FFI remains available.
