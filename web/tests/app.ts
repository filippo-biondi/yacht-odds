// The app as the tests drive it: a game started in the browser, its time and its dice in the
// test's hands.

import { expect, type Locator, type Page } from '@playwright/test';

/** How many states a card has: `values.bin` has their points, 4 bytes each, then their chances of
 * the bonus, 2 bytes each. */
const STATES = 2 ** 20;

/** Values to play by without solving them: no points, so the bots play badly, but by the rules, and
 * the same chance of the bonus from every state, a quarter, as bytes of 0x40, which "@" is. */
export const VALUES = '\0'.repeat(STATES * 4) + '@'.repeat(STATES * 2);

/** As long as a box scored shows before the next turn. */
const SCORED_PAUSE_MS = 1000;

/** Longer than any round of bots takes. */
const ROUND_MS = 120_000;

/** Opens the app and starts a game: the first player a person, the others bots of a kind. */
export async function startGame(page: Page, players: number, bot = 'Medium bot') {
  await page.route('**/values.bin', (route) => route.fulfill({ body: VALUES }));
  await page.clock.install({ time: 0 });
  await page.goto('/');

  const start = page.getByRole('button', { name: 'Start' });
  await expect(start).toBeVisible();
  // From here time passes only when a test says so
  await page.clock.pauseAt(ROUND_MS);

  if (players === 1) {
    await page.getByRole('button', { name: 'Remove Medium bot' }).click();
  }
  // The form starts with two
  for (let place = 1; place < players; place++) {
    if (place > 1) {
      await page.getByRole('button', { name: '+ Add a player' }).click();
    }
    await page.getByRole('button', { name: 'Bot', exact: true }).nth(place).click();
    await page
      .getByLabel('Level')
      .nth(place - 1)
      .selectOption(bot);
  }
  await start.click();
}

/** Has the dice land on these faces from now on, one after another, and over again. */
export async function rigDice(page: Page, ...faces: number[]) {
  await page.evaluate((faces) => {
    let rolled = 0;
    Math.random = () => (faces[rolled++ % faces.length] - 0.5) / 6;
  }, faces);
}

/** The button that rolls, and scores the box selected. */
export function mainButton(page: Page): Locator {
  return page.locator('.actions .primary');
}

/** Opens the example turn, from the help. */
export async function openExample(page: Page) {
  await page.getByRole('button', { name: 'Help' }).click();
  await page.getByRole('button', { name: 'Play an example turn' }).click();
}

/** What the example turn asks to press, in order. */
export function exampleMoves(page: Page): Locator[] {
  const button = mainButton(page);
  const die = (place: number) => page.locator('button.die').nth(place);
  const sixes = page.getByRole('button', { name: /^Sixes/ });
  return [button, die(0), die(2), button, die(3), button, sixes, button];
}

/** The boxes the dice may be scored in. */
export function openBoxes(page: Page): Locator {
  return page.locator('.cell.offered');
}

/** Scores the dice in a box, and lets the next turn begin. */
export async function scoreIn(page: Page, box: Locator) {
  await box.click();
  await mainButton(page).click();
  await page.clock.runFor(SCORED_PAUSE_MS);
}

/** Plays the person's turn, scoring its first roll in the first box open. */
export async function playTurn(page: Page) {
  await mainButton(page).click();
  await scoreIn(page, openBoxes(page).first());
}

/** Lets the bots play until it's the person's turn again, or the game is over. */
export async function playBots(page: Page) {
  await page.clock.runFor(ROUND_MS);
}

/** Chooses when the hints show, by the name the menu gives it. */
export async function chooseHints(page: Page, name: string) {
  await page.getByRole('button', { name: /^Hints/ }).click();
  await page.locator('.menu').getByText(name).click();
}
