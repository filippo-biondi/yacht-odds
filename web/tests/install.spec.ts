// The panel that offers to install the app, where the browser lets a page do it or a person can.

import { expect, test } from '@playwright/test';
import { VALUES } from './app';

test.beforeEach(({ page }) =>
  page.route('**/values.bin', (route) => route.fulfill({ body: VALUES })),
);

test('installing is offered once the browser allows it', async ({ page }) => {
  const install = page.getByRole('button', { name: 'Install' });
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'New game' })).toBeVisible();
  await expect(install).toHaveCount(0);

  // As Chrome does, but not under a test
  const asked = page.evaluate(
    () =>
      new Promise((resolve) => {
        const prompt = () => resolve('asked');
        dispatchEvent(Object.assign(new Event('beforeinstallprompt'), { prompt }));
      }),
  );
  await install.click();
  expect(await asked).toBe('asked');
  await expect(install).toHaveCount(0);
});

for (const installed of [false, true]) {
  test(`an iPhone is told how to install the app${installed ? ', but not in it' : ''}`, async ({
    page,
  }) => {
    await page.addInitScript((standalone) => Object.assign(navigator, { standalone }), installed);
    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'New game' })).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Get the app' })).toHaveCount(installed ? 0 : 1);
  });
}
