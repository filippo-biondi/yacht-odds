<script lang="ts">
  import type { Snippet } from 'svelte';

  /** A card of the help: something as it looks in the game if it's about that, its name, the points
   * if it scores, and what it means, given inside. */
  let {
    name,
    points,
    dashed = false,
    shown,
    children,
  }: {
    name: string;
    points?: number;
    dashed?: boolean;
    shown?: Snippet;
    children: Snippet;
  } = $props();
</script>

<li class={{ panel: true, dashed }}>
  <div class="heading">
    {#if shown}<span class="shown">{@render shown()}</span>{/if}
    <h3>{name}</h3>
    {#if points !== undefined}<span class="points numbers">{points}</span>{/if}
  </div>
  <div class="text">{@render children()}</div>
</li>

<style>
  li {
    container-type: inline-size;
  }
  .dashed {
    border-style: dashed;
    background: none;
  }
  .heading {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.4rem 0.8rem;
    min-height: 1.6rem;
  }
  .shown {
    display: flex;
    gap: 0.4rem;
    color: var(--player);
  }
  h3 {
    flex: 1;
    margin: 0;
    font-size: 1rem;
    font-weight: 600;
    line-height: 1.2;
  }
  .points {
    font-size: var(--text-large);
    font-weight: 700;
    line-height: 1;
    color: var(--player);
  }
  /* In a narrow card, dice go under the name */
  @container (max-width: 18rem) {
    .shown:has(:global(.five)) {
      order: 1;
      flex-basis: 100%;
    }
  }
  .text {
    margin-top: 0.4rem;
    font-size: var(--text-small);
    line-height: 1.4;
    color: var(--muted);
  }
</style>
