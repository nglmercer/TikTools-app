import { docLocales } from '../locales.ts';
import { demoTutorialIds } from '../../src/web/demo/tours.ts';

export function tourCoverageErrors(embedded: ReadonlyMap<string, ReadonlySet<string>>): string[] {
  const errors: string[] = [];
  for (const locale of docLocales) {
    const ids = embedded.get(locale);
    for (const id of demoTutorialIds) {
      if (!ids?.has(id)) errors.push(`${locale}: guided tour ${id} is not embedded in any article (add a <TourFrame id="${id}">)`);
    }
  }
  return errors;
}
