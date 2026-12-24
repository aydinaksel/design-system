{
  description = "Leptos components styled with Tailwind CSS";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "github:numtide/flake-utils";
    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      nixpkgs,
      git-hooks,
      rust-overlay,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };

        rustToolchain = pkgs.rust-bin.stable."1.100.1".default.override {
          targets = [ "wasm32-unknown-unknown" ];
          extensions = [
            "rust-analyzer"
            "rust-src"
          ];
        };

        wasmBindgenCli = pkgs.buildWasmBindgenCli rec {
          src = pkgs.fetchCrate {
            pname = "wasm-bindgen-cli";
            version = "0.2.130";
            hash = "sha256-9Og1O/6/VC3sc5hBjoIWBErmLW2UHGMsTQO+6+m/dng=";
          };

          cargoDeps = pkgs.rustPlatform.fetchCargoVendor {
            inherit src;
            inherit (src) pname version;
            hash = "sha256-j81sUf1m5yXU4FJfGj7GV+hdqVCV8mRmNb0QIsMCjqw=";
          };
        };

        watch = pkgs.writeShellApplication {
          name = "watch";
          text = ''
            exec nix develop --command cargo leptos watch -p component-gallery
          '';
        };
        formatting = git-hooks.lib.${system}.run {
          src = ./.;
          hooks.rustfmt = {
            enable = true;
            packageOverrides = {
              cargo = rustToolchain;
              rustfmt = rustToolchain;
            };
          };
        };

        useBlameIgnoreFile = ''
          if [ -f .git-blame-ignore-revs ]; then
            git config --local blame.ignoreRevsFile .git-blame-ignore-revs
          fi
        '';

      in
      {
        checks.formatting = formatting;

        devShells.default = pkgs.mkShell {
          shellHook = formatting.shellHook + useBlameIgnoreFile;
          nativeBuildInputs = [
            rustToolchain
            pkgs.cargo-leptos
            pkgs.tailwindcss_4
            pkgs.leptosfmt
            pkgs.just
            wasmBindgenCli
            pkgs.binaryen
            pkgs.curl
            pkgs.geckodriver
          ]
          ++ pkgs.lib.optionals pkgs.stdenv.isLinux [
            pkgs.chromium
            pkgs.chromedriver
            pkgs.firefox
          ];
          STRESS_CHROMIUM = pkgs.lib.optionalString pkgs.stdenv.isLinux "${pkgs.chromium}/bin/chromium";
        };

        apps.watch = {
          type = "app";
          program = "${watch}/bin/watch";
        };
      }
    );
}
