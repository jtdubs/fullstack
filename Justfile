set shell := ["bash", "-euo", "pipefail", "-c"]

PREFIX := env("PREFIX", "/usr/local")
DESTDIR := env("DESTDIR", "")

default: presubmit

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

clippy:
    cargo clippy --workspace --all-targets -- -D warnings

test:
    cargo test --workspace

# Check dependency licenses against the permissive allowlist (uses cargo-deny if installed,
# otherwise validates linked crate SPDX tokens offline via scripts/generate-third-party-licenses.py).
license-check:
    #!/usr/bin/env bash
    set -euo pipefail
    HOST_TARGET="$(rustc -vV | sed -n 's/^host: //p')"
    if command -v cargo-deny >/dev/null 2>&1; then
        cargo deny check licenses
    fi
    python3 scripts/generate-third-party-licenses.py --offline --check --target "$HOST_TARGET"

# Generate THIRD_PARTY_LICENSES.txt for the host target into `target/release/` (or a custom path).
licenses out_file="target/release/THIRD_PARTY_LICENSES.txt":
    #!/usr/bin/env bash
    set -euo pipefail
    HOST_TARGET="$(rustc -vV | sed -n 's/^host: //p')"
    python3 scripts/generate-third-party-licenses.py --target "$HOST_TARGET" -o "{{out_file}}"

presubmit: fmt-check clippy license-check test

run:
    cargo run --bin fullstack

run-cli *ARGS:
    cargo run --bin fscalc -- {{ARGS}}

build-release:
    cargo build --release --workspace

install: build-release
    #!/usr/bin/env bash
    set -euo pipefail
    PREFIX="{{PREFIX}}"
    DESTDIR="{{DESTDIR}}"
    SUDO=""
    if [[ -z "$DESTDIR" && "$(id -u)" -ne 0 ]]; then
        SUDO="sudo"
    fi
    $SUDO install -Dm755 target/release/fullstack "${DESTDIR}${PREFIX}/bin/fullstack"
    $SUDO install -Dm755 target/release/fscalc "${DESTDIR}${PREFIX}/bin/fscalc"
    $SUDO install -Dm644 contrib/fullstack.desktop "${DESTDIR}${PREFIX}/share/applications/io.github.jtdubs.fullstack.desktop"
    $SUDO install -Dm644 assets/fullstack.svg "${DESTDIR}${PREFIX}/share/icons/hicolor/scalable/apps/io.github.jtdubs.fullstack.svg"
    $SUDO install -Dm644 docs/man/fullstack.1 "${DESTDIR}${PREFIX}/share/man/man1/fullstack.1"
    $SUDO install -Dm644 docs/man/fscalc.1 "${DESTDIR}${PREFIX}/share/man/man1/fscalc.1"

uninstall:
    #!/usr/bin/env bash
    set -euo pipefail
    PREFIX="{{PREFIX}}"
    DESTDIR="{{DESTDIR}}"
    SUDO=""
    if [[ -z "$DESTDIR" && "$(id -u)" -ne 0 ]]; then
        SUDO="sudo"
    fi
    $SUDO rm -f "${DESTDIR}${PREFIX}/bin/fullstack"
    $SUDO rm -f "${DESTDIR}${PREFIX}/bin/fscalc"
    $SUDO rm -f "${DESTDIR}${PREFIX}/share/applications/io.github.jtdubs.fullstack.desktop"
    $SUDO rm -f "${DESTDIR}${PREFIX}/share/icons/hicolor/scalable/apps/io.github.jtdubs.fullstack.svg"
    $SUDO rm -f "${DESTDIR}${PREFIX}/share/man/man1/fullstack.1"
    $SUDO rm -f "${DESTDIR}${PREFIX}/share/man/man1/fscalc.1"

deb: build-release
    just licenses
    cargo deb -p fullstack-gtk --no-build
    cargo deb -p fullstack-cli --no-build

book:
    mdbook build book

book-serve:
    mdbook serve book --open

book-test:
    cargo test -p fullstack-cli --test book_examples
