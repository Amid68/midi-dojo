# Contributing to midi-dojo

Thanks for your interest! `midi-dojo` is a strict MIDI practice tool written in
Rust. Please read [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) and
[`docs/ROADMAP.md`](docs/ROADMAP.md) first — they explain *why* the project is
shaped the way it is, and which milestone we're on.

## Project layout

A Cargo workspace keeps the pure engine physically separate from anything that
does I/O. **Dependencies point strictly inward toward `dojo-core`.**

| Crate | Responsibility |
|-------|----------------|
| `dojo-core` | Pure engine: MIDI primitives, lesson model, matcher. **No I/O, no threads, no clock.** |
| `dojo-smf` | Parse `.mid` files into the lesson model (M1+). |
| `dojo-midi` | MIDI device adapter: enumerate ports, read input. |
| `dojo-tui` | Terminal front-end and the `midi-dojo` binary. |

If you can write a feature as pure logic, it belongs in `dojo-core` with unit
tests — not in an adapter.

## Development setup

You need a stable Rust toolchain (`rustup` recommended) with `rustfmt` and
`clippy`. On Linux the MIDI backend needs ALSA development headers:

```sh
# Debian/Ubuntu
sudo apt-get install libasound2-dev
# Fedora
sudo dnf install alsa-lib-devel
```

macOS needs no extra packages (CoreMIDI is built in).

## Before you push: the three CI checks

CI runs these on Linux and macOS; run them locally and they should all pass:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
```

`clippy` warnings are treated as errors. Keep the tree warning-free.

### Trying it out

```sh
cargo run -- list                 # list MIDI input ports
cargo run -- monitor --port 0     # print live note events from port 0
```

## License & source headers

`midi-dojo` is licensed under **GPL-3.0-or-later** (see
[`LICENSE-GPLv3`](LICENSE-GPLv3)). By contributing you agree to license your
contributions under the same terms.

Every source file starts with an SPDX identifier on its first line:

```rust
// SPDX-License-Identifier: GPL-3.0-or-later
```

Please add this header to any new `.rs` file you create.

## Open-source hygiene — do not commit

MIDI tooling has real legal/data traps. The following are git-ignored by default;
please keep it that way and never force-add them:

- **Copyrighted MIDI files.** Only public-domain or clearly-redistributable
  lessons belong under `assets/lessons/`.
- **SoundFonts** (`.sf2` / `.sf3`) — often large and non-redistributable. Ship a
  download script, not the file.
- **Player data** — practice progress, stats, or recordings of someone playing.

See [ARCHITECTURE.md § Open-source hygiene](docs/ARCHITECTURE.md#10-open-source-hygiene--no-sensitive-data).

## Commits & pull requests

- Keep commits focused; write clear messages explaining the *why*.
- Each PR should ideally map to a roadmap item and keep CI green.
- Add or update tests for any change to `dojo-core` logic.
