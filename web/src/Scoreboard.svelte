<script lang="ts">
  import type { Play } from './play.svelte';

  let { play }: { play: Play } = $props();

  /** The narrowest a player's plaque reads well, with the gap to the next: 5.5rem and a bit. */
  const PLAQUE_PX = 96;
  /** How many players show at a time when they don't all fit. */
  const SLOTS = 3;

  /** The width the scoreboard has, measured by the browser. */
  let width = $state(0);

  const count = $derived(play.state.players.length);
  const allFit = $derived(count <= SLOTS || count * PLAQUE_PX <= width);
  const slots = $derived(allFit ? count : SLOTS);

  /** The first player in the slots: the one whose card is shown sits in the middle, except at
   * either end of the table, where the slots stop. */
  const first = $derived.by(() => {
    const centered = play.shown - Math.floor(slots / 2);
    const last = count - slots;
    if (centered < 0) return 0;
    if (centered > last) return last;
    return centered;
  });
  const places = $derived(play.state.players.map((_, place) => place).slice(first, first + slots));

  /** Shows a player's card, or whoever is playing when their card is shown already. */
  function pick(place: number) {
    play.show(play.shown === place ? null : place);
  }
</script>

<div class="scoreboard" bind:clientWidth={width}>
  {#if !allFit}
    <button
      class="step"
      aria-label="Show the player before"
      disabled={play.shown === 0}
      onclick={() => pick(play.shown - 1)}
    >
      ‹
    </button>
  {/if}
  <ol>
    {#each places as place (place)}
      <li style="--player: var(--p{place})">
        <button
          class={{
            plaque: true,
            current: place === play.state.current && !play.isOver,
            shown: place === play.shown,
            winner: play.winners.includes(place),
          }}
          aria-pressed={place === play.shown}
          aria-label="Show {play.state.players[place].name}'s card"
          onclick={() => pick(place)}
        >
          <span class="plaque-inside">
            <span class="name">{play.state.players[place].name}</span>
            <span class="note">
              {#if play.winners.includes(place)}
                wins
              {:else if play.state.players[place].bot}
                {play.state.players[place].bot} bot
              {:else if place === play.state.current && !play.isOver}
                playing
              {/if}
            </span>
            <span class="total numbers">{play.totals[place].total}</span>
          </span>
        </button>
      </li>
    {/each}
  </ol>
  {#if !allFit}
    <button
      class="step"
      aria-label="Show the player after"
      disabled={play.shown === count - 1}
      onclick={() => pick(play.shown + 1)}
    >
      ›
    </button>
  {/if}
</div>

<style>
  .scoreboard {
    display: flex;
    align-items: stretch;
    gap: 0.3rem;
  }
  ol {
    flex: 1;
    min-width: 0;
    display: grid;
    grid-auto-columns: minmax(0, 1fr);
    grid-auto-flow: column;
    gap: var(--gap-small);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .step {
    padding: 0 0.35rem;
    background: none;
    color: var(--muted);
    font-size: var(--text-title);
    border-radius: var(--radius-small);
  }

  /* The plaque's slot, whose width the plaque's layout goes by: a button can't be measured so */
  li {
    container: plaque / inline-size;
  }
  /* A plaque on the felt, in the player's color */
  .plaque {
    width: 100%;
    padding: clamp(0.5rem, 1.4vmin, 0.9rem) clamp(0.7rem, 1.8vmin, 1.2rem);
    border-radius: var(--radius-small);
    background: var(--raised);
    box-shadow: var(--shadow);
    border: 1.5px solid var(--line);
    border-left: 4px solid var(--player);
    text-align: left;
  }
  .shown {
    border-color: var(--player);
    background: color-mix(in srgb, var(--player) 30%, transparent);
  }

  /* Inside the plaque: the name beside the total, the note under the name */
  .plaque-inside {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    column-gap: 0.5rem;
  }
  .name,
  .note {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name {
    font-weight: 600;
    font-size: var(--text-normal);
    color: var(--player);
  }
  /* A dot for whoever is playing, whichever card is shown */
  .current .name::before {
    content: '';
    display: inline-block;
    width: 0.5em;
    height: 0.5em;
    margin-right: 0.4em;
    border-radius: 50%;
    background: var(--player);
    vertical-align: 0.1em;
  }
  .note {
    grid-row: 2;
    min-height: 1.2em;
    font-size: var(--text-tiny);
    color: var(--muted);
  }
  .winner .note {
    color: var(--player);
    font-weight: 700;
  }
  .total {
    grid-row: 1 / 3;
    grid-column: 2;
    font-family: var(--display);
    font-size: var(--text-title);
    font-weight: 700;
  }

  /* Narrow plaques, as two side by side on a phone, keep to the names and totals */
  @container plaque (max-width: 11rem) {
    .note {
      display: none;
    }
    .name {
      font-size: 1rem;
    }
  }
  /* Too narrow for the name beside the total: the name above it */
  @container plaque (max-width: 9.5rem) {
    .plaque {
      padding-inline: 0.55rem 0.3rem;
    }
    .plaque-inside {
      grid-template-columns: minmax(0, 1fr);
    }
    .total {
      grid-row: 2;
      grid-column: 1;
      font-size: var(--text-large);
    }
  }
</style>
