<script lang="ts">
  import ActionPanel from './ActionPanel.svelte';
  import { savedGame } from './saved';

  let { oncontinue }: { oncontinue: () => void } = $props();

  const last = savedGame();
</script>

<!-- The last game, to go on with it until it's over -->
{#if last && !last.isOver()}
  {const totals = $derived(last.totals())}
  <ActionPanel title="Last game" action="Continue" onaction={oncontinue}>
    <ul>
      {#each last.state().players as player, place (place)}
        <li style="--player: var(--p{place})">
          {player.name} <span class="numbers">{totals[place].total}</span>
        </li>
      {/each}
    </ul>
  </ActionPanel>
{/if}

<style>
  /* As many to a line as fit */
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-wrap: wrap;
    gap: 0.2rem 1rem;
  }
  li {
    color: var(--player);
    overflow-wrap: anywhere;
  }
  .numbers {
    color: var(--text);
    font-weight: 700;
  }
</style>
