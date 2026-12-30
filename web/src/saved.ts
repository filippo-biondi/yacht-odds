// The last game, which the browser remembers after every move, to go on with it later.

import { Game } from './engine';

/** Saves a game in place of the last, once its first roll is made. */
export function saveGame(game: Game) {
  const state = game.state();
  const log = game.log();
  // A roll is in the log only once something is decided about it
  if (state.turn === 'start' && log.turns.length === 0) return;
  localStorage.setItem('game', JSON.stringify({ state, log }));
}

/** The game to go on with: none before the first one, once it's over, or if a version of the app
 * that kept games in another way saved it. */
export function savedGame(): Game | null {
  const saved = localStorage.getItem('game');
  if (saved === null) return null;
  try {
    const { state, log } = JSON.parse(saved);
    const game = Game.resume(state, log);
    return game.isOver() ? null : game;
  } catch {
    return null;
  }
}
