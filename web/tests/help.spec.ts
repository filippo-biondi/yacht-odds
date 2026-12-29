// The help: the rules, with examples, and what the odds and the hints show.

import { expect, test } from '@playwright/test';
import { LOWER_BOXES, UPPER_BOXES } from '../src/rules';
import { mainButton, openExample, rigDice, scoreIn, startGame } from './app';

test('the help opens over the game, and closes', async ({ page }) => {
  const help = page.getByRole('region', { name: 'Help' });
  await startGame(page, 1);
  await expect(help).toBeHidden();
  await page.getByRole('button', { name: 'Help' }).click();
  await expect(help).toBeVisible();
  await help.getByRole('button', { name: 'Close' }).click();
  await expect(help).toBeHidden();
});

test("the boxes' examples score as in the game", async ({ page }) => {
  await startGame(page, 1);
  const examples = [...UPPER_BOXES, ...LOWER_BOXES];
  const box = (name: string) =>
    page.locator('.cell').filter({ has: page.getByText(name, { exact: true }) });
  for (const [number, { name, dice, points }] of examples.entries()) {
    // Three to a turn, scored in the box of the first, already checked
    if (number > 0 && number % 3 === 0) await scoreIn(page, box(examples[number - 3].name));
    await rigDice(page, ...dice);
    await mainButton(page).click();
    await expect(box(name).locator('.score.shown')).toHaveText(String(points));
  }
});

test('an example turn is played as it says, then gives the game back', async ({ page }) => {
  const task = page.locator('.task');
  const button = mainButton(page);
  const die = (place: number) => page.locator('button.die').nth(place);
  const sixes = page.getByRole('button', { name: /^Sixes/ });
  await startGame(page, 1);
  await rigDice(page, 3);
  await button.click();
  await openExample(page);

  await expect(task).toHaveText(/Press Roll/);
  await button.click();
  await expect(task).toHaveText(/Tap the two sixes/);
  await expect(sixes).toContainText('17%');

  // Any die may be held, but it rolls with the two sixes alone
  await die(0).click();
  await expect(button).toBeDisabled();
  await die(2).click();
  await expect(task).toHaveText(/Roll the other three/);
  await expect(button).toBeEnabled();
  await die(1).click();
  await expect(task).toHaveText(/Tap the two sixes/);
  await expect(button).toBeDisabled();
  await die(1).click();
  await expect(sixes).toContainText('67%');
  await button.click();

  await expect(button).toBeDisabled();
  await die(3).click();
  await button.click();

  // It scores in Sixes alone
  await page.getByRole('button', { name: /^Four of a kind 28/ }).click();
  await expect(button).toBeDisabled();
  await sixes.click();
  await expect(task).toHaveText(/Press Score/);
  await button.click();
  await page.clock.runFor(1000);
  await expect(sixes).toHaveClass(/scored/);
  await expect(sixes).toContainText('24');

  await page.getByRole('button', { name: 'Done' }).click();
  await expect(task).toHaveCount(0);
  // The five threes on the table before it
  const yacht = page.locator('.cell').filter({ hasText: 'Yacht' });
  await expect(yacht.locator('.score.shown')).toHaveText('50');
});

for (const [screen, viewport] of Object.entries({
  'narrow phone': { width: 360, height: 640 },
  'phone on its side': { width: 667, height: 375 },
  tablet: { width: 768, height: 1024 },
  desktop: { width: 1280, height: 800 },
})) {
  test.describe(screen, () => {
    test.use({ viewport });

    test('fits the help', async ({ page }) => {
      await startGame(page, 1);
      await page.getByRole('button', { name: 'Help' }).click();
      const help = page.locator('#help');
      const scroll = help.locator('.scroll');
      for (const tab of ['Rules', 'Boxes', 'Odds', 'Hints']) {
        await help.getByRole('button', { name: tab }).click();
        const tooWide = await scroll.evaluate((all) => all.scrollWidth - all.clientWidth);
        expect(tooWide, tab).toBe(0);
        // Every row of cards is full, with no gap after the last
        const left = await scroll.locator('ul').evaluateAll((lists) =>
          lists.map((list) => {
            const columns = getComputedStyle(list).gridTemplateColumns.split(' ').length;
            return list.children.length % columns;
          }),
        );
        expect(new Set(left), tab).toEqual(new Set([0]));
      }
      await expect(page.getByRole('button', { name: 'Close' })).toBeInViewport({ ratio: 1 });
    });
  });
}
