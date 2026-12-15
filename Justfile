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

presubmit: fmt-check clippy test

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
    cargo deb -p fullstack-gtk --no-build
    cargo deb -p fullstack-cli --no-build
