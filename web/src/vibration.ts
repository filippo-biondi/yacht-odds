// The phone's vibration, felt at a person's moves.

import { settings } from './settings.svelte';

/** Whether the device can vibrate, as far as the browser tells: iPhones' never do, and computers'
 * claim to, but have no touch screen. */
export const canVibrate = 'vibrate' in navigator && matchMedia('(pointer: coarse)').matches;

/** Vibrates for a time in milliseconds, or for several, each followed by a pause: unless the player
 * turned it off. */
export function vibrate(pattern: number | number[]) {
  if (canVibrate && settings.vibration) navigator.vibrate(pattern);
}
