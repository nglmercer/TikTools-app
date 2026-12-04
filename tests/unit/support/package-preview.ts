import type { PackagePreview } from '../../../src/web/entities/plugin-package/api/package-types.ts';
import { PLUGIN_ID } from '../../shared/index.ts';

/** A complete package preview matching the wire shape; override only what a test cares about. */
export function packagePreview(overrides: Partial<PackagePreview> = {}): PackagePreview {
  return {
    id: PLUGIN_ID.acmeTts,
    name: 'Acme TTS',
    version: '1.1.0',
    runtime: 'plugin',
    securityModel: 'trusted',
    permissions: ['http'],
    capabilities: ['tts'],
    size: 1024,
    digest: 'sha256:demo',
    origin: { kind: 'registry', registry: 'official', url: 'https://example.test/acme.tts' },
    signature: { status: 'verified', publisher: 'Acme' },
    change: 'update',
    installedVersion: '1.0.0',
    permissionDiff: {
      addedPermissions: ['http'],
      removedPermissions: [],
      addedCapabilities: [],
      removedCapabilities: [],
    },
    requiresSideloadConsent: true,
    requiresAppRestart: false,
    metadata: { publisher: 'Acme', categories: ['audio'] },
    changelog: 'Bug fixes',
    consentToken: 'token-2',
    ...overrides,
  };
}
