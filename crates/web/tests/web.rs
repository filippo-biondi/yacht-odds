//! Run in Node, as WebAssembly: `nix flake check`, or `cargo test -p yacht-web --target
//! wasm32-unknown-unknown` with `wasm-bindgen-test-runner` as the target's runner.
#![cfg(target_arch = "wasm32")]

use engine::solver::StateValues;
use game::Player;
use js_sys::{Array, JSON, Object, Reflect};
use tsify::{Ts, Tsify};
use wasm_bindgen::JsValue;
use wasm_bindgen_test::wasm_bindgen_test;
use yacht_web::{Values, WebGame, new_player, roll_luck};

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

/// A plain object from JSON, as the type it stands for.
fn ts<T: Tsify>(json: &str) -> Ts<T> {
    Ts::new_unchecked(plain(json))
}

/// The players of a new game, each made by `newPlayer` from a name and a bot, as the app makes
/// them: from a JSON array.
fn players(json: &str) -> Vec<Ts<Player>> {
    let mut players = Vec::new();
    for seat in Array::from(&plain(json)).iter() {
        let name = field(&seat, "name").as_string().expect("a name");
        let bot = field(&seat, "bot");
        let bot = (!bot.is_null()).then(|| Ts::new_unchecked(bot));
        players.push(new_player(&name, bot).expect("a player"));
    }
    players
}

/// No die held, by their place, as before the first roll.
const NONE_HELD: &str = "[false, false, false, false, false]";

/// A plain object as JSON, to compare.
fn json(plain: &JsValue) -> String {
    let json = JSON::stringify(plain).expect("plain");
    json.as_string().expect("a string")
}

