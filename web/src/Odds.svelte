<script lang="ts">
  import type { BoxChance } from './engine';

  let { odds }: { odds: BoxChance } = $props();

  const holding = $derived(odds.chanceHolding.ways / odds.chanceHolding.outOf);
  const best = $derived(odds.bestChance.ways / odds.bestChance.outOf);
</script>

<!-- How likely the box is with the dice held, and a tick at what the best dice to hold for it give -->
<span class="bar" aria-hidden="true">
  <span class="fill" style="width: {holding * 100}%"></span>
  {#if best > holding}
    <span class="tick" style="left: {best * 100}%"></span>
  {/if}
</span>

<style>
  /* A line of its own in its box, as far from the left edge as from the right */
  .bar {
    position: relative;
    grid-column: 1 / -1;
    margin-right: 0.25rem;
    height: 3px;
    border-radius: 2px;
    background: var(--line);
  }
  .fill {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--player);
    transition: width 0.3s;
  }
  .tick {
    position: absolute;
    top: -2px;
    width: 2px;
    height: 7px;
    translate: -50%;
    background: var(--text);
    transition: left 0.3s;
  }
</style>
