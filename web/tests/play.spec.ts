// A game played in the app: what each move shows.

import { expect, test } from '@playwright/test';
import {
  chooseHints,
  mainButton,
  openBoxes,
  playBots,
  playTurn,
  rigDice,
  scoreIn,
  startGame,
} from './app';

test('a game is played to its end', async ({ page }) => {
  const errors: Error[] = [];
  page.on('pageerror', (error) => errors.push(error));

  await startGame(page, 2);
  for (let round = 0; round < 13; round++) {
    await playTurn(page);
    await playBots(page);
  }
  await expect(page.locator('.headline')).toHaveText(/(wins|tie)!$/);

  await page.getByRole('button', { name: 'New game' }).click();
  await expect(page.getByRole('button', { name: 'Start' })).toBeVisible();
  expect(errors).toEqual([]);
});

test('the dice held stay for the next roll', async ({ page }) => {
  await startGame(page, 1);
  await rigDice(page, 2);
  await mainButton(page).click();
  await page.locator('.die').first().click();
  await rigDice(page, 5);
  await mainButton(page).click();
  await expect(page.getByRole('button', { name: '2, held' })).toHaveCount(1);
  await expect(page.getByRole('button', { name: '5', exact: true })).toHaveCount(4);
});

test('a bot shows the dice it holds before it rolls the others', async ({ page }) => {
  const pause = () => page.clock.runFor(700);
  const held = page.getByRole('button', { name: '6, held' });
  await startGame(page, 2, 'Optimal bot');
  await playTurn(page);

  await rigDice(page, 6, 6, 6, 6, 1);
  await pause();
  await expect(page.getByRole('button', { name: '6', exact: true })).toHaveCount(4);
  await pause();
  await expect(held).toHaveCount(4);
  await expect(page.getByRole('button', { name: '1', exact: true })).toHaveCount(1);
  await pause();
  await expect(held).toHaveCount(4);
  await expect(page.getByRole('button', { name: '6', exact: true })).toHaveCount(1);
});

test('a box scored shows for a while before the next turn', async ({ page }) => {
  const hint = page.locator('.hint');
  const box = page.getByRole('button', { name: /^Sixes/ });
  const total = page.locator('.plaque .total');
  await startGame(page, 2);
  await rigDice(page, 6, 6, 6, 1, 2);
  await mainButton(page).click();
  await box.click();
  await mainButton(page).click();

  // Filled, on the card of who scored it, with nothing to do yet
  await expect(box).toHaveClass(/scored/);
  await expect(box).not.toHaveClass(/selected/);
  await expect(box).toContainText('18');
  await expect(total.first()).toHaveText('18');
  await expect(hint).toHaveText('Scored 18 in Sixes');
  await expect(page.locator('button.die')).toHaveCount(5);
  await expect(mainButton(page)).toBeDisabled();
  await expect(openBoxes(page)).toHaveCount(0);

  await page.clock.runFor(1000);
  await expect(hint).toHaveText('Bot is playing…');
  await expect(page.locator('.plaque').last()).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('button.die')).toHaveCount(0);
});

test("a bot's odds show as a person's, for the dice it holds", async ({ page }) => {
  const pause = () => page.clock.runFor(700);
  const odds = page.locator('.cell .figures');
  await startGame(page, 2, 'Optimal bot');
  await playTurn(page);
  // Every box but Chance, and the bonus
  await expect(odds).toHaveCount(13);
  await expect(page.locator('.cell .bar')).toHaveCount(13);

  await rigDice(page, 6, 6, 6, 6, 1);
  await pause();
  const holdingNone = await odds.allInnerTexts();
  await pause();
  expect(await odds.allInnerTexts()).not.toEqual(holdingNone);
});

test('a bot shows the box it picks before it scores it', async ({ page }) => {
  const selected = page.locator('.cell.selected');
  await startGame(page, 2);
  await playTurn(page);
  await rigDice(page, 6);
  while ((await selected.count()) === 0) {
    await page.clock.runFor(100);
  }
  await expect(page.locator('.cell.scored')).toHaveCount(0);
  await expect(mainButton(page)).toBeDisabled();
  await page.clock.runFor(700);
  await expect(selected).toHaveCount(0);
  await expect(page.locator('.cell.scored')).toHaveCount(1);
  await expect(page.locator('.hint')).toHaveText(/^Scored /);
});

