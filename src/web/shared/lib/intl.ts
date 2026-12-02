import { normalizeLocale } from '../i18n/supported-locales.ts';

const INTL_LOCALES = new Map<string, string>([
  ['en', 'en-US'],
  ['es', 'es-ES'],
  ['pt', 'pt-BR'],
  ['fr', 'fr-FR'],
  ['zh', 'zh-CN'],
  ['ja', 'ja-JP'],
]);

export function intlLocale(locale: string): string {
  return INTL_LOCALES.get(normalizeLocale(locale) ?? 'en') ?? 'en-US';
}

// Intl constructor calls cost ~90us each while the instances are immutable,
// so formatting through a cached instance is spec-equivalent to the
// construct-and-format behavior of the toLocale*String methods.
const numberFormatters = new Map<string, Intl.NumberFormat>();
const dateTimeFormatters = new Map<string, Intl.DateTimeFormat>();

export function cachedNumberFormat(locale: string, options: Intl.NumberFormatOptions = {}): Intl.NumberFormat {
  const key = `${intlLocale(locale)}:${JSON.stringify(options)}`;
  let formatter = numberFormatters.get(key);
  if (!formatter) {
    formatter = new Intl.NumberFormat(intlLocale(locale), options);
    numberFormatters.set(key, formatter);
  }
  return formatter;
}

export function cachedDateTimeFormat(locale: string, options: Intl.DateTimeFormatOptions): Intl.DateTimeFormat {
  const key = `${intlLocale(locale)}:${JSON.stringify(options)}`;
  let formatter = dateTimeFormatters.get(key);
  if (!formatter) {
    formatter = new Intl.DateTimeFormat(intlLocale(locale), options);
    dateTimeFormatters.set(key, formatter);
  }
  return formatter;
}

export function formatCount(value: number, locale: string): string {
  return cachedNumberFormat(locale).format(Math.round(value));
}

export function formatDate(timestamp: number, locale: string): string {
  if (!timestamp) return '';
  return cachedDateTimeFormat(locale, {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
  }).format(timestamp);
}
