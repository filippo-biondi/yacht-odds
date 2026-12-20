// A game in play, as the screens see it: the engine's game, what it's at, and the dice the player
// holds, kept up to date after every move.

import {
  Game,
  type Category,
  type Dice,
  type GameState,
  type Held,
  type Player,
  type Totals,
  type Values,
} from './engine';

/** How long a bot pauses before each move, and between holding dice and rolling, so its turn can
 * be followed. */
const BOT_PAUSE_MS = 700;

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
  /** Why the last move was refused, if it was. */
  error = $state('');
  /** Whether every card is full. */
  isOver = $state(false);
  /** The players with the highest total, by their place, once the game is over. */
  winners: number[] = $state([]);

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

  get rollsLeft(): number {
    return this.state.turn === 'start' ? 3 : this.state.turn.rolled.rollsLeft;
  }

  /** Whether the player at the table moves now, rather than a bot. */
  get isPersonsTurn(): boolean {
    return !this.isOver && this.current.bot === null;
  }

  /** Holds a die or lets it go, by its place, once the dice are rolled. */
  toggle(die: number) {
    if (this.isPersonsTurn && this.dice) {
      this.held[die] = !this.held[die];
    }
  }

  roll() {
    this.#move(() => this.#game.roll(this.held));
  }

  score(category: Category) {
    this.#move(() => this.#game.score(category));
    this.held = [...NONE_HELD];
  }

  /** Plays the bots' turns, a move at a time, until a person's turn or the game's end: showing
   * the dice a bot holds before it rolls the others. */
  async playBots() {
    while (!this.isOver && this.current.bot !== null) {
      await pause();
      const next = this.#game.botMove(this.#values);
      if ('roll' in next) {
        if (this.dice) {
          this.held = [...next.roll.held];
          await pause();
        }
        this.#move(() => this.#game.roll(next.roll.held));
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
    this.state = this.#game.state();
    this.totals = this.#game.totals();
    this.choices = this.#game.choices();
    this.isOver = this.#game.isOver();
    this.winners = this.isOver ? Array.from(this.#game.winners()) : [];
  }
}

function pause(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, BOT_PAUSE_MS));
}
