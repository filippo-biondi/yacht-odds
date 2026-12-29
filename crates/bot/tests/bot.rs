use std::sync::LazyLock;

use engine::solver::StateValues;
use game::{Bot, Decision, Face, Game, Player, Refusal};

/// Solved once for all the tests here: a few seconds.
static VALUES: LazyLock<StateValues> = LazyLock::new(StateValues::solve);

/// Numbers from 0 to 1, the same ones each run for a seed.
fn random(seed: u64) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        // Xorshift: plenty for dice
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Does what the bot whose turn it is decides next, as the app does: rolling the dice it doesn't
/// hold, or scoring them in its box.
fn play(game: &mut Game, random: &mut impl FnMut() -> f64) {
    let made = match bot::next_decision(game, &VALUES, random).expect("a bot's decision") {
        Decision::Roll { held } => game.roll(held),
        Decision::Score { category } => game.score(category),
    };
    made.expect("a decision the rules take");
}

/// A bot's final score on average, over some games.
fn average(bot: Bot, games: u32) -> f64 {
    let mut faces = random(1 + bot as u64);
    let mut random = random(11 + bot as u64);
    let mut total = 0;
    for _ in 0..games {
        let random_face = || Face::ALL[(faces() * 6.0) as usize];
        let mut game = Game::new(vec![Player::new("Bot", Some(bot))], random_face);
        while !game.is_over() {
            play(&mut game, &mut random);
        }
        total += u32::from(game.players()[0].card.total());
    }
    f64::from(total) / f64::from(games)
}

#[test]
fn stronger_bots_score_more() {
    let [easy, medium, optimal] =
        [Bot::Easy, Bot::Medium, Bot::Optimal].map(|bot| average(bot, 300));
    assert!(
        easy < medium && medium < optimal,
        "{easy} {medium} {optimal}"
    );
    // Perfect play expects 254.6, give or take about 60 points a game
    assert!((optimal - 254.6).abs() < 15.0, "{optimal}");
}

#[test]
fn two_bots_fill_their_cards_in_turn() {
    let bot = Some(Bot::Optimal);
    let players = vec![Player::new("Ann", bot), Player::new("Bob", bot)];
    let mut faces = random(3);
    let mut game = Game::new(players, move || Face::ALL[(faces() * 6.0) as usize]);
    let mut random = random(4);
    // 26 turns, each of 1 to 3 rolls and a score
    let mut decisions = 0;
    while !game.is_over() && decisions < 26 * 4 {
        play(&mut game, &mut random);
        decisions += 1;
    }
    assert!(
        game.players()
            .iter()
            .all(|player| player.card.is_complete())
    );
    assert_eq!(
        bot::next_decision(&game, &VALUES, &mut random),
        Err(Refusal::Over)
    );
    let people = Game::new(vec![Player::new("Ann", None)], || Face::Six);
    assert_eq!(
        bot::next_decision(&people, &VALUES, &mut random),
        Err(Refusal::NotABot)
    );
}
