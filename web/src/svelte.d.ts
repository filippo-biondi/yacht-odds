// What a Svelte file exports, for TypeScript outside the Svelte tools, such as the editor's for
// `.ts` files: its component. svelte-check reads the files themselves.
declare module '*.svelte' {
  import type { Component } from 'svelte';

  const component: Component;
  export default component;
}
