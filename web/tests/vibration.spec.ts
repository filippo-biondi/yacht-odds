// The phone's vibration, at a person's moves alone.

import { expect, test, type Page } from '@playwright/test';
import { mainButton, playBots, rigDice, startGame } from './app';

test.use({ hasTouch: true, isMobile: true });

test.beforeEach(({ page }) =>
  page.addInitScript(() => {
    const felt: VibratePattern[] = [];
    navigator.vibrate = (pattern) => felt.push(pattern as VibratePattern) > 0;
    Object.assign(window, { felt });
  }),
);

/** The vibrations since the last time it was asked. */
function felt(page: Page): Promise<VibratePattern[]> {
  return page.evaluate(() => (window as unknown as { felt: VibratePattern[] }).felt.splice(0));
}

test("the phone vibrates at a person's moves, not a bot's", async ({ page }) => {
  await startGame(page, 2);
  await rigDice(page, 6, 6, 6, 1, 2);
  await mainButton(page).click();
  expect(await felt(page)).toEqual([30]);
  await page.locator('button.die').first().click();
  expect(await felt(page)).toEqual([15]);
  await rigDice(page, 6);
  await mainButton(page).click();
  expect(await felt(page)).toEqual([30, [40, 60, 40, 60, 90]]);
  await page.getByRole('button', { name: /^Sixes/ }).click();
  await mainButton(page).click();
  expect(await felt(page)).toEqual([15, 40]);
  await playBots(page);
  expect(await felt(page)).toEqual([]);
});

test('the vibration can be turned off', async ({ page }) => {
  const vibration = page.getByRole('button', { name: 'Vibration' });
  await startGame(page, 1);
  await page.goBack();
  await vibration.click();
  await expect(vibration).toHaveAttribute('aria-pressed', 'false');
  await page.getByRole('button', { name: 'Start' }).click();
  await mainButton(page).click();
  await expect(page.locator('button.die')).toHaveCount(5);
  expect(await felt(page)).toEqual([]);
});
