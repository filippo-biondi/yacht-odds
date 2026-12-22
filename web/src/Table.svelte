<script lang="ts">
  import { BOX_NAMES, SHORT_NAMES } from './boxes';
  import Card from './Card.svelte';
  import Dice from './Dice.svelte';
  import Scoreboard from './Scoreboard.svelte';
  import type { Play } from './play.svelte';

  let { play, onnew }: { play: Play; onnew: () => void } = $props();

  function score() {
    play.score();
    play.playBots();
  }

  const winners = $derived(play.winners.map((place) => play.state.players[place]));
  const allHeld = $derived(play.held.every((held) => held));

  /** The rolls left as the dots show them: one less as soon as the dice are thrown. */
  const dots = $derived(play.rolling ? play.rollsLeft - 1 : play.rollsLeft);

  /** What perfect play would do, and what the box selected or the dice held cost against it: none
   * with the help off. */
  const tip = $derived.by(() => {
    if (!play.advice || !play.dice) return null;
    const { best, expected, expectedHolding, expectedScoring } = play.advice;

    let move = 'Best: roll them all';
    if ('score' in best) {
      move = `Best: ${SHORT_NAMES[best.score]}`;
    } else if (best.roll.held.includes(true)) {
      const faces = play.dice.filter((_, place) => best.roll.held[place]).sort();
      move = `Best: hold ${faces.join(' ')}`;
    }

    // What the player is about to do, if they chose
    let chosen: number | null = null;
    if (play.selected) {
      chosen = expectedScoring[play.selected] ?? null;
    } else if (play.held.includes(true)) {
      chosen = expectedHolding;
    }
    if (chosen === null) return move;

    const cost = (expected - chosen).toFixed(1);
    if (cost !== '0.0') return `${move} · yours −${cost}`;
    return play.selected ? 'The best box' : 'You hold the best dice';
  });

  /** What to do now, under the dice. */
  const hint = $derived.by(() => {
    if (!play.isPersonsTurn) return `${play.current.name} is playing…`;
    if (play.rolling) return '';
    if (!play.dice) return 'Roll to start your turn';
    if (tip) return tip;
    if (play.selected) return 'Score it, or tap another box';
    if (play.rollsLeft === 0) return 'No roll left: pick a box';
    return 'Tap dice to hold them, or pick a box';
  });
</script>

<div class="game">
  <div class="scoreboard-area"><Scoreboard {play} /></div>
  <div class="card-area"><Card {play} /></div>
  <section class="tray" style="--player: var(--p{play.state.current})">
    {#if play.isOver}
      <p class="headline">
        {winners.map((player) => player.name).join(' and ')}
        {winners.length > 1 ? 'tie' : 'wins'}!
      </p>
      <div class="actions">
        <button class="primary" onclick={onnew}>New game</button>
      </div>
    {:else}
      <p class="hint">{hint}</p>
      <Dice {play} />
      <div class="actions">
        {#if play.selected}
          <button class="primary" onclick={score}>
            <span class="label">
              Score {play.choices[play.selected]}<span class="long">
                &nbsp;· {BOX_NAMES[play.selected]}
              </span>
            </span>
          </button>
        {:else}
          <button
            class="primary"
            disabled={!play.isPersonsTurn ||
              play.rollsLeft === 0 ||
              (play.dice !== null && allHeld)}
            onclick={() => play.roll()}
          >
            <span class="label">
              {#if !play.dice}
                Roll
              {:else if play.rollsLeft === 0}
                Choose a box
              {:else if allHeld}
                All held<span class="long">: choose a box</span>
              {:else}
                Roll<span class="long">&nbsp;again</span>
              {/if}
            </span>
            <span class="dots" aria-label="{dots} rolls left">
              {#each [0, 1, 2] as roll (roll)}
                <span class={{ dot: true, left: roll < dots }}></span>
              {/each}
            </span>
          </button>
        {/if}
      </div>
    {/if}
    {#if play.error}<p class="error" role="alert">{play.error}</p>{/if}
  </section>
</div>

<style>
  .game {
    height: 100%;
    display: grid;
    /* Columns that may shrink, so that nothing in them widens the game past the screen */
    grid-template-columns: minmax(0, 1fr);
    /* The card takes the height left, never less than its boxes need: a screen too short scrolls
       rather than stacking the dice over it */
    grid-template-rows: auto 1fr auto;
    grid-template-areas: 'scoreboard' 'card' 'tray';
    gap: var(--gap-small);
  }
  .scoreboard-area {
    grid-area: scoreboard;
  }
  .card-area {
    grid-area: card;
    display: grid;
  }
  .tray {
    grid-area: tray;
    /* In one column, dice in proportion to the screen's height too */
    --dice-width: min(100%, 55dvh);
  }
  /* Given more than one column's width (the app says when): the card beside the scoreboard and the
     dice, as tall as the screen lets it be, up to a size that reads well */
  @container frame (min-width: 32.5rem) {
    .game {
      grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
      grid-template-rows: auto 1fr;
      grid-template-areas: 'card scoreboard' 'card tray';
      column-gap: clamp(2rem, 4vw, 4.5rem);
      row-gap: var(--gap);
      height: min(100%, 50rem);
      /* In the middle of the height to spare */
      align-self: center;
    }
    .tray {
      align-self: end;
      --dice-width: 100%;
    }
  }
  /* A row of its own between the card and the dice, the hint centered in it */
  .hint {
    height: clamp(1.6rem, 3.5vmin, 2.6rem);
    margin: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--muted);
    font-size: var(--text-small);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .headline {
    margin: 0 0 0.8rem;
    text-align: center;
    font-family: var(--display);
    color: var(--gold);
    font-size: var(--text-title);
    font-weight: 700;
  }
  .actions {
    container: actions / inline-size;
    display: flex;
    gap: 0.6rem;
  }
  .actions .primary {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.8rem;
    min-height: clamp(3.2rem, 6vmin, 4rem);
    font-size: var(--text-large);
    border-radius: var(--radius);
    background: var(--player);
    color: var(--felt-dark);
    box-shadow: var(--shadow);
  }
  /* One line whatever the width: the long words go when the button is narrow */
  .label {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  @container actions (max-width: 22.75rem) {
    .long {
      display: none;
    }
  }
  .dots {
    display: inline-flex;
    gap: 0.25rem;
  }
  .dot {
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 50%;
    background: var(--sunken);
  }
  .dot.left {
    background: currentColor;
  }
  .error {
    color: var(--error);
    text-align: center;
  }
</style>
