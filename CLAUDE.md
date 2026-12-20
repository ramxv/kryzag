# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

@AGENTS.md

## Current State

Kryzag is a working study timer with configurable focus/break intervals: a Tauri 2 app with a Rust backend and a React + TypeScript frontend (Tailwind CSS, shadcn/ui-style components, Phosphor icons). The design lives in `docs/architecture.md` (structure, module boundaries, timer state machine, SQLite schema) and `docs/domain.md` (business rules). Read both before adding features. Add a feature directory only when its first real code needs it.

## Commands

- `bun run tauri dev`: run the desktop app (it starts Vite on port 1420 through `beforeDevCommand`)
- `bun run build`: `tsc` type check + Vite build
- `bun run lint`: ESLint on `src/`
- `bun run test`: frontend unit tests (`bun test`) for the pure `*.view.ts` helpers
- `cargo test --manifest-path src-tauri/Cargo.toml`: Rust tests
- `cargo test --manifest-path src-tauri/Cargo.toml <test_name_substring>`: run a single Rust test
- `cargo fmt --manifest-path src-tauri/Cargo.toml`: format Rust

## Architecture Essentials

- **Modular monolith, organized by feature**: timer, sessions, presets, history, preferences and music, mirrored in `src/modules/` and `src-tauri/src/modules/`. Infrastructure adapters (SQLite, notifications, audio, the music player) go in `src-tauri/src/infrastructure/`. Don't add extra crates, DI frameworks or a trait for every service.
- **Rust is authoritative** for timer state, transitions, validation and persistence. TypeScript only renders. It can animate the countdown between Rust events, but it must never be the source of truth for elapsed time.
- **Thin Tauri commands**: `commands.rs` calls the module's service, and domain rules live in pure `domain.rs` code that can be tested without Tauri. Map typed errors to a serializable `{ code, message }` shape at the boundary.
- **Frontend boundary**: call `invoke()` only from each module's `*.api.ts` wrapper, never from components.
- **Frontend layers**: generic components in `src/shared/ui/` (shadcn/ui style: Radix primitives, `cva` variants, `cn()`); feature modules hold hooks (`use-*.ts`, state and API calls), pure helpers (`*.view.ts`) and presentational components; `src/app/` composes the modules. No router and no global state library.
- **Timer**: measure time with a monotonic clock, not decremented ticks. In tests, use explicit timestamps or mocked time, never real sleeps. States: Idle → Focus → TransitionCountdown (10s) → Break → AwaitingDecision → (continue → Focus) | SaveOrDiscard → End.
- **Terminology**: keep *time-block configuration (preset)*, *study session* and *interval* as separate concepts. History rows snapshot the configuration values so they stay accurate after a preset is edited.
- **Themes** (Eos, Gruvbox, Helios, Igui, Kryeohs, Selene) are CSS variable token sets in `src/styles.css`, named as shadcn/ui names them. Helios is the only light theme. Igui's accent colour is a saved preference applied as `data-accent`. Igui also restyles shapes (square, heavy borders, hard shadows): it zeroes the radius tokens and components add `igui:` Tailwind classes. Zen mode hides UI and never changes timer semantics.

## Domain Rules to Respect

- Focus duration must be strictly greater than break duration.
- When focus completes, Kryzag sends a notification and plays a sound, then starts a 10s countdown that begins the break automatically. If the user pauses during that countdown, ask whether to continue or end the session.
- Reset restarts the **current interval**, not the whole session. Breaks can be skipped, and a session can be ended at any time (it then goes to save or discard). A session counts as completed only after a full focus/break cycle. Saving stores the configuration and the session name. Session notes were removed from scope; don't add them back. If Kryzag closes mid-session, it saves the last configuration and offers to resume the session or start a new one.
- The app opens maximized (not fullscreen, which misbehaves under tiling window managers). Zen mode switches the window to fullscreen while a session is shown and back when it ends or Zen is turned off.
- Focus music plays from a local folder chosen by the user, only while a focus interval is running; it pauses on pause, the countdown and breaks.
- History lists past saved study sessions; saved and suggested time blocks are the presets shown on the setup screen.
