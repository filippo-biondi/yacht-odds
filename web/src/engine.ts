// The engine, as the app sees it: the WebAssembly module loaded once, with perfect play's values.
// Its types are the Rust ones, which wasm-bindgen declares.

import init, { Game, Values, newPlayer, rollLuck } from './wasm/yacht_web';

export { Game, Values, newPlayer, rollLuck };
export type * from './wasm/yacht_web';

/** Loads the engine and the values of perfect play, from `values.bin` next to the app. */
export async function load(): Promise<Values> {
  await init();
  const response = await fetch(new URL('values.bin', document.baseURI));
  if (!response.ok) {
    throw new Error(`values.bin: ${response.status} ${response.statusText}`);
  }
  return new Values(new Uint8Array(await response.arrayBuffer()));
}
