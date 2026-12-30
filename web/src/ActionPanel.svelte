<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    title,
    action,
    onaction,
    children,
  }: { title: string; action?: string; onaction?: () => void; children: Snippet } = $props();
</script>

<!-- A panel of the start screen: what it's about, and a button beside it, if there's one -->
<section class="panel">
  <div>
    <h2>{title}</h2>
    {@render children()}
  </div>
  {#if action}<button class="primary" onclick={onaction}>{action}</button>{/if}
</section>

<style>
  section {
    padding: var(--gap);
    box-shadow: var(--shadow);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
  }
  h2 {
    margin: 0 0 0.4rem;
    font-family: var(--display);
    color: var(--gold);
  }
</style>
