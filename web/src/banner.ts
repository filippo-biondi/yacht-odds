// The banner of a lucky or unlucky roll, in words.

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
export function bannerFor({ points, chance }: Luck): Banner | null {
  if (chance > RARE) return null;
  // Two digits, however rare: 17%, 3.1%, or 0.077% for a Yacht on the first roll
  const percent = `${(chance * 100).toPrecision(2)}%`;
  if (points >= LUCKY) {
    const detail = `+${points.toFixed(1)} points · ${percent} chance`;
    return { lucky: true, title: 'Lucky roll!', detail };
  }
  if (points <= -UNLUCKY) {
    const detail = `−${(-points).toFixed(1)} points · ${percent} chance`;
    return { lucky: false, title: 'Unlucky roll', detail };
  }
  return null;
}
