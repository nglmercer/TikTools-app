import { expect, it } from 'vitest';
import {
  developmentPluginBuildProfile,
  RELEASE_DEVELOPMENT_PLUGINS_ENV,
} from '../../../scripts/lib/dev-plugin-sources.ts';

it('stages textintel and moderation as release by default, ordinary plugins as debug', () => {
  expect(developmentPluginBuildProfile('textintel', {})).toBe('release');
  expect(developmentPluginBuildProfile('moderation', {})).toBe('release');
  expect(developmentPluginBuildProfile('tiktools.twitch', {})).toBe('debug');
  expect(developmentPluginBuildProfile('tiktools.event-gateway', {})).toBe('debug');
  expect(developmentPluginBuildProfile('tts', {})).toBe('debug');
});

it('lets the env override replace the release set exactly', () => {
  const only = { [RELEASE_DEVELOPMENT_PLUGINS_ENV]: 'tts, textintel' };
  expect(developmentPluginBuildProfile('tts', only)).toBe('release');
  expect(developmentPluginBuildProfile('textintel', only)).toBe('release');
  expect(developmentPluginBuildProfile('moderation', only)).toBe('debug');

  // An explicitly empty override disables release staging entirely.
  const empty = { [RELEASE_DEVELOPMENT_PLUGINS_ENV]: '' };
  expect(developmentPluginBuildProfile('textintel', empty)).toBe('debug');
  expect(developmentPluginBuildProfile('moderation', empty)).toBe('debug');
});
