<script lang="ts">
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import Percent from '@lucide/svelte/icons/percent';
  import { Game, load, newPlayer, type Bot } from './engine';
  import { newExample, stepOf } from './example';
  import Help from './Help.svelte';
  import HintsMenu from './HintsMenu.svelte';
  import LastGame from './LastGame.svelte';
  import { Play } from './play.svelte';
  import Review from './Review.svelte';
  import { settings } from './settings.svelte';
  import Setup from './Setup.svelte';
  import Table from './Table.svelte';

  const values = load();

  let play: Play | undefined = $state();
  /** Whether the game, once over, is being gone over. */
  let reviewing = $state(false);

  /** The example being played, over whatever was shown: none for most. */
  let example: Play | undefined = $state();

  async function startExample() {
    example = newExample(await values);
  }

  function endExample() {
    example = undefined;
  }

  function newGame() {
    play = undefined;
  }

  function start(entries: { name: string; bot: Bot | null }[]) {
    const players = entries.map((entry) => newPlayer(entry.name, entry.bot));
    open(new Game(players));
  }

  /** Puts a game on the table, new or saved. */
  async function open(game: Game) {
    play = new Play(game, await values);
    // It may be a bot's turn
    play.playBots();
  }

  // Saves the game after each move: Svelte runs this again when the game that shows changes
  $effect(() => play?.save());
</script>

<div class="app">
  <header>
    {#if example}
      <button class="icon on" aria-label="Leave the example" onclick={endExample}>
        <ArrowLeft size="1.4rem" />
      </button>
      <h1>Example turn</h1>
    {:else if reviewing}
      <button class="icon on" aria-label="Back to the game" onclick={() => (reviewing = false)}>
        <ArrowLeft size="1.4rem" />
      </button>
      <h1>Review</h1>
    {:else}
      <h1>Yacht <span>Odds</span></h1>
    {/if}
    {#if play && !reviewing && !example}
      {#if play.advice}
        <span class="expected numbers">Expect {play.advice.best.expected.toFixed(1)}</span>
      {/if}
      <button
        class={{ icon: true, on: settings.odds }}
        aria-label="Odds"
        aria-pressed={settings.odds}
        onclick={() => (settings.odds = !settings.odds)}
      >
        <Percent size="1.4rem" />
      </button>
      <HintsMenu />
    {/if}
    <Help onexample={startExample} />
  </header>

  <main>
    {#await values}
      <p class="loading">Loading perfect play…</p>
    {:then}
      {#if example}
        <Table play={example} step={stepOf(example)} onend={endExample} />
      {:else if play && reviewing}
        <Review {play} />
      {:else if play}
        <Table {play} onnew={newGame} onreview={() => (reviewing = true)} />
      {:else}
        <div class="start">
          <LastGame oncontinue={open} />
          <Setup onstart={start} />
        </div>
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
  /* On one line, closer together on a narrow phone */
  header {
    display: flex;
    align-items: center;
    gap: clamp(0.2rem, 1.2vw, 0.6rem);
    padding: 0.7rem var(--gap) 0;
  }
  h1,
  .expected {
    white-space: nowrap;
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
  /* All the height left, for the game to fill or to sit in the middle of */
  main {
    container: frame / inline-size;
    min-height: 0;
    display: grid;
    grid-template-rows: minmax(0, 1fr);
    padding: 0.7rem var(--gap) max(var(--gap), env(safe-area-inset-bottom));
  }
  .start {
    align-self: start;
    width: 100%;
    max-width: 30rem;
    margin: 0 auto;
    display: grid;
    gap: var(--gap);
  }
  .loading {
    color: var(--muted);
    text-align: center;
  }
</style>
