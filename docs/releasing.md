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
3. Update `Cargo.lock` and check the release notes. The script fails if the tag, the version and the changelog don't agree.

   ```sh
   cargo check --manifest-path src-tauri/Cargo.toml
   scripts/release-notes.sh v0.2.0
   ```

4. Commit on a branch, open a pull request, and merge it once the checks pass.

   ```sh
   git switch -c release-0.2.0
   git add src-tauri/Cargo.toml src-tauri/Cargo.lock CHANGELOG.md
   git commit -m "chore(release): 0.2.0"
   ```

5. Tag the merged commit. The tag is the version with a `v` in front.

   ```sh
   git switch main && git pull
   git tag -a v0.2.0 -m "Kryzag 0.2.0"
   git push origin v0.2.0
   ```

6. The `Release` workflow runs all the checks, builds the RPM and AppImage, and creates a **draft** GitHub Release with both files and that version's changelog entries. Download one, install it and try it.
7. Publish the draft on GitHub. That is the deployment: the site's download button points to the latest published release.

For a test build, tag a pre-release version such as `v0.2.0-beta.1`. Skip step 2: its notes come from `Unreleased`, and it has only an AppImage, because RPM versions can't contain a `-`. The release is marked as a pre-release, so the download button keeps pointing to the latest stable version.

If the workflow fails before you publish, re-run it from the Actions tab. If the code needs a fix, release the next PATCH or beta.

Never move or reuse a tag after pushing it. If a release is broken, fix it and release the next PATCH.
