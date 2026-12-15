<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/app.audiometric.dw.png" width="128" height="128" alt="Audiometric DW icon: a cream waveform running from a hexagonal jack to a red dot on a black tile">
</p>

<h1 align="center">Audiometric DW</h1>

<p align="center">
  <b>A compact, open-source loop workstation: patterns, a timeline and a mixer, built in pure Rust.</b>
</p>

<p align="center">
  Runs natively on macOS, Windows, Linux and FreeBSD, and in the browser via WebAssembly.
  Based on <a href="https://github.com/storytold/loopcraft">LoopCraft</a>.
</p>

## What it is

Audiometric DW is a fork of LoopCraft with its own name, look and layout. The goal is a small,
focused workstation that feels familiar to anyone who has used a timeline-based music app:

- a **channel rack and step sequencer** for drums,
- a **piano roll** for notes,
- a **timeline** for arranging pattern, audio and automation clips,
- a **mixer** with effects, sends and sidechains,
- sixteen built-in instruments, thirty-three effects, and CLAP / VST3 plugin hosting,
- WAV, FLAC, MP3, OGG, stems and MIDI export,
- an MCP server and JSON control channel, so AI agents can drive every command.

All of that comes from LoopCraft. What this fork changes is listed under [Status](#status).

## Quick start

You need [Rust](https://rustup.rs/) 1.95 or newer; on Linux also the ALSA development package
(`libasound2-dev` on Debian and Ubuntu).

```sh
cargo run --release -p loopcraft -- --demo        # desktop app (binary: audiometric-dw), with a demo song
cargo run --release -p loopcraft-cli -- mcp       # MCP server over stdio (binary: audiometric-dw-cli)
```

A release build leaves `target/release/audiometric-dw` and `target/release/audiometric-dw-cli`;
the installers put them on the path under those names.

Press <kbd>Space</kbd> to play. <kbd>F5</kbd> timeline, <kbd>F6</kbd> channel rack,
<kbd>F7</kbd> piano roll, <kbd>F9</kbd> mixer.

The shipped binaries are `audiometric-dw` and `audiometric-dw-cli`. The Cargo package and crate
names inside the workspace still start with `loopcraft` (hence `-p loopcraft` above).

## Status

Early alpha, following LoopCraft's own status. Changes in this fork so far:

- [x] New name, app identifier and icon
- [x] ArtCraft wordmark and logos removed; help links point to this project
- [x] The update checker looks at this project's releases, not LoopCraft's
- [ ] Patch-chart theme (cream, ink and red)
- [ ] Menus regrouped as File, Edit, Create, View, Options, Help
- [ ] Timeline-first layout: control bar, browser, track headers, device panel
- [ ] Custom knobs, jacks and bold clips
- [x] Packaging: binary names, installers and package ids (`app.audiometric.dw`)

The user manual in [`docs/manual`](docs/manual/README.md) still describes LoopCraft and applies
to this fork as well.

## License and credits

Audiometric DW is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your
option, like LoopCraft. Required notices are in [NOTICE](NOTICE).

LoopCraft is Copyright (c) 2026 ArtCraft Team and the LoopCraft contributors. Audiometric DW is
not made, sponsored or endorsed by the ArtCraft Team.

Bundled fonts, icons, images and other assets keep their own open licenses; each one is listed
with its author, source and license in [ATTRIBUTION.md](ATTRIBUTION.md).
