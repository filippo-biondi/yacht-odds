<script lang="ts">
  import Die from './Die.svelte';
  import type { Play } from './play.svelte';

  let { play }: { play: Play } = $props();

  const dice = $derived(play.inTheAir ?? play.dice);

  /** The dice perfect play holds, by their place: none when it has no roll to make. */
  const best = $derived.by(() => {
    const decision = play.advice?.best.decision;
    return decision && 'roll' in decision ? decision.roll.held : null;
  });

  /** What the help says to do with a die: hold it, or let it go. */
  function adviceFor(place: number): 'hold' | 'drop' | undefined {
    if (!best || best[place] === play.held[place]) return undefined;
    return best[place] ? 'hold' : 'drop';
  }
</script>

<div class="dice" style="--player: var(--p{play.state.current})">
  {#if dice}
    {#each dice as face, place (place)}
      <button
        class="die"
        aria-pressed={play.held[place]}
        aria-label="{face}{play.held[place] ? ', held' : ''}"
        disabled={!play.canMove}
        onclick={() => play.toggle(place)}
      >
        <!-- The dice held for this roll stay put -->
        <Die
          {face}
          held={play.held[place]}
          advice={adviceFor(place)}
          rolling={play.rolling && !play.held[place]}
        />
        {#if adviceFor(place)}
          <span class={{ tag: true, drop: adviceFor(place) === 'drop' }}>{adviceFor(place)}</span>
        {/if}
      </button>
    {/each}
  {:else}
    {#each [1, 2, 3, 4, 5] as place (place)}
      <div class="die blank"></div>
    {/each}
  {/if}
</div>

<style>
  .dice {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    /* At most as wide as the table says: in proportion to short screens, in one column */
    max-width: var(--dice-width, 100%);
    margin: 0 auto;
    gap: clamp(0.4rem, 2vw, 1.2rem);
    /* The same room above a held die as under the others: it lifts by about 2% of the width, and
       the hint's line has a little room of its own */
    padding: calc(0.4rem + 2%) 0 0.7rem;
  }
  .die {
    position: relative;
    padding: 0;
    background: none;
    border-radius: 20%;
    aspect-ratio: 1;
  }
  .die:disabled {
    opacity: 1;
  }
  /* On the die's lower edge, so it takes no room of its own */
  .tag {
    bottom: -0.5rem;
    left: 50%;
    translate: -50%;
  }
  .drop {
    background: var(--error);
  }
  /* As big as a die, which is drawn a little smaller than its place */
  .blank {
    margin: 4%;
    border: 2px dashed var(--line);
    border-radius: 20%;
    background: var(--sunken);
  }
</style>