#[wasm_bindgen_test]
fn a_game_is_played_saved_and_picked_up_again() {
    let people = players(r#"[{"name": "Ann", "bot": null}, {"name": "Bob", "bot": "easy"}]"#);
    let mut game = WebGame::new(people).expect("two players");
    game.roll(plain(NONE_HELD)).expect("the first roll");
    let first_held = plain("[true, false, false, false, false]");
    game.roll(first_held).expect("the second roll");
    game.score(ts(r#""chance""#)).expect("an open box");
    // Each player's sums, Ann's with her Chance
    let totals = game.totals().expect("the sums");
    assert_eq!(totals.len(), 2);
    let total = field(&totals[0].js_value(), "total")
        .as_f64()
        .expect("a number");
    assert!(total >= 5.0, "{total}");
    let state = game.state().expect("where the game is");
    let state_text = json(&state.js_value());
    assert!(state_text.contains(r#""current":1"#), "{state_text}");
    let log = game.log().expect("what has happened");
    let log_text = json(&log.js_value());
    let scored = r#""decision":{"score":{"category":"chance"}}"#;
    assert!(log_text.contains(scored), "{log_text}");
    let resumed = WebGame::resume(state, log).expect("a saved game");
    let resumed_state = resumed.state().expect("where it is");
    assert_eq!(json(&resumed_state.js_value()), state_text);
    let resumed_log = resumed.log().expect("what has happened");
    assert_eq!(json(&resumed_log.js_value()), log_text);
}

#[wasm_bindgen_test]
fn the_dice_show_the_faces_given() {
    let one = players(r#"[{"name": "Ann", "bot": null}]"#);
    let faces = ["6", "2", "6", "3", "1"].map(ts).into();
    let mut game = WebGame::with_faces(one, faces).expect("a player");
    game.roll(plain(NONE_HELD)).expect("the first roll");
    let state = json(&game.state().expect("where the game is").js_value());
    assert!(state.contains(r#""dice":[6,2,6,3,1]"#), "{state}");
    game.roll(plain(NONE_HELD)).expect("a roll at random");
}

#[wasm_bindgen_test]
fn what_the_rules_refuse_is_an_error() {
    let mut game = WebGame::new(players(r#"[{"name": "Ann", "bot": null}]"#)).expect("a player");
    assert!(game.score(ts(r#""chance""#)).is_err(), "not rolled");
    game.roll(plain(NONE_HELD)).expect("the first roll");
    assert!(game.score(ts(r#""sevens""#)).is_err(), "no such box");
    assert!(
        new_player("Ann", Some(ts(r#""genius""#))).is_err(),
        "no such bot"
    );
}

/// A field of a plain object.
fn field(plain: &JsValue, name: &str) -> JsValue {
    Reflect::get(plain, &name.into()).expect("a field")
}

#[wasm_bindgen_test]
fn the_advice_is_where_the_turn_is() {
    let values = Values::new(&StateValues::zeros().to_bytes()).expect("values");
    let mut game = WebGame::new(players(r#"[{"name": "Ann", "bot": null}]"#)).expect("a player");
    // Before the first roll, the best is to roll them all
    let before = game.advice(plain(NONE_HELD), &values).expect("advice");
    let before = before.js_value();
    assert_eq!(
        json(&field(&field(&before, "best"), "decision")),
        r#"{"roll":{"held":[false,false,false,false,false]}}"#
    );
    game.roll(plain(NONE_HELD)).expect("the first roll");
    let advice = game.advice(plain(NONE_HELD), &values).expect("advice");
    let advice = advice.js_value();
    let best = field(&advice, "best");
    assert!(field(&best, "expected").as_f64().is_some(), "a number");
    // Which of the five dice to hold, or the box to score them in
    let best = field(&best, "decision");
    let roll = field(&best, "roll");
    if roll.is_undefined() {
        let category = field(&field(&best, "score"), "category");
        assert!(category.as_string().is_some(), "a box");
    } else {
        assert_eq!(Array::from(&field(&roll, "held")).length(), 5);
    }
    // Any decision is worth asking about: these values are all zero, so Chance is worth its points
    let chance = ts(r#"{"score":{"category":"chance"}}"#);
    let valued = game.valued(chance, &values).expect("its worth");
    let expected = field(&valued.js_value(), "expected").as_f64();
    let scores = game.choices().expect("choices");
    assert_eq!(expected, field(&scores, "chance").as_f64());
    let bonus = game.bonus_odds(plain(NONE_HELD), &values);
    let bonus = json(&bonus.expect("a chance").js_value());
    assert_eq!(bonus, r#"{"holding":0,"perfect":0}"#);
    // What the dice score in each box
    assert_eq!(Object::keys(&Object::from(scores)).length(), 13);
}

#[wasm_bindgen_test]
fn each_open_box_has_its_odds() {
    let mut game = WebGame::new(players(r#"[{"name": "Ann", "bot": null}]"#)).expect("a player");
    let odds = game.box_odds(plain(NONE_HELD)).expect("odds");
    let odds = Object::from(odds);
    assert_eq!(Object::keys(&odds).length(), 13, "every box is open");
    // Chance is made whatever the dice
    let chance = field(&odds, "chance");
    assert_eq!(json(&chance), r#"{"holding":1,"best":1,"atLeast":null}"#);
    // Holding all five, the odds are of the dice as they are: each made or not
    game.roll(plain(NONE_HELD)).expect("the first roll");
    let all_held = plain("[true, true, true, true, true]");
    let odds = Object::from(game.box_odds(all_held).expect("odds"));
    for odds in Object::values(&odds) {
        let holding = field(&odds, "holding").as_f64();
        assert!(holding == Some(0.0) || holding == Some(1.0), "{holding:?}");
    }
}

#[wasm_bindgen_test]
fn bots_play_a_game_through() {
    let values = Values::new(&StateValues::zeros().to_bytes()).expect("values");
    let bots = players(r#"[{"name": "Ann", "bot": "optimal"}, {"name": "Bob", "bot": "easy"}]"#);
    let mut game = WebGame::new(bots).expect("two bots");
    // 26 turns, each of 1 to 3 rolls and a score
    let mut decisions = 0;
    while !game.is_over() && decisions < 26 * 4 {
        // Done as the app does it: rolling the dice it holds, or scoring them in its box
        let next = game.bot_decision(&values).expect("a decision").js_value();
        let roll = field(&next, "roll");
        if roll.is_undefined() {
            let category = Ts::new_unchecked(field(&field(&next, "score"), "category"));
            game.score(category).expect("an open box");
        } else {
            game.roll(field(&roll, "held")).expect("a roll left");
        }
        decisions += 1;
    }
    assert!(game.is_over(), "{decisions} decisions");
    assert!(game.bot_decision(&values).is_err(), "the game is over");
    assert!(!game.winners().is_empty(), "a winner");
    assert!(
        game.advice(plain(NONE_HELD), &values).is_err(),
        "the game is over"
    );
    let people = WebGame::new(players(r#"[{"name": "Ann", "bot": null}]"#)).expect("a person");
    assert!(people.bot_decision(&values).is_err(), "a person's turn");
}

#[wasm_bindgen_test]
fn the_review_goes_over_each_decision() {
    let values = Values::new(&StateValues::zeros().to_bytes()).expect("values");
    let mut game = WebGame::new(players(r#"[{"name": "Ann", "bot": null}]"#)).expect("a player");
    game.roll(plain(NONE_HELD)).expect("the first roll");
    game.roll(plain("[true, false, false, false, false]"))
        .expect("the second roll");
    game.score(ts(r#""chance""#)).expect("an open box");
    let turns = game.review(0, &values).expect("a review");
    assert_eq!(turns.len(), 1);
    let rolls = Array::from(&field(&turns[0].js_value(), "rolls"));
    assert_eq!(rolls.length(), 2);
    let last = rolls.get(1);
    assert_eq!(
        json(&field(&field(&last, "made"), "decision")),
        r#"{"score":{"category":"chance"}}"#
    );
    let best = field(&last, "best");
    assert!(field(&best, "expected").as_f64().is_some(), "a number");
}

#[wasm_bindgen_test]
fn a_roll_is_lucky_from_where_the_turn_was() {
    let values = Values::new(&StateValues::zeros().to_bytes()).expect("values");
    let card = || ts(r#"{"scores":{},"yachtBonuses":0}"#);
    let before = || ts(r#"{"rolled":{"dice":[6,6,6,6,1],"rollsLeft":1}}"#);
    let sixes = plain("[true,true,true,true,false]");
    let luck = roll_luck(card(), before(), sixes, ts("[6,6,6,6,6]"), &values).expect("its luck");
    // One of the six ways the last die can fall
    let chance = field(&luck.js_value(), "chance").as_f64();
    assert_eq!(chance, Some(1.0 / 6.0));
    // Rolling none is no roll
    let all = plain("[true,true,true,true,true]");
    assert!(roll_luck(card(), before(), all, ts("[6,6,6,6,1]"), &values).is_err());
}
