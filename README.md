# midi-dojo

> A strict, patient piano teacher for your digital keyboard.

`midi-dojo` is a practice tool in the spirit of Synthesia, with one defining
difference: it is **strict**. Import a MIDI file, and the dojo guides you through
it note-by-note — but it will **not let you move on until you play the right
note**, and it buzzes when you play a wrong one. Think of it as a metronome that
also checks your work.

It is built for people learning piano on a digital keyboard who want their imitation
practice to *correct them* instead of silently scrolling past mistakes.

## Status

🏗️ **Early implementation — M0.** The Cargo workspace is scaffolded and the
keyboard can talk to us: `midi-dojo list` enumerates MIDI input ports and
`midi-dojo monitor` prints live, timestamped note events. The gating engine and
the scrolling lesson view come next — see [`docs/ROADMAP.md`](docs/ROADMAP.md)
for the milestone plan and [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the
design.

### Quickstart

```sh
# Linux needs ALSA headers (macOS needs nothing extra):
#   Debian/Ubuntu: sudo apt-get install libasound2-dev
#   Fedora:        sudo dnf install alsa-lib-devel

cargo run -- list               # which MIDI inputs can we see?
cargo run -- monitor --port 0   # print live note-on/off from port 0 (Ctrl-C to stop)
```

## How it works (the short version)

1. Your keyboard sends every key press to `midi-dojo` over USB-MIDI.
2. `midi-dojo` reads a lesson `.mid` file and knows which note(s) come next.
3. **Gating mode (v1):** the lesson cursor advances only when you play the
   correct note; wrong notes trigger a buzzer. Your piano still makes its own
   sound — the dojo controls *progress*, not the speaker.
4. **Routing mode (later):** with the piano set to *Local Control Off*, the dojo
   takes over sound entirely and simply refuses to sound wrong notes.

See [Why two modes?](docs/ARCHITECTURE.md#the-core-constraint-who-makes-the-sound)
for the hardware reasoning behind this.

## Key decisions

| Decision | Choice | Record |
|----------|--------|--------|
| Language | Rust | [ADR-0001](docs/adr/0001-language-rust.md) |
| Enforcement | Gating first, routing later | [ADR-0002](docs/adr/0002-enforcement-gating-first.md) |
| First interface | Terminal UI (ratatui) | [ADR-0003](docs/adr/0003-interface-ratatui.md) |

## License

Intended to be released under GPLv3.

## A note on content

Please do **not** commit copyrighted MIDI files or non-redistributable
SoundFonts to this repository. See
[ARCHITECTURE.md § Open-source hygiene](docs/ARCHITECTURE.md#open-source-hygiene--no-sensitive-data).
