/**
 * Closed visual style shared by Cloud overlay elements and the v2 OBS runtime.
 * Every field is an enum, a bounded number or a hex color: no free CSS, URLs or
 * expressions ever reach the renderer.
 */
export const ELEMENT_STYLE_KEYS = [
  'color',
  'background',
  'borderColor',
  'borderWidth',
  'radius',
  'fontSize',
  'fontWeight',
  'fontFamily',
  'textAlign',
  'lineHeight',
  'letterSpacing',
  'padding',
  'shadow',
] as const;
const ELEMENT_STYLE_KEY_SET: ReadonlySet<string> = new Set(ELEMENT_STYLE_KEYS);

export type ElementFontFamily = 'sans' | 'serif' | 'mono';
export type ElementTextAlign = 'left' | 'center' | 'right';

export interface ElementStyle {
  color?: string;
  background?: string;
  borderColor?: string;
  borderWidth?: number;
  radius?: number;
  fontSize?: number;
  fontWeight?: number;
  fontFamily?: ElementFontFamily;
  textAlign?: ElementTextAlign;
  lineHeight?: number;
  letterSpacing?: number;
  padding?: number;
  shadow?: boolean;
}

const COLOR = /^#[\da-f]{6}([\da-f]{2})?$/i;
const FONT_FAMILIES: readonly ElementFontFamily[] = ['sans', 'serif', 'mono'];
const TEXT_ALIGNS: readonly ElementTextAlign[] = ['left', 'center', 'right'];
const FONT_FAMILY_CSS: Record<ElementFontFamily, string> = {
  sans: "system-ui, -apple-system, 'Segoe UI', sans-serif",
  serif: 'Georgia, serif',
  mono: "'JetBrains Mono', ui-monospace, monospace",
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function oneOf<T extends string>(value: unknown, allowed: readonly T[]): T | null {
  return allowed.find((entry) => entry === value) ?? null;
}

function bounded(value: unknown, min: number, max: number, integer = false): number | undefined | null {
  if (typeof value !== 'number' || !Number.isFinite(value) || value < min || value > max) return null;
  return integer ? Math.round(value) : value;
}

/**
 * Normalizes one untrusted style object. `null` means it is malformed: an
 * unknown key, an out-of-range number, a bad color or an unsupported enum.
 * An absent value is `{}` so callers can treat it uniformly.
 */
export function readElementStyle(value: unknown): ElementStyle | null {
  if (value === undefined) return {};
  if (!isRecord(value)) return null;
  if (Object.keys(value).some((key) => !ELEMENT_STYLE_KEY_SET.has(key))) return null;
  const style: ElementStyle = {};
  const color = (key: 'color' | 'background' | 'borderColor'): string | null | undefined => {
    const raw = value[key];
    if (raw === undefined) return undefined;
    if (typeof raw !== 'string' || !COLOR.test(raw)) return null;
    return raw;
  };
  const set = <K extends keyof ElementStyle>(key: K, next: ElementStyle[K] | null | undefined): boolean => {
    if (next === null) return false;
    if (next !== undefined) style[key] = next;
    return true;
  };
  if (!set('color', color('color'))) return null;
  if (!set('background', color('background'))) return null;
  if (!set('borderColor', color('borderColor'))) return null;
  if (!set('borderWidth', value.borderWidth === undefined ? undefined : bounded(value.borderWidth, 0, 8, true))) return null;
  if (!set('radius', value.radius === undefined ? undefined : bounded(value.radius, 0, 48, true))) return null;
  if (!set('fontSize', value.fontSize === undefined ? undefined : bounded(value.fontSize, 8, 96, true))) return null;
  if (!set('fontWeight', value.fontWeight === undefined ? undefined : bounded(value.fontWeight, 100, 900, true))) return null;
  if (!set('fontFamily', value.fontFamily === undefined ? undefined : oneOf(value.fontFamily, FONT_FAMILIES))) return null;
  if (!set('textAlign', value.textAlign === undefined ? undefined : oneOf(value.textAlign, TEXT_ALIGNS))) return null;
  if (!set('lineHeight', value.lineHeight === undefined ? undefined : bounded(value.lineHeight, 1, 3))) return null;
  if (!set('letterSpacing', value.letterSpacing === undefined ? undefined : bounded(value.letterSpacing, -2, 8))) return null;
  if (!set('padding', value.padding === undefined ? undefined : bounded(value.padding, 0, 48, true))) return null;
  if (value.shadow !== undefined) {
    if (typeof value.shadow !== 'boolean') return null;
    style.shadow = value.shadow;
  }
  return style;
}

/** CSS-ready properties for one normalized style. Only allow-listed values. */
export function elementStyleCss(style: ElementStyle | undefined): Record<string, string> {
  if (!style) return {};
  const css: Record<string, string> = {};
  if (style.color) css.color = style.color;
  if (style.background) css.background = style.background;
  if (style.borderColor) css.borderColor = style.borderColor;
  if (style.borderWidth !== undefined) {
    css.borderStyle = 'solid';
    css.borderWidth = `${style.borderWidth}px`;
  }
  if (style.radius !== undefined) css.borderRadius = `${style.radius}px`;
  if (style.fontSize !== undefined) css.fontSize = `${style.fontSize}px`;
  if (style.fontWeight !== undefined) css.fontWeight = String(style.fontWeight);
  if (style.fontFamily) css.fontFamily = FONT_FAMILY_CSS[style.fontFamily];
  if (style.textAlign) css.textAlign = style.textAlign;
  if (style.lineHeight !== undefined) css.lineHeight = String(style.lineHeight);
  if (style.letterSpacing !== undefined) css.letterSpacing = `${style.letterSpacing}px`;
  if (style.padding !== undefined) css.padding = `${style.padding}px`;
  if (style.shadow) css.textShadow = '0 1px 2px rgb(0 0 0 / 60%)';
  return css;
}
