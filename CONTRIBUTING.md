# Contributing to Kryzag

See the [README](README.md) for requirements, setup and checks. Run `bun install` before your first commit: it also installs the Git hook that checks commit messages.

## Commit messages

Kryzag uses [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):

```
type(scope): subject

Optional body: what changed and why.

Optional footers
```

- Write the subject in the imperative, starting in lowercase and without a final period: `add the Gruvbox dark theme`.
- Keep the header (the first line) to 100 characters, and wrap the body at 100.
- Keep each commit to one change.

### Types

| Type | Use it for |
| --- | --- |
| `feat` | Something new the user can see or do |
| `fix` | A bug fix |
| `perf` | Faster or lighter, with the same behavior |
| `refactor` | Code restructuring, with the same behavior |
| `style` | Visual polish, such as spacing or layout, or code formatting |
| `docs` | Documentation only |
| `test` | Tests only |
| `build` | Build setup, bundling or dependencies |
| `ci` | GitHub Actions workflows |
| `chore` | Maintenance that fits nothing above, including releases |
| `revert` | Undoing an earlier commit |

### Scopes

The scope is optional. Leave it out when a change covers several areas.

| Scope | Covers |
| --- | --- |
| `timer`, `sessions`, `presets`, `history`, `preferences`, `music` | That feature module, in the frontend, the backend or both |
| `ui` | Shared components and the app layout |
| `window` | Window behavior, such as maximized or fullscreen |
| `frontend`, `backend` | Changes across one whole side of the app |
| `database` | SQLite setup and migrations |
| `site` | The landing page in `site/` |
| `bundle` | Installers, icons and packaging |
| `deps` | Dependency updates |
| `release` | Release commits: `chore(release): 0.2.0` |

To add a type or scope, change both `commitlint.config.js` and these tables.

### Breaking changes

A change is breaking when updating costs the user something: saved data is lost or can no longer be read, or a feature is removed. Internal changes, such as renaming a Tauri command, are not breaking.

Mark it with both a `!` before the colon and a `BREAKING CHANGE:` footer that says what the user loses and what to do about it:

```
feat(presets)!: store durations in seconds

BREAKING CHANGE: presets saved by earlier versions are deleted. Create them again.
```

See [docs/releasing.md](docs/releasing.md) for how commits affect the version number.

### Automated checks

[commitlint](https://commitlint.js.org) applies these rules in two places:

- The `commit-msg` hook in `.husky/` rejects a bad message when you commit.
- The `Commits` workflow checks every commit in a pull request or pushed to `main`.

To fix the last message, run `git commit --amend`. To check your branch yourself:

```sh
bunx commitlint --from origin/main
```

## Pull requests

`main` is protected: every change goes through a pull request, and these checks must pass before merging. Merge with a merge commit or a rebase, so the checked commit messages are kept.

| Check | Runs |
| --- | --- |
| `commitlint` | Commit messages |
| `Frontend` | ESLint, frontend tests, type check and build |
| `Rust` | `cargo fmt`, Clippy, tests and a build of the app |
| `Site` | `astro check` and the site build |

To run the app's checks yourself:

```sh
bun run lint && bun run test && bun run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

The protection rules are in `.github/ruleset.json`. GitHub doesn't read that file: after changing it, apply it with `gh api` (see the [rulesets API](https://docs.github.com/en/rest/repos/rules)).

Describe the behavior change, link related issues, say what you checked, and include screenshots for visible UI changes. Add user-visible changes to `CHANGELOG.md` under `Unreleased`.
