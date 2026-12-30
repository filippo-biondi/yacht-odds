<script lang="ts">
  import UserCheck from '@lucide/svelte/icons/user-check';
  import UserPlus from '@lucide/svelte/icons/user-plus';
  import type { Bot } from './engine';
  import { createProfile, profileOf, profiles, putFirst } from './profiles.svelte';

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
    { name: profiles[0]?.name ?? '', bot: null },
    { name: '', bot: 'medium' },
  ]);

  function add() {
    players.push({ name: '', bot: null });
  }

  /** What a player without a name is called: a bot by its level, with a number from the second of
   * the same one on. */
  function unnamed({ bot }: Entry, place: number): string {
    if (bot === null) return `Player ${place + 1}`;
    const { label } = KINDS.find((kind) => kind.bot === bot)!;
    const before = players.slice(0, place).filter((player) => player.bot === bot).length;
    return before === 0 ? label : `${label} ${before + 1}`;
  }

  function start() {
    putFirst(players[0].name);
    onstart(
      players.map((player, place) => ({
        name: player.name.trim() || unnamed(player, place),
        bot: player.bot,
      })),
    );
  }
</script>

<section class="panel">
  <h2>New game</h2>
  <ol>
    {#each players as player, place (place)}
      <li>
        <div class="name">
          <input
            aria-label="Name"
            placeholder={unnamed(player, place)}
            list="profiles"
            autocomplete="off"
            bind:value={player.name}
          />
          {#if player.bot === null && profileOf(player.name)}
            <span class="mark" title="Has a profile"><UserCheck size="1.1rem" /></span>
          {:else if player.bot === null && player.name.trim()}
            <button
              class="mark"
              title="Save a profile"
              aria-label="Save a profile for {player.name}"
              onclick={() => createProfile(player.name)}
            >
              <UserPlus size="1.1rem" />
            </button>
          {/if}
        </div>
        <select aria-label="Plays as" bind:value={player.bot}>
          {#each KINDS as kind (kind.label)}
            <option value={kind.bot}>{kind.label}</option>
          {/each}
        </select>
        <button
          class="remove"
          aria-label="Remove {player.name || unnamed(player, place)}"
          disabled={players.length === 1}
          onclick={() => players.splice(place, 1)}
        >
          ✕
        </button>
      </li>
    {/each}
  </ol>
  <datalist id="profiles">
    {#each profiles as { id, name } (id)}
      <option value={name}></option>
    {/each}
  </datalist>
  <button class="ghost" disabled={players.length >= MOST} onclick={add}>+ Add a player</button>
  <button class="primary start" onclick={start}>Start</button>
</section>

<style>
  section {
    padding: var(--gap);
    box-shadow: var(--shadow);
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
  /* A name, with its profile's mark, or the button to save one, over its end */
  .name {
    position: relative;
  }
  input {
    width: 100%;
  }
  /* Chrome's arrow for the suggestions, which show without it too, takes room from the name */
  input::-webkit-calendar-picker-indicator {
    display: none !important;
  }
  .name:has(.mark) input {
    padding-right: 2.1rem;
  }
  .mark {
    position: absolute;
    inset: 0 0 0 auto;
    display: grid;
    place-items: center;
    width: 2.1rem;
    padding: 0;
    background: none;
    color: var(--gold);
  }
  button.mark {
    color: var(--muted);
  }
  .remove {
    padding: 0.4rem;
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
