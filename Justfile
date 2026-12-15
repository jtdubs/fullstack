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
    install -Dm755 target/release/fullstack "{{DESTDIR}}{{PREFIX}}/bin/fullstack"
    install -Dm755 target/release/fscalc "{{DESTDIR}}{{PREFIX}}/bin/fscalc"
    install -Dm644 contrib/fullstack.desktop "{{DESTDIR}}{{PREFIX}}/share/applications/io.github.jtdubs.fullstack.desktop"
    install -Dm644 assets/fullstack.svg "{{DESTDIR}}{{PREFIX}}/share/icons/hicolor/scalable/apps/io.github.jtdubs.fullstack.svg"
    install -Dm644 docs/man/fullstack.1 "{{DESTDIR}}{{PREFIX}}/share/man/man1/fullstack.1"
    install -Dm644 docs/man/fscalc.1 "{{DESTDIR}}{{PREFIX}}/share/man/man1/fscalc.1"

uninstall:
    rm -f "{{DESTDIR}}{{PREFIX}}/bin/fullstack"
    rm -f "{{DESTDIR}}{{PREFIX}}/bin/fscalc"
    rm -f "{{DESTDIR}}{{PREFIX}}/share/applications/io.github.jtdubs.fullstack.desktop"
    rm -f "{{DESTDIR}}{{PREFIX}}/share/icons/hicolor/scalable/apps/io.github.jtdubs.fullstack.svg"
    rm -f "{{DESTDIR}}{{PREFIX}}/share/man/man1/fullstack.1"
    rm -f "{{DESTDIR}}{{PREFIX}}/share/man/man1/fscalc.1"

deb:
    cargo deb -p fullstack-gtk
    cargo deb -p fullstack-cli
