# Kryzag Architecture

## Overview

Kryzag is a minimal, non-distracting desktop study application for configurable focus and break intervals. It draws inspiration from the Pomodoro technique but does **not** enforce a fixed 25/5 schedule. Users define their own time-block configurations.

**Technology stack**

- Desktop runtime: Tauri
- Frontend: React and TypeScript, styled with Tailwind CSS; shadcn/ui-style components on Radix primitives; Phosphor icons
- Backend: Rust
- Local persistence: SQLite

**Architectural style:** modular monolith. Kryzag ships as one desktop application while its code is organized into feature modules with explicit responsibilities and controlled dependencies. Avoid separate services, additional Rust crates, dependency injection frameworks, and abstractions without a concrete use case.

**Guiding principles**

- Minimal, simple, useful, and non-distracting UX.
- Organize code by **feature**, not only by technical layer.
- Keep business rules in Rust; keep rendering and user interaction in React.
- Keep Tauri commands thin and domain logic testable without Tauri.
- Prefer direct, readable code over speculative abstraction.
- Keep operations local-first; the initial architecture does not require a server.

## Domain Concepts

Use distinct names for three different things:

| Concept | Meaning |
| --- | --- |
| **Time-block configuration (preset)** | A reusable name and focus/break duration pair, either suggested by Kryzag or created by the user. |
| **Study session** | One execution of a selected configuration. It can contain repeated focus/break cycles. |
| **Interval** | A single focus or break segment within a study session. |

For example, a user saves a configuration named **Math Study** with a 50-minute focus interval and a 10-minute break interval. A study session started from that configuration may include multiple focus/break cycles. The session's actual runtime and completion outcome are different from the reusable configuration.

**Confirmed domain invariants**

- Focus duration is strictly greater than break duration.
- Users configure their own focus/break durations; suggestions are optional starting points.
- Each cycle starts with a focus interval followed by a break interval.
- When focus finishes, Kryzag emits a notification and sound, then begins a 10-second transition countdown before the break starts automatically.
- When a break finishes, Kryzag asks whether the user wants to continue.
- Continuing starts another cycle with the original focus/break durations.
- Declining prompts the user to save or discard the session.
- Session notes are out of scope (removed 2026-11-10).
- Users can save or decline to save a time-block configuration.
- Timer controls include pause, resume, and reset.
- Pausing during the 10-second transition countdown asks the user whether to continue the session or end it.
- Reset restarts the **current interval** only, not the whole session.
- The user may skip a break.
- A session counts as completed only after a full focus/break cycle.
- Saving a session stores the time-block configuration and the session name.
- If Kryzag closes during a running session, it saves the last time configuration and, on next launch, asks whether to continue that session or start a new one.
- Kryzag exposes a history of past saved study sessions; saved and suggested configurations are offered as presets in the setup screen.
- The application opens maximized and provides Zen mode and six themes: **Eos**, **Gruvbox**, **Helios**, **Igui**, **Kryeohs**, and **Selene**.

## High-Level Architecture

```text
┌────────────────────────────────────────────────────┐
│ Frontend: React + TypeScript                       │
│                                                    │
│ App composition + feature modules + shared UI      │
│ Display state, rendering, user input               │
└──────────────────────┬─────────────────────────────┘
                       │ invoke() / Tauri events
                       ▼
┌────────────────────────────────────────────────────┐
│ Tauri boundary: Rust commands + event publishing   │
├────────────────────────────────────────────────────┤
│ Application modules                                │
│ Timer | Sessions | Presets | History | Preferences  │
│ Music                                               │
├────────────────────────────────────────────────────┤
│ Domain models, validation, state transitions       │
├────────────────────────────────────────────────────┤
│ Infrastructure                                     │
│ SQLite | OS notifications | Audio | Window control │
└────────────────────────────────────────────────────┘
```

The TypeScript UI sends explicit commands to Rust and receives state updates. Rust is authoritative for timer state and domain transitions. TypeScript can render a smooth countdown between updates but must not become the source of truth for elapsed time.

