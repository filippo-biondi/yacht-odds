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

`web` is the app, in Svelte and TypeScript, built with Vite: it plays the game in
the browser on the web crate.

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

## The app

From `web`, in the dev shell, which also has Node and `wasm-bindgen`, or with the
tools below:

```bash
npm ci          # the packages package-lock.json pins
npm run wasm    # the web crate as WebAssembly, into src/wasm
npm run values  # perfect play's values, into public/values.bin
npm run dev
```

Without Nix, the app needs Node, Rust through [rustup](https://rustup.rs) (not a
system package such as Homebrew's `rust`, which ignores `rust-toolchain.toml` and
can't add the WebAssembly target), and the `wasm-bindgen` command of the same
version as the crate:

```bash
cargo install wasm-bindgen-cli --version 0.2.130 --locked
```

`npm run build` checks the app (its formatting with Prettier, which `npm run format`
fixes, and its types) and builds it into `dist`. With Nix,
`nix build .#site` builds it the same way and solves the values, into `result`, a
folder any web server can serve.

Each push to `main` on GitHub publishes it at
<https://filippo-biondi.github.io/yacht-odds/>. For that, the repository's Pages
settings need "GitHub Actions" as their source.

The start screen offers to install it, on a phone or a computer, where the browser lets
a page do it: elsewhere, the browser's menu may. A service worker,
`public/service-worker.js`, keeps its files on the device, so it opens at once and
without a connection. A newer version is fetched while the one kept is open, and shows
the next time, or by itself on the start screen. This is only for the app as built, not
for `npm run dev`. Its icon is `public/icon.svg`, which makes `icon.png`:

```bash
resvg public/icon.svg public/icon.png
```

`npm test` builds the app and plays it in Chromium: moves show what they should, and
the game fits screens from a small phone to a big desktop with nothing cut or moving.
The tests are in `web/tests`, and `nix flake check` runs them too. Without Nix,
Playwright downloads its own browser, once for each version:

```bash
npx playwright install chromium
```

## Plans

- **History of games.** The browser keeps only the last game. Those before it should be
  kept too, for each profile, to go over them again later.
- **Playing on two devices.** The app stays on GitHub Pages, and players enter the
  address of a server that one of them hosts, on a computer or a server of theirs. It's
  a REST API in Rust, with the rules of `yacht-game`: it creates matches, lets players
  join them, rolls the dice, and holds a request for news until there's some. How the
  devices reach it is up to whoever hosts it.
  - A page may call a server it doesn't know in advance, as long as the server allows any
    origin (CORS). Chrome asks the player's permission for one on their network, and only
    then allows plain HTTP: other browsers need HTTPS.
  - The service worker must leave requests to other sites alone: passed on by it, they
    fail even with that permission.
  - Later, the server could announce itself on the local network as `yacht-odds.local`,
    for the app to find it there.

## License

[GPL-3.0-or-later](LICENSE).
