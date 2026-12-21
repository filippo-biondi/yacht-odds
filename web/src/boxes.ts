// The boxes of the score card as the app names them, in the card's order: the upper section first.
// A Record, so TypeScript checks every box has its name.

import type { Category } from './engine';

export const BOX_NAMES: Record<Category, string> = {
  ones: 'Ones',
  twos: 'Twos',
  threes: 'Threes',
  fours: 'Fours',
  fives: 'Fives',
  sixes: 'Sixes',
  threeOfAKind: 'Three of a kind',
  fourOfAKind: 'Four of a kind',
  fullHouse: 'Full house',
  smallStraight: 'Small straight',
  largeStraight: 'Large straight',
  yacht: 'Yacht',
  chance: 'Chance',
};

const ALL = Object.keys(BOX_NAMES) as Category[];

/** The upper boxes, each counting a face. */
export const UPPER = ALL.slice(0, 6);

/** The lower boxes, each scoring a pattern. */
export const LOWER = ALL.slice(6);

/** The names again, short enough for a narrow box. */
export const SHORT_NAMES: Record<Category, string> = {
  ...BOX_NAMES,
  threeOfAKind: '3 of a kind',
  fourOfAKind: '4 of a kind',
  smallStraight: 'Sm straight',
  largeStraight: 'Lg straight',
};