## Project Structure

```text
kryzag/
├── index.html
├── package.json
├── src/
│   ├── main.tsx
│   ├── styles.css          # Tailwind entry, theme tokens
│   ├── app/                # Composition root: connects the modules
│   ├── modules/
│   │   ├── timer/
│   │   ├── sessions/
│   │   ├── presets/
│   │   ├── history/
│   │   ├── preferences/
│   │   └── music/
│   └── shared/
│       ├── ui/             # shadcn/ui-style components (atoms)
│       ├── hooks/
│       ├── lib/
│       ├── utils/
│       └── types/
└── src-tauri/
    ├── Cargo.toml
    ├── tauri.conf.json
    └── src/
        ├── main.rs
        ├── lib.rs
        ├── modules/
        │   ├── mod.rs
        │   ├── timer/
        │   ├── sessions/
        │   ├── presets/
        │   ├── history/
        │   ├── preferences/
        │   └── music/
        ├── infrastructure/
        │   ├── mod.rs
        │   ├── database.rs
        │   ├── notifications.rs
        │   ├── audio.rs
        │   └── music_player.rs
        └── shared/
            ├── mod.rs
            ├── error.rs
            └── state.rs
```

Directories represent feature boundaries, **not** a requirement to create every file immediately. Example for a growing Rust module:

```text
modules/timer/
├── mod.rs          # Module exports and visibility
├── commands.rs     # Tauri entry points
├── service.rs      # Timer orchestration
└── domain.rs       # State, transitions, and invariants
```

Add `repository.rs` only to modules that actually persist data. Small modules may need only `mod.rs` and `commands.rs` or `service.rs`.

## Frontend

The frontend is responsible for displaying the timer, choosing configurations, selecting themes and Zen mode, and communicating user actions to Rust.

**Responsibilities**

- Render the UI with React components.
- Handle clicks, forms, keyboard shortcuts, and accessibility.
- Maintain ephemeral UI state (open dialogs, selected tabs, form drafts).
- Perform basic input checks for immediate feedback; Rust revalidates authoritative constraints.
- Call Rust through a small feature-specific API wrapper.
- Subscribe to timer/state events and render the latest authoritative state.

Each concern has its own kind of file inside a feature module:

```text
src/modules/timer/
├── timer.api.ts      # invoke() wrappers and event subscriptions
├── timer.types.ts    # Types that mirror Rust's
├── timer.view.ts     # Pure helpers: labels, formatting (no React)
├── use-timer.ts      # Hook: state, effects and calls to the API
└── run-view.tsx      # Components: render props, report events
```

**Layers**

- **`shared/ui/`** holds small, generic components in the shadcn/ui style: Button, Tabs, Popover, Accordion, RadioGroup, Slider, Checkbox, Input, Card and so on. They wrap Radix primitives, take a `className`, use `cva` for variants and know nothing about Kryzag. `components.json` points the shadcn CLI at this folder, so `bunx shadcn add <name>` puts new ones there.
- **Feature modules** build their components from `shared/ui`. Components receive data and callbacks as props; hooks (`use-*.ts`) own state and talk to the module's `*.api.ts`.
- **`app/`** is the composition root. It calls the hooks and passes one module's data to another's components, so modules never import each other's UI. The exception already in the domain is presets using the timer's duration rules and types.

**State.** React state and hooks only; there is no router and no global state library. Rust stays the source of truth: hooks mirror what Rust sends and never keep time or validate authoritatively.

**Styling.** Tailwind utility classes in the components. `src/styles.css` defines the theme tokens with shadcn/ui's variable names (`--background`, `--card`, `--primary`, …), the shape tokens (`rounded-card`, `rounded-pill`, …) and the `igui:` variant. Use `cn()` from `shared/lib/utils` to combine classes.

**Icons.** Phosphor, from `@phosphor-icons/react`, in the light weight set once in `app/app.tsx`.

