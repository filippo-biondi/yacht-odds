<script lang="ts">
  import type { Play } from './play.svelte';

  let { play }: { play: Play } = $props();

  /** Each face as a die shows it. */
  const FACES = ['⚀', '⚁', '⚂', '⚃', '⚄', '⚅'];
</script>

<div class="dice">
  {#if play.dice}
    {#each play.dice as face, place (place)}
      <button
        class={{ die: true, held: play.held[place] }}
        aria-pressed={play.held[place]}
        aria-label="{face}{play.held[place] ? ', held' : ''}"
        onclick={() => play.toggle(place)}
      >
        {FACES[face - 1]}
      </button>
    {/each}
  {:else}
    {#each FACES.slice(0, 5) as _, place (place)}
      <span class="die blank" aria-hidden="true">⚀</span>
    {/each}
  {/if}
</div>

<style>
  .dice {
    display: flex;
    gap: 0.4rem;
    justify-content: center;
    margin: 1rem 0;
  }
  .die {
    font-size: 3rem;
    line-height: 1;
    padding: 0.1rem 0.2rem;
    border: 2px solid transparent;
    border-radius: 0.5rem;
    background: none;
  }
  .held {
    border-color: currentColor;
    background: var(--held);
  }
  .blank {
    opacity: 0.2;
  }
</style>
