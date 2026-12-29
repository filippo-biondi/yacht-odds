// The banner of a lucky or unlucky roll, in words.

import { luckInWords } from './advice';
import type { Luck } from './engine';

// A roll has a banner when it both matters and is rare: about once a game when lucky, and every other
// game when not. By the points alone, missing a Yacht five times in six would be bad luck.

/** The points of final score expected that a lucky roll gains at least, and an unlucky one loses. */
const LUCKY = 20;
const UNLUCKY = 6;
/** The most a roll as good, or as bad, may be likely: 1 in 5, so that a Yacht from four alike, 1 in
 * 6, is still lucky. */
const RARE = 0.2;

/** What the banner of a roll says. */
export interface Banner {
  lucky: boolean;
  title: string;
  detail: string;
}

/** The banner of a roll by its luck: none for most. */
export function bannerFor(luck: Luck): Banner | null {
  if (luck.chance > RARE) return null;
  const detail = luckInWords(luck);
  if (luck.points >= LUCKY) return { lucky: true, title: 'Lucky roll!', detail };
  if (luck.points <= -UNLUCKY) return { lucky: false, title: 'Unlucky roll', detail };
  return null;
}
