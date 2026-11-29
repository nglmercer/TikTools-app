import { afterEach, describe, expect, it } from 'vitest';
import { activateLocale, i18n, supportedLocales } from '@/shared/i18n/i18n.ts';
import { controlLabels, scalarControls } from '../../../../../../src/web/features/edit-overlay-design/lib/design-controls.ts';

const controlsWithOwnId = scalarControls(controlLabels((id) => id));

afterEach(async () => {
  await activateLocale('en');
});

describe('design control labels', () => {
  it.each(Object.entries(controlsWithOwnId))('gives the %s control its label instead of leaving it undefined', (id, control) => {
    expect(control.label).toBe(id);
  });

  it('includes the motion controls the inspector lists in its motion group', () => {
    expect(Object.keys(controlsWithOwnId)).toEqual(
      expect.arrayContaining(['motionPreset', 'motionEnterMs', 'motionExitMs', 'motionEasing', 'motionStaggerMs']),
    );
  });

  it.each(supportedLocales)('%s translates every control label', async (locale) => {
    await activateLocale(locale);
    const blank = Object.keys(controlsWithOwnId).filter((id) => i18n.global.t(`overlays.editor.controls.${id}`).trim() === '');
    expect(blank).toEqual([]);
  });
});
