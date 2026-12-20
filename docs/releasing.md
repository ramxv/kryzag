# Releasing Kryzag

## Version numbers

Kryzag uses [Semantic Versioning](https://semver.org/): `MAJOR.MINOR.PATCH`. Pick the bump from the biggest change since the last release, and reset the numbers to its right to 0.

| Bump | When |
| --- | --- |
| PATCH | Only fixes |
| MINOR | New features. Before 1.0, also breaking changes |
| MAJOR | From 1.0 on: something breaks for the user, such as lost data or a removed feature |

Commits hint at the bump: `fix` means PATCH, `feat` means MINOR, and a [breaking change](../CONTRIBUTING.md#breaking-changes) (`!`) means MAJOR, or MINOR before 1.0. Not every commit needs a release.

Test builds use a pre-release suffix, such as `0.2.0-beta.1`.

## Where the version lives

Only in `src-tauri/Cargo.toml`. Tauri reads it from there because `tauri.conf.json` has no `version`, and `Cargo.lock` is updated by Cargo. `package.json` has none because it is never published.

These are separate and don't follow the app version:

- The database schema version (`PRAGMA user_version`), set by the migrations. Never edit the SQL of a released migration; add a new one.
- `ACTIVE_SESSION_VERSION`, the format of a saved in-progress session.
- The version in `site/package.json`.

## Between releases

Add each user-visible change to `CHANGELOG.md` under `Unreleased`, grouped as `Added`, `Changed`, `Fixed` or `Removed`. Write it for users, not developers.

## Making a release

The examples use `0.2.0`. For the first release, `0.1.0`, the version is already set: in steps 1 and 2 only replace "not yet released" with the date.

1. Set `version` in `src-tauri/Cargo.toml`.
2. In `CHANGELOG.md`, move the `Unreleased` entries under a new `## [0.2.0] - YYYY-MM-DD` heading.
3. Run the checks. `cargo test` also updates `Cargo.lock`.

   ```sh
   cargo test --manifest-path src-tauri/Cargo.toml
   bun run build
   ```

4. Build the RPM and AppImage, then install one and try it. The files are in `src-tauri/target/release/bundle/`.

   ```sh
   bun run tauri build
   ```

5. Commit and tag. The tag is the version with a `v` in front.

   ```sh
   git add src-tauri/Cargo.toml src-tauri/Cargo.lock CHANGELOG.md
   git commit -m "chore(release): 0.2.0"
   git tag -a v0.2.0 -m "Kryzag 0.2.0"
   git push origin main v0.2.0
   ```

6. On GitHub, create a release from the tag. Paste that version's changelog entries and attach the `.rpm` and `.AppImage`. Mark test builds as pre-releases, so the site's download button keeps pointing to the latest stable version.

Never move or reuse a tag after pushing it. If a release is broken, fix it and release the next PATCH.
