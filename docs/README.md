# `fullstack` Documentation

For the user-facing tutorial, guides, and searchable command/unit reference, see the **mdBook** in [`book/`](../book/) (published to [GitHub Pages](https://jtdubs.github.io/fullstack/)).

This directory contains contributor, architecture, and design documentation:

- [architecture.md](architecture.md) — Crate boundaries, pure core engine, atomic execution, and GTK4 Wayland shell.
- [grammar-and-units.md](grammar-and-units.md) — The 7-type stack model (`Scalar`, `Complex`, `Quantity`, `Unit`, `Ident`, `Block`, `List`), lexer rules, unit algebra, temperature handling, and command overview.
- [roadmap.md](roadmap.md) — Completed phases and upcoming milestones.
- [phase-7-lists.md](phase-7-lists.md) — Design specification for Phase 7 (1D lists/vectors, `{ ... }` block flip, broadcasting, and GTK4 list display).
- [releasing.md](releasing.md) — Tag-driven release process, `.deb` verification, and distro packaging manifests.
