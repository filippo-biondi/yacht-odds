<script lang="ts">
  import { Game, load, type GameState } from './engine';

  const none = [false, false, false, false, false];

  let game: Game | undefined = $state();
  let at: GameState | undefined = $state();
  let error = $state('');

  const values = load();

  function newGame() {
    game = new Game([{ name: 'You', bot: null }]);
    at = game.state();
  }

  function roll() {
    try {
      game?.roll(none);
      at = game?.state();
      error = '';
    } catch (refused) {
      error = String(refused);
    }
  }
</script>

<main>
  <h1>Yacht Odds</h1>
  {#await values}
    <p>Loading perfect play…</p>
  {:then values}
    <p>Perfect play scores {values.expectedGame().toFixed(1)} on average.</p>
    {#if at}
      {#if at.turn === 'start'}
        <p>Roll to start your turn.</p>
      {:else}
        <p>
          Dice: {at.turn.rolled.dice.join(' ')}, {at.turn.rolled.rollsLeft} rolls left.
        </p>
      {/if}
      <button onclick={roll}>Roll</button>
    {:else}
      <button onclick={newGame}>New game</button>
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
  {:catch failure}
    <p role="alert">The engine didn't load: {failure.message}</p>
  {/await}
</main>
