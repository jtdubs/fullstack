# Releasing `fullstack`

This document describes the repeatable, tag-driven release process for `fullstack` and `fscalc`,
and how to build and verify Debian/Ubuntu `.deb` packages locally.

## Prerequisites

- Rust toolchain (`rustup`, matching `rust-version` in `Cargo.toml`)
- `just` task runner
- `cargo-deb` (`cargo install cargo-deb --locked`)
- `dpkg-deb` (part of `dpkg` on Debian/Ubuntu)
- GTK4 development headers (`libgtk-4-dev pkg-config` on Debian/Ubuntu)

## Local `.deb` Packaging & Verification

To build release binaries and package both `fullstack` (GUI) and `fscalc` (headless CLI) `.deb`
packages:

```bash
just deb
```

Inspect the resulting packages before distributing or installing:

```bash
dpkg-deb --info target/debian/fullstack_*.deb
dpkg-deb --contents target/debian/fullstack_*.deb
dpkg-deb --info target/debian/fscalc_*.deb
dpkg-deb --contents target/debian/fscalc_*.deb
```

Expected installed paths inside `fullstack_*.deb`:
- `/usr/bin/fullstack`
- `/usr/share/applications/io.github.jtdubs.fullstack.desktop`
- `/usr/share/icons/hicolor/scalable/apps/io.github.jtdubs.fullstack.svg`
- `/usr/share/man/man1/fullstack.1`

Expected installed paths inside `fscalc_*.deb`:
- `/usr/bin/fscalc`
- `/usr/share/man/man1/fscalc.1`

To test-install locally on Debian/Ubuntu:

```bash
sudo apt install ./target/debian/fullstack_*.deb ./target/debian/fscalc_*.deb
```

## Distro Packaging Manifests (AUR, Nix, Fedora)

In addition to Debian/Ubuntu `.deb` packages, `fullstack` ships distribution packaging recipes kept
in sync with `Justfile`:
- **Arch Linux (AUR):** [`packaging/aur/PKGBUILD`](../packaging/aur/PKGBUILD) — update `pkgver` and
  `sha256sums` when cutting a release.
- **Nix / NixOS:** [`flake.nix`](../flake.nix) — update `version` alongside `Cargo.toml` /
  `Cargo.lock`.
- **Fedora (RPM / Copr):** [`packaging/fedora/fullstack.spec`](../packaging/fedora/fullstack.spec)
  — update `Version` and `%changelog` when cutting a release.

## Versioning Convention

`fullstack` follows [Semantic Versioning](https://semver.org/) (`vMAJOR.MINOR.PATCH`, optional
pre-release suffix such as `-beta.1` or `-rc.1`), derived from Conventional Commits (`feat:`,
`fix:`, `docs:`, `chore:`, `refactor:`, `test:`):

### Pre-`1.0` (`0.y.z`, current phase)
- **`patch` (`0.y.Z`)**: Bug fixes, hardening, documentation, CI, or packaging fixes with **no**
  new user-facing features and **no** breaking changes to KDL config, RPN grammar, or `fscalc` CLI.
- **`minor` (`0.Y.0`)**: New user-facing features (`feat:`) **or** breaking config/grammar/CLI
  changes during `0.x` (explicitly documented under `### Breaking Changes` in
  [`CHANGELOG.md`](../CHANGELOG.md)).
- **`major` (`1.0.0`)**: Reserved for an explicit decision to declare `1.0` stability.

### Post-`1.0` (`X.Y.Z`)
- **`major` (`X.0.0`)**: Breaking changes to RPN grammar, KDL config schema, or `fscalc` CLI.
- **`minor` (`X.Y.0`)**: Backwards-compatible `feat:` additions.
- **`patch` (`X.Y.Z`)**: Backwards-compatible bug fixes and maintenance.

## Cutting a Release

Releases are automated by [`.github/workflows/release.yml`](../.github/workflows/release.yml)
whenever a SemVer tag matching `v*.*.*` is pushed to GitHub. You can run this flow interactively
with the **`/release`** agent skill (`.agents/skills/release/SKILL.md`).

### 1. Pre-Release Checklist

1. Ensure `main` is green in GitHub Actions CI ([`.github/workflows/ci.yml`](../.github/workflows/ci.yml)).
2. Determine the target SemVer version (`X.Y.Z`) using the Versioning Convention above.
3. Update the version in lockstep across all manifests:
   - [`Cargo.toml`](../Cargo.toml) (`[workspace.package].version`)
   - `Cargo.lock` (run `cargo check --workspace`)
   - [`packaging/aur/PKGBUILD`](../packaging/aur/PKGBUILD) (`pkgver`, reset `pkgrel=1`)
   - [`flake.nix`](../flake.nix) (`version` for both `fullstack` and `fscalc`)
   - [`packaging/fedora/fullstack.spec`](../packaging/fedora/fullstack.spec) (`Version`, reset
     `Release: 1%{?dist}`, prepend `%changelog` entry)
4. Update [`CHANGELOG.md`](../CHANGELOG.md): move items under a dated `## [X.Y.Z] - YYYY-MM-DD`
   heading and leave a fresh `## [Unreleased]` heading at the top.
5. Run local verification:
   ```bash
   cargo fmt --all && just presubmit
   ```
6. Commit with `chore(release): prepare vX.Y.Z`.

### 2. Push & Tag

Push `main` first, then create and push an annotated tag on `main`:

```bash
jj git push --bookmark main --no-pager
git tag -a v0.1.0 -m "fullstack v0.1.0" main
git push origin v0.1.0
```

> **Note:** Pre-release tags containing a hyphen (for example `v0.1.0-beta.1`) are automatically
> marked as GitHub Pre-releases by `.github/workflows/release.yml`.

### 3. Automated Release Pipeline & Validation

Pushing `vX.Y.Z` triggers `.github/workflows/release.yml`, which:
1. Verifies the tag matches `Cargo.toml`, `PKGBUILD`, `fullstack.spec`, and `flake.nix`.
2. Runs `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test --workspace`.
3. Builds `x86_64` and `aarch64` `.deb` packages (`fullstack` and `fscalc`) and `.tar.gz` archives.
4. Populates `PKGBUILD` `sha256sums` from the GitHub tag archive and generates `SHA256SUMS`.
5. Extracts the `## [X.Y.Z]` section from `CHANGELOG.md` and publishes the GitHub Release.

Verify after pushing:

```bash
gh run list --limit 5
gh release view v0.1.0
```
