// When perfect play's hints show, as the menu offers them and the help explains them.

import History from '@lucide/svelte/icons/history';
import Lightbulb from '@lucide/svelte/icons/lightbulb';
import LightbulbOff from '@lucide/svelte/icons/lightbulb-off';

export const HINTS = [
  {
    value: 'live',
    Icon: Lightbulb,
    name: 'Live hints',
    note: 'The best move, before you choose',
    help: 'They show you the best move while you are still choosing. You can see below what they put on the table.',
  },
  {
    value: 'after',
    Icon: History,
    name: 'Feedback',
    note: 'How good each choice was, after it',
    help:
      'You choose without any help. After each choice, you are told if it was the best one or, ' +
      'if not, what was better and by how many points.',
  },
  {
    value: 'off',
    Icon: LightbulbOff,
    name: 'No hints',
    note: 'Play on your own',
    help: 'You play on your own.',
  },
] as const;
