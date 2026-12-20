//! Times in WebAssembly what the app does on every move: solving the turn of the card at hand.
//! Run in Node: `cargo bench -p yacht-web --target wasm32-unknown-unknown` with
//! `wasm-bindgen-test-runner` as the target's runner.
#![cfg(target_arch = "wasm32")]

use engine::analysis::Analysis;
use engine::solver::StateValues;
use engine::state::State;
use game::Category::{self, *};
use game::Face::*;
use std::collections::BTreeMap;
use wasm_bindgen_test::{Criterion, wasm_bindgen_bench};

/// The state of a card with these boxes filled, with nothing scored in them.
fn state(filled: &[Category]) -> State {
    let scores: BTreeMap<Category, u16> = filled.iter().map(|&category| (category, 0)).collect();
    let saved = serde_json::json!({ "scores": scores, "yachtBonuses": 0 });
    State::of(&serde_json::from_value(saved).expect("a card"))
}

#[wasm_bindgen_bench]
fn solving_a_turn(c: &mut Criterion) {
    let values = StateValues::zeros();
    let cards = [
        ("empty card", state(&[])),
        (
            "six boxes filled",
            state(&[
                Upper(One),
                Upper(Three),
                Upper(Five),
                FullHouse,
                Chance,
                LargeStraight,
            ]),
        ),
        (
            "two boxes open",
            state(
                &Category::all()
                    .filter(|&c| c != Yacht && c != Upper(Six))
                    .collect::<Vec<_>>(),
            ),
        ),
    ];
    for (name, state) in cards {
        c.bench_function(name, |b| b.iter(|| Analysis::new(&values, state)));
    }
}
