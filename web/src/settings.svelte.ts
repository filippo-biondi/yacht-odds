// What the players choose of how the app shows the game, remembered by the browser.

export interface Settings {
  /** When perfect play's advice shows: before each choice, only after it, or never. */
  hints: 'live' | 'after' | 'off';
  /** Whether each open box shows how likely it is this turn. */
  odds: boolean;
  /** Whether the phone vibrates at a person's moves. */
  vibration: boolean;
}

const DEFAULTS: Settings = { hints: 'live', odds: true, vibration: true };

const saved = localStorage.getItem('settings');

export const settings: Settings = $state({ ...DEFAULTS, ...JSON.parse(saved ?? '{}') });

// Saves them whenever one changes
$effect.root(() => {
  $effect(() => localStorage.setItem('settings', JSON.stringify(settings)));
});