test("looking at another player's card lets the box selected go", async ({ page }) => {
  await startGame(page, 2);
  await mainButton(page).click();
  await openBoxes(page).first().click();
  await expect(mainButton(page)).toHaveAccessibleName(/^Score/);

  await page.getByRole('button', { name: "Show Bot's card" }).click();
  await expect(page.locator('.cell.selected')).toHaveCount(0);
  await expect(mainButton(page)).toHaveAccessibleName(/^Roll/);
});

test('each Yacht after the first adds 100 beside its 50', async ({ page }) => {
  await startGame(page, 1);
  await rigDice(page, 6);
  const yacht = page.locator('.cell').filter({ hasText: /^\s*Yacht/ });

  await mainButton(page).click();
  await scoreIn(page, yacht);
  await expect(yacht).toHaveAccessibleName(/^Yacht 50$/);

  await playTurn(page);
  await expect(yacht).toHaveAccessibleName(/^Yacht \+100 50$/);
});

test.describe('with motion', () => {
  test.use({ contextOptions: { reducedMotion: 'no-preference' } });

  test('nothing but the dice and a dot changes while they roll', async ({ page }) => {
    // Everything the page says, but for the dice and their dots
    const words = () => page.locator('main, header').allInnerTexts();
    await startGame(page, 1);
    for (const faces of [
      [6, 6, 6, 6, 1],
      [1, 2, 3, 4, 5],
    ]) {
      await rigDice(page, ...faces);
      const before = await words();
      await mainButton(page).click();
      await expect(page.locator('.rolling')).toHaveCount(5);
      expect(await words()).toEqual(before);
      await page.clock.runFor(1000);
      expect(await words()).not.toEqual(before);
    }
  });

  test('feedback on a roll shows as soon as the dice are thrown', async ({ page }) => {
    await startGame(page, 1);
    await chooseHints(page, 'Feedback');
    await rigDice(page, 6, 6, 6, 6, 1);
    await mainButton(page).click();
    await page.clock.runFor(1000);
    await mainButton(page).click();
    await expect(page.locator('.rolling')).toHaveCount(5);
    await expect(page.locator('.hint')).toHaveText(/^Better: hold 6 6 6 6 /);
  });

  test('a dot goes out as soon as the dice are thrown', async ({ page }) => {
    const left = page.locator('.dot.left');
    await startGame(page, 1);
    await expect(left).toHaveCount(3);
    await mainButton(page).click();
    await expect(left).toHaveCount(2);
    await page.clock.runFor(1000);
    await expect(left).toHaveCount(2);
  });

  test('the boxes follow every roll', async ({ page }) => {
    const chance = page.getByRole('button', { name: /^Chance/ });
    await startGame(page, 1);
    for (const face of [1, 2, 3]) {
      await rigDice(page, face);
      await mainButton(page).click();
      await page.clock.runFor(1000);
      await expect(chance).toHaveAccessibleName(`Chance ${face * 5}`);
    }
  });

  test('the boxes keep the last points until the dice land', async ({ page }) => {
    const chance = page.getByRole('button', { name: /^Chance/ });
    await startGame(page, 1);

    await rigDice(page, 1);
    await mainButton(page).click();
    await expect(chance.locator('.score')).toHaveText('');
    await page.clock.runFor(1000);
    await expect(chance).toHaveAccessibleName(/^Chance 5$/);

    await rigDice(page, 6);
    await mainButton(page).click();
    await expect(chance).toHaveAccessibleName(/^Chance 5$/);
    await expect(chance).toBeDisabled();
    await page.clock.runFor(1000);
    await expect(chance).toHaveAccessibleName(/^Chance 30$/);
  });
});

test('the help marks the dice to hold and to drop', async ({ page }) => {
  const hint = page.locator('.hint');
  const sixes = page.getByRole('button', { name: /^6/ });
  const one = page.getByRole('button', { name: /^1/ });
  await startGame(page, 1);
  await rigDice(page, 6, 6, 6, 6, 1);
  await mainButton(page).click();
  await expect(sixes.getByText('hold')).toHaveCount(4);
  await expect(hint).toHaveText(/^Best: hold 6 6 6 6 · yours −\d+\.\d$/);

  await one.click();
  await expect(one.getByText('drop')).toBeVisible();
  await expect(hint).toHaveText(/^Best: hold 6 6 6 6 · yours −\d+\.\d$/);

  await one.click();
  for (let six = 0; six < 4; six++) {
    await sixes.nth(six).click();
  }
  await expect(page.locator('.dice .tag')).toHaveCount(0);
  await expect(hint).toHaveText('You hold the best dice');
});

