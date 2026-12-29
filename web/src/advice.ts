// Perfect play's advice in words.

import { SHORT_NAMES } from './boxes';
import type { Advice, Category, Chance, Decision, Dice } from './engine';

/** What a player is about to do with the dice, or did, against the best. */
export interface Choice {
  /** Scoring them in a box, or rolling them, holding some or none: or nothing yet, when only
   * scoring is left and no box is selected. */
  kind: 'score' | 'hold' | 'rollAll' | 'nothing';
  /** The best decision, in words. */
  best: string;
  /** The points of final score expected that the choice gives away. */
  cost: number;
}

/** Whether a choice is as good as the best: its cost would read as zero. */
export function isBest({ cost }: Choice): boolean {
  return cost < 0.05;
}

/** A decision in a few words: "hold 4 4 4", "roll them all", or the box to score. */
export function nameDecision(decision: Decision, dice: Dice): string {
  if ('score' in decision) return SHORT_NAMES[decision.score.category];
  const faces = dice.filter((_, place) => decision.roll.held[place]).sort();
  return faces.length > 0 ? `hold ${faces.join(' ')}` : 'roll them all';
}

/** What to tell a player before they make a choice. */
export function hintFor(choice: Choice): string {
  if (!isBest(choice)) return `Best: ${choice.best} · yours −${choice.cost.toFixed(1)}`;
  if (choice.kind === 'score') return 'The best box';
  if (choice.kind === 'hold') return 'You hold the best dice';
  return `Best: ${choice.best}`;
}

/** What to tell a player of the choice they made. */
export function feedbackOn(choice: Choice): string {
  if (!isBest(choice)) return `Better: ${choice.best} · −${choice.cost.toFixed(1)}`;
  return choice.kind === 'score' ? 'That was the best box' : 'That was the best hold';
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
