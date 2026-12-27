---
name: release
description: >-
  Coordinate a SemVer release of fullstack: analyze changes since the last tag, recommend
  patch/minor/major, update CHANGELOG.md and version manifests (Cargo.toml, Cargo.lock, PKGBUILD,
  flake.nix, fullstack.spec), verify presubmit, and (after explicit confirmation) push, tag, and
  validate GitHub Actions CI & Release workflows.
  Activate when the user invokes /release or asks to cut, prepare, or publish a patch, minor, or
  major release.
---

# Release Coordination Workflow (`/release`)

Use this workflow to prepare, verify, tag, and publish a SemVer release of `fullstack` cleanly and
repeatably.

## Core Release Rules

1. **Never Push or Tag Autonomously**: Per [AGENTS.md](../../../AGENTS.md), never push commits or
   tags to `origin` without explicit user authorization. Always pause at the **Push & Tag
   Confirmation Gate** (Stage 3) to show the target version, changelog diff, and exact push/tag
   commands unless the user explicitly authorized pushing and tagging in their `/release` request.
2. **Always Pass `--no-pager` to `jj`**: Never run direct `git commit` or `git push` commands (use
   `jj` for commits/pushing `main`; `git tag -a` and `git push origin v<version>` are only used for
   annotated release tags because `jj` does not manage Git tags natively).
3. **Lockstep Version Manifests**: Every release commit MUST update the version in lockstep across:
   - `Cargo.toml` (`[workspace.package].version`)
   - `Cargo.lock` (refreshed via `cargo check --workspace`)
   - `packaging/aur/PKGBUILD` (`pkgver=...`, reset `pkgrel=1`)
   - `flake.nix` (`version = "..."` for both `fullstack` and `fscalc`)
   - `packaging/fedora/fullstack.spec` (`Version: ...`, reset `Release: 1%{?dist}`, prepend
     `%changelog` entry)
   - `CHANGELOG.md` (stamp `## [<version>] - YYYY-MM-DD`, preserve an empty `## [Unreleased]`
     heading above it)
4. **Conventional Release Commit**: Always describe the release commit as:
   ```text
   chore(release): prepare v<version>
   ```
5. **Forgejo Origin → GitHub Mirror**: `origin` points to the internal Forgejo instance
   (`git@git.dubs.zone:jtdubs/fullstack.git`), which push-mirrors branches and tags to the public
   GitHub repository (`jtdubs/fullstack`).
   - Always pass `--repo jtdubs/fullstack` explicitly to **every** `gh` command (since `origin` is
     Forgejo, not GitHub).
   - After pushing `main` and `v<version>` to `origin`, allow a brief sync delay (typically a few
     seconds) for Forgejo's push-mirror to deliver the branch and tag to GitHub before expecting
     GitHub Actions runs to appear.
6. **Post-Push CI & Asset Validation**: Never consider a release complete until GitHub Actions `CI`
   (`ci.yml`) and `Release` (`release.yml`) both finish green and
   `gh release view v<version> --repo jtdubs/fullstack` confirms `.deb`, `.tar.gz`, `PKGBUILD`, and
   `SHA256SUMS` assets are attached.

## Versioning Policy & SemVer Recommendation Rules

Analyze all commits since the latest `v*.*.*` tag (or all commits on `main` if no release tag
exists yet):

### Pre-`1.0` (`0.y.z`)
- **First public release (no prior `v*` tag)**: Recommend `0.1.0` (or `0.1.0-beta.1` if the user
  wants a pre-release).
- **`patch` (`0.y.Z`)**: Recommend when commits since the last tag are exclusively `fix:`, `docs:`,
  `chore:`, `refactor:`, `test:`, or `perf:` with **no** new user-facing features and **no**
  breaking changes to RPN grammar, KDL config, or `fscalc` CLI.
- **`minor` (`0.Y.0`)**: Recommend when commits include any `feat:` **or** any breaking change to
  RPN grammar, KDL config, or `fscalc` CLI during `0.x` (document under `### Breaking Changes` in
  `CHANGELOG.md`).
- **`major` (`1.0.0`)**: Recommend **only** when the user explicitly asks to declare `1.0`
  stability.

### Post-`1.0` (`X.Y.Z`)
- **`major` (`X.0.0`)**: Any `feat!:` / `fix!:` / `BREAKING CHANGE:` or incompatible RPN grammar,
  KDL config schema, or `fscalc` CLI change.
- **`minor` (`X.Y.0`)**: Backwards-compatible `feat:` additions.
- **`patch` (`X.Y.Z`)**: Bug fixes, hardening, docs, and packaging fixes.

