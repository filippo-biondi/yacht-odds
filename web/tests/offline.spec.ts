// The app kept on the device, by its service worker.

import { expect, test, type BrowserContext, type Page } from '@playwright/test';
import { mainButton, VALUES } from './app';

test.use({ serviceWorkers: 'allow' });

/** Opens the app for the first time, and waits for it to be kept. */
async function openAndKeep(page: Page, context: BrowserContext) {
  await context.route('**/values.bin', (route) => route.fulfill({ body: VALUES }));
  await page.goto('/');
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready;
  });
}

test('the app opens and plays without a connection', async ({ page, context }) => {
  await openAndKeep(page, context);
  await context.unrouteAll();
  await context.setOffline(true);

  await page.reload();
  await page.getByRole('button', { name: 'Start' }).click();
  await mainButton(page).click();
  await expect(page.locator('button.die')).toHaveCount(5);
});

test('a newer version shows by itself on the start screen', async ({ page, context }) => {
  // An older one at first, as told by its title. Playwright can't change what the browser gets
  // when it looks for a newer one
  const change = (url: string, from: string, to: string) =>
    context.route(url, async (route) => {
      const response = await route.fetch();
      await route.fulfill({ response, body: (await response.text()).replace(from, to) });
    });
  await change('/', '<title>', '<title>Older ');
  await change('**/version.js', 'VERSION = "', 'VERSION = "older ');
  await openAndKeep(page, context);
  await context.unrouteAll();

  await page.reload();
  await expect(page).toHaveTitle('Older Yacht Odds');
  await expect(page).toHaveTitle('Yacht Odds', { timeout: 15_000 });
  expect(await page.evaluate(() => caches.keys())).toHaveLength(1);
});
