// Whether the app helps the players, with perfect play's advice: on until it's turned off, and
// remembered by the browser.

const KEY = 'help';

let on = $state(localStorage.getItem(KEY) !== 'off');

export const help = {
  get on() {
    return on;
  },
  toggle() {
    on = !on;
    localStorage.setItem(KEY, on ? 'on' : 'off');
  },
};
