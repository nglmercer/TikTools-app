/**
 * Code-generated sample images for previews and demos.
 *
 * Avatars and the gift glyph are deterministic inline SVGs instead of
 * binary assets, so demos and tests carry no image weight in the repo
 * while templates still exercise their real `<img>` paths.
 */

const AVATAR_HUES = [210, 340, 150, 265, 25, 190, 315, 95];

function hashSeed(seed: string): number {
  let hash = 0;
  for (const char of seed) hash = (hash * 31 + (char.codePointAt(0) ?? 0)) % 9973;
  return hash;
}

export function avatarDataUri(name: string): string {
  const trimmed = name.trim();
  const initials = trimmed
    .split(/\s+/)
    .slice(0, 2)
    .map((part) => part.charAt(0).toUpperCase())
    .join('') || '?';
  const hue = AVATAR_HUES[hashSeed(trimmed || '?') % AVATAR_HUES.length] ?? 210;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96"><rect width="96" height="96" fill="hsl(${hue} 55% 38%)"/><text x="48" y="62" font-family="Arial, sans-serif" font-size="36" font-weight="bold" fill="#ffffff" text-anchor="middle">${initials}</text></svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

export function giftIconDataUri(): string {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#f5c518" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="2" width="20" height="20" rx="4" fill="#23233a" stroke="none"/><rect x="3" y="8" width="18" height="4" rx="1"/><path d="M12 8v13"/><path d="M19 12v7a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-7"/><path d="M7.5 8a2.5 2.5 0 0 1 0-5C11 3 12 8 12 8s1-5 4.5-5a2.5 2.5 0 0 1 0 5"/></svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}
