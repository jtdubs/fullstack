## Summary

<!-- Briefly describe what this PR changes and why. -->

## Verification

- [ ] `just presubmit` (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`) passes locally
- [ ] Pure crate boundaries preserved (`fullstack-core` and `fullstack-cli` have no GTK4, Wayland, or network dependencies)
- [ ] Atomic line evaluation preserved (no half-mutated stack or variables on error)
- [ ] Relevant documentation updated (`README.md`, `CHANGELOG.md`, `docs/*.md`, man pages if user-facing)
