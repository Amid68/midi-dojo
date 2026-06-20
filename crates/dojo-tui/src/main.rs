// SPDX-License-Identifier: GPL-3.0-or-later

//! `midi-dojo` — a strict, patient piano teacher for your digital keyboard.
//!
//! At milestone M0 the binary proves the keyboard reaches our code: it can
//! `list` MIDI input ports and `monitor` one, printing live, timestamped note
//! events. The scrolling lesson view (ratatui) and the gating engine arrive in
//! later milestones.

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use crossbeam_channel::unbounded;
use dojo_core::{note_name, MidiMessage};
use dojo_midi::{connect_input, input_port_names, TimedMidiEvent};

/// A strict, patient piano teacher for your digital keyboard.
#[derive(Debug, Parser)]
#[command(name = "midi-dojo", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// List available MIDI input ports.
    List,
    /// Print live note events from a MIDI input port until interrupted.
    Monitor {
        /// Index of the input port to listen on (see `list`).
        #[arg(short, long, default_value_t = 0)]
        port: usize,
    },
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::List => list(),
        Command::Monitor { port } => monitor(port),
    }
}

/// Print every available MIDI input port with its index.
fn list() -> Result<()> {
    let names = input_port_names().context("listing MIDI input ports")?;
    if names.is_empty() {
        println!("No MIDI input ports found. Is your keyboard connected and powered on?");
        return Ok(());
    }
    println!("Available MIDI input ports:");
    for (index, name) in names.iter().enumerate() {
        println!("  [{index}] {name}");
    }
    Ok(())
}

/// Connect to one port and print note events as they arrive, until Ctrl-C.
fn monitor(port: usize) -> Result<()> {
    let names = input_port_names().context("listing MIDI input ports")?;
    let port_name = names
        .get(port)
        .with_context(|| format!("no MIDI input port at index {port} (found {})", names.len()))?
        .clone();

    let (tx, rx) = unbounded::<TimedMidiEvent>();
    // Held until the function returns so the connection (and its sender) stays
    // alive; dropping it would end the loop below.
    let _conn = connect_input(port, tx).context("connecting to MIDI input port")?;

    println!("Listening on [{port}] {port_name}. Press Ctrl-C to stop.\n");
    for event in rx {
        print_event(event);
    }
    Ok(())
}

/// Format a single timed event as one aligned line of output.
fn print_event(event: TimedMidiEvent) {
    let ms = event.timestamp_us as f64 / 1000.0;
    let (kind, channel, key, velocity) = match event.message {
        MidiMessage::NoteOn {
            channel,
            key,
            velocity,
        } => ("NoteOn ", channel, key, velocity),
        MidiMessage::NoteOff {
            channel,
            key,
            velocity,
        } => ("NoteOff", channel, key, velocity),
    };
    println!(
        "{ms:12.3} ms  {kind}  {key:>3} {:<4}  vel {velocity:>3}  ch {channel}",
        note_name(key)
    );
}
