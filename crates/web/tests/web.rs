//! Run in Node, as WebAssembly: `nix flake check`, or `cargo test -p yacht-web --target
//! wasm32-unknown-unknown` with `wasm-bindgen-test-runner` as the target's runner.
#![cfg(target_arch = "wasm32")]

use engine::solver::StateValues;
use wasm_bindgen_test::wasm_bindgen_test;
use yacht_web::Values;

#[wasm_bindgen_test]
fn loads_perfect_plays_values_and_nothing_else() {
    let bytes = StateValues::zeros().to_bytes();
    let values = Values::new(&bytes).expect("perfect play's values");
    assert_eq!(values.expected_game(), 0.0);
    assert!(Values::new(&bytes[1..]).is_err());
}
