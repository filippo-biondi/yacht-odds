{
  description = "The dice game Yacht with its odds and perfect play, as a web app";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    crane.url = "github:ipetkov/crane";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = {
    nixpkgs,
    flake-utils,
    crane,
    rust-overlay,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (
      system: let
        inherit (nixpkgs) lib;
        pkgs = import nixpkgs {
          inherit system;
          overlays = [(import rust-overlay)];
        };
        # The toolchain rustup would install from the same file, with the WebAssembly target
        craneLib = (crane.mkLib pkgs).overrideToolchain (p: p.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml);

        commonArgs = {
          pname = "yacht-odds";
          inherit ((lib.importTOML ./Cargo.toml).workspace.package) version;
          # Only what cargo reads, so editing the docs or the web app doesn't rebuild the engine
          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [
              ./Cargo.toml
              ./Cargo.lock
              ./crates
            ];
          };
          strictDeps = true;
          cargoExtraArgs = "--locked --workspace";
        };

        # Rebuilt only when Cargo.lock changes
        cargoArtifacts = craneLib.buildDepsOnly commonArgs;

        # The web crate as WebAssembly, the engine in it without threads, its tests run in Node
        wasmArgs =
          commonArgs
          // {
            CARGO_BUILD_TARGET = "wasm32-unknown-unknown";
            CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER = "wasm-bindgen-test-runner";
            cargoExtraArgs = "--locked --package yacht-web";
            nativeBuildInputs = [pkgs.wasm-bindgen-cli_0_2_130 pkgs.nodejs];
          };
        wasmArtifacts = craneLib.buildDepsOnly wasmArgs;
      in {
        checks = {
          test = craneLib.cargoTest (commonArgs // {inherit cargoArtifacts;});
          clippy = craneLib.cargoClippy (commonArgs
            // {
              inherit cargoArtifacts;
              cargoClippyExtraArgs = "--all-targets -- --deny warnings";
            });
          fmt = craneLib.cargoFmt {inherit (commonArgs) src;};
          wasm-test = craneLib.cargoTest (wasmArgs // {cargoArtifacts = wasmArtifacts;});
        };

        # cargo, rustc, clippy and rustfmt come with crane's shell
        devShells.default = craneLib.devShell {
          packages = [pkgs.rust-analyzer pkgs.wasm-bindgen-cli_0_2_130 pkgs.nodejs];
        };
      }
    );
}