**Boundary rule:** avoid calling `invoke()` throughout unrelated UI files. Keep Tauri interaction in the corresponding module's `*.api.ts`.

## Backend

Rust owns timekeeping, state transitions, validation, persistence, and native desktop integration.

| Module | Primary responsibility |
| --- | --- |
| **Timer** | Authoritative timer state, focus-to-countdown-to-break transitions, pause/resume/reset, and timing events. |
| **Sessions** | Lifecycle of an active study session and its repeated cycles. |
| **Presets** | Suggested and user-created configurations, duration validation, and configuration saving. |
| **History** | Read recorded session outcomes (saved study sessions and their intervals) and expose them for browsing. |
| **Preferences** | Theme, Zen mode, and application preferences; coordinate window behavior via infrastructure. |
| **Music** | Focus music from a local folder: scanning, a shuffled looping playlist, and following the timer (plays only during a running focus). The folder is watched (`folder_watcher` adapter) and rescanned when tracks are added, removed or renamed, without interrupting the playing track. Settings live in `preferences`; playback is the `music_player` adapter. |

### Boundaries and Dependencies

- Tauri `commands.rs` functions receive requests, invoke the owning module's service, and return serializable responses/errors.
- Services coordinate domain operations. State-transition rules should be implemented in domain code or similarly isolated pure functions when possible.
- Modules expose intentional public APIs. One module must not directly manipulate another module's private repository or in-memory state.
- Shared infrastructure provides SQLite connections, notifications, audio playback, and platform APIs without taking ownership of business decisions.
- Avoid circular module dependencies. If coordination across modules grows, use a small application-level coordinator rather than having modules call one another bidirectionally.
- Do not create a trait for every service or repository; introduce traits only when they are useful for substitution, testing, or multiple real implementations.

### Tauri State

Initialize long-lived dependencies once at application startup and register them as managed Tauri state, such as a database pool/connection manager and the timer/session coordinator. Guard mutable state appropriately and avoid holding locks across slow operations or asynchronous waits.

### Errors

Expose a consistent, serializable application error shape to the frontend (for example, `code` and `message`). Internal implementation details should be logged rather than shown to end users. Prefer typed errors in Rust and map them at the Tauri boundary.

## Timer State Machine

Initial state model:

```text
Idle
  │ start
  ▼
Focus ── focus elapsed ──► TransitionCountdown (10s)
  ▲                                  │
  │                                  │ countdown elapsed
  │                                  ▼
  │                                Break
  │                                  │ break elapsed
  │                                  ▼
  └──────── continue: yes ◄── AwaitingDecision
                                     │
                                     └── continue: no ──► SaveOrDiscard ──► End
```

Additional transitions:

- **Pause / resume** apply to Focus and Break. Pausing during TransitionCountdown instead asks the user whether to continue the session (resume the countdown into Break) or end it (go to SaveOrDiscard).
- **Reset** restarts the current interval (Focus or Break) from its full duration; it does not restart the session or discard completed cycles. Reset is not available during the transition countdown. Time spent in the interval before a reset is not recorded: the interval restarts at the reset.
- **End session** is available while Focus, Break or the countdown is running or paused, with no extra confirmation (the save-or-discard prompt that follows is the only question). The current interval is recorded with the time spent so far as stopped early, an unfinished break does not complete its cycle, and the timer goes to SaveOrDiscard, where Discard returns to the setup screen.
- **Skip break** moves from Break directly to AwaitingDecision.
- A session is **completed** only once at least one full focus/break cycle has finished; ending earlier records it as not completed. A cycle whose break was skipped counts as a full cycle.

**Timer implementation guidance**

