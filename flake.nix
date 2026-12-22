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

        # The web crate as the WebAssembly package the app imports, with its JavaScript bindings
        wasmPackage = craneLib.mkCargoDerivation (wasmArgs
          // {
            pname = "yacht-web";
            cargoArtifacts = wasmArtifacts;
            buildPhaseCargoCommand = "cargo build --release --locked --package yacht-web";
            installPhaseCommand = "wasm-bindgen --target web --out-dir $out target/wasm32-unknown-unknown/release/yacht_web.wasm";
            doInstallCargoArtifacts = false;
          });

        # The app, built and type-checked, the WebAssembly package in it; the values of perfect play
        # are left out, to be solved apart
        web = pkgs.buildNpmPackage {
          pname = "yacht-odds-web";
          inherit (commonArgs) version;
          src = ./web;
          npmDepsHash = "sha256-5MB8tTz7YBQl4/8spC8uGdzV1ZburqWe6oXmPVflNFw=";
          preBuild = "cp -r ${wasmPackage} src/wasm";
          installPhase = "cp -r dist $out";
        };

        # The app's tests, which build it and play it in Chromium. The browser comes from nixpkgs, so
        # package.json pins the Playwright of the same version
        browsers = pkgs.playwright-driver.browsers;
        webTest = web.overrideAttrs {
          name = "yacht-odds-web-test";
          PLAYWRIGHT_BROWSERS_PATH = browsers;
          # The build has no fonts of its own: Android's, as a phone shows the app
          FONTCONFIG_FILE = pkgs.makeFontsConf {fontDirectories = [pkgs.roboto];};
          buildPhase = "runHook preBuild; npm test";
          installPhase = "touch $out";
        };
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
          inherit web;
          web-test = webTest;
        };

        packages = {inherit web;};

        # cargo, rustc, clippy and rustfmt come with crane's shell
        devShells.default = craneLib.devShell {
          packages = [pkgs.rust-analyzer pkgs.wasm-bindgen-cli_0_2_130 pkgs.nodejs];
          PLAYWRIGHT_BROWSERS_PATH = browsers;
        };
      }
    );
}
