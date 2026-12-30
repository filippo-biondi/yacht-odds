// Keeps the app on the device, by public/service-worker.js: but while developing it, as its files
// change all the time, or where browsers don't allow it, as over plain HTTP.

import { navigation } from './navigation.svelte';

if (import.meta.env.PROD && 'serviceWorker' in navigator) {
  navigator.serviceWorker.register('service-worker.js', { updateViaCache: 'none' });

  // A newer version took the place of the one that is open: it shows at once from the start screen,
  // but a game isn't interrupted
  navigator.serviceWorker.addEventListener('controllerchange', () => {
    if (navigation.shown === 'start') location.reload();
  });
}
