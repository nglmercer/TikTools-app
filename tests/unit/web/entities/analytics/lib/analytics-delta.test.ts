import { describe, expect, it } from 'vitest';
import { analyticsDelta } from '../../../../../../src/web/entities/analytics/lib/analytics-delta.ts';

const NEW = 'new';

describe('analyticsDelta', () => {
  it('shows nothing when there is no previous period to compare with', () => {
    expect(analyticsDelta(50, null, NEW)).toEqual({ text: '', tone: 'none' });
  });

  it('shows a flat dash when the metric is zero in both periods', () => {
    expect(analyticsDelta(0, 0, NEW)).toEqual({ text: '—', tone: 'flat' });
  });

  it('labels growth from zero as new instead of dividing by zero', () => {
    expect(analyticsDelta(7, 0, NEW)).toEqual({ text: '▲ new', tone: 'up' });
  });

  it('reports the rounded percentage of an increase and a decrease', () => {
    expect(analyticsDelta(150, 100, NEW)).toEqual({ text: '▲ 50%', tone: 'up' });
    expect(analyticsDelta(25, 100, NEW)).toEqual({ text: '▼ 75%', tone: 'down' });
  });

  it('reads a change under half a percent as unchanged', () => {
    expect(analyticsDelta(1002, 1000, NEW)).toEqual({ text: '=', tone: 'flat' });
    expect(analyticsDelta(1000, 1000, NEW)).toEqual({ text: '=', tone: 'flat' });
  });

  it('treats negative totals as zero on either side', () => {
    expect(analyticsDelta(-5, 0, NEW)).toEqual({ text: '—', tone: 'flat' });
    expect(analyticsDelta(10, -3, NEW)).toEqual({ text: '▲ new', tone: 'up' });
  });
});
