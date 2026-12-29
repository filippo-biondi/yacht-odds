// The rules of the game, told with dice.

import { BOX_NAMES } from './boxes';
import type { Category, Dice } from './engine';

/** Some dice and what they show, those that matter for it by their place. */
export interface Example {
  name: string;
  text: string;
  dice: Dice;
  matter: number[];
}

/** A turn, step by step. */
export const TURN: Example[] = [
  {
    name: '1. Roll the dice',
    text: 'Then tap the dice you want to keep, to hold them. Here, the two sixes.',
    dice: [6, 2, 6, 3, 1],
    matter: [0, 2],
  },
  {
    name: '2. Roll again',
    text: "Only the dice you don't hold are rolled. You can roll again twice, and change which dice you hold before each roll.",
    dice: [6, 5, 6, 6, 2],
    matter: [0, 2, 3],
  },
  {
    name: '3. Fill a box',
    text:
      'Tap an empty box, then Score. Here, the four sixes are worth 24 points in the Sixes box. ' +
      'You must fill a box every turn: if your dice fit none, one gets 0 points.',
    dice: [6, 4, 6, 6, 6],
    matter: [0, 2, 3, 4],
  },
];

/** A box, with the points of its dice. */
export interface BoxExample extends Example {
  points: number;
}

/** A box from Ones to Sixes, with three dice of its number first. */
function upper(category: Category, dice: Dice): BoxExample {
  const name = BOX_NAMES[category];
  return {
    name,
    text: `Add up the ${name.toLowerCase()}.`,
    dice,
    matter: [0, 1, 2],
    points: 3 * dice[0],
  };
}

/** The boxes on the left of the card: together 63, what the bonus asks for. */
export const UPPER_BOXES: BoxExample[] = [
  upper('ones', [1, 1, 1, 4, 6]),
  upper('twos', [2, 2, 2, 5, 3]),
  upper('threes', [3, 3, 3, 1, 6]),
  upper('fours', [4, 4, 4, 2, 5]),
  upper('fives', [5, 5, 5, 1, 3]),
  upper('sixes', [6, 6, 6, 2, 4]),
];

/** The boxes on its right. */
export const LOWER_BOXES: BoxExample[] = [
  {
    name: BOX_NAMES.threeOfAKind,
    text: 'Three or more the same. Add up all five dice.',
    dice: [4, 4, 4, 6, 2],
    matter: [0, 1, 2],
    points: 20,
  },
  {
    name: BOX_NAMES.fourOfAKind,
    text: 'Four or more the same. Add up all five dice.',
    dice: [5, 5, 5, 5, 2],
    matter: [0, 1, 2, 3],
    points: 22,
  },
  {
    name: BOX_NAMES.fullHouse,
    text: 'Three of one number, two of another. Always 25.',
    dice: [3, 3, 3, 6, 6],
    matter: [0, 1, 2, 3, 4],
    points: 25,
  },
  {
    name: BOX_NAMES.smallStraight,
    text: 'Four numbers in a row. Always 30.',
    dice: [1, 2, 3, 4, 6],
    matter: [0, 1, 2, 3],
    points: 30,
  },
  {
    name: BOX_NAMES.largeStraight,
    text: 'Five numbers in a row. Always 40.',
    dice: [2, 3, 4, 5, 6],
    matter: [0, 1, 2, 3, 4],
    points: 40,
  },
  {
    name: BOX_NAMES.yacht,
    text: 'All five the same. Always 50.',
    dice: [5, 5, 5, 5, 5],
    matter: [0, 1, 2, 3, 4],
    points: 50,
  },
  {
    name: BOX_NAMES.chance,
    text: 'Any dice. Add up all five dice.',
    dice: [6, 5, 3, 3, 2],
    matter: [0, 1, 2, 3, 4],
    points: 19,
  },
];
