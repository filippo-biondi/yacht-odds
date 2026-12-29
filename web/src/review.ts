// A player's game gone over: where their final score came from, and what mattered most.

import { feedbackOn, givenAway, isBest, luckInWords, nameMade } from './advice';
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
  let lost = 0;
  for (const roll of rounds.flatMap((turn) => turn.rolls)) {
    lost += givenAway(roll);
  }
  lost = inTenths(lost);
  // The rest is luck: the engine's tests check that the rolls' adds up to it
  return { average, luck: total - average + lost, givenAway: lost };
}

function inTenths(points: number): number {
  return Math.round(points * 10) / 10;
}

/** A roll worth going back to: the round it's in, from 0, and what happened. */
export interface Moment {
  round: number;
  title: string;
  detail: string;
  good: boolean;
}

/** How many of the costliest choices are key moments. */
const MISTAKES = 3;

/** The moments that mattered most: the costliest choices, then the luckiest roll and the unluckiest. */
export function keyMoments(rounds: TurnReview[]): Moment[] {
  const rolls = rounds.flatMap((turn, round) => turn.rolls.map((roll) => ({ ...roll, round })));
  const moments = rolls
    .filter((roll) => !isBest(roll))
    .sort((one, other) => givenAway(other) - givenAway(one))
    .slice(0, MISTAKES)
    .map((roll) => ({
      round: roll.round,
      title: nameMade(roll),
      detail: feedbackOn(roll),
      good: false,
    }));
  rolls.sort((one, other) => other.luck.points - one.luck.points);
  const luckiest = rolls[0];
  const unluckiest = rolls[rolls.length - 1];
  return [
    ...moments,
    {
      round: luckiest.round,
      title: 'Luckiest roll',
      detail: luckInWords(luckiest.luck),
      good: true,
    },
    {
      round: unluckiest.round,
      title: 'Unluckiest roll',
      detail: luckInWords(unluckiest.luck),
      good: false,
    },
  ];
}
