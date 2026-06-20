// SPDX-License-Identifier: GPL-3.0-or-later

//! # dojo-midi
//!
//! The MIDI input adapter — the "imperative shell" around the pure core. It
//! enumerates input ports and opens a connection whose real-time callback
//! timestamps each message, parses it with [`dojo_core::MidiMessage`], and
//! forwards it over a lock-free [`crossbeam_channel`]. No matching logic lives
//! here; deciding right-from-wrong is the core's job.

use crossbeam_channel::Sender;
use dojo_core::MidiMessage;
use midir::{MidiInput, MidiInputConnection};
use thiserror::Error;

/// The application name reported to the OS MIDI subsystem.
const CLIENT_NAME: &str = "midi-dojo";

/// Errors that can occur while talking to the MIDI subsystem.
#[derive(Debug, Error)]
pub enum MidiError {
    /// The platform MIDI backend could not be initialised.
    #[error("failed to initialise the MIDI backend: {0}")]
    Init(#[from] midir::InitError),
    /// A port's name could not be read.
    #[error("failed to read MIDI port information: {0}")]
    PortInfo(#[from] midir::PortInfoError),
    /// The requested port index does not exist.
    #[error("no MIDI input port at index {index} (found {available})")]
    PortOutOfRange { index: usize, available: usize },
    /// Opening the connection to a port failed.
    #[error("failed to connect to MIDI input port: {0}")]
    Connect(String),
}

/// A MIDI message tagged with the backend's monotonic timestamp.
///
/// `timestamp_us` is microseconds from an arbitrary origin chosen by the OS MIDI
/// backend; only differences between timestamps are meaningful.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimedMidiEvent {
    pub timestamp_us: u64,
    pub message: MidiMessage,
}

/// An open MIDI input connection.
///
/// Events flow only while this value is held; dropping it closes the port and
/// stops delivery to the channel.
pub struct InputConnection {
    _conn: MidiInputConnection<Sender<TimedMidiEvent>>,
}

/// List the names of all available MIDI input ports, in port-index order.
pub fn input_port_names() -> Result<Vec<String>, MidiError> {
    let midi_in = MidiInput::new(CLIENT_NAME)?;
    midi_in
        .ports()
        .iter()
        .map(|port| midi_in.port_name(port).map_err(MidiError::from))
        .collect()
}

/// Open the MIDI input port at `port_index` and forward every parsed note event
/// to `sender`.
///
/// The returned [`InputConnection`] must be kept alive for events to keep
/// flowing. Messages that [`MidiMessage::from_bytes`] does not model are dropped
/// inside the callback, so only note on/off reach the channel.
pub fn connect_input(
    port_index: usize,
    sender: Sender<TimedMidiEvent>,
) -> Result<InputConnection, MidiError> {
    let midi_in = MidiInput::new(CLIENT_NAME)?;
    let ports = midi_in.ports();
    let port = ports.get(port_index).ok_or(MidiError::PortOutOfRange {
        index: port_index,
        available: ports.len(),
    })?;
    let port_name = midi_in.port_name(port)?;

    let conn = midi_in
        .connect(
            port,
            &port_name,
            |timestamp_us, bytes, sender| {
                if let Some(message) = MidiMessage::from_bytes(bytes) {
                    // This runs on a real-time MIDI thread: never block. If the
                    // consumer has fallen behind we drop the event rather than
                    // wait on (or allocate for) the channel.
                    let _ = sender.try_send(TimedMidiEvent {
                        timestamp_us,
                        message,
                    });
                }
            },
            sender,
        )
        .map_err(|err| MidiError::Connect(err.to_string()))?;

    Ok(InputConnection { _conn: conn })
}
