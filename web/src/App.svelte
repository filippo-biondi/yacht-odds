<script lang="ts">
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import CircleQuestionMark from '@lucide/svelte/icons/circle-question-mark';
  import Percent from '@lucide/svelte/icons/percent';
  import Vibrate from '@lucide/svelte/icons/vibrate';
  import VibrateOff from '@lucide/svelte/icons/vibrate-off';
  import { Game, load, newPlayer, type Bot } from './engine';
  import { newExample, stepOf } from './example';
  import GetTheApp from './GetTheApp.svelte';
  import Help from './Help.svelte';
  import HintsMenu from './HintsMenu.svelte';
  import LastGame from './LastGame.svelte';
  import { navigation, type Screen } from './navigation.svelte';
  import { Play } from './play.svelte';
  import Review from './Review.svelte';
  import { savedGame } from './saved';
  import { settings } from './settings.svelte';
  import Setup from './Setup.svelte';
  import Table from './Table.svelte';
  import { canVibrate } from './vibration';

  const loading = load();

  /** The titles of the screens opened over the start and the table. */
  const TITLES: Partial<Record<Screen, string>> = {
    review: 'Review',
    example: 'Example turn',
    help: 'How to play',
  };

  /** The game on the table: none at the start. */
  let play: Play | undefined = $state();

  function start(entries: { name: string; bot: Bot | null }[]) {
    const players = entries.map((entry) => newPlayer(entry.name, entry.bot));
    put(new Game(players));
    navigation.open('game');
  }

  /** Puts the last game back on the table. */
  async function resume() {
    await loading;
    // Left while it loaded
    if (navigation.shown === 'start') return;
    const game = savedGame();
    if (game) {
      put(game);
    } else {
      navigation.toStart();
    }
  }

  /** Puts a game on the table, new or saved. */
  function put(game: Game) {
    play = new Play(game);
    // It may be a bot's turn
    play.playBots();
  }

  // Readies the game for the screen shown, however it was reached: opened in the app, by the
  // browser's Back or Forward, or by a reload
  $effect(() => {
    if (navigation.shown === 'start') play = undefined;
    if (navigation.shown === 'game' && !play) resume();
  });

  // Saves the game after each move: Svelte runs this again when the game that shows changes
  $effect(() => play?.save());
</script>

<div class={{ app: true, help: navigation.shown === 'help' }}>
  {const title = $derived(TITLES[navigation.shown])}
  <header>
    {#if title}
      <button class="icon on" aria-label="Back" onclick={() => navigation.back()}>
        <ArrowLeft size="1.4rem" />
      </button>
      <h1>{title}</h1>
    {:else}
      <h1>Yacht <span>Odds</span></h1>
    {/if}
    {#if navigation.shown === 'game' && play}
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
    {#if navigation.shown === 'start' && canVibrate}
      {const Icon = $derived(settings.vibration ? Vibrate : VibrateOff)}
      <button
        class={{ icon: true, on: settings.vibration }}
        aria-label="Vibration"
        aria-pressed={settings.vibration}
        onclick={() => (settings.vibration = !settings.vibration)}
      >
        <Icon size="1.4rem" />
      </button>
    {/if}
    {#if navigation.shown !== 'help' && navigation.shown !== 'example'}
      <button class="icon on" aria-label="Help" onclick={() => navigation.open('help')}>
        <CircleQuestionMark size="1.4rem" />
      </button>
    {/if}
  </header>

  <main>
    {#await loading}
      <p class="loading">Loading perfect play…</p>
    {:then}
      {#if navigation.shown === 'help'}
        <Help onexample={() => navigation.open('example')} />
      {:else if navigation.shown === 'example'}
        {const example = $derived(newExample())}
        <Table play={example} step={stepOf(example)} onend={() => navigation.back()} />
      {:else if navigation.shown === 'review'}
        {const last = $derived(savedGame())}
        {#if last}
          <Review game={last} />
        {:else}
          <p class="loading">There's no game to go over.</p>
        {/if}
      {:else if navigation.shown === 'game' && play}
        <Table {play} onnew={() => navigation.back()} onreview={() => navigation.open('review')} />
      {:else if navigation.shown === 'start'}
        <div class="start">
          <LastGame oncontinue={() => navigation.open('game')} />
          <Setup onstart={start} />
          <GetTheApp />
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
  /* A width that reads well */
  .help {
    max-width: 60rem;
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
