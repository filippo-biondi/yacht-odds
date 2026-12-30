<script lang="ts">
  import type { Game } from './engine';
  import { savedGame } from './saved';

  let { oncontinue }: { oncontinue: (game: Game) => void } = $props();

  const last = savedGame();
</script>

<!-- The last game, to go on with it -->
{#if last}
  {const totals = $derived(last.totals())}
  <section class="panel">
    <h2>Last game</h2>
    <ul>
      {#each last.state().players as player, place (place)}
        <li style="--player: var(--p{place})">
          {player.name} <span class="numbers">{totals[place].total}</span>
        </li>
      {/each}
    </ul>
    <button class="primary" onclick={() => oncontinue(last)}>Continue</button>
  </section>
{/if}

<style>
  /* The button beside the title and the players */
  section {
    padding: var(--gap);
    box-shadow: var(--shadow);
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 0.4rem 1rem;
  }
  button {
    grid-column: 2;
    grid-row: 1 / span 2;
  }
  h2 {
    margin: 0;
    font-family: var(--display);
    color: var(--gold);
  }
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