### Pre-Release Suffixes
- Tags containing a hyphen (e.g. `v0.2.0-beta.1`, `v1.0.0-rc.1`) must use the exact same version
  string in `Cargo.toml` so `.github/workflows/release.yml` passes its tag-vs-manifest checks and
  automatically passes `--prerelease` to `gh release create`.

## Procedure

### Stage 0 — Pre-Flight & Change Analysis

1. Verify repo cleanliness and remote `main` CI health:
   ```bash
   jj status --no-pager
   gh run list --repo jtdubs/fullstack --branch main --workflow ci.yml --limit 1
   ```
   - If the latest `CI` run on `main` is failing, stop and investigate/fix it before preparing a
     release.
2. Find the latest release tag and inspect the changelist since that tag:
   ```bash
   git describe --tags --abbrev=0 --match 'v*.*.*' 2>/dev/null || true
   ```
   - Read current `workspace.package.version` from `Cargo.toml`.
   - List commits on `main` since the last tag (`jj log --no-pager -r '<last-tag>..main'` or
     `jj log --no-pager -r 'ancestors(main)' -n 50` if no tag exists yet).

### Stage 1 — SemVer Recommendation & Version Confirmation

1. Compute the recommended bump (`patch`, `minor`, or `major`) and target version (`vX.Y.Z`).
2. Present a brief summary to the user:
   - Current version & last tag
   - Commit breakdown (`feat`, `fix`, breaking changes)
   - Recommended bump + target version (`vX.Y.Z`) and concise rationale

### Stage 2 — Prepare & Verify Release Commit

1. Update all version manifests in lockstep:
   - `Cargo.toml` (`[workspace.package].version = "<version>"`)
   - `packaging/aur/PKGBUILD` (`pkgver=<version>`, `pkgrel=1`)
   - `flake.nix` (`version = "<version>";` for both `fullstack` and `fscalc`)
   - `packaging/fedora/fullstack.spec` (`Version: <version>`, `Release: 1%{?dist}`, prepend dated
     `%changelog` entry)
   - Run `cargo check --workspace` to refresh `Cargo.lock`.
2. Update `CHANGELOG.md`:
   - Synthesize any commits since the last tag not yet reflected under `## [Unreleased]`.
   - Move those items under a new dated heading `## [<version>] - YYYY-MM-DD`.
   - Keep an empty `## [Unreleased]` heading directly above `## [<version>]`.
3. Verify everything locally:
   ```bash
   cargo fmt --all && just presubmit
   ```
   - Confirm `cargo tree -p fullstack-cli` has zero `gtk4` / Wayland dependencies.
   - If `cargo-deb` is installed locally, optionally run `just deb` to smoke-test `.deb` generation.
4. Commit on `main` with:
   ```bash
   jj describe -m "chore(release): prepare v<version>" --no-pager
   jj bookmark set main -r @ --no-pager
   jj new --no-pager
   ```

### Stage 3 — Push & Tag Gate

1. Present the final `CHANGELOG.md` section, commit ID (`chore(release): prepare v<version>`), and
   exact commands to be run, and **confirm with the user before pushing** (unless explicitly
   pre-authorized in the current turn).
2. Push `main` first (using `jj`), then create and push the annotated git tag to `origin` (Forgejo,
   which push-mirrors both to GitHub):
   ```bash
   jj git push --bookmark main --no-pager
   git tag -a v<version> -m "fullstack v<version>" main
   git push origin v<version>
   ```

### Stage 4 — Monitor & Validate Mirrored GitHub Actions

1. Account for the brief Forgejo → GitHub push-mirror sync delay (typically 5–15 seconds), then
   verify the mirrored `CI` (`ci.yml`) and `Release` (`release.yml`) workflow runs have appeared
   and watch them to completion via `gh` (always passing `--repo jtdubs/fullstack`):
   ```bash
   gh run list --repo jtdubs/fullstack --limit 5
   gh run watch <run-id> --repo jtdubs/fullstack --exit-status
   ```
   If the new `v<version>` run has not appeared yet on the first check, wait a few seconds and
   re-run `gh run list --repo jtdubs/fullstack --limit 5`.
2. Verify the published GitHub Release and attached artifacts:
   ```bash
   gh release view v<version> --repo jtdubs/fullstack
   ```
   Confirm:
   - Release notes match `CHANGELOG.md` `## [<version>]`
   - `fullstack_<version>-1_amd64.deb`, `fscalc_<version>-1_amd64.deb`, arm64 `.deb`s, `.tar.gz`
     archives, `PKGBUILD`, and `SHA256SUMS` are attached
   - Pre-release flag matches expectations
3. Report the release URL, workflow status, and a copy-pasteable install snippet for Debian/Ubuntu.
