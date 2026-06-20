# ADR-0003: First user interface is a terminal UI (ratatui)

- **Status:** Accepted
- **Date:** 2026-06-19

## Context

`midi-dojo` needs a Synthesia-style view of upcoming notes plus live feedback
(current expected note, correct/wrong flashes, score). The interface could be a
terminal UI, a desktop GUI, or initially headless. The priority for early
milestones is getting the **matching engine** right, not visual polish.

## Decision

Build the first interface as a **terminal UI using `ratatui`** (with `crossterm`).
Keep all UI behind the `dojo-tui` crate; the pure `dojo-core` engine has no
knowledge of it, so a desktop GUI can be added later without touching the core.

## Rationale

- Fast to iterate; keeps focus on the engine and the realtime input loop.
- No windowing/graphics stack to fight while learning Rust.
- A scrolling falling-notes view and a keyboard strip are very achievable in a
  TUI and run anywhere a terminal does.
- The functional-core design means the GUI is a swap of the shell, not a rewrite.

## Consequences

- Visual fidelity is lower than a native GUI (character cells, limited color);
  acceptable for v1 and for a practice tool.
- A future desktop GUI (egui/iced) is explicitly deferred (roadmap M4, optional)
  and will reuse `dojo-core` unchanged.
