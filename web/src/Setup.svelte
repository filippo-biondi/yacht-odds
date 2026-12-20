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

<section>
  <h2>Players</h2>
  <ol>
    {#each players as player, place (place)}
      <li>
        <input aria-label="Name" bind:value={player.name} />
        <select aria-label="Plays as" bind:value={player.bot}>
          {#each KINDS as kind (kind.label)}
            <option value={kind.bot}>{kind.label}</option>
          {/each}
        </select>
        {#if players.length > 1}
          <button aria-label="Remove {player.name}" onclick={() => players.splice(place, 1)}>
            ✕
          </button>
        {/if}
      </li>
    {/each}
  </ol>
  {#if players.length < MOST}
    <button onclick={add}>Add a player</button>
  {/if}
  <button class="primary" onclick={() => onstart(players.map((player) => ({ ...player })))}>
    Start
  </button>
</section>

<style>
  ol {
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    gap: 0.5rem;
    margin-bottom: 0.5rem;
  }
  input {
    flex: 1;
    min-width: 0;
  }
</style>