test('the help marks the box to score, and says what another costs', async ({ page }) => {
  const hint = page.locator('.hint');
  const straight = page.getByRole('button', { name: /^Large straight/ });
  await startGame(page, 1);
  await rigDice(page, 1, 2, 3, 4, 5);
  await mainButton(page).click();
  await expect(straight.getByText('score')).toBeVisible();
  // Rolling them all again would cost too
  await expect(hint).toHaveText(/^Best: Lg straight · yours −\d+\.\d$/);

  // With values of zero only this turn counts: 15 points rather than 40
  await page.getByRole('button', { name: /^Chance/ }).click();
  await expect(hint).toHaveText('Best: Lg straight · yours −25.0');
  await straight.click();
  await expect(hint).toHaveText('The best box');
});

test('the hints stay off once turned off', async ({ page }) => {
  await startGame(page, 1);
  await mainButton(page).click();
  await expect(page.locator('.tag')).not.toHaveCount(0);
  await chooseHints(page, 'No hints');
  await expect(page.locator('.tag')).toHaveCount(0);
  await expect(page.getByText(/^Expect/)).toHaveCount(0);

  await page.reload();
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByRole('button', { name: 'Hints: No hints' })).toBeVisible();
});

test('feedback tells how good each choice was, once made', async ({ page }) => {
  const hint = page.locator('.hint');
  await startGame(page, 2);
  await chooseHints(page, 'Feedback');
  await expect(page.getByText(/^Expect/)).toHaveCount(0);
  await rigDice(page, 6, 6, 6, 6, 1);
  await mainButton(page).click();
  // Nothing gives the best move away before the choice
  await expect(page.locator('.tag')).toHaveCount(0);
  await expect(hint).toHaveText('Tap dice to hold them, or pick a box');

  await page.locator('.die').last().click();
  await rigDice(page, 1, 2, 3, 4);
  await mainButton(page).click();
  await expect(hint).toHaveText(/^Better: hold 6 6 6 6 · −\d+\.\d$/);

  // Of a box scored, until the next turn begins
  await page.getByRole('button', { name: /^Small straight/ }).click();
  await expect(hint).toHaveText('Score it, or tap another box');
  await mainButton(page).click();
  await expect(hint).toHaveText(/^(That was the best box|Better: )/);
  await page.clock.runFor(1000);
  await expect(hint).toHaveText('Bot is playing…');
});

test("each open box shows its odds with the dice held, until there's no roll left", async ({
  page,
}) => {
  const yacht = page.locator('.cell').filter({ hasText: /^\s*Yacht/ });
  await startGame(page, 1);
  await rigDice(page, 6, 6, 6, 6, 1);
  await mainButton(page).click();
  // Holding none, the odds say less than the tick: the best hold's
  await expect(yacht.locator('.tick')).toBeVisible();

  for (let six = 0; six < 4; six++) {
    await page.locator('.die').nth(six).click();
  }
  // Two rolls for one more six: 11 in 36
  await expect(yacht).toHaveAccessibleName(/^Yacht 31% /);
  await expect(yacht.locator('.tick')).toHaveCount(0);

  await mainButton(page).click();
  await rigDice(page, 1);
  await mainButton(page).click();
  await expect(page.locator('button .bar')).toHaveCount(0);
});

test('after the last roll, only a box selected has a cost', async ({ page }) => {
  const hint = page.locator('.hint');
  await startGame(page, 1);
  await rigDice(page, 1, 2, 3, 4, 5);
  for (let roll = 0; roll < 3; roll++) {
    await mainButton(page).click();
  }
  await expect(hint).toHaveText('Best: Lg straight');
  await page.getByRole('button', { name: /^Chance/ }).click();
  await expect(hint).toHaveText('Best: Lg straight · yours −25.0');
});

