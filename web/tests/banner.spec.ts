// Which rolls have a banner, from their luck alone.

import { expect, test } from '@playwright/test';
import { bannerFor } from '../src/banner';

/** The luck of gaining these points, with so many ways out of 6 to do as well, and to do as badly. */
function luck(points: number, asGood: number, asBad: number) {
  return { points, asGood: { ways: asGood, outOf: 6 }, asBad: { ways: asBad, outOf: 6 } };
}

test('a roll that matters and is rare has a banner', () => {
  // A Yacht from four alike
  const lucky = { lucky: true, title: 'Lucky roll!', detail: '+36.5 points · 1 in 6 as good' };
  expect(bannerFor(luck(36.5, 1, 6))).toEqual(lucky);
  const unlucky = { lucky: false, title: 'Unlucky roll', detail: '−7.2 points · 1 in 6 as bad' };
  expect(bannerFor(luck(-7.2, 6, 1))).toEqual(unlucky);
});

test('a likely roll has none, however much it matters', () => {
  // Missing the Yacht from four alike, with one scored already
  expect(bannerFor(luck(-18.6, 6, 5))).toBeNull();
  expect(bannerFor(luck(23.3, 2, 6))).toBeNull();
});

test('a roll that matters little has none, however rare', () => {
  expect(bannerFor(luck(12, 1, 6))).toBeNull();
  expect(bannerFor(luck(-4, 6, 1))).toBeNull();
});
