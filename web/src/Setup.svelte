<script lang="ts">
  import type { Bot } from './engine';

  /** Who sits at the table, as the form edits them: a name, and a bot or none for a person. */
  type Entry = { name: string; bot: Bot | null };

  let { onstart }: { onstart: (entries: Entry[]) => void } = $props();

  /** Who plays: a person, or a bot by how well it plays. */
  const KINDS: { label: string; bot: Bot | null }[] = [
    { label: 'Person', bot: null },
    { label: 'Easy bot', bot: 'easy' },
    { label: 'Medium bot', bot: 'medium' },
    { label: 'Optimal bot', bot: 'optimal' },
  ];
  const MOST = 6;

  let players: Entry[] = $state([
    { name: 'You', bot: null },
    { name: 'Bot', bot: 'medium' },
  ]);

  function add() {
    players.push({ name: `Player ${players.length + 1}`, bot: null });
  }
</script>

<section class="setup">
  <h2>New game</h2>
  <ol>
    {#each players as player, place (place)}
      <li>
        <input aria-label="Name" bind:value={player.name} />
        <select aria-label="Plays as" bind:value={player.bot}>
          {#each KINDS as kind (kind.label)}
            <option value={kind.bot}>{kind.label}</option>
          {/each}
        </select>
        <button
          class="remove"
          aria-label="Remove {player.name}"
          disabled={players.length === 1}
          onclick={() => players.splice(place, 1)}
        >
          ✕
        </button>
      </li>
    {/each}
  </ol>
  <button class="ghost" disabled={players.length >= MOST} onclick={add}>+ Add a player</button>
  <button class="primary start" onclick={() => onstart(players.map((player) => ({ ...player })))}>
    Start
  </button>
</section>

<style>
  /* A panel on the felt */
  .setup {
    align-self: start;
    width: 100%;
    max-width: 30rem;
    padding: var(--gap);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
    margin: 0 auto;
    display: grid;
    gap: 0.6rem;
  }
  h2 {
    margin: 0 0 0.4rem;
    font-family: var(--display);
    color: var(--gold);
  }
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: 0.5rem;
  }
  li {
    display: grid;
    grid-template-columns: 1fr auto auto;
    gap: 0.5rem;
  }
  input {
    min-width: 0;
  }
  .remove {
    padding: 0.4rem 0.75rem;
    background: none;
    color: var(--muted);
  }
  .ghost {
    justify-self: start;
  }
  .start {
    margin-top: 0.4rem;
  }
</style>
