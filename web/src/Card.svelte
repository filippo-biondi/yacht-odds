<script lang="ts">
  import { flip } from 'svelte/animate';
  import { prefersReducedMotion } from 'svelte/motion';
  import { aimFor } from './advice';
  import { BOX_NAMES, LOWER, SHORT_NAMES, UPPER } from './boxes';
  import type { BoxChance, Category } from './engine';
  import { settings } from './settings.svelte';
  import Odds from './Odds.svelte';
  import type { Play } from './play.svelte';

  let { play }: { play: Play } = $props();

  /** The room a box needs for its name and its edges, for the score of the player shown, and for
   * each of the others'. */
  const NAME_PX = 126;
  const SHOWN_PX = 40;
  const SCORE_PX = 24;

  /** The height a box needs for its odds in figures, under its name, with the gap to the next. */
  const TALL_PX = 62;

  /** The size of a column of boxes, seven of them, measured by the browser. */
  let width = $state(0);
  let height = $state(0);
  const tall = $derived(height / 7 >= TALL_PX);

  const card = $derived(play.state.players[play.shown].card);
  const totals = $derived(play.totals[play.shown]);
  /** Whether the card shown is the one being played, so its open boxes offer the dice's points. */
  const live = $derived(play.shown === play.state.current && !play.isOver);

  /** The players whose scores show, the one whose card is shown last, so always at the box's right:
   * everyone, or only them where the boxes are too narrow, as showing some would mislead. */
  const others = $derived(
    play.state.players.map((_, place) => place).filter((place) => place !== play.shown),
  );
  const allFit = $derived(NAME_PX + SHOWN_PX + others.length * SCORE_PX <= width);
  const places = $derived(allFit ? [...others, play.shown] : [play.shown]);

  /** The box perfect play scores the dice in now, on the card it's for. */
  const best = $derived(
    live && play.advice && 'score' in play.advice.best ? play.advice.best.score : null,
  );

  function offered(category: Category): number | undefined {
    return live ? play.choices[category] : undefined;
  }

  /** The chance of a box to aim for, while rolling is best. */
  function aimOf(category: Category): number | undefined {
    return live && play.advice && !best ? aimFor(category, play.advice.aims) : undefined;
  }

  /** A box's odds, on the card being played: but for Chance, which is always sure. */
  function oddsOf(category: Category): BoxChance | undefined {
    if (!settings.odds || !live || category === 'chance') return undefined;
    return play.odds.find((chance) => chance.category === category);
  }

  /** Odds in figures, as "27%", or "3+ · 27%" for three of an upper box's face or more. */
  function inFigures({ chanceHolding, atLeast }: BoxChance): string {
    const percent = `${Math.round((chanceHolding.ways / chanceHolding.outOf) * 100)}%`;
    return atLeast === null ? percent : `${atLeast}+ · ${percent}`;
  }

  /** What a player's column says in a box: their score, or the points on offer to them. */
  function pointsOf(place: number, category: Category): number | undefined {
    const score = play.state.players[place].card.scores[category];
    return score ?? (place === play.shown ? offered(category) : undefined);
  }
</script>

