//! Run in Node, as WebAssembly: `nix flake check`, or `cargo test -p yacht-web --target
//! wasm32-unknown-unknown` with `wasm-bindgen-test-runner` as the target's runner.
#![cfg(target_arch = "wasm32")]

use engine::solver::StateValues;
use js_sys::JSON;
use wasm_bindgen::JsValue;
use wasm_bindgen_test::wasm_bindgen_test;
use yacht_web::{Values, WebGame};

#[wasm_bindgen_test]
fn loads_perfect_plays_values_and_nothing_else() {
    let bytes = StateValues::zeros().to_bytes();
    let values = Values::new(&bytes).expect("perfect play's values");
    assert_eq!(values.expected_game(), 0.0);
    assert!(Values::new(&bytes[1..]).is_err());
}

/// A plain object, from JSON.
fn plain(json: &str) -> JsValue {
    JSON::parse(json).expect("JSON")
}

/// A plain object as JSON, to compare.
fn json(plain: &JsValue) -> String {
    let json = JSON::stringify(plain).expect("plain");
    json.as_string().expect("a string")
}

#[wasm_bindgen_test]
fn a_game_is_played_saved_and_picked_up_again() {
    let players = plain(r#"[{"name": "Ann", "bot": null}, {"name": "Bob", "bot": "easy"}]"#);
    let mut game = WebGame::new(players).expect("two players");
    game.roll().expect("the first roll");
    game.toggle(0).expect("a roll is left");
    game.roll().expect("the second roll");
    game.score("chance".to_owned()).expect("an open box");
    let saved = game.state().expect("what the game is at");
    let text = json(&saved);
    assert!(text.contains(r#""current":1"#), "{text}");
    assert!(text.contains(r#""chance""#), "{text}");
    let resumed = WebGame::resume(saved).expect("a saved game");
    assert_eq!(json(&resumed.state().expect("what it's at")), text);
}

#[wasm_bindgen_test]
fn what_the_rules_refuse_is_an_error() {
    let mut game = WebGame::new(plain(r#"[{"name": "Ann", "bot": null}]"#)).expect("a player");
    assert!(game.score("chance".to_owned()).is_err(), "not rolled");
    game.roll().expect("the first roll");
    assert!(game.score("sevens".to_owned()).is_err(), "no such box");
    let genius = plain(r#"[{"name": "Ann", "bot": "genius"}]"#);
    assert!(WebGame::new(genius).is_err(), "no such bot");
}
