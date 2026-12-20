# Kryzag

## Description

Kryzag is a study app whose main purpose is to track your study time, following the principle of the Pomodoro Technique. However, it doesn't strictly follow the classic 25/5 structure: you set your own time blocks.

Built with [Tauri 2](https://tauri.app), Rust, React and TypeScript.

## Philosophy

A minimal, simple, useful and non-distracting study app.

## Features

- **Focus and break cycles.** Focus must be longer than the break. When focus ends you get a notification and a sound, then a 10-second countdown into the break.
- **Pause, reset and skip.** Pause or reset the current interval, skip a break, or end the session at any time.
- **Presets.** Save time blocks you use often, or start from the suggested Classic Pomodoro (25/5). Presets can be edited and deleted.
- **History.** Save or discard each finished session; past sessions are listed and can be cleared.
- **Resume.** If Kryzag closes mid-session, it offers to continue where you left off.
- **Focus music.** Play your own music from a local folder. It plays only while you focus, pauses on breaks, and picks up new files automatically.
- **Themes and fonts.** Eos, Gruvbox, Helios, Igui (with a choice of accent colour), Kryeohs and Selene, or follow the system, plus a choice of bundled fonts.
- **Zen mode.** Fullscreen with only the clock; press `Z` to toggle.

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) and [Bun](https://bun.sh)
- The [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your OS
- On Linux: ALSA (`alsa-lib`) for sound and a notification daemon for alerts

## Development

```sh
bun install          # install frontend dependencies
bun run tauri dev    # run the app
bun run tauri build  # build an installable bundle
```

Checks:

```sh
bun run lint                                        # lint the frontend
bun run test                                        # frontend tests
bun run build                                       # type check and build the frontend
cargo test --manifest-path src-tauri/Cargo.toml     # Rust tests
cargo clippy --manifest-path src-tauri/Cargo.toml   # lint Rust
cargo fmt --manifest-path src-tauri/Cargo.toml      # format Rust
```

## Data

Everything is stored locally in a SQLite database. Nothing is sent over the network.

In development, the database is `data/kryzag.sqlite` in the project folder. It is gitignored; delete it to start fresh.

## Project layout

- `src/` — the frontend, one folder per feature in `src/modules/`
- `src-tauri/` — the Rust backend: feature modules in `src/modules/`, and adapters (database, audio, notifications, folder watching) in `src/infrastructure/`
- `docs/` — the domain rules (`domain.md`), architecture (`architecture.md`) and release guide (`releasing.md`)
- `CHANGELOG.md` — what changed in each version
- `CONTRIBUTING.md` — commit and pull request conventions
