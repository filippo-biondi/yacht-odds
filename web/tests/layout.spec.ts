// The game fits every screen: without scrolling, overlapping, cutting text or moving as it's played.

import { expect, test, type Page } from '@playwright/test';
import {
  exampleMoves,
  mainButton,
  openBoxes,
  openExample,
  playBots,
  playTurn,
  rigDice,
  startGame,
} from './app';

const SCREENS = {
  'narrow phone': { width: 360, height: 640 },
  'small phone': { width: 375, height: 667 },
  phone: { width: 390, height: 844 },
  'big phone': { width: 430, height: 932 },
  'small phone on its side': { width: 667, height: 375 },
  'phone on its side': { width: 838, height: 462 },
  'small window': { width: 586, height: 517 },
  tablet: { width: 768, height: 1024 },
  laptop: { width: 1000, height: 650 },
  desktop: { width: 1280, height: 800 },
  'big desktop': { width: 1920, height: 1080 },
};

/** What's wrong with the page as it is, in words: nothing, if it fits. */
function problems(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const found: string[] = [];
    const { scrollWidth, scrollHeight } = document.documentElement;
    if (scrollWidth > innerWidth) found.push(`${scrollWidth - innerWidth}px too wide`);
    if (scrollHeight > innerHeight) found.push(`${scrollHeight - innerHeight}px too tall`);

    const card = document.querySelector('.card')!.getBoundingClientRect();
    const tray = document.querySelector('.tray')!.getBoundingClientRect();
    const besides = tray.left >= card.right || tray.top >= card.bottom;
    if (!besides) found.push('the dice overlap the card');

    // The boxes' tags are clear of the points and of the names, but for the empty edge above letters
    for (const tag of document.querySelectorAll<HTMLElement>('.card .tag')) {
      const over = tag.getBoundingClientRect();
      for (const text of tag.parentElement!.querySelectorAll('.long, .short, .score.shown')) {
        const line = document.createRange();
        line.selectNodeContents(text);
        const under = line.getBoundingClientRect();
        const words = text.textContent!.trim();
        const beside = over.left >= under.right || over.right <= under.left;
        const above = over.bottom <= under.top + under.height / 4;
        if (words && under.width > 0 && !beside && !above) {
          found.push(`"${tag.innerText}" covers "${words}"`);
        }
      }
    }

    // Not the players' names, which may be of any length
    for (const text of document.querySelectorAll<HTMLElement>(
      '.cell .name, .label, .hint, .banner span',
    )) {
      const cut = text.scrollWidth > text.clientWidth || text.scrollHeight > text.clientHeight + 1;
      if (cut) found.push(`"${text.innerText}" is cut`);
    }
    return found;
  });
}

/** Where the parts that must stay put are. */
async function positions(page: Page) {
  const parts = ['.scoreboard', '.card', '.dice', '.actions'];
  return Promise.all(parts.map((part) => page.locator(part).boundingBox()));
}

for (const [screen, viewport] of Object.entries(SCREENS)) {
  test.describe(screen, () => {
    test.use({ viewport });

    for (const players of [2, 4, 6]) {
      test(`fits ${players} players`, async ({ page }) => {
        await startGame(page, players);
        const before = await positions(page);

        // A few rounds, for scores on every card
        for (let round = 0; round < 3; round++) {
          await playTurn(page);
          await playBots(page);
        }
        await mainButton(page).click();
        expect(await problems(page)).toEqual([]);
        expect(await positions(page)).toEqual(before);

        // Chance, the last box, whose name the button then shows
        await openBoxes(page).last().click();
        expect(await problems(page)).toEqual([]);
        expect(await positions(page)).toEqual(before);
      });
    }

    test('fits the banner of a roll', async ({ page }) => {
      await startGame(page, 1);
      await rigDice(page, 6);
      const before = await positions(page);
      await mainButton(page).click();
      await expect(page.locator('.banner')).toBeVisible();
      expect(await problems(page)).toEqual([]);
      expect(await positions(page)).toEqual(before);
    });

    test('fits an example turn, step by step', async ({ page }) => {
      const places = async () =>
        Promise.all(['.card', '.dice', '.actions'].map((part) => page.locator(part).boundingBox()));
      await startGame(page, 1);
      await openExample(page);
      await expect(page.locator('.explanation')).toBeVisible();
      const before = await places();
      for (const move of exampleMoves(page)) {
        expect(await problems(page)).toEqual([]);
        await move.click();
        // The pause after a score
        await page.clock.runFor(1000);
        expect(await places()).toEqual(before);
      }
      expect(await problems(page)).toEqual([]);
      await expect(page.getByRole('button', { name: 'Done' })).toBeVisible();
    });

    test('fits the longest hint', async ({ page }) => {
      await startGame(page, 1);
      await rigDice(page, 6, 6, 6, 6, 1);
      await mainButton(page).click();
      await page.getByRole('button', { name: /^1/ }).click();
      await expect(page.locator('.hint')).toHaveText(/yours/);
      expect(await problems(page)).toEqual([]);
    });
  });
}