- Use monotonic elapsed-time measurement for intervals while the process is running; do not decrement a counter and assume every tick arrives on schedule.
- Store sufficient timestamps and state snapshots to render remaining time accurately. When the app exits during a running session, persist the last time configuration and session snapshot; on the next launch, ask the user whether to continue that session or start a new one.
- Use Rust to determine when an interval completes and whether the next transition is allowed.
- Emit state changes to the frontend; the frontend may update its visual countdown more often than Rust publishes events.
- Trigger notification/sound when the focus interval completes, and make the 10-second transition explicit in state.
- Keep platform notifications, audio playback, and fullscreen/window calls in adapters; the domain decides **when** they should happen.
- Make each timer transition independently testable, including edge cases and invalid commands.

## Persistence

SQLite is the recommended default: it is local, lightweight, and suitable for a single-device desktop application. Data storage is independent of Tauri command handlers.

Potential initial entities:

| Entity | Example fields | Notes |
| --- | --- | --- |
| `time_block_configs` | `id`, `name`, `focus_seconds`, `break_seconds`, `source`, `created_at` | `source` can distinguish suggested from user-defined configurations if desired. |
| `study_sessions` | `id`, `config_id` (optional), `name_snapshot`, `focus_seconds_snapshot`, `break_seconds_snapshot`, `started_at`, `ended_at`, `status` | Snapshot configuration values so history remains accurate if a preset changes later. Saving stores the configuration, session name, and notes. |
| `session_intervals` | `id`, `session_id`, `kind`, `started_at`, `ended_at`, `elapsed_seconds`, `status` | Supports repeated focus/break cycles and actual recorded time. |
| `session_notes` | `session_id`, `notes_json` | Created by migration 0001 and now unused, because notes were removed from scope on 2026-11-10. It can be dropped by a later migration. |
| `preferences` | `key`, `value` | For theme, Igui accent, font and Zen mode; typed accessors should validate values. |

These are **architecture candidates**, not a finalized database schema. Do not enforce undecided behaviors through schema constraints prematurely. History, per `docs/domain.md` §2, is the list of past saved study sessions.

## Desktop Behavior

- **Window size:** open maximized (`"maximized": true` in `tauri.conf.json`). Startup fullscreen was dropped because it does not fit tiling window managers.
- **Zen mode:** a UI presentation mode that hides nonessential controls and makes the window fullscreen while a session is shown, without altering timer semantics.
- **Themes:** Eos, Gruvbox, Helios, Igui, Kryeohs, and Selene should be implemented as CSS design tokens/variables, not duplicated style sheets for every view. Igui (a brutalist forest theme) additionally changes shapes such as corners, borders, and shadows: it zeroes the radius tokens, and components add `igui:` classes.
- **Notifications and sound:** Rust coordinates domain events; infrastructure adapters integrate with Tauri/OS facilities. Respect OS permissions and audio availability.

## Testing Strategy

Prioritize deterministic Rust unit tests for domain rules, then a small number of integration tests across command/persistence boundaries.

Suggested tests include:

- Reject configurations where focus duration is less than or equal to break duration.
- Enter Focus when a session starts.
- Transition from Focus to a 10-second countdown on completion.
- Transition from the countdown to Break.
- Prompt for continuation after Break completes.
- Start a new cycle with the original durations when continuing.
- Pausing during the transition countdown requires a continue-or-end decision.
- Reset restarts only the current interval.
- Skipping a break moves to the continuation prompt.
- A session is marked completed only after a full focus/break cycle.
- An interrupted session can be restored or replaced on next launch.
- Handle invalid or repeated actions without corrupting state.
- Preserve historical duration snapshots when a saved configuration changes.

Use mocked time or explicit timestamps in timer tests rather than real sleeps. Frontend tests should focus on rendering, user actions, and integration with the typed Tauri API boundary; the pure `*.view.ts` helpers and `duration.ts` are the easiest place to start.

## Evolution Guidelines

Start with a small, working vertical slice: configure a focus/break pair, run the timer, transition between phases, and display the result. Add persistence, history, and preferences incrementally.

Introduce additional files, layers, or modules only when responsibility or complexity makes the split helpful. The goal is a **modular monolith with clear ownership**, not a distributed architecture recreated inside one process.
