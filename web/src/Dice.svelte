<script lang="ts">
  import Die from './Die.svelte';
  import type { Play } from './play.svelte';

  let { play }: { play: Play } = $props();
</script>

<div class="dice" style="--player: var(--p{play.state.current})">
  {#if play.dice}
    {#each play.dice as face, place (place)}
      <button
        class="die"
        aria-pressed={play.held[place]}
        aria-label="{face}{play.held[place] ? ', held' : ''}"
        disabled={!play.canMove}
        onclick={() => play.toggle(place)}
      >
        <!-- The dice held for this roll stay put -->
        <Die {face} held={play.held[place]} rolling={play.rolling && !play.state.lastHeld[place]} />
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
    /* Room for a held die to lift */
    padding: 0.5rem 0 0.7rem;
  }
  .die {
    padding: 0;
    background: none;
    border-radius: 20%;
    aspect-ratio: 1;
  }
  .die:disabled {
    opacity: 1;
  }
  .blank {
    border: 2px dashed var(--line);
    border-radius: 20%;
    background: var(--sunken);
  }
</style>
