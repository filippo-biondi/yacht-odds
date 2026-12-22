<script lang="ts">
  import Lightbulb from '@lucide/svelte/icons/lightbulb';
  import LightbulbOff from '@lucide/svelte/icons/lightbulb-off';
  import Percent from '@lucide/svelte/icons/percent';
  import { load, newPlayer, type Bot } from './engine';
  import { help, odds } from './help.svelte';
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

<div class="app">
  <header>
    <h1>Yacht <span>Odds</span></h1>
    {#if play}
      {#if play.advice}
        <span class="expected numbers">Expect {play.advice.expected.toFixed(1)}</span>
      {/if}
      <button class="switch" aria-label="Odds" aria-pressed={odds.on} onclick={odds.toggle}>
        <Percent size="1.4rem" />
      </button>
      <button class="switch" aria-label="Help" aria-pressed={help.on} onclick={help.toggle}>
        {#if help.on}<Lightbulb size="1.4rem" />{:else}<LightbulbOff size="1.4rem" />{/if}
      </button>
    {/if}
  </header>

  <main>
    {#await values}
      <p class="loading">Loading perfect play…</p>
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
</div>

<style>
  /* The whole screen, no more: the game fits it without scrolling. In one column, as wide as a
     big phone at most, so the dice don't grow past a comfortable size; the screens below go by
     the width it gives them, so this is the one place that says when the card goes beside the
     rest: on wide screens, and on phones on their side */
  .app {
    height: 100dvh;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    max-width: calc(32rem + 2 * var(--gap));
    margin: 0 auto;
  }
  @media (min-width: 860px), (orientation: landscape) and (min-width: 560px) {
    .app {
      max-width: 96rem;
    }
  }
  header {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    padding: 0.7rem var(--gap) 0;
  }
  h1 {
    margin: 0 auto 0 0;
    font-family: var(--display);
    font-size: var(--text-title);
    font-weight: 600;
    letter-spacing: 0.01em;
  }
  h1 span {
    color: var(--gold);
  }
  .expected {
    font-size: var(--text-small);
    color: var(--muted);
  }
  .switch {
    display: flex;
    padding: 0.3rem;
    background: none;
    color: var(--faint);
  }
  .switch[aria-pressed='true'] {
    color: var(--gold);
  }
  /* All the height left, for the game to fill or to sit in the middle of */
  main {
    container: frame / inline-size;
    min-height: 0;
    display: grid;
    grid-template-rows: minmax(0, 1fr);
    padding: 0.7rem var(--gap) max(var(--gap), env(safe-area-inset-bottom));
  }
  .loading {
    color: var(--muted);
    text-align: center;
  }
</style>
