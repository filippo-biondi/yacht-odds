<script lang="ts">
  import { flip } from 'svelte/animate';
  import { prefersReducedMotion } from 'svelte/motion';
  import { aimFor } from './advice';
  import Bar from './Bar.svelte';
  import { BOX_NAMES, LOWER, SHORT_NAMES, UPPER } from './boxes';
  import type { BoxOdds, Category, Chance } from './engine';
  import type { Play } from './play.svelte';

  let { play }: { play: Play } = $props();

  /** The room a box needs for its name and its edges, for the score of the player shown, and for
   * each of the others'. */
  const NAME_PX = 126;
  const SHOWN_PX = 40;
  const SCORE_PX = 24;

  /** The height a box needs for figures beside its points, its odds and its tag, with the gap to
   * the next box: a shorter one shows its bar and its tint alone. */
  const TALL_PX = 68;

  /** The size of a column of boxes, seven of them, measured by the browser. */
  let width = $state(0);
  let height = $state(0);
  const tall = $derived(height / 7 >= TALL_PX);

  /** The width a box needs for its tag to say "aim 47%" or "score" without reaching its name: in a
   * narrower one it's only "47%" or a star. */
  const TAG_WORD_PX = 185;
  const tagHasWord = $derived(width >= TAG_WORD_PX);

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
  const best = $derived.by(() => {
    const decision = play.advice?.best.decision;
    return live && decision && 'score' in decision ? decision.score.category : null;
  });

  function offered(category: Category): number | undefined {
    return live ? play.choices[category] : undefined;
  }

  /** The chance of a box to aim for, while rolling is best. */
  function aimOf(category: Category): number | undefined {
    return live && play.advice && !best ? aimFor(category, play.advice.aims) : undefined;
  }

  /** A box's odds, on the card being played: but for Chance, which is always sure. */
  function oddsOf(category: Category): BoxOdds | undefined {
    if (!play.settings.odds || !live || category === 'chance') return undefined;
    return play.odds[category];
  }

  function inPercent(chance: Chance): string {
    return `${Math.round(chance * 100)}%`;
  }

  /** Odds in figures, as "27%", or "3+ · 27%" for three of an upper box's face or more. */
  function inFigures({ holding, atLeast }: BoxOdds): string {
    return atLeast === null ? inPercent(holding) : `${atLeast}+ · ${inPercent(holding)}`;
  }

  const bonusWon = $derived(totals.upperBonus > 0);

  /** The odds of the upper bonus, on the card being played, until it's won or lost. */
  const bonusOdds = $derived(
    play.settings.odds && live && !bonusWon && totals.bonusInReach ? play.bonusOdds : null,
  );

  /** How the upper boxes are doing for the bonus, against three of each number. */
  const paceInWords = $derived.by(() => {
    const { pace, bonusInReach } = totals;
    if (!bonusInReach) return 'out of reach';
    if (pace === 0) return 'on pace';
    return pace > 0 ? `${pace} ahead` : `${-pace} behind`;
  });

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

