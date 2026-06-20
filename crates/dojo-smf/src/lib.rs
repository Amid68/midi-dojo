// SPDX-License-Identifier: GPL-3.0-or-later

//! # dojo-smf
//!
//! Standard MIDI File parsing for `midi-dojo`: turning a `.mid` file into the
//! `Lesson` model (ordered steps, tempo map, hand assignment) defined in
//! `dojo-core`.
//!
//! This crate is an intentional placeholder at milestone M0. The real parser —
//! built on [`midly`](https://docs.rs/midly) — lands in M1 ("the Synthesia
//! view"), once `dojo-core` defines the lesson model it compiles into.
