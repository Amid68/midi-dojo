// SPDX-License-Identifier: GPL-3.0-or-later

//! MIDI message primitives.
//!
//! Turning raw MIDI bytes into structured messages is pure logic, so it lives in
//! the core where it can be unit-tested without any hardware.

/// A parsed MIDI channel-voice message that `midi-dojo` acts on.
///
/// Only note on/off are modelled today; other channel-voice and system messages
/// are intentionally dropped during parsing, as they do not affect gating.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiMessage {
    /// A key was pressed. `velocity` is how hard it was struck (1–127).
    NoteOn { channel: u8, key: u8, velocity: u8 },
    /// A key was released.
    NoteOff { channel: u8, key: u8, velocity: u8 },
}

impl MidiMessage {
    /// Parse one raw MIDI message into a [`MidiMessage`].
    ///
    /// Returns `None` for messages we do not model (control change, pitch bend,
    /// system messages, …) and for truncated/empty input. By MIDI convention a
    /// note-on with velocity 0 is treated as a note-off.
    ///
    /// Data bytes are masked to 7 bits, so the `key`/`velocity` of the result are
    /// always valid MIDI values (0–127).
    pub fn from_bytes(bytes: &[u8]) -> Option<MidiMessage> {
        let (&status, data) = bytes.split_first()?;
        let channel = status & 0x0F;
        match status & 0xF0 {
            0x80 => {
                let &[key, velocity, ..] = data else {
                    return None;
                };
                Some(MidiMessage::NoteOff {
                    channel,
                    key: key & 0x7F,
                    velocity: velocity & 0x7F,
                })
            }
            0x90 => {
                let &[key, velocity, ..] = data else {
                    return None;
                };
                let key = key & 0x7F;
                let velocity = velocity & 0x7F;
                if velocity == 0 {
                    Some(MidiMessage::NoteOff {
                        channel,
                        key,
                        velocity,
                    })
                } else {
                    Some(MidiMessage::NoteOn {
                        channel,
                        key,
                        velocity,
                    })
                }
            }
            _ => None,
        }
    }
}

/// Human-readable name for a MIDI key number, e.g. `60` → `"C4"`.
///
/// Uses the convention where MIDI key 60 is Middle C (C4), which matches most
/// keyboards and trainers. The full MIDI range 0–127 maps to `C-1` … `G9`; an
/// 88-key piano spans `A0` (21) to `C8` (108).
pub fn note_name(key: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let octave = (key / 12) as i16 - 1;
    let name = NAMES[(key % 12) as usize];
    format!("{name}{octave}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_note_on() {
        assert_eq!(
            MidiMessage::from_bytes(&[0x90, 60, 100]),
            Some(MidiMessage::NoteOn {
                channel: 0,
                key: 60,
                velocity: 100,
            })
        );
    }

    #[test]
    fn parses_note_off_on_any_channel() {
        assert_eq!(
            MidiMessage::from_bytes(&[0x82, 64, 0]),
            Some(MidiMessage::NoteOff {
                channel: 2,
                key: 64,
                velocity: 0,
            })
        );
    }

    #[test]
    fn note_on_with_zero_velocity_is_a_note_off() {
        assert_eq!(
            MidiMessage::from_bytes(&[0x90, 60, 0]),
            Some(MidiMessage::NoteOff {
                channel: 0,
                key: 60,
                velocity: 0,
            })
        );
    }

    #[test]
    fn ignores_unmodelled_and_malformed_input() {
        assert_eq!(MidiMessage::from_bytes(&[0xB0, 7, 127]), None); // control change
        assert_eq!(MidiMessage::from_bytes(&[0xE0, 0, 64]), None); // pitch bend
        assert_eq!(MidiMessage::from_bytes(&[0x90, 60]), None); // truncated
        assert_eq!(MidiMessage::from_bytes(&[]), None); // empty
    }

    #[test]
    fn masks_data_bytes_to_seven_bits() {
        // Running-status / corrupt streams can carry a high bit; never panic and
        // never produce an out-of-range key.
        assert_eq!(
            MidiMessage::from_bytes(&[0x90, 0xFF, 0xFF]),
            Some(MidiMessage::NoteOn {
                channel: 0,
                key: 127,
                velocity: 127,
            })
        );
    }

    #[test]
    fn names_notes_across_the_piano() {
        assert_eq!(note_name(60), "C4"); // middle C
        assert_eq!(note_name(21), "A0"); // lowest key on an 88-key piano
        assert_eq!(note_name(108), "C8"); // highest key on an 88-key piano
        assert_eq!(note_name(69), "A4"); // concert-pitch A (440 Hz)
        assert_eq!(note_name(0), "C-1"); // bottom of the MIDI range
        assert_eq!(note_name(127), "G9"); // top of the MIDI range
    }
}
