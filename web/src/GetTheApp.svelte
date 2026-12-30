<script lang="ts">
  import ActionPanel from './ActionPanel.svelte';
  import { install } from './install.svelte';
</script>

{#if install.canAsk}
  <ActionPanel title="Get the app" action="Install" onaction={() => install.ask()}>
    <p>Full screen, and without a connection too.</p>
  </ActionPanel>
{:else if install.byHand}
  <ActionPanel title="Get the app">
    <p>
      Tap the browser's Share button, then “Add to Home Screen”: it opens full screen, and without a
      connection too.
    </p>
  </ActionPanel>
{/if}

<style>
  p {
    margin: 0;
    font-size: var(--text-small);
    line-height: 1.4;
    color: var(--muted);
  }
</style>
