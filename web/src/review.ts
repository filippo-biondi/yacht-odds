// Where a player's final score came from.

import type { TurnReview } from './engine';

/** A final score as the average of perfect play, plus the luck of the rolls, less what the decisions
 * gave away. */
export interface Split {
  average: number;
  luck: number;
  givenAway: number;
}

/** Splits a player's final score by their rounds, in tenths of a point that add up as they show. */
export function splitScore(total: number, perfectAverage: number, rounds: TurnReview[]): Split {
  const average = inTenths(perfectAverage);
  let givenAway = 0;
  for (const { made, best } of rounds.flatMap((turn) => turn.rolls)) {
    givenAway += best.expected - made.expected;
  }
  givenAway = inTenths(givenAway);
  // The rest is luck: the engine's tests check that the rolls' adds up to it
  return { average, luck: total - average + givenAway, givenAway };
}

function inTenths(points: number): number {
  return Math.round(points * 10) / 10;
}
