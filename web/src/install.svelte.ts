// Whether the app can be installed from the page, and how.

/** What Chrome, Edge and Samsung Internet send when the app can be installed and isn't yet, to open
 * their dialog with: TypeScript doesn't know it, as it isn't a standard. */
interface InstallOffer extends Event {
  prompt(): Promise<void>;
}

let offer: InstallOffer | null = $state.raw(null);

addEventListener('beforeinstallprompt', (event) => {
  // Our button in place of the browser's own banner
  event.preventDefault();
  offer = event as InstallOffer;
});

export const install = {
  get canAsk(): boolean {
    return offer !== null;
  },

  /** Opens the browser's dialog: only once for each offer, as browsers want. */
  ask() {
    offer?.prompt();
    offer = null;
  },

  /** Whether it's an iPhone's or an iPad's browser, where only its menu can install the app. They
   * alone say whether the page is open as an installed app. */
  byHand: 'standalone' in navigator && navigator.standalone === false,
};
