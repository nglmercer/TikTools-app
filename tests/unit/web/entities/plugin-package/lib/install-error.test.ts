import { describe, expect, it } from 'vitest';
import type { InstallError, PackagePreview } from '../../../../../../src/web/entities/plugin-package/api/package-types.ts';
import { isPackagePreview, reviewFromError } from '../../../../../../src/web/entities/plugin-package/lib/install-error.ts';
import { PLUGIN_ID } from '../../../../../shared/index.ts';

const preview: PackagePreview = {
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
  permissionDiff: { addedPermissions: ['http'], removedPermissions: [], addedCapabilities: [], removedCapabilities: [] },
  requiresSideloadConsent: true,
  metadata: { publisher: 'Acme', categories: ['audio'] },
  changelog: 'Bug fixes',
  consentToken: 'token-2',
};

describe('isPackagePreview', () => {
  it('accepts a complete preview and a minimal one', () => {
    expect(isPackagePreview(preview)).toBe(true);
    const { description: _d, icon: _i, installedVersion: _v, changelog: _c, requiresAppRestart: _r, ...minimal } = preview;
    expect(isPackagePreview(minimal)).toBe(true);
  });

  it('rejects values that are not plain records', () => {
    for (const value of [null, undefined, 'preview', 42, [], true]) {
      expect(isPackagePreview(value)).toBe(false);
    }
  });

  it('rejects missing or mistyped required scalars', () => {
    expect(isPackagePreview({ ...preview, id: '' })).toBe(false);
    expect(isPackagePreview({ ...preview, name: 7 })).toBe(false);
    expect(isPackagePreview({ ...preview, version: undefined })).toBe(false);
    expect(isPackagePreview({ ...preview, size: '1024' })).toBe(false);
    expect(isPackagePreview({ ...preview, digest: null })).toBe(false);
    expect(isPackagePreview({ ...preview, consentToken: 9 })).toBe(false);
    expect(isPackagePreview({ ...preview, requiresSideloadConsent: 'yes' })).toBe(false);
    expect(isPackagePreview({ ...preview, permissions: 'http' })).toBe(false);
    expect(isPackagePreview({ ...preview, capabilities: [1, 2] })).toBe(false);
  });

  it('rejects unknown enum discriminants', () => {
    expect(isPackagePreview({ ...preview, securityModel: 'yolo' })).toBe(false);
    expect(isPackagePreview({ ...preview, change: 'sidegrade' })).toBe(false);
    expect(isPackagePreview({ ...preview, origin: { kind: 'ftp' } })).toBe(false);
    expect(isPackagePreview({ ...preview, signature: { status: 'bogus' } })).toBe(false);
    expect(isPackagePreview({ ...preview, incompatibility: { kind: 'widget' } })).toBe(false);
  });

  it('rejects malformed nested states', () => {
    expect(isPackagePreview({ ...preview, origin: 'registry' })).toBe(false);
    expect(isPackagePreview({ ...preview, signature: null })).toBe(false);
    expect(isPackagePreview({ ...preview, signature: { status: 'verified', publisher: 3 } })).toBe(false);
    expect(isPackagePreview({ ...preview, permissionDiff: { addedPermissions: ['http'] } })).toBe(false);
    expect(isPackagePreview({ ...preview, metadata: [] })).toBe(false);
    expect(isPackagePreview({ ...preview, requiresAppRestart: 'soon' })).toBe(false);
    expect(isPackagePreview({ ...preview, description: 12 })).toBe(false);
  });
});

describe('reviewFromError', () => {
  const consentError = (details: unknown): InstallError => ({ code: 'consent-required', message: 'review', details });

  it('returns the preview only for consent-required errors with a valid payload', () => {
    expect(reviewFromError(consentError(preview))).toEqual(preview);
    expect(reviewFromError(consentError({ id: 'partial' }))).toBeNull();
    expect(reviewFromError(consentError(null))).toBeNull();
  });

  it('ignores other error codes and missing details', () => {
    expect(reviewFromError({ code: 'incompatible', message: 'no build', details: preview })).toBeNull();
    expect(reviewFromError({ code: 'consent-required', message: 'review' })).toBeNull();
  });
});
