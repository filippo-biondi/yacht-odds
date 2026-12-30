// A game in play, as the screens see it: the engine's game, what it's at, and the dice the player
// holds, kept up to date after every move.

import { prefersReducedMotion } from 'svelte/motion';
import {
  rollLuck,
  type Advice,
  type BonusOdds,
  type BoxOdds,
  type Category,
  type Decision,
  type Dice,
  type Game,
  type GameState,
  type Held,
  type Player,
  type Totals,
  type TurnReview,
  type Values,
} from './engine';
import type { Choice } from './advice';
import { bannerFor, type Banner } from './banner';
import { saveGame } from './saved';
import { settings, type Settings } from './settings.svelte';
import { vibrate } from './vibration';

/** How long a bot pauses before each move, and between holding dice and rolling, so its turn can
 * be followed. */
const BOT_PAUSE_MS = 700;

/** How long a box scored shows before the next turn begins. */
const SCORED_PAUSE_MS = 1000;

/** How long the dice roll before they land. */
export const ROLL_MS = 650;

/** When they first touch the table, as Die.svelte moves them. */
const FALL_MS = 0.75 * ROLL_MS;

/** How the phone vibrates: at a tap on a die or a box, as the dice land, at a Yacht, and at a
 * score. */
const TAP_MS = 15;
const LANDING_MS = 30;
const YACHT_MS = [40, 60, 40, 60, 90];
const SCORE_MS = 40;

/** What a table shows of the odds and the hints. */
type Shown = Pick<Settings, 'hints' | 'odds'>;

const NONE_HELD: Held = [false, false, false, false, false];

export class Play {
  readonly #game: Game;
  readonly #values: Values;
  readonly settings: Shown;

  /** The game as it shows, which everything below follows: a roll changes it once the dice land.
   * Svelte can't see the engine's game change, so each change sets this anew. */
  #shown: { game: Game; state: GameState } = $state.raw()!;
  /** The dice of a roll under way, until they land: for the dice to show, as nothing else changes
   * before then. */
  inTheAir: Dice | null = $state(null);
  /** Which dice are held for the next roll, by their place. */
  held: Held = $state([...NONE_HELD]);
  /** The box picked to score the dice in, waiting to be confirmed, or for a bot to score it. */
  selected: Category | null = $state(null);
  /** The box just scored, with its points, until the next turn begins. */
  scored: { category: Category; points: number } | null = $state(null);
  /** The player whose card is shown, picked on the scoreboard: none for whoever is playing. */
  picked: number | null = $state(null);
  /** The banner of the last roll, if it was lucky or unlucky, with the place of who rolled it: until
   * the dice are rolled again, or the next turn. */
  banner: (Banner & { player: number }) | null = $state(null);
  /** Why the last move was refused, if it was. */
  error = $state('');

