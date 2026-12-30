// The last game, saved in the browser: gone on with from the start screen.

import { expect, test } from '@playwright/test';
import { mainButton, playBots, playTurn, rigDice, startGame } from './app';

test('a game goes on after a reload where it was', async ({ page }) => {
  const dice = page.locator('button.die');
  const totals = page.locator('.plaque .total');
  await startGame(page, 2);
  await playTurn(page);
  await playBots(page);
  await rigDice(page, 6, 2, 5, 1, 3);
  await mainButton(page).click();
  const before = await totals.allInnerTexts();

  await page.reload();
  await expect(dice.first()).toHaveAccessibleName('6');
  await expect(dice.last()).toHaveAccessibleName('3');
  await expect(page.getByLabel('2 rolls left')).toBeVisible();
  expect(await totals.allInnerTexts()).toEqual(before);
});

test('a bot goes on with its turn after a reload', async ({ page }) => {
  const hint = page.locator('.hint');
  await startGame(page, 2);
  await playTurn(page);
  await expect(hint).toHaveText('Medium bot is playing…');

  await page.reload();
  await expect(hint).toHaveText('Medium bot is playing…');
  await playBots(page);
  await expect(hint).toHaveText('Roll to start your turn');
});

test('a game over is kept, but not offered', async ({ page }) => {
  await startGame(page, 1);
  for (let round = 0; round < 13; round++) await playTurn(page);
  await expect(page.locator('.headline')).toBeVisible();

  await page.reload();
  await expect(page.locator('.headline')).toBeVisible();
  await page.getByRole('button', { name: 'New game' }).click();
  await expect(page.getByRole('button', { name: 'Start' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Continue' })).toHaveCount(0);
});

test('a new game takes the place of the last at its first roll', async ({ page }) => {
  const players = page.locator('.panel ul li');
  await startGame(page, 2);
  await mainButton(page).click();
  await page.goBack();
  await expect(players).toHaveCount(2);

  const startAlone = async () => {
    await page.getByRole('button', { name: 'Remove Medium bot' }).click();
    await page.getByRole('button', { name: 'Start' }).click();
  };
  await startAlone();
  await page.goBack();
  await expect(players).toHaveCount(2);

  await startAlone();
  await mainButton(page).click();
  await page.goBack();
  await expect(players).toHaveCount(1);
});

test("a saved game that can't be read isn't offered", async ({ page }) => {
  await startGame(page, 1);
  await mainButton(page).click();
  await page.goBack();
  await expect(page.getByRole('button', { name: 'Continue' })).toBeVisible();

  await page.evaluate(() => localStorage.setItem('game', '{"players":[]}'));
  await page.reload();
  await expect(page.getByRole('button', { name: 'Start' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Continue' })).toHaveCount(0);
});
