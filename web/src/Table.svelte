<script lang="ts">
  import Card from './Card.svelte';
  import Dice from './Dice.svelte';
  import type { Category } from './engine';
  import type { Play } from './play.svelte';

  let { play, onnew }: { play: Play; onnew: () => void } = $props();

  function score(category: Category) {
    play.score(category);
    play.playBots();
  }

  const winners = $derived(play.winners.map((place) => play.state.players[place]));
</script>

{#if play.isOver}
  <p class="turn">
    {winners.map((player) => player.name).join(' and ')}
    {winners.length > 1 ? 'tie' : 'wins'}.
  </p>
  <button class="primary" onclick={onnew}>New game</button>
{:else}
  <p class="turn">
    {play.current.name}{play.current.bot ? ' is playing…' : ' to play'}
  </p>
  <Dice {play} />
  <button
    class="primary"
    disabled={!play.isPersonsTurn || play.rollsLeft === 0}
    onclick={() => play.roll()}
  >
    Roll ({play.rollsLeft} left)
  </button>
{/if}
{#if play.error}<p role="alert">{play.error}</p>{/if}
<Card {play} onscore={score} />

<style>
  .turn {
    font-size: 1.2rem;
    text-align: center;
  }
  button.primary {
    display: block;
    margin: 0 auto 1rem;
  }
</style>
