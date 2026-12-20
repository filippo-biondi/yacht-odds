# Yacht Odds

The dice game Yacht, by the rules of its best-known version, with the odds of
the game at hand and perfect play: the choices that make the final score
highest on average.

The Rust crates, each on those before it:

- `crates/game`: the rules, and a game played by them.
- `crates/engine`: the odds and perfect play: the values of every card, the
  analysis of a turn, the odds of each box, and a game's advice and review.
- `crates/bot`: bots that play by perfect play's values.
- `crates/web`: the three as the browser calls them, through WebAssembly, in a
  single module.

## Build and check

With Nix, the dev shell has the Rust toolchain:

```bash
nix develop
cargo test
```

Without it, [rustup](https://rustup.rs) installs the toolchain that
`rust-toolchain.toml` names on the first `cargo` command.

Before a change goes for review, its tests, Clippy and formatting should all
pass:

```bash
nix flake check
```

or, without Nix:

```bash
cargo test && cargo clippy --all-targets -- --deny warnings && cargo fmt --check
```

The web crate's tests run as WebAssembly in Node, with the `wasm-bindgen-cli` of
the same version as the `wasm-bindgen` crate:

```bash
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner \
  cargo test --package yacht-web --target wasm32-unknown-unknown
```

To time in WebAssembly what the app does on every move, solving the turn at hand:

```bash
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner \
  cargo bench --package yacht-web --target wasm32-unknown-unknown
```

To time the solver, a turn and every state:

```bash
cargo run --release --example bench
```

The app loads the values of perfect play rather than solve every state. To
solve them and write them to `values.bin`:

```bash
cargo run --release --bin solve -- values.bin
```

## License

[GPL-3.0-or-later](LICENSE).
