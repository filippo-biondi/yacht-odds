// A game in play, as the screens see it: the engine's game, what it's at, and the dice the player
// holds, kept up to date after every move.

import { prefersReducedMotion } from 'svelte/motion';
import {
  Game,
  type Advice,
  type Category,
  type Dice,
  type GameState,
  type Held,
  type Player,
  type Totals,
  type Values,
} from './engine';
import { help } from './help.svelte';

/** How long a bot pauses before each move, and between holding dice and rolling, so its turn can
 * be followed. */
const BOT_PAUSE_MS = 700;

/** How long the dice roll before they land. */
export const ROLL_MS = 650;

const NONE_HELD: Held = [false, false, false, false, false];

export class Play {
  readonly #game: Game;
  readonly #values: Values;

  /** What the game is at. */
  state: GameState = $state()!;
  /** Each player's card's sums, in their order at the table. */
  totals: Totals[] = $state([]);
  /** Each box the dice on the table may go in, with its points. */
  choices: Partial<Record<Category, number>> = $state({});
  /** Which dice are held for the next roll, by their place. */
  held: Held = $state([...NONE_HELD]);
  /** Whether the dice are still rolling: nothing can be done with them until they land. */
  rolling = $state(false);
  /** The box picked to score the dice in, waiting to be confirmed. */
  selected: Category | null = $state(null);
  /** The player whose card is shown, picked on the scoreboard: none for whoever is playing. */
  picked: number | null = $state(null);
  /** Why the last move was refused, if it was. */
  error = $state('');
  /** Whether every card is full. */
  isOver = $state(false);
  /** The players with the highest total, by their place, once the game is over. */
  winners: number[] = $state([]);

  /** Perfect play's advice for the person to move, holding the dice they hold: none on a bot's
   * turn, while the dice roll, or with the help off. */
  readonly advice: Advice | null = $derived.by(() =>
    help.on && this.canMove ? this.#game.advice([...this.held], this.#values) : null,
  );

  constructor(players: Player[], values: Values) {
    this.#game = new Game(players);
    this.#values = values;
    this.#refresh();
  }

  get current(): Player {
    return this.state.players[this.state.current];
  }

  /** The dice on the table: none before the turn's first roll. */
  get dice(): Dice | null {
    return this.state.turn === 'start' ? null : this.state.turn.rolled.dice;
  }

  /** The player whose card is shown: the one picked, or whoever is playing. */
  get shown(): number {
    return this.picked ?? this.state.current;
  }

  get rollsLeft(): number {
    return this.state.turn === 'start' ? 3 : this.state.turn.rolled.rollsLeft;
  }

  /** Whether the player at the table moves now, rather than a bot. */
  get isPersonsTurn(): boolean {
    return !this.isOver && this.current.bot === null;
  }

  /** Whether a person may move now: on their turn, once the dice have landed. */
  get canMove(): boolean {
    return this.isPersonsTurn && !this.rolling;
  }

  /** Holds a die or lets it go, by its place, once the dice are rolled. */
  toggle(die: number) {
    if (this.canMove && this.dice) {
      this.held[die] = !this.held[die];
    }
  }

  /** Rolls the dice that aren't held. */
  roll() {
    if (this.canMove) {
      this.selected = null;
      this.#roll(this.held);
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
      this.selected = this.selected === category ? null : category;
    }
  }

  /** Scores the dice in the box picked, and passes the turn on. */
  score() {
    if (this.selected === null) {
      return;
    }
    const category = this.selected;
    this.selected = null;
    this.#move(() => this.#game.score(category));
    this.held = [...NONE_HELD];
  }

  /** Plays the bots' turns, a move at a time, until a person's turn or the game's end: showing
   * the dice a bot holds before it rolls the others. */
  async playBots() {
    while (!this.isOver && this.current.bot !== null) {
      await pause(BOT_PAUSE_MS);
      const next = this.#game.botMove(this.#values);
      if ('roll' in next) {
        if (this.dice) {
          this.held = [...next.roll.held];
          await pause(BOT_PAUSE_MS);
        }
        await this.#roll(next.roll.held);
      } else {
        this.#move(() => this.#game.score(next.score));
        this.held = [...NONE_HELD];
      }
    }
  }

  /** Frees the engine's game, which JavaScript's garbage collector can't: once it's done with. */
  free() {
    this.#game.free();
  }

  /** Rolls the dice, and waits for them to land: only then the boxes offer their points, in place
   * of the last dice's. */
  async #roll(held: Held) {
    // Without motion there's no roll to see
    this.rolling = !prefersReducedMotion.current;
    this.#move(() => this.#game.roll(held));
    if (this.rolling && !this.error) {
      await pause(ROLL_MS);
    }
    this.rolling = false;
    this.choices = this.#game.choices();
  }

  #move(move: () => void) {
    try {
      move();
      this.error = '';
    } catch (refused) {
      this.error = String(refused);
    }
    this.#refresh();
  }

  #refresh() {
    const state = this.#game.state();
    // A new turn shows its player's card
    if (this.state && this.state.current !== state.current) {
      this.picked = null;
    }
    this.state = state;
    this.totals = this.#game.totals();
    if (!this.rolling) {
      this.choices = this.#game.choices();
    }
    this.isOver = this.#game.isOver();
    this.winners = this.isOver ? Array.from(this.#game.winners()) : [];
  }
}

function pause(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}
