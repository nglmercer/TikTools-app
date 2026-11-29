/**
 * Motion for code that animates with the Web Animations API (CSS handles the rest). Durations and the travel
 * distance come from the design tokens in `app/styles/tokens.css`, so one source decides them and
 * `prefers-reduced-motion` (tokens become 0) turns every animation off without a second media query here.
 */
export type MotionToken = '--duration-fast' | '--duration-normal' | '--duration-slow' | '--motion-shift';
export type EaseToken = '--ease-out' | '--ease-in';

/** The token values, used only where the stylesheet that defines them is not loaded (embeds, tests). */
const EASE_FALLBACK: Record<EaseToken, string> = {
  '--ease-out': 'cubic-bezier(0.2, 0, 0, 1)',
  '--ease-in': 'cubic-bezier(0.4, 0, 1, 1)',
};
const CUBIC_BEZIER = /^cubic-bezier\(\s*(-?[\d.]+)\s*,\s*(-?[\d.]+)\s*,\s*(-?[\d.]+)\s*,\s*(-?[\d.]+)\s*\)$/;

const UNIT = /^(-?\d*\.?\d+)(ms|s|px)?$/;

/** A token in ms (or px for the shift) as a number; 0 when it is unset, unparsable or reduced to zero. */
export function motionValue(token: MotionToken, root: Element = document.documentElement): number {
  const raw = getComputedStyle(root).getPropertyValue(token).trim();
  const match = UNIT.exec(raw);
  if (!match) return 0;
  const value = Number(match[1]);
  return match[2] === 's' ? value * 1000 : value;
}

/** An easing token as a CSS `cubic-bezier(...)` string; the token's documented value when it is unset. */
export function motionEasing(token: EaseToken = '--ease-out', root: Element = document.documentElement): string {
  const raw = getComputedStyle(root).getPropertyValue(token).trim();
  return CUBIC_BEZIER.test(raw) ? raw : EASE_FALLBACK[token];
}

/** An easing token as the four control points motion libraries take (`[x1, y1, x2, y2]`). */
export function motionBezier(token: EaseToken = '--ease-out', root: Element = document.documentElement): [number, number, number, number] {
  const match = CUBIC_BEZIER.exec(motionEasing(token, root));
  const [x1, y1, x2, y2] = (match?.slice(1) ?? []).map(Number);
  return [x1 ?? 0, y1 ?? 0, x2 ?? 1, y2 ?? 1];
}

/** Fade (and optionally travel) `element` in. Does nothing when motion is reduced or the API is missing. */
export function enter(element: Element, { shift = 0, token = '--duration-normal' }: { shift?: number; token?: MotionToken } = {}): void {
  const duration = motionValue(token);
  if (duration === 0 || typeof element.animate !== 'function') return;
  const travel = shift === 0 ? 0 : shift * Math.min(1, motionValue('--motion-shift') / 8);
  element.animate(
    [{ opacity: 0, transform: `translateY(${travel}px)` }, { opacity: 1, transform: 'translateY(0)' }],
    { duration, easing: motionEasing('--ease-out') },
  );
}
