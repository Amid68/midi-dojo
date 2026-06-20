// SPDX-License-Identifier: GPL-3.0-or-later

//! # dojo-core
//!
//! The pure, deterministic heart of `midi-dojo`. This crate performs **no I/O**,
//! spawns **no threads**, and owns **no clock** — it is a library of plain data
//! types and functions that can be exercised entirely from unit tests.
//!
//! At milestone M0 it provides the MIDI primitives that the device adapters parse
//! raw bytes into: [`MidiMessage`] and the [`note_name`] helper. The lesson
//! model, matcher state machine, and practice modes described in the architecture
//! document arrive in later milestones, and will live here alongside them.

mod midi;

pub use midi::{note_name, MidiMessage};
