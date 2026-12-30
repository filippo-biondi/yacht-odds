// The profiles of who plays on this device, remembered by the browser: who last played first is the
// first. Anyone may play without one.

export interface Profile {
  /** Whose it is, whatever they're called: it never changes. */
  id: string;
  name: string;
}

export const profiles: Profile[] = $state(JSON.parse(localStorage.getItem('profiles') ?? '[]'));

// Saves them whenever one changes
$effect.root(() => {
  $effect(() => localStorage.setItem('profiles', JSON.stringify(profiles)));
});

/** The profile of a name, in capitals or not: none for most. */
export function profileOf(name: string): Profile | undefined {
  return profiles.find((profile) => profile.name.toLowerCase() === name.trim().toLowerCase());
}

export function createProfile(name: string) {
  // A number nobody else has, but for a chance too small to count
  const id = crypto.getRandomValues(new Uint32Array(3)).join('-');
  profiles.push({ id, name: name.trim() });
}

/** Puts the profile of who plays first before the others, if they have one. */
export function putFirst(name: string) {
  const profile = profileOf(name);
  if (!profile) return;
  profiles.splice(profiles.indexOf(profile), 1);
  profiles.unshift(profile);
}
