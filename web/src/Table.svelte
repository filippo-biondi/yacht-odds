<script lang="ts">
  import { advise, feedbackOn, hintFor, isBest } from './advice';
  import { BOX_NAMES } from './boxes';
  import Card from './Card.svelte';
  import Dice from './Dice.svelte';
  import type { Step } from './example';
  import LuckBanner from './LuckBanner.svelte';
  import Scoreboard from './Scoreboard.svelte';
  import type { Play } from './play.svelte';

  /** A game's table, or an example's at a step, which it explains and leads through. */
  let {
    play,
    onnew,
    onreview,
    step,
    onend,
  }: {
    play: Play;
    onnew?: () => void;
    onreview?: () => void;
    step?: Step;
    onend?: () => void;
  } = $props();

  async function score() {
    await play.score();
    play.playBots();
  }

  const winners = $derived(play.winners.map((place) => play.state.players[place]));
  const allHeld = $derived(play.held.every((held) => held));

  /** The rolls left as the dots show them: one less as soon as the dice are thrown. */
  const dots = $derived(play.rolling ? play.rollsLeft - 1 : play.rollsLeft);

  /** The box picked, or just scored, with its points. */
  const scoring = $derived(
    play.selected ? { category: play.selected, points: play.choices[play.selected] } : play.scored,
  );

  /** What to do now, under the dice. */
  const hint = $derived.by(() => {
    if (play.feedback) return feedbackOn(play.feedback);
    if (play.scored) return `Scored ${play.scored.points} in ${BOX_NAMES[play.scored.category]}`;
    if (!play.isPersonsTurn) return `${play.current.name} is playing…`;
    if (!play.dice) return 'Roll to start your turn';
    if (play.choice) return hintFor(play.choice);
    if (play.advice) return advise(play.advice.best, play.dice);
    if (play.selected) return 'Score it, or tap another box';
    if (play.rollsLeft === 0) return 'No roll left: pick a box';
    return 'Tap dice to hold them, or pick a box';
  });
</script>

<div class="game">
  <div class="scoreboard-area">
    {#if step}
      <div class="panel explanation" role="status">
        <p>{step.explanation}</p>
        <p class="task">{step.task}</p>
      </div>
    {:else}
      <Scoreboard
        players={play.state.players}
        totals={play.totals}
        playing={play.isOver ? undefined : play.state.current}
        shown={play.shown}
        onpick={(place) => play.show(place === play.shown ? null : place)}
      />
      <LuckBanner {play} />
    {/if}
  </div>
  <!-- An example uses all its rolls before it fills a box -->
  <div class="card-area" inert={step && play.rollsLeft > 0}><Card {play} /></div>
  <section class="tray" style="--player: var(--p{play.state.current})">
    {#if play.isOver}
      <p class="headline">
        {winners.map((player) => player.name).join(' and ')}
        {winners.length > 1 ? 'tie' : 'wins'}!
      </p>
      <div class="actions">
        <button class="ghost" onclick={onreview}>Review</button>
        <button class="primary" onclick={onnew}>New game</button>
      </div>
    {:else}
      {#if !step}
        <p
          class={{
            hint: true,
            good: play.feedback && isBest(play.feedback),
            bad: play.feedback && !isBest(play.feedback),
          }}
        >
          {hint}
        </p>
      {/if}
      <Dice {play} />
      <div class="actions">
        {#if step && !step.task}
          <button class="primary" onclick={onend}>Done</button>
        {:else if scoring}
          <button class="primary" disabled={step?.buttonWaits || !play.canMove} onclick={score}>
            <span class="label">
              Score {scoring.points}<span class="long">
                &nbsp;· {BOX_NAMES[scoring.category]}
              </span>
            </span>
          </button>
        {:else}
          <button
            class="primary"
            disabled={step?.buttonWaits ||
              !play.isPersonsTurn ||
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
    position: relative;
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
  /* With room for four lines and what to do, so that nothing under it moves. In a narrow column
     beside the card it may take more, from the empty room under it */
  .explanation {
    min-height: calc(5.4 * 1.4em + 1.6rem + 3px);
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    font-size: var(--text-normal);
    line-height: 1.4;
  }
  .explanation p {
    margin: 0;
  }
  .task {
    font-weight: 700;
    color: var(--gold);
  }
  .good {
    color: var(--good);
  }
  .bad {
    color: var(--error);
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
  .actions button {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.8rem;
    min-height: clamp(3.2rem, 6vmin, 4rem);
    font-size: var(--text-large);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
  }
  .actions .primary {
    background: var(--player);
    color: var(--felt-dark);
  }
  .actions .ghost {
    border: 1.5px solid var(--player);
    color: var(--player);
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
