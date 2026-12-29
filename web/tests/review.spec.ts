// A game gone over once it's played.

import { expect, test } from '@playwright/test';
import type { RollReview, TurnReview } from '../src/engine';
import { keyMoments, splitScore } from '../src/review';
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

test('the key moments are the costliest choices and the rolls of most luck', () => {
  const roll = (givenAway: number, points: number): RollReview => ({
    dice: [6, 1, 6, 6, 2],
    luck: { points, chance: 0.5 },
    made: {
      decision: { roll: { held: [false, true, false, false, false] } },
      expected: 200 - givenAway,
    },
    best: { decision: { score: { category: 'sixes' } }, expected: 200 },
  });
  const rounds = [[roll(2, 1), roll(0, -7)], [roll(1, 3)], [roll(5, 9), roll(3, 2)]].map(
    (rolls) => ({ rolls, luck: { points: 0, chance: 1 } }),
  );
  expect(keyMoments(rounds)).toEqual([
    { round: 2, title: 'Held 1', detail: 'Better: Sixes · −5.0', good: false },
    { round: 2, title: 'Held 1', detail: 'Better: Sixes · −3.0', good: false },
    { round: 0, title: 'Held 1', detail: 'Better: Sixes · −2.0', good: false },
    { round: 2, title: 'Luckiest roll', detail: '+9.0 points · 50% chance', good: true },
    { round: 0, title: 'Unluckiest roll', detail: '−7.0 points · 50% chance', good: false },
  ]);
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

      // A key moment leads to its round
      const moment = page.getByRole('button', { name: /Unluckiest roll/ });
      const number = Number(/Round (\d+)/.exec(await moment.innerText())![1]);
      await moment.click();
      await expect(rounds.nth(number - 1).locator('h2')).toBeInViewport();
      await expect(rounds.nth(number - 1)).toBeFocused();

      await page.getByRole('button', { name: "Show Bot's card" }).click();
      await expect(rounds).toHaveCount(13);
      await expect(rounds.first()).not.toContainText('Chance · 11');

      await page.getByRole('button', { name: 'Back to the game' }).click();
      await expect(page.locator('.headline')).toBeVisible();
    });
  });
}
