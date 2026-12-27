Name:           fullstack
Version:        0.2.2
Release:        1%{?dist}
Summary:        A minimal, command-driven RPN calculator with dimensional units — GUI and CLI

License:        MIT-0
URL:            https://github.com/jtdubs/fullstack
Source0:        %{url}/archive/refs/tags/v%{version}/%{name}-%{version}.tar.gz

ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo >= 1.99
BuildRequires:  rust >= 1.99
BuildRequires:  pkgconfig(gtk4)

%description
fullstack is a lightweight, keyboard-first Wayland Reverse Polish Notation (RPN)
calculator built with Rust and GTK4. It features a minimal bottom-aligned value
stack, atomic multi-word line evaluation, first-class dimensional units, KDL
configuration, theming, session persistence, and the headless fscalc CLI/REPL.

%prep
%autosetup -n %{name}-%{version}

%build
export CARGO_TARGET_DIR=target
cargo build --release --locked --workspace

%install
install -Dm755 target/release/fullstack %{buildroot}%{_bindir}/fullstack
install -Dm755 target/release/fscalc %{buildroot}%{_bindir}/fscalc

install -Dm644 contrib/fullstack.desktop %{buildroot}%{_datadir}/applications/io.github.jtdubs.fullstack.desktop
install -Dm644 assets/fullstack.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/io.github.jtdubs.fullstack.svg
install -Dm644 docs/man/fullstack.1 %{buildroot}%{_mandir}/man1/fullstack.1
install -Dm644 docs/man/fscalc.1 %{buildroot}%{_mandir}/man1/fscalc.1

%files
%license LICENSE
%doc README.md CHANGELOG.md contrib/config.kdl
%{_bindir}/fullstack
%{_bindir}/fscalc
%{_datadir}/applications/io.github.jtdubs.fullstack.desktop
%{_datadir}/icons/hicolor/scalable/apps/io.github.jtdubs.fullstack.svg
%{_mandir}/man1/fullstack.1*
%{_mandir}/man1/fscalc.1*

%changelog
* Sun Dec 27 2026 jtdubs <jtdubs@gmail.com> - 0.2.2-1
- Release v0.2.2: add Forgejo Actions workflows for Arch package publishing and documentation deployment, and update release automation for Forgejo-to-GitHub push mirroring.

* Sat Dec 19 2026 jtdubs <jtdubs@gmail.com> - 0.2.1-1
- Release v0.2.1: load user style.css via load_from_path for relative @import support and lower Rust MSRV to 1.99.

* Wed Dec 16 2026 jtdubs <jtdubs@gmail.com> - 0.2.0-1
- Release v0.2.0: hybrid exact rational & 256-bit float engine, compound/glued units, blocks & macros, 1D lists & vectors, complex numbers, numerical solve/integrate, financial TVM, and mdBook documentation.

* Mon Dec 14 2026 jtdubs <jtdubs@gmail.com> - 0.1.0-1
- Initial Fedora RPM packaging for fullstack and fscalc with desktop integration and man pages.
