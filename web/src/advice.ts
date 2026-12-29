// Perfect play's advice in words.

import { SHORT_NAMES } from './boxes';
import type {
  Advice,
  Category,
  Chance,
  Decision,
  Dice,
  RollReview,
  ValuedDecision,
} from './engine';

/** A decision made with some dice, or about to be, and the best one with them: as the review has for
 * each roll. */
export type Choice = Pick<RollReview, 'dice' | 'made' | 'best'>;

/** The points of final score expected that a choice gives away. */
function givenAway({ made, best }: Choice): number {
  return best.expected - made.expected;
}

/** Whether a choice is as good as the best: what it gives away would read as zero. */
export function isBest(choice: Choice): boolean {
  return givenAway(choice) < 0.05;
}

/** A decision in a few words: "hold 4 4 4", "roll them all", or the box to score. */
function nameDecision(decision: Decision, dice: Dice): string {
  if ('score' in decision) return SHORT_NAMES[decision.score.category];
  const faces = dice.filter((_, place) => decision.roll.held[place]).sort();
  return faces.length > 0 ? `hold ${faces.join(' ')}` : 'roll them all';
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

/** A chance as a percentage, from 0 to 100. */
export function percentage({ ways, outOf }: Chance): number {
  return (ways / outOf) * 100;
}

/** The least chance, in percent, of ending the turn in a box that makes it one to aim for. */
const LEAST_AIM = 10;

/** The chance, in percent, that perfect play ends the turn in a box, for the boxes to aim for. */
export function aimFor(category: Category, aims: Advice['aims']): number | undefined {
  const aim = aims[category];
  const chance = aim ? percentage(aim) : 0;
  return chance >= LEAST_AIM ? chance : undefined;
}
