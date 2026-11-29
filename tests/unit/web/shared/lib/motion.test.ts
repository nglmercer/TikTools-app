import { afterEach, describe, expect, it, vi } from 'vitest';
import { enter, motionBezier, motionEasing, motionValue } from '@/shared/lib/motion.ts';

const root = document.documentElement;

afterEach(() => {
  for (const token of ['--duration-normal', '--duration-fast', '--ease-out', '--ease-in', '--motion-shift']) root.style.removeProperty(token);
});

describe('motion tokens', () => {
  it('reads a duration token in milliseconds, whether it is written in ms or s', () => {
    root.style.setProperty('--duration-normal', '160ms');
    root.style.setProperty('--duration-fast', '0.08s');
    expect(motionValue('--duration-normal')).toBe(160);
    expect(motionValue('--duration-fast')).toBe(80);
  });

  it('reads zero when a token is unset, as under reduced motion', () => {
    expect(motionValue('--duration-slow')).toBe(0);
  });

  it('reads an easing token as a CSS curve and as its control points', () => {
    root.style.setProperty('--ease-out', 'cubic-bezier(0.2, 0, 0, 1)');
    expect(motionEasing('--ease-out')).toBe('cubic-bezier(0.2, 0, 0, 1)');
    expect(motionBezier('--ease-out')).toEqual([0.2, 0, 0, 1]);
  });

  it('falls back to the documented curve when the stylesheet is not loaded', () => {
    expect(motionEasing('--ease-in')).toBe('cubic-bezier(0.4, 0, 1, 1)');
    expect(motionBezier('--ease-in')).toEqual([0.4, 0, 1, 1]);
  });
});

describe('enter', () => {
  it('animates with the easing token and does nothing once the duration token is zero', () => {
    const element = document.createElement('div');
    const animate = vi.fn();
    element.animate = animate;
    root.style.setProperty('--ease-out', 'cubic-bezier(0.1, 0.2, 0.3, 0.4)');
    enter(element);
    expect(animate).not.toHaveBeenCalled();
    root.style.setProperty('--duration-normal', '160ms');
    enter(element);
    expect(animate).toHaveBeenCalledWith(expect.any(Array), { duration: 160, easing: 'cubic-bezier(0.1, 0.2, 0.3, 0.4)' });
  });
});
