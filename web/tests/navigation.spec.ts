// The screens, in the address: opened, left with the browser's Back, and kept by a reload.

import { expect, test } from '@playwright/test';
import { mainButton, openExample, playTurn, rigDice, startGame } from './app';

test('Back leaves a game for the start, which goes on with it', async ({ page }) => {
  const sixes = page.getByRole('button', { name: '6', exact: true });
  await startGame(page, 1);
  await expect(page).toHaveURL(/#game$/);
  await rigDice(page, 6);
  await mainButton(page).click();

  await page.goBack();
  await expect(page).not.toHaveURL(/#/);
  await page.getByRole('button', { name: 'Continue' }).click();
  await expect(sixes).toHaveCount(5);

  await page.goBack();
  await expect(page.getByRole('button', { name: 'Start' })).toBeVisible();
  await page.goForward();
  await expect(sixes).toHaveCount(5);
});

test('Back leaves the example, then the help, for the game', async ({ page }) => {
  const title = page.getByRole('heading', { level: 1 });
  await startGame(page, 1);
  await openExample(page);
  await expect(title).toHaveText('Example turn');
  await page.goBack();
  await expect(title).toHaveText('How to play');
  await page.goBack();
  await expect(title).toHaveText('Yacht Odds');
  await expect(page.locator('.card')).toBeVisible();
});

test('Back leaves the review for the game', async ({ page }) => {
  await startGame(page, 1);
  for (let round = 0; round < 13; round++) await playTurn(page);
  await page.getByRole('button', { name: 'Review' }).click();
  await expect(page).toHaveURL(/#review$/);
  await page.goBack();
  await expect(page.locator('.headline')).toBeVisible();

  await page.goForward();
  await page.reload();
  await expect(page.locator('li.panel')).toHaveCount(13);
  await page.goBack();
  await expect(page.locator('.headline')).toBeVisible();
});

test('a screen opened by its address leaves for the start', async ({ page }) => {
  await startGame(page, 1);
  await page.goto('about:blank');
  await page.goto('/#help');
  await expect(page.getByRole('region', { name: 'Help' })).toBeVisible();
  await page.getByRole('button', { name: 'Back' }).click();
  await expect(page.getByRole('button', { name: 'Start' })).toBeVisible();

  // With no game begun, there's none to show
  await page.goto('/#game');
  await expect(page.getByRole('button', { name: 'Start' })).toBeVisible();
  await expect(page).not.toHaveURL(/#/);
});
