// The screen shown, kept in the address after a #, so that the browser's Back returns to the one
// before, and a reload stays on it.

/** Every screen, by its name in the address, which leaves out the start's. */
const SCREENS = ['start', 'game', 'review', 'example', 'help'] as const;

export type Screen = (typeof SCREENS)[number];

/** The screen the address asks for: the start for a name that is none. */
function inAddress(): Screen {
  const name = location.hash.slice(1);
  return SCREENS.find((screen) => screen === name) ?? 'start';
}

class Navigation {
  shown: Screen = $state(inAddress());

  constructor() {
    // The browser's Back or Forward was pressed, or the address changed by hand
    addEventListener('popstate', () => (this.shown = inAddress()));
  }

  /** Opens a screen, for Back to return from it. */
  open(screen: Screen) {
    history.pushState({ opened: true }, '', `#${screen}`);
    this.shown = screen;
  }

  /** Returns to the screen before, as the browser's Back does, or to the start from a screen that
   * wasn't opened from another, but by its address. */
  back() {
    if (history.state?.opened) {
      history.back();
    } else {
      this.toStart();
    }
  }

  /** Shows the start in place of a screen that has nothing to show. */
  toStart() {
    history.replaceState(null, '', location.pathname);
    this.shown = 'start';
  }
}

export const navigation = new Navigation();
