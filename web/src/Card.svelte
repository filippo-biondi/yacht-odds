<script lang="ts">
  import { BOX_NAMES, LOWER, UPPER } from './boxes';
  import type { Category } from './engine';
  import type { Play } from './play.svelte';

  let { play, onscore }: { play: Play; onscore: (category: Category) => void } = $props();

  /** The points a player scored in a box: none while it's open. */
  function scored(place: number, category: Category): number | undefined {
    return play.state.players[place].card.scores[category];
  }

  /** The points the dice on the table would score in a box, on its player's turn. */
  function offered(place: number, category: Category): number | undefined {
    return place === play.state.current ? play.choices[category] : undefined;
  }
</script>

{#snippet boxes(categories: Category[])}
  {#each categories as category (category)}
    <tr>
      <th scope="row">{BOX_NAMES[category]}</th>
      {#each play.state.players as _, place (place)}
        <td>
          {#if scored(place, category) !== undefined}
            {scored(place, category)}
          {:else if offered(place, category) !== undefined && play.isPersonsTurn}
            <button class="offer" onclick={() => onscore(category)}>{offered(place, category)}</button>
          {:else if offered(place, category) !== undefined}
            <span class="offer">{offered(place, category)}</span>
          {/if}
        </td>
      {/each}
    </tr>
  {/each}
{/snippet}

{#snippet sum(name: string, value: (place: number) => number)}
  <tr class="sum">
    <th scope="row">{name}</th>
    {#each play.totals as _, place (place)}
      <td>{value(place)}</td>
    {/each}
  </tr>
{/snippet}

<table>
  <thead>
    <tr>
      <th></th>
      {#each play.state.players as player, place (place)}
        <th scope="col" class={{ current: place === play.state.current && !play.isOver }}>
          {player.name}
        </th>
      {/each}
    </tr>
  </thead>
  <tbody>
    {@render boxes(UPPER)}
    {@render sum('Upper bonus', (place) => play.totals[place].upperBonus)}
    {@render boxes(LOWER)}
    {@render sum('Yacht bonus', (place) => play.totals[place].yachtBonus)}
    {@render sum('Total', (place) => play.totals[place].total)}
  </tbody>
</table>

<style>
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th,
  td {
    padding: 0.25rem 0.4rem;
    border-bottom: 1px solid var(--line);
    text-align: right;
  }
  th[scope='row'] {
    text-align: left;
    font-weight: normal;
  }
  .sum th,
  .sum td {
    font-weight: bold;
  }
  .current {
    text-decoration: underline;
  }
  .offer {
    color: var(--offer);
  }
  button.offer {
    width: 100%;
    text-align: right;
  }
</style>
