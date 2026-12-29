// Which rolls have a banner, from their luck alone.

import { expect, test } from '@playwright/test';
import { bannerFor } from '../src/banner';

test('a roll that matters and is rare has a banner', () => {
  // A Yacht from four alike
  const lucky = { lucky: true, title: 'Lucky roll!', detail: '+36.5 points · 17% chance' };
  expect(bannerFor({ points: 36.5, chance: 1 / 6 })).toEqual(lucky);
  const unlucky = { lucky: false, title: 'Unlucky roll', detail: '−7.2 points · 17% chance' };
  expect(bannerFor({ points: -7.2, chance: 1 / 6 })).toEqual(unlucky);
});

test('a banner says how rare the roll was, however rare', () => {
  // Five alike on the first roll
  const { detail } = bannerFor({ points: 66.2, chance: 6 / 7776 })!;
  expect(detail).toBe('+66.2 points · 0.077% chance');
});

test('a likely roll has none, however much it matters', () => {
  // Missing the Yacht from four alike, with one scored already
  expect(bannerFor({ points: -18.6, chance: 5 / 6 })).toBeNull();
  expect(bannerFor({ points: 23.3, chance: 2 / 6 })).toBeNull();
});

test('a roll that matters little has none, however rare', () => {
  expect(bannerFor({ points: 12, chance: 1 / 6 })).toBeNull();
  expect(bannerFor({ points: -4, chance: 1 / 6 })).toBeNull();
});
