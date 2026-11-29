export interface Delta {
  text: string;
  tone: 'up' | 'down' | 'flat' | 'none';
}

/**
 * The change of a metric against the previous same-length period, as the KPI card shows it.
 * `before` is null when there is no comparison period; `newLabel` is the (translated) word for growth from zero.
 * Values below zero are treated as zero, and a change under half a percent reads as unchanged.
 */
export function analyticsDelta(current: number, before: number | null, newLabel: string): Delta {
  const now = Math.max(0, current);
  if (before === null) return { text: '', tone: 'none' };
  const previous = Math.max(0, before);
  if (previous === 0 && now === 0) return { text: '—', tone: 'flat' };
  if (previous === 0) return { text: `▲ ${newLabel}`, tone: 'up' };
  const ratio = (now - previous) / previous;
  if (Math.abs(ratio) < 0.005) return { text: '=', tone: 'flat' };
  const percent = `${Math.abs(Math.round(ratio * 100))}%`;
  return ratio > 0 ? { text: `▲ ${percent}`, tone: 'up' } : { text: `▼ ${percent}`, tone: 'down' };
}
