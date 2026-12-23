<script lang="ts">
  import History from '@lucide/svelte/icons/history';
  import Lightbulb from '@lucide/svelte/icons/lightbulb';
  import LightbulbOff from '@lucide/svelte/icons/lightbulb-off';
  import { settings } from './settings.svelte';

  const CHOICES = [
    {
      value: 'live',
      Icon: Lightbulb,
      name: 'Live hints',
      note: 'The best move, before you choose',
    },
    { value: 'after', Icon: History, name: 'Feedback', note: 'How good each choice was, after it' },
    { value: 'off', Icon: LightbulbOff, name: 'No hints', note: 'Play on your own' },
  ] as const;

  const chosen = $derived(CHOICES.find(({ value }) => value === settings.hints)!);

  let menu: HTMLElement;

  function choose(value: typeof settings.hints) {
    settings.hints = value;
    menu.hidePopover();
  }
</script>

<button
  class={{ icon: true, on: settings.hints !== 'off' }}
  aria-label="Hints: {chosen.name}"
  popovertarget="hints-menu"
>
  <chosen.Icon size="1.4rem" />
</button>

<!-- A popover: the browser puts it over everything, and closes it on a tap elsewhere -->
<div class="menu" id="hints-menu" popover bind:this={menu}>
  {#each CHOICES as { value, Icon, name, note } (value)}
    <button class="choice" aria-pressed={value === settings.hints} onclick={() => choose(value)}>
      <Icon size="1.4rem" />
      <span>
        <span class="name">{name}</span>
        <span class="note">{note}</span>
      </span>
    </button>
  {/each}
</div>

<style>
  .icon {
    anchor-name: --hints;
  }
  /* Under its button; a browser that can't place it so puts it in the middle */
  .menu {
    position-anchor: --hints;
    padding: 0.4rem;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--felt);
    color: var(--text);
    box-shadow: var(--shadow);
  }
  @supports (position-area: bottom) {
    .menu {
      position-area: bottom span-left;
      margin: 0.4rem 0;
    }
  }
  .choice {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    width: 100%;
    padding: 0.6rem 0.8rem;
    border-radius: var(--radius-small);
    background: none;
    color: var(--muted);
    text-align: left;
  }
  @media (hover: hover) {
    .choice:hover {
      background: var(--raised);
    }
  }
  .choice[aria-pressed='true'] {
    color: var(--gold);
  }
  .name,
  .note {
    display: block;
  }
  .name {
    font-weight: 600;
  }
  .note {
    font-size: var(--text-small);
    color: var(--muted);
  }
</style>
