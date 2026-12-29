<script lang="ts">
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import CircleQuestionMark from '@lucide/svelte/icons/circle-question-mark';
  import Percent from '@lucide/svelte/icons/percent';
  import X from '@lucide/svelte/icons/x';
  import Bar from './Bar.svelte';
  import Die from './Die.svelte';
  import HelpCard from './HelpCard.svelte';
  import { HINTS } from './hints';
  import { LOWER_BOXES, TURN, UPPER_BOXES, type Example } from './rules';

  let { onexample }: { onexample: () => void } = $props();

  const TABS = { rules: 'Rules', boxes: 'Boxes', odds: 'Odds', hints: 'Hints' };

  type Tab = keyof typeof TABS;

  let tab: Tab = $state('rules');

  /** Whether the help is open, as it's empty until then. */
  let open = $state(false);
</script>

{#snippet example({ name, text, dice, matter }: Example, points?: number)}
  <HelpCard {name} {points}>
    {#snippet shown()}
      <span class="five">
        {#each dice as face, place (place)}
          <Die {face} held={matter.includes(place)} />
        {/each}
      </span>
    {/snippet}
    {text}
  </HelpCard>
{/snippet}

<button class="icon on" aria-label="Help" popovertarget="help">
  <CircleQuestionMark size="1.4rem" />
</button>

<section
  class="help"
  id="help"
  popover
  aria-label="Help"
  onbeforetoggle={({ newState }) => (open = newState === 'open')}
>
  {#if open}
    <header>
      <h2>How to play</h2>
      <button class="icon" aria-label="Close" popovertarget="help" popovertargetaction="hide">
        <X size="1.4rem" />
      </button>
    </header>
    <nav>
      {#each Object.entries(TABS) as [value, name] (value)}
        <button aria-pressed={tab === value} onclick={() => (tab = value as Tab)}>
          {name}
        </button>
      {/each}
    </nav>

    <!-- Anew for each tab, so from the top -->
    {#key tab}
      <div class="scroll">
        <div class="page">
          {#if tab === 'rules'}
            <p>
              You play with five dice and a card of 13 boxes. Each turn you roll the dice and fill
              one box with points. When every box is full, the player with the most points wins.
            </p>
            <h3>Your turn</h3>
            <ul class="three">
              {#each TURN as step (step.name)}
                {@render example(step)}
              {/each}
            </ul>
            <button
              class="primary play"
              popovertarget="help"
              popovertargetaction="hide"
              onclick={onexample}
            >
              Play an example turn
            </button>
            <h3>If you roll another Yacht</h3>
            <ul>
              <HelpCard name="100 extra points">
                If you scored 50 in the Yacht box, each new Yacht gives you 100 points more,
                wherever it goes.
              </HelpCard>
              <HelpCard name="Where it goes">
                When your Yacht box is already full, it goes in the first of these that is empty:
                <ol>
                  <li>The box of its number: five fours go in Fours.</li>
                  <li>
                    Any box on the right of the card: Three of a kind, Four of a kind, Full house,
                    Small straight, Large straight or Chance. Full house gives 25 points, Small
                    straight 30 and Large straight 40, as if you had rolled them.
                  </li>
                  <li>Any other box on the left, for 0 points.</li>
                </ol>
              </HelpCard>
            </ul>
          {:else if tab === 'boxes'}
            <p>
              This is your card. Each box asks for something different: in these examples, the
              raised dice are the ones it asks for, and the number is the points you get.
            </p>
            <ul class="card">
              {#each UPPER_BOXES as box (box.name)}
                {@render example(box, box.points)}
              {/each}
              <HelpCard name="Bonus" points={35} dashed>
                Extra, if the boxes above add up to 63 or more. That is three of each number: you
                see if you are ahead or behind.
              </HelpCard>
              {#each LOWER_BOXES as box (box.name)}
                {@render example(box, box.points)}
              {/each}
            </ul>
          {:else if tab === 'odds'}
            <p>
              The odds are your chances of getting each empty box this turn. The app counts every
              way the dice can fall.
            </p>
            <ul>
              <HelpCard name="Show or hide them">
                {#snippet shown()}<Percent size="1.4rem" />{/snippet}
                Press this button, at the top of the screen.
              </HelpCard>
              <HelpCard name="Your chance">
                {#snippet shown()}
                  <span class="odds">41%<Bar percent={41} tick={66} /></span>
                {/snippet}
                If you hold the dice you are holding now, you have a 41% chance of getting this box. The
                white mark is the chance you would have by holding the best dice for it.
              </HelpCard>
              <HelpCard name="In Ones to Sixes">
                {#snippet shown()}<span class="odds">3+ · 17%</span>{/snippet}
                Your chance of getting at least three dice with that number. Three in each of these boxes
                give you the 35 extra points.
              </HelpCard>
              <HelpCard name="Rare rolls">
                {#snippet shown()}
                  <span class="lucky"><ArrowUp size="1em" />Lucky roll!</span>
                {/snippet}
                You see this when a roll is rare and changes your final score a lot. It says how many
                points the roll won or lost you, on average, and how likely it was.
              </HelpCard>
            </ul>
          {:else}
            <p>
              The app knows the best move for any dice: the one that gives the highest final score
              on average. The button next to the odds lets you choose when to see it.
            </p>
            <ul class="three">
              {#each HINTS as { value, Icon, name, help } (value)}
                <HelpCard {name}>
                  {#snippet shown()}<Icon size="1.4rem" />{/snippet}
                  {help}
                </HelpCard>
              {/each}
            </ul>
            <h3>What live hints show</h3>
            <ul>
              <HelpCard name="On the dice">
                {#snippet shown()}
                  <span class="tag">hold</span><span class="tag drop">drop</span>
                {/snippet}
                Hold this die for the next roll, or let it go and roll it again.
              </HelpCard>
              <HelpCard name="On the best box">
                {#snippet shown()}<span class="tag">score</span>{/snippet}
                Don't roll again: fill this box now. On a small screen it is a star.
              </HelpCard>
              <HelpCard name="On a box to aim for">
                {#snippet shown()}<span class="tag aim">aim 39%</span>{/snippet}
                If you follow the hints, you will fill this box 39% of the time this turn. On a small
                screen you see only the number.
              </HelpCard>
              <HelpCard name="At the top">
                {#snippet shown()}<span class="words">Expect 254.6</span>{/snippet}
                The final score you will get on average, if you follow the hints from now on.
              </HelpCard>
              <HelpCard name="On the Bonus">
                {#snippet shown()}<span class="odds">68%<Bar percent={68} /></span>{/snippet}
                Your chance of getting the 35 extra points, if you follow the hints after this move.
              </HelpCard>
              <HelpCard name="Above the dice">
                {#snippet shown()}<span class="words">Best: hold 6 6 · yours −4.5</span>{/snippet}
                The best move with these dice. If you chose another one, you also see how many points
                it would lose you, on average.
              </HelpCard>
            </ul>
          {/if}
        </div>
      </div>
    {/key}
  {/if}
</section>

<style>
  /* The whole screen, over the page, so as to leave none of it half covered */
  .help {
    --player: var(--gold);
    width: 100%;
    height: 100%;
    padding: 0;
    border: none;
    background: var(--table);
    color: var(--text);
  }
  .help:popover-open {
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr);
  }
  header,
  nav,
  .page {
    width: 100%;
    max-width: 60rem;
    margin: 0 auto;
    padding: 0.7rem var(--gap);
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h2 {
    margin: 0;
    font-family: var(--display);
    font-size: var(--text-title);
    font-weight: 600;
    color: var(--gold);
  }

  nav {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: var(--gap-small);
    padding-top: 0;
  }
  nav button {
    padding: 0.55rem 0;
    border: 1.5px solid var(--line);
    border-radius: var(--radius-small);
    font-size: var(--text-normal);
    font-weight: 600;
  }
  nav button[aria-pressed='true'] {
    border-color: var(--gold);
    background: color-mix(in srgb, var(--gold) 30%, transparent);
  }

  .scroll {
    overflow-y: auto;
  }
  .page {
    padding-top: 0;
  }
  .page > p {
    margin: 0.2rem 0 0.9rem;
    font-size: var(--text-small);
    line-height: 1.4;
  }
  .page > h3 {
    margin: 1.2rem 0 0.7rem;
    font-size: var(--text-normal);
    color: var(--gold);
  }
  /* The cards, two side by side where they fit */
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr));
    gap: var(--gap-small);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* Three to read in order: on a row of their own, or one under the other */
  .three {
    grid-template-columns: 1fr;
  }
  @media (min-width: 50rem) {
    .three {
      grid-template-columns: repeat(3, 1fr);
    }
  }
  /* As the card in the game: the upper boxes and the bonus on the left, the lower ones on the right */
  .card {
    grid-auto-flow: column;
    grid-template-rows: repeat(7, auto);
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .play {
    display: block;
    margin: 0.9rem auto 0;
  }

  /* In a card's text */
  ol {
    margin: 0.3rem 0 0;
    padding-left: 1.3rem;
  }

  /* What the cards show, as it looks in the game */
  .five {
    display: grid;
    grid-template-columns: repeat(5, clamp(1.35rem, 3vmin, 1.8rem));
    gap: 0.2rem;
  }
  .odds {
    width: 5.5rem;
    font-size: var(--text-tiny);
    font-weight: 600;
  }
  .odds :global(.bar) {
    display: block;
    margin-top: 0.4rem;
  }
  .lucky {
    display: flex;
    align-items: center;
    gap: 0.3em;
    padding: 0.2rem 0.6rem;
    border-radius: var(--radius-small);
    background: var(--gold);
    color: var(--felt-dark);
    font-family: var(--display);
    font-weight: 700;
  }
  .tag {
    position: static;
  }
  .drop {
    background: var(--error);
  }
  .aim {
    background: var(--aim);
  }
  .words {
    font-size: var(--text-small);
    color: var(--muted);
  }
</style>
