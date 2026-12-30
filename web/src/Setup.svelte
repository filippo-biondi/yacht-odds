<script lang="ts">
  import BotIcon from '@lucide/svelte/icons/bot';
  import User from '@lucide/svelte/icons/user';
  import UserCheck from '@lucide/svelte/icons/user-check';
  import UserPlus from '@lucide/svelte/icons/user-plus';
  import type { Bot } from './engine';
  import { createProfile, profileOf, profiles, putFirst } from './profiles.svelte';

  /** Who sits at the table, as the form edits them: a name, and a bot or none for a person. */
  type Entry = { name: string; bot: Bot | null };

  let { onstart }: { onstart: (entries: Entry[]) => void } = $props();

  /** The bots, from the one that plays worst. */
  const BOTS: { level: Bot; label: string }[] = [
    { level: 'easy', label: 'Easy bot' },
    { level: 'medium', label: 'Medium bot' },
    { level: 'optimal', label: 'Optimal bot' },
  ];
  const MOST = 6;

  let players: Entry[] = $state([
    { name: profiles[0]?.name ?? '', bot: null },
    { name: '', bot: 'medium' },
  ]);

  function add() {
    players.push({ name: '', bot: null });
  }

  /** How well a bot plays: 0 for the worst. */
  function rankOf(bot: Bot): number {
    return BOTS.findIndex(({ level }) => level === bot);
  }

  /** What a player without a name is called: a bot by its level, with a number from the second of
   * the same one on. */
  function unnamed({ bot }: Entry, place: number): string {
    if (bot === null) return `Player ${place + 1}`;
    const { label } = BOTS[rankOf(bot)];
    const before = players.slice(0, place).filter((player) => player.bot === bot).length;
    return before === 0 ? label : `${label} ${before + 1}`;
  }

  function start() {
    if (players[0].bot === null) putFirst(players[0].name);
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
        <div class="kind">
          <button
            class={{ icon: true, on: player.bot === null }}
            title="Person"
            aria-label="Person"
            aria-pressed={player.bot === null}
            onclick={() => (player.bot = null)}
          >
            <User size="1.2rem" />
          </button>
          <button
            class={{ icon: true, on: player.bot !== null }}
            title="Bot"
            aria-label="Bot"
            aria-pressed={player.bot !== null}
            onclick={() => (player.bot ??= 'medium')}
          >
            <BotIcon size="1.2rem" />
          </button>
        </div>
        <div class="name">
          <input
            aria-label="Name"
            placeholder={unnamed(player, place)}
            list={player.bot === null ? 'profiles' : undefined}
            autocomplete="off"
            bind:value={player.name}
          />
          {#if player.bot !== null}
            <!-- As many chevrons as its level, under a list to choose it from that doesn't show
                 until it's opened -->
            <span class="mark level">
              <svg viewBox="0 0 18 20" aria-hidden="true">
                {#each BOTS as { level }, rank (level)}
                  <path
                    class={{ lit: rank <= rankOf(player.bot) }}
                    d="M3 {18 - rank * 5.5}l6-5 6 5"
                  />
                {/each}
              </svg>
              <select title="Level" aria-label="Level" bind:value={player.bot}>
                {#each BOTS as { level, label } (level)}
                  <option value={level}>{label}</option>
                {/each}
              </select>
            </span>
          {:else if profileOf(player.name)}
            <span class="mark" title="Has a profile"><UserCheck size="1.1rem" /></span>
          {:else if player.name.trim()}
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
    grid-template-columns: auto minmax(0, 1fr) auto;
    gap: 0.5rem;
  }
  /* A person or a bot: the one chosen in gold */
  .kind {
    display: flex;
    border-radius: var(--radius-small);
    background: var(--sunken);
    border: 1px solid var(--line);
  }
  .kind button {
    align-items: center;
    padding: 0 0.55rem;
  }
  /* A name, and over its end a bot's level, a profile's mark or the button to save one */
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
  .level:has(:focus-visible) {
    outline: 2px solid var(--gold);
    border-radius: var(--radius-small);
  }
  .level svg {
    height: 1.2rem;
  }
  .level path {
    fill: none;
    stroke: var(--line);
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .level .lit {
    stroke: var(--gold);
  }
  .level select {
    position: absolute;
    inset: 0;
    width: 100%;
    padding: 0;
    opacity: 0;
    cursor: pointer;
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
