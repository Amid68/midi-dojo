# ADR-0002: Enforce correctness via Gating first; add Sound-routing later

- **Status:** Accepted
- **Date:** 2026-06-19

## Context

The defining feature is strictness: wrong notes must not be rewarded. But a
digital piano (Casio CDP-S110) **produces its own sound in hardware** the instant
a key is pressed — software cannot suppress a note the player physically played
unless the piano is set to *Local Control Off* (MIDI CC 122 = 0), which routes
key presses to MIDI only and silences the internal voice.

This yields two enforcement models:

- **Model A — Gating:** the piano always sounds; the dojo blocks lesson *progress*
  until the correct note is played, and buzzes on wrong notes.
- **Model B — Sound-routing:** with Local Control Off, the dojo owns the sound and
  simply never plays wrong notes (the literal "refuse to play" experience).

Whether the CDP-S110 honors Local Control Off is unverified, and Model B adds a
synth, a latency budget, and a SoundFont-licensing concern.

## Decision

Ship **Model A (Gating) first**. Design the matching engine to be
**model-agnostic** so Model B is an output-side addition, not a rewrite. Add
Model B in M3, contingent on verifying Local Control Off on the hardware.

## Rationale

- Model A works on **any** keyboard with **zero configuration** — fastest path to
  the headline "won't let me move on until I'm right" behavior.
- The matcher (right/wrong, advance/hold) is identical for both models; only the
  emitted commands differ (`Buzz/Advance` vs. additionally `PlaySound/Suppress`).
- De-risks the project: we are not blocked on an unverified firmware capability.

## Consequences

- In v1 the player still hears their own wrong notes (pedagogically acceptable,
  arguably honest feedback).
- Model B remains a clean later increment guarded by a config flag.
- A hardware verification task (CC 122) is tracked in the roadmap (M3) and risks.
