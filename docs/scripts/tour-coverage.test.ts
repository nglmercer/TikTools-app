import { expect, test } from 'bun:test';
import { docLocales } from '../locales.ts';
import { demoTutorialIds } from '../../src/web/demo/tours.ts';
import { tourCoverageErrors } from './tour-coverage.ts';

const complete = () => new Map(docLocales.map(locale => [locale, new Set(demoTutorialIds)]));

test('accepts every demo tour in every language', () => {
  expect(tourCoverageErrors(complete())).toEqual([]);
});

test('reports every missing ID when the last embed disappears from a language', () => {
  const embedded = complete();
  embedded.delete('ja');
  const errors = tourCoverageErrors(embedded);
  expect(errors).toHaveLength(demoTutorialIds.length);
  for (const id of demoTutorialIds) {
    expect(errors).toContainEqual(expect.stringContaining(`ja: guided tour ${id} `));
  }
});

test('reports just the missing tour and its language', () => {
  const embedded = complete();
  const [id] = demoTutorialIds;
  if (!id) throw new Error('Expected a demo tour');
  embedded.get('fr')?.delete(id);
  expect(tourCoverageErrors(embedded)).toEqual([expect.stringContaining(`fr: guided tour ${id} `)]);
});
