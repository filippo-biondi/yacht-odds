<script lang="ts">
  import type { Face } from './engine';
  import { ROLL_MS } from './play.svelte';

  let {
    face,
    held = false,
    advice,
    rolling = false,
  }: { face: Face; held?: boolean; advice?: 'hold' | 'drop'; rolling?: boolean } = $props();

  /** Each die its own gradients, as ids are the whole page's. */
  const id = $props.id();

  /** How long each face shows while the die rolls, and how long before the end the last one does. */
  const FACE_MS = 75;
  const LANDING_MS = 180;

  /** The face a rolling die is passing through: none once it shows its own. */
  let passing: Face | null = $state(null);

  $effect(() => {
    if (!rolling) return;
    passing = faceAfter(face);
    const turning = setInterval(() => (passing = faceAfter(passing ?? face)), FACE_MS);
    const land = () => {
      clearInterval(turning);
      passing = null;
    };
    const landing = setTimeout(land, ROLL_MS - LANDING_MS);
    return () => {
      clearTimeout(landing);
      land();
    };
  });

  /** How far a roll spins the die, in degrees: either way, and never the same. */
  const spin = $derived(rolling ? (Math.random() < 0.5 ? -1 : 1) * (200 + Math.random() * 220) : 0);

  /** A face at random but the one showing, so that every change is seen. */
  function faceAfter(showing: Face): Face {
    const others = ([1, 2, 3, 4, 5, 6] as Face[]).filter((other) => other !== showing);
    return others[Math.floor(Math.random() * others.length)];
  }

  /** Where each face's pips sit, on a 3×3 grid of a die 100 wide. */
  const PIPS: Record<Face, [number, number][]> = {
    1: [[50, 50]],
    2: [
      [28, 28],
      [72, 72],
    ],
    3: [
      [28, 28],
      [50, 50],
      [72, 72],
    ],
    4: [
      [28, 28],
      [72, 28],
      [28, 72],
      [72, 72],
    ],
    5: [
      [28, 28],
      [72, 28],
      [50, 50],
      [28, 72],
      [72, 72],
    ],
    6: [
      [28, 26],
      [72, 26],
      [28, 50],
      [72, 50],
      [28, 74],
      [72, 74],
    ],
  };
</script>

<svg viewBox="0 0 100 100" class={[{ held }, advice]} aria-hidden="true">
  <defs>
    <!-- Ivory lit from above, and pips sunk into it -->
    <linearGradient id="{id}-ivory" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" style="stop-color: var(--ivory)" />
      <stop offset="1" style="stop-color: var(--ivory-shade)" />
    </linearGradient>
    <radialGradient id="{id}-pip" cx="0.4" cy="0.35" r="0.7">
      <stop offset="0" style="stop-color: var(--pip-light)" />
      <stop offset="1" style="stop-color: var(--pip)" />
    </radialGradient>
  </defs>
  <g class={{ rolling }} style="--spin: {spin}deg; --roll: {ROLL_MS}ms">
    <rect x="4" y="4" width="92" height="92" rx="20" fill="url(#{id}-ivory)" />
    {#each PIPS[passing ?? face] as [x, y], pip (pip)}
      <circle cx={x} cy={y} r="9" fill="url(#{id}-pip)" />
    {/each}
  </g>
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    height: auto;
    overflow: visible;
    filter: drop-shadow(var(--die-shadow));
    transition:
      transform 0.15s,
      filter 0.15s;
  }
  rect {
    stroke: var(--die-edge);
    stroke-width: 1.5;
  }
  /* Held: lifted off the felt, glowing in the player's color */
  .held {
    transform: translateY(-9%);
    filter: drop-shadow(0 0 6px var(--player, var(--gold))) drop-shadow(var(--die-shadow-lifted));
  }
  .held rect {
    stroke: var(--player, var(--gold));
    stroke-width: 5;
  }
  /* What the help says to do with it */
  .hold rect,
  .drop rect {
    stroke: var(--player, var(--gold));
    stroke-width: 6;
    animation: pulse 0.8s ease-in-out infinite alternate;
  }
  .drop rect {
    stroke: var(--error);
  }
  .drop {
    filter: drop-shadow(var(--die-shadow-lifted));
  }
  @keyframes pulse {
    from {
      stroke-opacity: 0.35;
    }
  }
  /* Thrown up, then landing with a small bounce, in one spin that slows down. The die turns inside
     its shadow, which stays below it */
  .rolling {
    transform-box: fill-box;
    transform-origin: center;
    animation:
      hop var(--roll) ease-out,
      spin calc(var(--roll) * 0.8) ease-out;
  }
  @keyframes spin {
    from {
      rotate: var(--spin);
    }
    to {
      rotate: 0deg;
    }
  }
  @keyframes hop {
    0% {
      translate: 0 0;
      scale: 0.85;
    }
    40% {
      translate: 0 -26%;
      scale: 1.06;
    }
    75% {
      translate: 0 0;
      scale: 1;
    }
    87% {
      translate: 0 -5%;
    }
    100% {
      translate: 0 0;
    }
  }
</style>
