// A turn to play as an example: each step explains the table and says what to do next.

import { Game, newPlayer, type Face, type Values } from './engine';
import { Play } from './play.svelte';

/** What the dice rolled show, one after another: 6 2 6 3 1, then 5 6 2, then 4 6. */
const FACES: Face[] = [6, 2, 6, 3, 1, 5, 6, 2, 4, 6];

export interface Step {
  explanation: string;
  /** What to do next: none at the turn's end. */
  task?: string;
  /** Whether the button, to roll or to score, waits for it to be done. */
  buttonWaits?: boolean;
}

/** The turn as perfect play plays it, which the engine's tests check. */
const STEPS = {
  firstRoll: {
    explanation:
      "Let's play one turn. You have up to three rolls, then you fill one box of your card with " +
      'the dice.',
    task: 'Press Roll to throw the dice.',
  },
  holdTwo: {
    explanation:
      'Two sixes! The big number in each box is what the dice would score there now. The bar is ' +
      'the chance of getting the box this turn.',
    task: 'Tap the two sixes to hold them.',
    buttonWaits: true,
  },
  secondRoll: {
    explanation:
      'You keep the dice you hold, and roll the others. Look at the Sixes box: the chance of ' +
      'three sixes or more went up from 17% to 67%.',
    task: 'Roll the other three dice.',
  },
  holdThree: {
    explanation:
      'Another six! You could score the three sixes now, for 18 points. But you have one roll ' +
      'left, and it can only make them better.',
    task: 'Tap the new six to hold it too.',
    buttonWaits: true,
  },
  lastRoll: {
    explanation:
      'The other two dice may become sixes too. Four sixes would give 24 points, and five are a ' +
      'Yacht, for 50.',
    task: 'Roll the other two dice.',
  },
  pick: {
    explanation:
      'Four sixes, and no rolls left: now you fill a box. Four of a kind would give 28 points ' +
      'and Sixes only 24, but Sixes also count for the Bonus.',
    task: 'Tap the Sixes box.',
    buttonWaits: true,
  },
  score: {
    explanation:
      'The Bonus is 35 extra points, if the boxes above it add up to 63 or more. Three of each ' +
      'number are enough, so a fourth six puts you 6 points ahead.',
    task: 'Press Score to fill the box.',
  },
  end: {
    explanation:
      'The Sixes box is now full for the rest of the game, and your turn is over. After 13 turns ' +
      'like this one, the points of all the boxes are your final score.',
  },
} satisfies Record<string, Step>;

/** A game to play the example in, on a table that shows the odds, as it explains them. */
export function newExample(values: Values): Play {
  const game = Game.withFaces([newPlayer('You')], FACES);
  return new Play(game, values, { hints: 'off', odds: true });
}

/** The step an example is at, by what's on its table. */
export function stepOf(example: Play): Step {
  const { dice, held, rollsLeft } = example;
  if (!dice) return example.totals[0].total === 0 ? STEPS.firstRoll : STEPS.end;

  const onlySixesHeld = dice.every((face, die) => held[die] === (face === 6));
  if (rollsLeft === 2) return onlySixesHeld ? STEPS.secondRoll : STEPS.holdTwo;
  if (rollsLeft === 1) return onlySixesHeld ? STEPS.lastRoll : STEPS.holdThree;

  const box = example.selected ?? example.scored?.category;
  return box === 'sixes' ? STEPS.score : STEPS.pick;
}
