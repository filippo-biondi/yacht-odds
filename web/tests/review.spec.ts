// A game gone over once it's played.

import { expect, test } from '@playwright/test';
import type { RollReview, TurnReview } from '../src/engine';
import { splitScore } from '../src/review';
import { mainButton, playBots, playTurn, rigDice, scoreIn, startGame } from './app';

test('a score splits into parts that add up as they show', () => {
  const roll = (givenAway: number): RollReview => ({
    dice: [6, 1, 6, 6, 2],
    luck: { points: 0, chance: 1 },
    made: { decision: { score: { category: 'chance' } }, expected: 200 - givenAway },
    best: { decision: { score: { category: 'sixes' } }, expected: 200 },
  });
  const turn = (givenAway: number): TurnReview => ({
    rolls: [roll(givenAway)],
    luck: { points: 0, chance: 1 },
  });
  const { average, luck, givenAway } = splitScore(200, 254.5877, [turn(1.24), turn(2.04)]);
  expect(average).toBe(254.6);
  expect(givenAway).toBe(3.3);
  expect(average + luck - givenAway).toBeCloseTo(200);
});

for (const [screen, viewport] of Object.entries({
  'small phone': { width: 375, height: 667 },
  desktop: { width: 1280, height: 800 },
})) {
  test.describe(screen, () => {
    test.use({ viewport });

    test('a game over is gone over, player by player', async ({ page }) => {
      const rounds = page.locator('li.panel');
      await startGame(page, 2);
      // Holding a 1 rather than four sixes
      await rigDice(page, 6, 6, 6, 6, 1);
      await mainButton(page).click();
      await page.locator('.die').last().click();
      await rigDice(page, 1, 2, 3, 4);
      await mainButton(page).click();
      await scoreIn(page, page.getByRole('button', { name: /^Chance/ }));
      await playBots(page);
      for (let round = 1; round < 13; round++) {
        await playTurn(page);
        await playBots(page);
      }

      await page.getByRole('button', { name: 'Review' }).click();
      await expect(rounds).toHaveCount(13);
      await expect(rounds.first()).toContainText('Chance · 11');
      await expect(rounds.first()).toContainText(/Luck [+−]\d+\.\d points/);
      await expect(rounds.first()).toContainText(/Better: hold 6 6 6 6 · −\d/);
      await expect(rounds.first().locator('.roll')).toHaveCount(2);
      await expect(rounds.first().locator('.held')).toHaveCount(1);
      const size = await page.evaluate(() => {
        const { scrollWidth, scrollHeight } = document.documentElement;
        return [scrollWidth, scrollHeight];
      });
      expect(size).toEqual([viewport.width, viewport.height]);

      await page.getByRole('button', { name: "Show Bot's card" }).click();
      await expect(rounds).toHaveCount(13);
      await expect(rounds.first()).not.toContainText('Chance · 11');

      await page.getByRole('button', { name: 'Back to the game' }).click();
      await expect(page.locator('.headline')).toBeVisible();
    });
  });
}
