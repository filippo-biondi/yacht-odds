// Perfect play's advice in words.

import { SHORT_NAMES } from './boxes';
import type {
  Advice,
  Category,
  Decision,
  Dice,
  Held,
  Luck,
  RollReview,
  ValuedDecision,
} from './engine';

/** A decision made with some dice, or about to be, and the best one with them: as the review has for
 * each roll. */
export type Choice = Pick<RollReview, 'dice' | 'made' | 'best'>;

/** The points of final score expected that a choice gives away. */
export function givenAway({ made, best }: Choice): number {
  return best.expected - made.expected;
}

/** Whether a choice is as good as the best: what it gives away would read as zero. */
export function isBest(choice: Choice): boolean {
  return givenAway(choice) < 0.05;
}

/** The faces of the dice held, in order, as "4 4 6": empty for none. */
function facesHeld(held: Held, dice: Dice): string {
  const faces = dice.filter((_, place) => held[place]);
  return faces.sort().join(' ');
}

/** A decision in a few words: "hold 4 4 4", "roll them all", or the box to score. */
function nameDecision(decision: Decision, dice: Dice): string {
  if ('score' in decision) return SHORT_NAMES[decision.score.category];
  const faces = facesHeld(decision.roll.held, dice);
  return faces ? `hold ${faces}` : 'roll them all';
}

/** What a choice was, once made: "Held 4 4 4", "Rolled them all" or "Scored Sixes". */
export function nameMade({ dice, made: { decision } }: Choice): string {
  if ('score' in decision) return `Scored ${SHORT_NAMES[decision.score.category]}`;
  const faces = facesHeld(decision.roll.held, dice);
  return faces ? `Held ${faces}` : 'Rolled them all';
}

/** What to tell a player of the best decision with some dice. */
export function advise(best: ValuedDecision, dice: Dice): string {
  return `Best: ${nameDecision(best.decision, dice)}`;
}

/** What to tell a player before they make a choice. */
export function hintFor(choice: Choice): string {
  const { dice, made, best } = choice;
  if (!isBest(choice)) return `${advise(best, dice)} · yours −${givenAway(choice).toFixed(1)}`;
  if ('score' in made.decision) return 'The best box';
  if (made.decision.roll.held.includes(true)) return 'You hold the best dice';
  return advise(best, dice);
}

/** What to tell a player of the choice they made. */
export function feedbackOn(choice: Choice): string {
  const { dice, made, best } = choice;
  if (!isBest(choice)) {
    return `Better: ${nameDecision(best.decision, dice)} · −${givenAway(choice).toFixed(1)}`;
  }
  return 'score' in made.decision ? 'That was the best box' : 'That was the best hold';
}

/** Points gained or lost, as "+3.2" or "−0.5". */
export function signed(points: number): string {
  const size = Math.abs(points).toFixed(1);
  if (size === '0.0') return size;
  return points < 0 ? `−${size}` : `+${size}`;
}

/** Luck in words, as "+36.5 points · 17% chance": its chance with two digits, however rare, as 0.077%
 * for a Yacht on the first roll. A turn away from perfect play may have luck no perfect turn has, so
 * no chance to tell. */
export function luckInWords({ points, chance }: Luck): string {
  if (chance === 0) return `${signed(points)} points`;
  const percent = chance.toLocaleString('en', { style: 'percent', maximumSignificantDigits: 2 });
  return `${signed(points)} points · ${percent} chance`;
}

/** The least chance, in percent, of ending the turn in a box that makes it one to aim for. */
const LEAST_AIM = 10;

/** The chance, in percent, that perfect play ends the turn in a box, for the boxes to aim for. */
export function aimFor(category: Category, aims: Advice['aims']): number | undefined {
  const chance = (aims[category] ?? 0) * 100;
  return chance >= LEAST_AIM ? chance : undefined;
}
