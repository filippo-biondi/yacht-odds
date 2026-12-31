<script lang="ts">
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import { prefersReducedMotion } from 'svelte/motion';
  import { feedbackOn, isBest, luckInWords, signed } from './advice';
  import { BOX_NAMES } from './boxes';
  import Die from './Die.svelte';
  import { values, type Game, type Luck } from './engine';
  import { keyMoments, splitScore } from './review';
  import Scoreboard from './Scoreboard.svelte';

  let { game }: { game: Game } = $props();

  /** The points of luck that make a roll or a turn stand out. */
  const NOTABLE = 5;

  const { players } = $derived(game.state());
  const totals = $derived(game.totals());

  /** Whose game is gone over, by their place. */
  let shown = $state(0);

  const { scores } = $derived(players[shown].card);
  const { total } = $derived(totals[shown]);
  const rounds = $derived(game.review(shown, values));
  const split = $derived(splitScore(total, values.expectedGame(), rounds));

  /** Each round on the page, to scroll to. */
  const panels: HTMLElement[] = $state([]);

  function goTo(round: number) {
    const behavior = prefersReducedMotion.current ? 'auto' : 'smooth';
    panels[round].scrollIntoView({ behavior });
    // Which outlines it, as the last rounds can't scroll to the top
    panels[round].focus({ preventScroll: true });
  }

  /** The color of some luck, when it stands out. */
  function toneOf({ points }: Luck): 'good' | 'bad' | undefined {
    if (points >= NOTABLE) return 'good';
    if (points <= -NOTABLE) return 'bad';
  }
</script>

{#snippet part(name: string, points: string)}
  <div>
    <dt>{name}</dt>
    <dd class="numbers">{points}</dd>
  </div>
{/snippet}

<div class="review" style="--player: var(--p{shown})">
  <Scoreboard {players} {totals} {shown} onpick={(place) => (shown = place)} />
  <!-- Anew for each player, so from the top -->
  {#key shown}
    <div class="scroll">
      <div class="summary">
        <section class="panel">
          <dl>
            {@render part('Perfect average', split.average.toFixed(1))}
            {@render part('Luck', signed(split.luck))}
            {@render part('Given away', signed(-split.givenAway))}
            {@render part('Score', String(total))}
          </dl>
        </section>
        <section class="panel">
          <h2>Key moments</h2>
          {#each keyMoments(rounds) as { round, title, detail, good }, place (place)}
            <button class="moment" onclick={() => goTo(round)}>
              <span>Round {round + 1} · {title}</span>
              <span class={['numbers', good ? 'good' : 'bad']}>{detail}</span>
              <ChevronRight size="1.2rem" />
            </button>
          {/each}
        </section>
      </div>
      <ol>
        {#each rounds as { rolls, luck }, round (round)}
          {const last = $derived(rolls[rolls.length - 1].made.decision)}
          <li class="panel" tabindex="-1" bind:this={panels[round]}>
            <h2>
              Round {round + 1}
              {#if 'score' in last}
                <span class="numbers">
                  {BOX_NAMES[last.score.category]} · {scores[last.score.category]}
                </span>
              {/if}
            </h2>
            <p class={['luck', 'numbers', toneOf(luck)]}>Luck {luckInWords(luck)}</p>
            {#each rolls as roll, place (place)}
              {const { decision } = $derived(roll.made)}
              <div class="roll">
                {#each roll.dice as face, die (die)}
                  <Die {face} held={'roll' in decision && decision.roll.held[die]} />
                {/each}
                <span class={['luck', 'numbers', toneOf(roll.luck)]}>
                  {signed(roll.luck.points)}
                </span>
              </div>
              {#if !isBest(roll)}
                <p class="bad">{feedbackOn(roll)}</p>
              {/if}
            {/each}
          </li>
        {/each}
      </ol>
    </div>
  {/key}
</div>

<style>
  .review {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: var(--gap-small);
    min-height: 0;
  }
  .scroll {
    overflow-y: auto;
  }
  .panel p {
    margin: 0.5rem 0 0;
    font-size: var(--text-small);
  }
  .panel:focus {
    border-color: var(--player);
    outline: none;
  }
  .summary {
    display: grid;
    gap: var(--gap-small);
  }

  /* What happened over its detail, and an arrow, as it leads to its round */
  .moment {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    width: 100%;
    margin-top: 0.5rem;
    padding: 0.5rem 0.7rem;
    border-radius: var(--radius-small);
    font-size: var(--text-small);
    text-align: left;
  }
  .moment :global(svg) {
    grid-area: 1 / 2 / 3;
    color: var(--muted);
  }
  @media (hover: hover) {
    .moment:hover {
      background-image: linear-gradient(var(--hover), var(--hover));
    }
  }

  dl {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0.4rem 1rem;
    margin: 0;
  }
  dt {
    font-size: var(--text-tiny);
    color: var(--muted);
  }
  dd {
    margin: 0;
    font-size: var(--text-large);
    font-weight: 700;
  }
  ol {
    display: grid;
    gap: var(--gap-small);
    margin: var(--gap-small) 0 0;
    padding: 0;
    list-style: none;
  }
  h2 {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    margin: 0;
    font-size: var(--text-small);
    white-space: nowrap;
    color: var(--player);
  }
  h2 span {
    color: var(--text);
  }
  .roll {
    display: grid;
    grid-template-columns: repeat(5, clamp(2rem, 5vmin, 3rem)) 1fr;
    align-items: center;
    gap: 0.4rem;
    margin-top: 0.8rem;
  }
  .luck {
    color: var(--muted);
  }
  .roll .luck {
    text-align: right;
    font-weight: 600;
  }
  .good {
    color: var(--good);
  }
  .bad {
    color: var(--error);
  }

  /* Given more than one column's width, as the game: the players and the summary beside the rounds,
     each scrolling by itself */
  @container frame (min-width: 32.5rem) {
    .review {
      grid-template-columns: minmax(0, 1fr) minmax(0, 1.2fr);
      grid-template-areas: 'scoreboard rounds' 'summary rounds';
      column-gap: var(--gap);
    }
    .scroll {
      display: contents;
    }
    .summary {
      grid-area: summary;
      align-self: start;
      max-height: 100%;
      overflow-y: auto;
    }
    ol {
      grid-area: rounds;
      margin: 0;
      overflow-y: auto;
    }
    /* The split as a sum, a part on each line */
    dl {
      flex-direction: column;
    }
    dl div {
      display: flex;
      justify-content: space-between;
      align-items: baseline;
    }
    dl div:last-child {
      padding-top: 0.4rem;
      border-top: 1.5px solid var(--line);
    }
    dt {
      font-size: var(--text-normal);
    }
  }
</style>
