# Repository Guidelines

## Project Documentation

Before making changes, look up project information in `docs/` and read the documents relevant to the task. Consult `docs/domain.md` for domain concepts and `docs/architecture.md` for architecture guidance, and use that context to inform implementation decisions.

## Project Structure & Module Organization

Kryos is a Tauri 2 desktop application with a vanilla TypeScript frontend and a Rust backend.

- `src/main.ts` handles DOM events and invokes Tauri commands; `src/styles.css` contains application styles.
- `index.html` defines the frontend markup.
- `src-tauri/src/lib.rs` implements commands and configures the Tauri runtime; `main.rs` launches it.
- `src-tauri/tauri.conf.json` controls application and bundle settings; `capabilities/` defines permissions, and `icons/` contains app icons.
- `vite.config.ts` and `tsconfig.json` configure frontend development and type checking.
- `dist/` and `src-tauri/target/` contain generated output. Do not edit them directly.

## Build, Test, and Development Commands

Use Bun for frontend dependencies and scripts, matching `bun.lock` and Tauri's lifecycle commands. Desktop development also requires Rust and platform-specific Tauri prerequisites.

- `bun install`: install JavaScript dependencies.
- `bun run dev`: start the frontend development server on port 1420.
- `bun run tauri dev`: launch the desktop app with the development server.
- `bun run build`: run TypeScript checks and build frontend assets.
- `bun run preview`: preview the built frontend.
- `bun run tauri build`: build and bundle the desktop application.
- `cargo test --manifest-path src-tauri/Cargo.toml`: run Rust tests.

## Coding Style & Naming Conventions

Follow existing TypeScript conventions: two-space indentation, double quotes, semicolons, and camelCase variables and functions. Preserve strict typing and handle nullable DOM queries explicitly. Use snake_case for Rust functions and variables, and format Rust changes with `cargo fmt --manifest-path src-tauri/Cargo.toml`. No dedicated JavaScript formatter or linter is configured. Register new Rust commands in `generate_handler!` and keep frontend invocation names consistent.

## Testing Guidelines

No frontend test runner, existing test suite, or coverage threshold is configured. Run `bun run build` for frontend changes and manually verify affected flows in `bun run tauri dev`, especially frontend-to-Rust calls. Add Rust unit tests in adjacent `#[cfg(test)]` modules with descriptive snake_case names; place integration tests in `src-tauri/tests/` when needed.

## Commit & Pull Request Guidelines

Git history is unavailable in this checkout, so no existing commit convention can be verified. Use concise, imperative subjects such as `Add input validation to greeting command`. Keep changes focused. Pull requests should describe behavior changes, link relevant issues, record validation performed, and include screenshots for visible UI changes.
