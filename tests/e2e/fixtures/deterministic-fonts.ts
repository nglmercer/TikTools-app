/**
 * Pins the browser specs to one self-hosted sans and mono font.
 *
 * The application intentionally uses native system font families. That is the
 * right product behavior, but Linux distributions resolve the missing Windows
 * families differently: the screenshot baselines only stay comparable when the
 * fake-host browser uses fonts shipped with the test dependencies instead.
 * The override is scoped to these Playwright pages; production CSS is unchanged.
 */
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

import type { Page } from '@playwright/test';

const nodeRequire = createRequire(import.meta.url);

const FONT_ROUTE_BASE = '/__tiktools-e2e-fonts/';
const SANS_FAMILY = 'TikTools E2E Sans';
const MONO_FAMILY = 'TikTools E2E Mono';
const WEIGHTS = [400, 600, 700];
const SUBSETS = ['latin', 'latin-ext'];

const LATIN_RANGES = [
  'U+0000-00FF',
  'U+0131',
  'U+0152-0153',
  'U+02BB-02BC',
  'U+02C6',
  'U+02DA',
  'U+02DC',
  'U+0304',
  'U+0308',
  'U+0329',
  'U+2000-206F',
  'U+20AC',
  'U+2122',
  'U+2191',
  'U+2193',
  'U+2212',
  'U+2215',
  'U+FEFF',
  'U+FFFD',
].join(',');

const LATIN_EXT_RANGES = [
  'U+0100-02BA',
  'U+02BD-02C5',
  'U+02C7-02CC',
  'U+02CE-02D7',
  'U+02DD-02FF',
  'U+0304',
  'U+0308',
  'U+0329',
  'U+1D00-1DBF',
  'U+1E00-1E9F',
  'U+1EF2-1EFF',
  'U+2020',
  'U+20A0-20AB',
  'U+20AD-20C0',
  'U+2113',
  'U+2C60-2C7F',
  'U+A720-A7FF',
].join(',');

const fontFiles = new Map<string, string>();

for (const [packageName, prefix] of [
  ['@fontsource/noto-sans', 'noto-sans'],
  ['@fontsource/noto-sans-mono', 'noto-sans-mono'],
]) {
  for (const subset of SUBSETS) {
    for (const weight of WEIGHTS) {
      const file = `${prefix}-${subset}-${weight}-normal.woff2`;
      fontFiles.set(file, nodeRequire.resolve(`${packageName}/files/${file}`));
    }
  }
}

const fontBodies = new Map<string, Buffer>();

function fontBody(file: string): Buffer {
  const cached = fontBodies.get(file);
  if (cached) return cached;
  const body = readFileSync(file);
  fontBodies.set(file, body);
  return body;
}

function face(family: string, weight: number, file: string, unicodeRange: string): string {
  return `@font-face {
  font-family: '${family}';
  font-style: normal;
  font-weight: ${weight};
  font-display: block;
  src: url('${FONT_ROUTE_BASE}${file}') format('woff2');
  unicode-range: ${unicodeRange};
}`;
}

function familyFaces(family: string, prefix: string): string[] {
  const faces: string[] = [];
  for (const weight of WEIGHTS) {
    faces.push(face(family, weight, `${prefix}-latin-${weight}-normal.woff2`, LATIN_RANGES));
    faces.push(face(family, weight, `${prefix}-latin-ext-${weight}-normal.woff2`, LATIN_EXT_RANGES));
  }
  return faces;
}

/** Routes the pinned font files and overrides the app's font tokens in every frame. */
export async function installDeterministicFonts(page: Page): Promise<void> {
  await page.route(
    (url) => url.pathname.startsWith(FONT_ROUTE_BASE),
    async (route) => {
      const pathname = new URL(route.request().url()).pathname;
      const name = pathname.slice(FONT_ROUTE_BASE.length);
      const file = fontFiles.get(name);
      if (!file) {
        await route.fulfill({
          status: 404,
          contentType: 'text/plain',
          headers: { 'access-control-allow-origin': '*' },
          body: 'e2e font not found',
        });
        return;
      }
      await route.fulfill({
        status: 200,
        contentType: 'font/woff2',
        headers: {
          'access-control-allow-origin': '*',
          'cache-control': 'public, immutable, max-age=31536000',
        },
        body: fontBody(file),
      });
    },
  );

  const css = [
    ...familyFaces(SANS_FAMILY, 'noto-sans'),
    ...familyFaces(MONO_FAMILY, 'noto-sans-mono'),
    `:root {
  --font-family: '${SANS_FAMILY}', sans-serif !important;
  --font-family-mono: '${MONO_FAMILY}', monospace !important;
}
body,
button,
input,
select,
textarea {
  font-family: '${SANS_FAMILY}', sans-serif;
}
code,
pre,
kbd,
samp {
  font-family: '${MONO_FAMILY}', monospace;
}`,
  ].join('\n');

  await page.addInitScript((fontCss) => {
    const attach = (): boolean => {
      const root = document.head ?? document.documentElement;
      if (!root) return false;
      const style = document.createElement('style');
      style.id = 'tiktools-e2e-fonts';
      style.textContent = fontCss;
      root.appendChild(style);
      return true;
    };
    if (attach()) return;
    const observer = new MutationObserver(() => {
      if (attach()) observer.disconnect();
    });
    observer.observe(document, { childList: true, subtree: true });
  }, css);
}

/** Fails loudly when the override or one routed font did not reach the document. */
export async function waitForDeterministicFonts(page: Page): Promise<void> {
  await page.evaluate(
    async ({ sans, mono }) => {
      const rootStyle = getComputedStyle(document.documentElement);
      const missing: string[] = [];
      if (!rootStyle.getPropertyValue('--font-family').includes(sans)) missing.push(`${sans} token`);
      if (!rootStyle.getPropertyValue('--font-family-mono').includes(mono)) missing.push(`${mono} token`);
      for (const family of [sans, mono]) {
        const loaded = await document.fonts.load(`13px "${family}"`, 'TikTools');
        if (loaded.length === 0) missing.push(`${family} file`);
      }
      if (missing.length > 0) throw new Error(`Deterministic e2e fonts unavailable: ${missing.join(', ')}`);
    },
    { sans: SANS_FAMILY, mono: MONO_FAMILY },
  );
}
