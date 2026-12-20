<script lang="ts">
  import { load, newPlayer, type Bot } from './engine';
  import { Play } from './play.svelte';
  import Setup from './Setup.svelte';
  import Table from './Table.svelte';

  const values = load();

  let play: Play | undefined = $state();

  function newGame() {
    play?.free();
    play = undefined;
  }

  async function start(entries: { name: string; bot: Bot | null }[]) {
    const players = entries.map((entry) => newPlayer(entry.name, entry.bot));
    play = new Play(players, await values);
    // A bot may play first
    play.playBots();
  }
</script>

<main>
  <h1>Yacht Odds</h1>
  {#await values}
    <p>Loading perfect play…</p>
  {:then}
    {#if play}
      <Table {play} onnew={newGame} />
    {:else}
      <Setup onstart={start} />
    {/if}
  {:catch failure}
    <p role="alert">The engine didn't load: {failure.message}</p>
  {/await}
</main>

<style>
  :global(:root) {
    --line: #ddd;
    --held: #fff3c4;
    --offer: #1a6fd1;
    font-family: system-ui, sans-serif;
    color-scheme: light dark;
  }
  @media (prefers-color-scheme: dark) {
    :global(:root) {
      --line: #444;
      --held: #5a4a00;
      --offer: #7ab4ff;
    }
  }
  :global(body) {
    margin: 0;
  }
  /* Big enough to tap */
  :global(button),
  :global(input),
  :global(select) {
    font: inherit;
    padding: 0.4rem 0.6rem;
  }
  :global(button.primary) {
    padding: 0.6rem 1.6rem;
  }
  main {
    max-width: 32rem;
    margin: 0 auto;
    padding: 1rem;
  }
  h1 {
    text-align: center;
    margin-top: 0;
  }
</style>
