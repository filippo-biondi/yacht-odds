// What the app shows to help the players: each on until it's turned off, and remembered by the
// browser.

class Switch {
  readonly #key: string;
  on = $state(true);

  /** A switch the browser remembers by a name of its own. */
  constructor(key: string) {
    this.#key = key;
    this.on = localStorage.getItem(key) !== 'off';
  }

  toggle = () => {
    this.on = !this.on;
    localStorage.setItem(this.#key, this.on ? 'on' : 'off');
  };
}

/** Perfect play's advice: the best move, and what others cost. */
export const help = new Switch('help');

/** How likely each open box is this turn. */
export const odds = new Switch('odds');
