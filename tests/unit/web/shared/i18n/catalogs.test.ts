import { afterEach, describe, expect, it, vi } from 'vitest';
import { activateLocale, i18n, supportedLocales, type Locale } from '../../../../../src/web/shared/i18n/i18n.ts';
import { BUILTIN_EVENT_TYPES } from '../../../../../src/automation/contracts/events.ts';
import { triggerMessageKey } from '../../../../../src/web/entities/automation/lib/automation-records.ts';
import english from '../../../../../src/web/shared/i18n/locales/en.ts';
import { defined } from '../../../../shared/index.ts';

type Tree = { [key: string]: string | Tree };

const catalogs: Record<Locale, () => Promise<{ default: Tree }>> = {
  en: () => import('../../../../../src/web/shared/i18n/locales/en.ts'),
  es: () => import('../../../../../src/web/shared/i18n/locales/es.ts'),
  pt: () => import('../../../../../src/web/shared/i18n/locales/pt.ts'),
  fr: () => import('../../../../../src/web/shared/i18n/locales/fr.ts'),
  zh: () => import('../../../../../src/web/shared/i18n/locales/zh.ts'),
  ja: () => import('../../../../../src/web/shared/i18n/locales/ja.ts'),
};

function flatten(tree: Tree, prefix = ''): Map<string, string> {
  const leaves = new Map<string, string>();
  for (const [key, value] of Object.entries(tree)) {
    const path = `${prefix}${key}`;
    if (typeof value === 'string') leaves.set(path, value);
    else for (const [leafKey, leafValue] of flatten(value, `${path}.`)) leaves.set(leafKey, leafValue);
  }
  return leaves;
}

const placeholders = (message: string): string[] => [...message.matchAll(/\{(\w+)\}/g)].map((match) => defined(match[1])).sort();
const compilerSyntax = /[{}@|]/;

afterEach(async () => {
  await activateLocale('en');
});

describe('message catalogs', () => {
  it.each(supportedLocales)('%s ships the English keys, placeholder occurrences and plural forms', async (locale) => {
    const reference = flatten(english);
    const catalog = flatten((await catalogs[locale]()).default);
    expect([...catalog.keys()].sort(), `${locale} catalog keys`).toEqual([...reference.keys()].sort());
    for (const [key, source] of reference) {
      const translated = defined(catalog.get(key));
      expect(placeholders(translated), `${locale}: ${key}`).toEqual(placeholders(source));
      expect(translated.split('|').length, `${locale} plural forms: ${key}`).toBe(source.split('|').length);
    }
  });

  it.each(supportedLocales)('%s labels every built-in automation trigger', async (locale) => {
    const catalog = flatten((await catalogs[locale]()).default);
    for (const trigger of BUILTIN_EVENT_TYPES) {
      const key = triggerMessageKey(trigger);
      expect(catalog.get(key), `${locale}: ${key}`).toBeTruthy();
    }
  });

  it.each(supportedLocales)('%s compiles every message with compiler syntax', async (locale) => {
    const catalog = flatten((await catalogs[locale]()).default);
    const keys = [...flatten(english).keys()].filter((key) => compilerSyntax.test(defined(catalog.get(key))));
    const errors: string[] = [];
    let current = '';
    // Vue-i18n can report a compiler error and return the raw message instead of
    // throwing. Catch that failure as well, especially unescaped @ and braces.
    const logger = vi.spyOn(console, 'error').mockImplementation((...args: unknown[]) => errors.push(`${current}: ${args.map(String).join(' ')}`));
    try {
      await activateLocale(locale);
      for (const key of keys) {
        current = `${locale}:${key}`;
        expect(() => i18n.global.t(key, { count: 1, ms: 1, attempt: 1, max: 5 })).not.toThrow();
      }
      expect(errors).toEqual([]);
    } finally { logger.mockRestore(); }
  });
});
