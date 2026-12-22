<script lang="ts">
  let { percent, tick }: { percent: number; tick?: number } = $props();
</script>

<!-- A bar filled up to a percentage, with a tick at another to hold it against -->
<span class="bar" aria-hidden="true">
  <span class="fill" style="width: {percent}%"></span>
  {#if tick !== undefined}
    <span class="tick" style="left: {tick}%"></span>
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
