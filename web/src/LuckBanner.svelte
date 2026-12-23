<script lang="ts">
  import ArrowDown from '@lucide/svelte/icons/arrow-down';
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import type { Play } from './play.svelte';
  import { settings } from './settings.svelte';

  let { play }: { play: Play } = $props();
</script>

<!-- Over the scoreboard, so that it covers neither the boxes nor the dice: a tap uncovers it -->
<div role="status">
  {#if play.banner && settings.odds}
    <button
      class={{ banner: true, lucky: play.banner.lucky }}
      style="--player: var(--p{play.banner.player})"
      onclick={() => (play.banner = null)}
    >
      <span class="title">
        {#if play.banner.lucky}<ArrowUp size="1em" />{:else}<ArrowDown size="1em" />{/if}
        {play.banner.title}
      </span>
      <span class="detail numbers">{play.banner.detail}</span>
    </button>
  {/if}
</div>

<style>
  .banner {
    position: absolute;
    z-index: 2;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 0 0.8rem;
    border-radius: var(--radius-small);
    /* In the color of who rolled: filled when lucky, only its border and words when not */
    border: 1.5px solid var(--player);
    background: var(--felt-dark);
    color: var(--player);
    box-shadow: var(--shadow);
    animation: drop 0.25s ease-out;
  }
  .lucky {
    background: var(--player);
    color: var(--felt-dark);
  }
  .title,
  .detail {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    line-height: 1.25;
  }
  .title {
    display: flex;
    align-items: center;
    gap: 0.3em;
    font-family: var(--display);
    font-size: var(--text-large);
    font-weight: 700;
  }
  .detail {
    font-size: var(--text-small);
    font-weight: 600;
  }
  @keyframes drop {
    from {
      opacity: 0;
      translate: 0 -30%;
    }
  }
</style>