test('the hints name the boxes to aim for, while rolling on is best', async ({ page }) => {
  const aims = page.locator('.tag').filter({ hasText: 'aim' });
  await startGame(page, 1);
  // From before the first roll
  await expect(aims).not.toHaveCount(0);

  // Four sixes and two rolls to come: a Yacht 11 times in 36, or else what four sixes are good for
  await rigDice(page, 6, 6, 6, 6, 1);
  await mainButton(page).click();
  await expect(page.locator('.cell').filter({ hasText: /^\s*Yacht/ })).toContainText('aim 31%');

  // Nothing to aim for when scoring is best
  await rigDice(page, 1, 2, 3, 4, 5);
  await mainButton(page).click();
  await expect(aims).toHaveCount(0);
});

test('a box selected keeps its color under the mouse', async ({ page }) => {
  const box = openBoxes(page).last();
  const color = () => box.evaluate((element) => getComputedStyle(element).backgroundColor);
  await startGame(page, 1);
  await mainButton(page).click();
  await box.hover();
  const open = await color();
  await box.click();
  expect(await color()).not.toEqual(open);
});

test.describe('on a touch screen', () => {
  test.use({ hasTouch: true, isMobile: true });

  test('a box tapped twice looks as it did', async ({ page }) => {
    const box = openBoxes(page).last();
    const veil = () => box.evaluate((element) => getComputedStyle(element).backgroundImage);
    await startGame(page, 1);
    await mainButton(page).tap();
    const open = await veil();
    await box.tap();
    await box.tap();
    expect(await veil()).toEqual(open);
  });
});

test('the bonus box shows its pace until it is won', async ({ page }) => {
  const bonus = page.locator('.cell').filter({ hasText: 'Bonus' });
  await startGame(page, 1);
  // Five of a number each time, but in Ones, which get none
  for (const [name, face, pace] of [
    [/^Ones/, 4, 'on pace'],
    [/^Fours/, 4, '3 behind'],
    [/^Fives/, 5, '5 ahead'],
    [/^Sixes/, 6, '15 ahead'],
  ] as const) {
    await expect(bonus.locator('.pace')).toHaveText(pace);
    await rigDice(page, face);
    await mainButton(page).click();
    await scoreIn(page, page.getByRole('button', { name }));
  }
  await expect(bonus).toContainText('75/63');
  await expect(bonus.locator('.points')).toHaveText('35');
  await expect(bonus.locator('.figures, .bar')).toHaveCount(0);
});

test('the bonus box says once the bonus is out of reach', async ({ page }) => {
  const bonus = page.locator('.cell').filter({ hasText: 'Bonus' });
  await startGame(page, 1);
  await rigDice(page, 1);
  await mainButton(page).click();
  await scoreIn(page, page.getByRole('button', { name: /^Sixes/ }));
  await expect(bonus.locator('.pace')).toHaveText('18 behind');
  await mainButton(page).click();
  await scoreIn(page, page.getByRole('button', { name: /^Fives/ }));
  await expect(bonus.locator('.pace')).toHaveText('out of reach');
  await expect(bonus.locator('.bar')).toHaveCount(0);
});

test('the bonus box shows its chance with live hints alone', async ({ page }) => {
  const bonus = page.locator('.cell').filter({ hasText: 'Bonus' });
  await startGame(page, 1);
  await expect(bonus).toContainText('25%');
  await expect(bonus.locator('.bar')).toBeVisible();
  await chooseHints(page, 'Feedback');
  await expect(bonus).not.toContainText('25%');
  await expect(bonus.locator('.bar')).toHaveCount(0);
});

test('a lucky roll has a banner until the dice are rolled again or scored', async ({ page }) => {
  const banner = page.locator('.banner');
  await startGame(page, 1);
  await rigDice(page, 1, 2, 2, 4, 6);
  await mainButton(page).click();
  await expect(banner).toHaveCount(0);

  await rigDice(page, 6);
  await mainButton(page).click();
  await expect(banner).toContainText('Lucky roll!');
  await rigDice(page, 1, 2, 2, 4, 6);
  await mainButton(page).click();
  await expect(banner).toHaveCount(0);

  await scoreIn(page, openBoxes(page).first());
  await rigDice(page, 6);
  await mainButton(page).click();
  await expect(banner).toContainText('Lucky roll!');
  await scoreIn(page, openBoxes(page).first());
  await expect(banner).toHaveCount(0);
});