{#snippet scores(pointsOf: (place: number) => number | undefined)}
  {#each places as place (place)}
    <span
      class={{ score: true, numbers: true, shown: place === play.shown }}
      style="--player: var(--p{place})"
      animate:flip={{ duration: prefersReducedMotion.current ? 0 : 300 }}
    >
      {pointsOf(place) ?? ''}
    </span>
  {/each}
{/snippet}

{#snippet cell(category: Category)}
  {const chance = $derived(oddsOf(category))}
  {const aim = $derived(aimOf(category))}
  <button
    class={{
      cell: true,
      scored: card.scores[category] !== undefined,
      offered: offered(category) !== undefined,
      zero: offered(category) === 0,
      selected: play.selected === category,
      best: best === category,
      aim: aim !== undefined,
      tall,
    }}
    style:--aim-chance={aim}
    disabled={!live || offered(category) === undefined || !play.canMove}
    aria-pressed={play.selected === category}
    onclick={() => play.select(category)}
  >
    <span class="name">
      <span class="long">{BOX_NAMES[category]}</span>
      <span class="short">{SHORT_NAMES[category]}</span>
      {#if chance && tall}<span class="odds numbers">{inFigures(chance)}</span>{/if}
    </span>
    {#if category === 'yacht' && totals.yachtBonus > 0}
      <span class="yacht-bonus numbers">+{totals.yachtBonus}</span>
    {/if}
    {@render scores((place) => pointsOf(place, category))}
    {#if best === category && play.selected !== category}
      <span class="tag">score</span>
    {:else if aim !== undefined}
      <span class="tag numbers">aim {Math.round(aim * 100)}%</span>
    {/if}
    {#if chance}<Odds odds={chance} />{/if}
  </button>
{/snippet}

<section class="card" style="--player: var(--p{play.shown})">
  <div class="column" bind:clientWidth={width} bind:clientHeight={height}>
    {#each UPPER as category (category)}
      {@render cell(category)}
    {/each}
    <!-- Once won, the bonus is a score as the others -->
    <div class={{ cell: true, bonus: totals.upperBonus === 0, scored: totals.upperBonus > 0 }}>
      <span class="name">Bonus <small class="numbers">{totals.upper}/63</small></span>
      {@render scores((place) => play.totals[place].upperBonus || undefined)}
    </div>
  </div>
  <div class="column">
    {#each LOWER as category (category)}
      {@render cell(category)}
    {/each}
  </div>
</section>

<style>
  .card {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: var(--gap-small);
    min-height: 0;
  }
  .column {
    display: grid;
    grid-template-rows: repeat(7, minmax(2rem, 1fr));
    gap: var(--gap-small);
    min-height: 0;
  }

  /* A box, raised on the felt while it's open */
  .cell {
    position: relative;
    display: flex;
    /* The odds' bar goes under the rest, the space shared evenly around the two */
    flex-wrap: wrap;
    align-content: space-evenly;
    align-items: center;
    min-width: 0;
    padding: 0 clamp(0.5rem, 1.2vmin, 0.9rem) 0 clamp(0.75rem, 1.6vmin, 1.25rem);
    border-radius: var(--radius-small);
    border: 1.5px solid var(--line);
    background: var(--raised);
    box-shadow: var(--shadow);
    text-align: left;
    font-size: var(--text-normal);
  }
  .cell:disabled {
    opacity: 1;
  }
  .cell:hover:not(:disabled) {
    /* Over the box's own color, whichever it has */
    background-image: linear-gradient(var(--hover), var(--hover));
  }
  /* A filled box is sunk into the felt */
  .scored {
    border-color: transparent;
    background: var(--sunken);
    box-shadow: var(--inset);
  }
  .selected {
    border-color: var(--player);
    background: color-mix(in srgb, var(--player) 22%, transparent);
  }
  .best:not(.selected) {
    border-color: var(--player);
    animation: pulse 0.8s ease-in-out infinite alternate;
  }
  @keyframes pulse {
    from {
      border-color: color-mix(in srgb, var(--player) 35%, transparent);
    }
    to {
      box-shadow: 0 0 10px color-mix(in srgb, var(--player) 45%, transparent);
    }
  }
  /* Tinted as strongly as it's likely */
  .aim:not(.selected) {
    background: color-mix(in srgb, var(--aim) calc(var(--aim-chance) * 45%), var(--raised));
  }
  .aim .tag {
    background: var(--aim);
  }
  /* On the box's upper edge, so it takes no room of its own */
  .tag {
    top: -0.55rem;
    left: 0.7rem;
  }
  /* In a short box, clear of the name */
  .cell:not(.tall) .tag {
    top: -0.65rem;
    left: auto;
    right: 2.2rem;
  }
  /* The upper bonus, until it's won */
  .bonus {
    border-style: dashed;
    background: none;
    box-shadow: none;
  }

  .name {
    container: name / inline-size;
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .scored .name,
  .bonus small {
    color: var(--muted);
  }
  .short {
    display: none;
  }
  /* Too narrow for the longest name */
  @container name (max-width: 7.6em) {
    .long {
      display: none;
    }
    .short {
      display: inline;
    }
  }
  .odds {
    display: block;
    font-size: var(--text-tiny);
    font-weight: 600;
    color: var(--player);
  }
  /* The bonuses of the Yachts after the first, beside its 50 */
  .yacht-bonus {
    font-size: var(--text-tiny);
    font-weight: 700;
    color: var(--gold);
  }

  /* A player's column, in their color */
  .score {
    flex: none;
    width: 1.5rem;
    line-height: 1;
    text-align: center;
    font-size: var(--text-tiny);
    font-weight: 600;
    color: var(--player);
    opacity: 0.8;
    transition:
      width 0.3s,
      font-size 0.3s,
      color 0.3s,
      opacity 0.3s;
  }
  /* The column of the card shown grows, as it moves to the right: as wide as two digits need */
  .score.shown {
    width: 1.35em;
    font-size: var(--text-title);
    font-weight: 700;
    color: var(--text);
    opacity: 1;
  }
  .offered .score.shown {
    color: var(--player);
    /* In their color from the start, unlike a score, which turns white */
    transition-property: width, font-size, opacity;
    animation: appear 0.2s;
  }
  .zero .score.shown {
    color: var(--faint);
    font-weight: 400;
  }
  @keyframes appear {
    from {
      opacity: 0;
    }
  }
</style>
