// The profiles of who plays, for those who want one.

import { expect, test } from '@playwright/test';
import { startGame } from './app';

test('a game starts with any names, or none', async ({ page }) => {
  const name = page.getByLabel('Name', { exact: true });
  const add = page.getByRole('button', { name: '+ Add a player' });
  const bot = page.getByRole('button', { name: 'Bot', exact: true });
  await startGame(page, 1);
  await expect(page.locator('.plaque .name')).toHaveText('Player 1');

  await page.goBack();
  await name.first().fill('Ann');
  await add.click();
  await bot.last().click();
  await add.click();
  await bot.last().click();
  await name.last().fill('Hal');
  await page.getByLabel('Level').last().selectOption('Optimal bot');
  await add.click();
  await page.getByRole('button', { name: 'Start' }).click();
  await page.setViewportSize({ width: 1280, height: 800 });
  const names = ['Ann', 'Medium bot', 'Medium bot 2', 'Hal', 'Player 5'];
  await expect(page.locator('.plaque .name')).toHaveText(names);
  await expect(page.locator('.plaque .note').nth(3)).toHaveText('optimal bot');

  // Without a profile, Ann isn't remembered
  await page.goBack();
  await expect(name.first()).toHaveValue('');
  await expect(page.locator('datalist option')).toHaveCount(0);
});

test('a profile is saved on request, and filled in the next time', async ({ page }) => {
  const name = page.getByLabel('Name', { exact: true });
  const start = page.getByRole('button', { name: 'Start' });
  const save = page.getByRole('button', { name: /^Save a profile/ });
  await startGame(page, 1);
  await page.goBack();
  await expect(save).toHaveCount(0);
  for (const person of ['Ann', 'Bob']) {
    await name.first().fill(person);
    await save.click();
    await expect(save).toHaveCount(0);
  }
  await expect(page.locator('datalist option')).toHaveCount(2);

  // Bob played first last, then a guest did
  for (const person of ['bob', 'Guest']) {
    await name.first().fill(person);
    await start.click();
    await page.goBack();
    await expect(name.first()).toHaveValue('Bob');
  }
  await page.reload();
  await expect(name.first()).toHaveValue('Bob');
});
