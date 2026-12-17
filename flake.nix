{
  description = "fullstack — a minimal, command-driven RPN calculator with dimensional units — GUI and CLI";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachSystem [ "x86_64-linux" "aarch64-linux" ] (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};

        nativeBuildInputs = with pkgs; [
          installShellFiles
          pkg-config
          wrapGAppsHook4
        ];

        buildInputs = with pkgs; [
          gtk4
        ];

        fullstackPackage = pkgs.rustPlatform.buildRustPackage {
          pname = "fullstack";
          version = "0.2.0";
          src = self;

          cargoLock = {
            lockFile = ./Cargo.lock;
          };

          inherit nativeBuildInputs buildInputs;

          cargoBuildFlags = [ "--workspace" ];

          postInstall = ''
            install -Dm644 contrib/fullstack.desktop \
              "$out/share/applications/io.github.jtdubs.fullstack.desktop"
            install -Dm644 assets/fullstack.svg \
              "$out/share/icons/hicolor/scalable/apps/io.github.jtdubs.fullstack.svg"
            install -Dm644 contrib/config.kdl \
              "$out/share/doc/fullstack/config.kdl"
            installManPage docs/man/fullstack.1 docs/man/fscalc.1
          '';

          meta = with pkgs.lib; {
            description = "A minimal, command-driven RPN calculator with dimensional units — GUI and CLI";
            homepage = "https://github.com/jtdubs/fullstack";
            license = licenses.mit0;
            mainProgram = "fullstack";
            platforms = platforms.linux;
          };
        };

        fscalcPackage = pkgs.rustPlatform.buildRustPackage {
          pname = "fscalc";
          version = "0.2.0";
          src = self;

          cargoLock = {
            lockFile = ./Cargo.lock;
          };

          nativeBuildInputs = with pkgs; [
            installShellFiles
          ];

          cargoBuildFlags = [ "-p" "fullstack-cli" ];
          cargoTestFlags = [ "-p" "fullstack-core" "-p" "fullstack-cli" ];

          postInstall = ''
            installManPage docs/man/fscalc.1
          '';

          meta = with pkgs.lib; {
            description = "Headless RPN calculator CLI and REPL with first-class units";
            homepage = "https://github.com/jtdubs/fullstack";
            license = licenses.mit0;
            mainProgram = "fscalc";
            platforms = platforms.linux;
          };
        };
      in
      {
        packages = {
          default = fullstackPackage;
          fullstack = fullstackPackage;
          fscalc = fscalcPackage;
        };

        apps = {
          default = flake-utils.lib.mkApp {
            drv = fullstackPackage;
          };
          fscalc = flake-utils.lib.mkApp {
            drv = fscalcPackage;
          };
        };

        devShells.default = pkgs.mkShell {
          nativeBuildInputs = nativeBuildInputs ++ (with pkgs; [
            cargo
            cargo-deb
            cargo-deny
            clippy
            just
            mdbook
            python3
            rust-analyzer
            rustc
            rustfmt
          ]);
          inherit buildInputs;
          RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
        };
      });
}