<!-- The odds with the dice held, and a tick at better ones -->
{#snippet bar(holding: Chance, better: Chance)}
  <Bar percent={holding * 100} tick={better > holding ? better * 100 : undefined} />
{/snippet}

{#snippet cell(category: Category)}
  {const odds = $derived(oddsOf(category))}
  {const aim = $derived(aimOf(category))}
  {const selected = $derived(live && play.selected === category)}
  <button
    class={{
      cell: true,
      scored: card.scores[category] !== undefined,
      offered: offered(category) !== undefined,
      zero: offered(category) === 0,
      selected,
      best: best === category,
      aim: aim !== undefined,
    }}
    style:--aim-chance={aim}
    disabled={!live || offered(category) === undefined || !play.canMove}
    aria-pressed={selected}
    onclick={() => play.select(category)}
  >
    <span class="name">
      <span class="long">{BOX_NAMES[category]}</span>
      <span class="short">{SHORT_NAMES[category]}</span>
    </span>
    {#if odds && tall}<span class="figures numbers">{inFigures(odds)}</span>{/if}
    <span class="points">
      {#if category === 'yacht' && totals.yachtBonus > 0}
        <span class="yacht-bonus numbers">+{totals.yachtBonus}</span>
      {/if}
      {@render scores((place) => pointsOf(place, category))}
    </span>
    {#if tall && best === category && !selected}
      <span class="tag" aria-label="score">{tagHasWord ? 'score' : '★'}</span>
    {:else if tall && aim !== undefined}
      <span class="tag numbers">
        {#if tagHasWord}aim{/if}
        {Math.round(aim)}%
      </span>
    {/if}
    {#if odds}
      <!-- With a tick at what the best dice to hold for it give -->
      {@render bar(odds.holding, odds.best)}
    {/if}
  </button>
{/snippet}

<section class="card" style="--player: var(--p{play.shown})">
  <div class="column" bind:clientWidth={width} bind:clientHeight={height}>
    {#each UPPER as category (category)}
      {@render cell(category)}
    {/each}
    <!-- Once won, the bonus is a score as the others -->
    <div
      class={{
        cell: true,
        bonus: !bonusWon,
        scored: bonusWon,
        ahead: !bonusWon && totals.pace > 0,
        behind: totals.bonusInReach && totals.pace < 0,
        lost: !totals.bonusInReach,
      }}
    >
      <span class="name">Bonus <span class="sum numbers">{totals.upper}/63</span></span>
      {#if !bonusWon && tall}
        <span class="figures numbers">
          <span class="pace">{paceInWords}</span>
          {#if bonusOdds}· {inPercent(bonusOdds.holding)}{/if}
        </span>
      {/if}
      <span class="points">
        {@render scores((place) => play.totals[place].upperBonus || undefined)}
      </span>
      {#if bonusOdds}
        <!-- With a tick at what playing perfectly gives -->
        {@render bar(bonusOdds.holding, bonusOdds.perfect)}
      {/if}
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
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    /* The name, its odds and their bar, the space shared evenly around them */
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
  /* Only for a mouse, as a tap would leave it on */
  @media (hover: hover) {
    .cell:hover:not(:disabled) {
      /* Over the box's own color, whichever it has */
      background-image: linear-gradient(var(--hover), var(--hover));
    }
  }
  /* A filled box is sunk into the felt */
  .scored {
    border-color: transparent;
    background: var(--sunken);
    box-shadow: var(--inset);
    transition:
      background 0.4s,
      border-color 0.4s;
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
    background: color-mix(in srgb, var(--aim) calc(var(--aim-chance) * 0.45%), var(--raised));
  }
  .aim .tag {
    background: var(--aim);
  }
  /* In the box's corner, above its points */
  .tag {
    top: 0;
    right: 0;
    padding-block: 0.15rem;
    border-radius: 0 calc(var(--radius-small) - 1.5px) 0 var(--radius-small);
    line-height: 1;
  }
  /* The upper bonus, until it's won */
  .bonus {
    border-style: dashed;
    background: none;
    box-shadow: none;
  }
  .sum {
    font-weight: 700;
  }
  /* Too narrow for the sum at full size */
  @container name (max-width: 6.2em) {
    .sum {
      font-size: 0.8em;
    }
  }
  .pace,
  .lost .sum {
    color: var(--muted);
  }
  .ahead :is(.sum, .pace) {
    color: var(--good);
  }
  .behind :is(.sum, .pace) {
    color: var(--error);
  }

  .name {
    container: name / inline-size;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .scored .name {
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
  /* Closer than their lines are, by the empty part above their letters, so that the space shows
     even */
  .name:has(+ .figures) {
    margin-top: -0.3em;
  }
  .figures {
    grid-row: 2;
    margin-top: -0.3em;
    line-height: 1;
    font-size: var(--text-tiny);
    font-weight: 600;
    color: var(--player);
  }
  /* Beside the name, or in the middle of the box when it has figures too */
  .points {
    grid-column: 2;
    grid-row: 1;
    display: flex;
    align-items: center;
  }
  .figures + .points {
    grid-row: 1 / span 2;
  }
  .figures + .points:has(+ :global(.bar)) {
    grid-row: 1 / span 3;
  }
  .figures ~ :global(.bar) {
    grid-row: 3;
  }
  /* The bonuses of the Yachts after the first, beside its 50 */
  .yacht-bonus {
    margin-right: 0.4rem;
    font-size: var(--text-tiny);
    font-weight: 700;
    color: var(--player);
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
