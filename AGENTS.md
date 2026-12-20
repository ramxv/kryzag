# Repository Guidelines

## Project Documentation

Before making changes, look up project information in `docs/` and read the documents relevant to the task. Consult `docs/domain.md` for domain concepts and `docs/architecture.md` for architecture guidance, and use that context to inform implementation decisions.

## Project Structure & Module Organization

Kryzag is a Tauri 2 desktop application with a React and TypeScript frontend and a Rust backend.

- `src/main.tsx` mounts the React app; `src/app/` composes the feature modules in `src/modules/`.
- `src/shared/ui/` holds the shadcn/ui-style components; `src/styles.css` is the Tailwind entry and defines the theme tokens.
- `index.html` is the page shell that loads `src/main.tsx`.
- `src-tauri/src/lib.rs` implements commands and configures the Tauri runtime; `main.rs` launches it.
- `src-tauri/tauri.conf.json` controls application and bundle settings; `capabilities/` defines permissions, and `icons/` contains app icons.
- `vite.config.ts` and `tsconfig.json` configure frontend development and type checking; `@/` is an alias for `src/`. `components.json` configures the shadcn CLI.
- `dist/` and `src-tauri/target/` contain generated output. Do not edit them directly.

## Build, Test, and Development Commands

Use Bun for frontend dependencies and scripts, matching `bun.lock` and Tauri's lifecycle commands. Desktop development also requires Rust and platform-specific Tauri prerequisites.

- `bun install`: install JavaScript dependencies.
- `bun run dev`: start the frontend development server on port 1420.
- `bun run tauri dev`: launch the desktop app with the development server.
- `bun run build`: run TypeScript checks and build frontend assets.
- `bun run lint`: run ESLint on `src/`.
- `bun run test`: run the frontend unit tests.
- `bun run preview`: preview the built frontend.
- `bun run tauri build`: build and bundle the desktop application.
- `cargo test --manifest-path src-tauri/Cargo.toml`: run Rust tests.
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`: lint Rust.

## Coding Style & Naming Conventions

Follow existing TypeScript conventions: two-space indentation, double quotes, semicolons, and camelCase variables and functions. Name files in kebab-case (`run-view.tsx`, `use-timer.ts`) and components in PascalCase. Keep components presentational, put state and effects in `use-*.ts` hooks, and put pure helpers in `*.view.ts`. Style with Tailwind classes and the theme tokens, and use Phosphor icons from `@phosphor-icons/react`. Preserve strict typing. Use snake_case for Rust functions and variables, and format Rust changes with `cargo fmt --manifest-path src-tauri/Cargo.toml`. ESLint checks the frontend (`eslint.config.js`); no JavaScript formatter is configured. Register new Rust commands in `generate_handler!` and keep frontend invocation names consistent.

## Testing Guidelines

CI runs every check below on each pull request (`.github/workflows/ci.yml`). No coverage threshold is configured. Frontend unit tests use `bun test` and sit next to the pure helpers they cover (`*.view.test.ts`); components have no tests. Run `bun run lint`, `bun run test` and `bun run build` for frontend changes and manually verify affected flows in `bun run tauri dev`, especially frontend-to-Rust calls. Add Rust unit tests in adjacent `#[cfg(test)]` modules with descriptive snake_case names; place integration tests in `src-tauri/tests/` when needed.

## Versioning

The app version lives only in `src-tauri/Cargo.toml`; don't add one to `package.json` or `tauri.conf.json`. Add user-visible changes to `CHANGELOG.md` under `Unreleased`. Bump the version only when releasing, following `docs/releasing.md`.

## Commit & Pull Request Guidelines

Use Conventional Commits with the types, scopes and breaking change format in `CONTRIBUTING.md`, such as `feat(timer): end a session at any time`. commitlint enforces them in a Git hook and in CI; don't bypass the hook with `--no-verify`. Keep changes focused. Pull requests should describe behavior changes, link relevant issues, record validation performed, and include screenshots for visible UI changes.