  /** Each player's card's sums, in their order at the table. */
  readonly totals: Totals[] = $derived.by(() => this.#shown.game.totals());
  /** Each box the dice on the table may go in, with its points. */
  readonly choices = $derived.by(() => this.#shown.game.choices());
  /** Whether every card is full, and the last box scored has been seen. */
  readonly isOver = $derived.by(() => !this.scored && this.#shown.game.isOver());
  /** The players with the highest total, by their place, once the game is over. */
  readonly winners: number[] = $derived.by(() =>
    this.isOver ? Array.from(this.#shown.game.winners()) : [],
  );
  /** How likely each open box is this turn, holding the dice held: none with no roll left. */
  readonly odds: Partial<Record<Category, BoxOdds>> = $derived.by(() =>
    this.turnIsOn && this.rollsLeft > 0 ? this.#shown.game.boxOdds([...this.held]) : {},
  );
  /** The odds of the upper bonus, holding the dice held: none without live hints, as they tell what
   * perfect play would do next. */
  readonly bonusOdds: BonusOdds | null = $derived.by(() =>
    this.settings.hints === 'live' && this.turnIsOn
      ? this.#shown.game.bonusOdds([...this.held], this.#values)
      : null,
  );
  /** Perfect play's advice for the person to move, holding the dice they hold: none on a bot's
   * turn, or with the hints off. */
  readonly #analysis: Advice | null = $derived.by(() =>
    this.settings.hints !== 'off' && this.isPersonsTurn
      ? this.#shown.game.advice([...this.held], this.#values)
      : null,
  );
  /** The advice to show before the person chooses. */
  readonly advice = $derived.by(() => (this.settings.hints === 'live' ? this.#analysis : null));
  /** What the person is about to decide: to score the box selected or, with none, to roll, holding
   * the dice held. None without a roll to make. */
  readonly #decision: Decision | null = $derived.by(() => {
    if (this.selected) return { score: { category: this.selected } };
    const canRoll = this.rollsLeft > 0 && this.held.includes(false);
    return canRoll ? { roll: { held: [...this.held] } } : null;
  });
  /** That decision and the best one: none without dice on the table or advice to go by. */
  readonly #choice: Choice | null = $derived.by(() => {
    if (!this.#analysis || !this.dice || !this.#decision) return null;
    const made = this.#shown.game.valued(this.#decision, this.#values);
    return { dice: this.dice, made, best: this.#analysis.best };
  });
  /** The choice to weigh before the person makes it. */
  readonly choice = $derived.by(() => (this.settings.hints === 'live' ? this.#choice : null));
  /** The last choice made, until the next one is begun, or the next turn. */
  #lastChoice: Choice | null = $state(null);
  /** The choice to tell the person about after it. */
  readonly feedback = $derived.by(() =>
    this.settings.hints === 'after' ? this.#lastChoice : null,
  );

  /** A game to play, by what the players chose to be shown unless told otherwise. */
  constructor(game: Game, values: Values, shown: Shown = settings) {
    this.#game = game;
    this.#values = values;
    this.settings = shown;
    this.#update();
  }

  /** What the game is at. */
  get state(): GameState {
    return this.#shown.state;
  }

  get current(): Player {
    return this.state.players[this.state.current];
  }

  /** The dice on the table: none before the turn's first roll. */
  get dice(): Dice | null {
    return diceOf(this.state);
  }

  /** Whether the dice are rolling: nothing can be done with them until they land. */
  get rolling(): boolean {
    return this.inTheAir !== null;
  }

  /** The player whose card is shown: the one picked, or whoever is playing. */
  get shown(): number {
    return this.picked ?? this.state.current;
  }

  get rollsLeft(): number {
    return this.state.turn === 'start' ? 3 : this.state.turn.rolled.rollsLeft;
  }

  /** Whether a player is at their turn, rather than nobody, between two turns or at the end. */
  get turnIsOn(): boolean {
    return !this.isOver && !this.scored;
  }

  /** Whether it's the turn of a person, rather than a bot's. */
  get isPersonsTurn(): boolean {
    return this.turnIsOn && this.current.bot === null;
  }

  /** Whether a person may move now: on their turn, once the dice have landed. */
  get canMove(): boolean {
    return this.isPersonsTurn && !this.rolling;
  }

  /** Holds a die or lets it go, by its place, once the dice are rolled. */
  toggle(die: number) {
    if (this.canMove && this.dice) {
      this.#lastChoice = null;
      this.held[die] = !this.held[die];
      vibrate(TAP_MS);
    }
  }

  /** Rolls the dice that aren't held. */
  async roll() {
    if (this.canMove) {
      this.selected = null;
      this.#lastChoice = this.#choice;
      vibrate(prefersReducedMotion.current ? LANDING_MS : [0, FALL_MS, LANDING_MS]);
      await this.#roll();
      if (this.dice?.every((face, _place, dice) => face === dice[0])) vibrate(YACHT_MS);
    }
  }

  /** Shows a player's card, or whoever is playing for none. The box selected is let go, as it's on
   * the card of whoever is playing. */
  show(place: number | null) {
    this.picked = place;
    this.selected = null;
  }

  /** Picks a box to score the dice in, or lets it go when picked again. */
  select(category: Category) {
    if (this.canMove && this.choices[category] !== undefined) {
      this.#lastChoice = null;
      this.selected = this.selected === category ? null : category;
      vibrate(TAP_MS);
    }
  }

  /** Scores the dice in the box picked, and passes the turn on. */
  async score() {
    if (this.canMove && this.selected !== null) {
      this.#lastChoice = this.#choice;
      vibrate(SCORE_MS);
      await this.#score(this.selected);
    }
  }

  /** Plays the bots' turns, a move at a time, until a person's turn or the game's end: showing
   * the dice a bot holds before it rolls the others, and the box it picks before it scores it. */
  async playBots() {
    while (!this.isOver && this.current.bot !== null) {
      await pause(BOT_PAUSE_MS);
      const next = this.#game.botDecision(this.#values);
      if ('roll' in next) {
        if (this.dice) {
          this.held = next.roll.held;
          await pause(BOT_PAUSE_MS);
        }
        await this.#roll();
      } else {
        this.selected = next.score.category;
        await pause(BOT_PAUSE_MS);
        await this.#score(next.score.category);
      }
    }
  }

  /** The final score of perfect play, on average. */
  get perfectAverage(): number {
    return this.#values.expectedGame();
  }

  /** A player's turns so far gone over. */
  review(player: number): TurnReview[] {
    return this.#game.review(player, this.#values);
  }

  /** Saves the game in the browser, as it is after the last move that shows. */
  save() {
    saveGame(this.#shown.game);
  }

  /** Rolls the dice not held, and shows the game once they land. */
  async #roll() {
    this.#move(() => this.#game.roll([...this.held]));
    // Without motion there's no roll to see
    if (!this.error && !prefersReducedMotion.current) {
      this.inTheAir = diceOf(this.#game.state());
      await pause(ROLL_MS);
      this.inTheAir = null;
    }
    const before = this.state;
    this.#update();
    this.banner = this.#bannerFrom(before);
  }

  /** The banner of the roll from this state, holding the dice held, to the dice now on the table. */
  #bannerFrom(before: GameState) {
    if (this.error || !this.dice) return null;
    const player = before.current;
    const { card } = before.players[player];
    const luck = rollLuck(card, before.turn, [...this.held], this.dice, this.#values);
    const banner = bannerFor(luck);
    return banner && { ...banner, player };
  }

  /** Scores the dice in a box, and shows the next turn after a pause: its player's card, and no
   * die held. */
  async #score(category: Category) {
    const { current, turn } = this.state;
    const points = this.choices[category]!;
    this.#move(() => this.#game.score(category));
    this.selected = null;
    if (!this.error) {
      // The box filled, but still the turn it was scored in
      this.scored = { category, points };
      this.#shown = { game: this.#game, state: { ...this.#game.state(), current, turn } };
      await pause(SCORED_PAUSE_MS);
      this.scored = null;
    }
    this.#update();
    this.#lastChoice = null;
    this.banner = null;
    this.picked = null;
    this.held = [...NONE_HELD];
  }

  /** Shows the game as it is now. */
  #update() {
    this.#shown = { game: this.#game, state: this.#game.state() };
  }

  /** Makes a move, keeping why if it's refused. */
  #move(move: () => void) {
    try {
      move();
      this.error = '';
    } catch (refused) {
      this.error = String(refused);
    }
  }
}

/** The dice of the turn at hand: none before its first roll. */
function diceOf(state: GameState): Dice | null {
  return state.turn === 'start' ? null : state.turn.rolled.dice;
}

function pause(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}
