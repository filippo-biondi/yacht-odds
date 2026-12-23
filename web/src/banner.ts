// The banner of a lucky or unlucky roll, in words.

import type { Chance, Luck } from './engine';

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
export function bannerFor({ points, asGood, asBad }: Luck): Banner | null {
  if (points >= LUCKY && isRare(asGood)) {
    const detail = `+${points.toFixed(1)} points · ${odds(asGood)} as good`;
    return { lucky: true, title: 'Lucky roll!', detail };
  }
  if (points <= -UNLUCKY && isRare(asBad)) {
    const detail = `−${(-points).toFixed(1)} points · ${odds(asBad)} as bad`;
    return { lucky: false, title: 'Unlucky roll', detail };
  }
  return null;
}

function isRare({ ways, outOf }: Chance): boolean {
  return ways / outOf <= RARE;
}

/** A chance as people say it: "1 in 32", or "5 in 6" when it's a simple one, else in percent. */
function odds({ ways, outOf }: Chance): string {
  const common = greatestDivisor(ways, outOf);
  if (outOf / common <= 36) return `${ways / common} in ${outOf / common}`;
  if (ways / outOf <= 0.1) return `1 in ${Math.round(outOf / ways)}`;
  return `${Math.round((ways / outOf) * 100)}%`;
}

function greatestDivisor(one: number, other: number): number {
  return other === 0 ? one : greatestDivisor(other, one % other);
}
