import { ControlCallError, errorMessage } from '@/shared/api/control-client.ts';
import type { InstallError, InstallErrorCode, PackagePreview } from '../api/package-types.ts';
import { isPlainRecord, isRecord } from '@/shared/api/control-wire.ts';

const CODES: readonly InstallErrorCode[] = [
  'already-installed',
  'not-installed',
  'not-found',
  'no-compatible-release',
  'download-failed',
  'digest-mismatch',
  'signature-required',
  'signature-invalid',
  'untrusted-publisher',
  'revoked',
  'invalid-package',
  'incompatible',
  'consent-required',
  'downgrade-blocked',
  'busy',
  'cancelled',
  'io-error',
  'unsupported',
];

export function isInstallErrorCode(value: unknown): value is InstallErrorCode {
  return typeof value === 'string' && (CODES as readonly string[]).includes(value);
}

export function asInstallError(value: unknown): InstallError | null {
  if (!isRecord(value) || !isInstallErrorCode(value.code) || typeof value.message !== 'string') return null;
  return { code: value.code, message: value.message, details: value.details };
}

export function installErrorOf(failure: unknown): InstallError | null {
  if (failure instanceof ControlCallError) return asInstallError(failure.data);
  return null;
}

export function installFailure(failure: unknown): InstallError {
  return installErrorOf(failure) ?? { code: 'unsupported', message: errorMessage(failure) };
}

const SECURITY_MODELS = ['trusted', 'isolated', 'sandboxed'] as const;
const CHANGE_KINDS = ['install', 'update', 'reinstall', 'downgrade'] as const;
const SIGNATURE_STATUSES = ['verified', 'unsigned', 'untrusted'] as const;
const ORIGIN_KINDS = ['registry', 'url', 'file', 'builtin', 'development', 'adopted'] as const;
const INCOMPATIBILITY_KINDS = ['schema', 'protocol', 'abi', 'host-version', 'target', 'runtime'] as const;

const oneOf = (list: readonly string[], value: unknown): boolean => typeof value === 'string' && list.includes(value);
const optionalString = (value: unknown): boolean => value === undefined || typeof value === 'string';
const stringArray = (value: unknown): value is string[] => Array.isArray(value) && value.every((entry) => typeof entry === 'string');

function isSignatureState(value: unknown): boolean {
  return isPlainRecord(value) && oneOf(SIGNATURE_STATUSES, value.status) &&
    optionalString(value.publisher) && optionalString(value.keyId) && optionalString(value.source) && optionalString(value.reason);
}

function isPermissionDiff(value: unknown): boolean {
  return isPlainRecord(value) && stringArray(value.addedPermissions) && stringArray(value.removedPermissions) &&
    stringArray(value.addedCapabilities) && stringArray(value.removedCapabilities);
}

/**
 * Structural check for a host-sent `PackagePreview` (inspect response or a
 * consent-required error's details). Required scalars, enum discriminants and
 * array shapes are verified; optional nested metadata is checked shallowly —
 * the same trust level the host contract gives the payload.
 */
export function isPackagePreview(value: unknown): value is PackagePreview {
  if (!isPlainRecord(value)) return false;
  if (typeof value.id !== 'string' || !value.id || typeof value.name !== 'string' || !value.name ||
      typeof value.version !== 'string' || !value.version || typeof value.runtime !== 'string' || !value.runtime ||
      typeof value.size !== 'number' || typeof value.digest !== 'string' || typeof value.consentToken !== 'string' ||
      !oneOf(SECURITY_MODELS, value.securityModel) || !oneOf(CHANGE_KINDS, value.change) ||
      !stringArray(value.permissions) || !stringArray(value.capabilities) ||
      typeof value.requiresSideloadConsent !== 'boolean') return false;
  if (!optionalString(value.description) || !optionalString(value.icon) || !optionalString(value.installedVersion) ||
      !optionalString(value.changelog) || !(value.requiresAppRestart === undefined || typeof value.requiresAppRestart === 'boolean')) return false;
  if (!isPlainRecord(value.origin) || !oneOf(ORIGIN_KINDS, value.origin.kind)) return false;
  if (!isSignatureState(value.signature) || !isPermissionDiff(value.permissionDiff) || !isPlainRecord(value.metadata)) return false;
  if (value.incompatibility !== undefined &&
      (!isPlainRecord(value.incompatibility) || !oneOf(INCOMPATIBILITY_KINDS, value.incompatibility.kind))) return false;
  return true;
}

export function reviewFromError(error: InstallError): PackagePreview | null {
  if (error.code !== 'consent-required' || !isRecord(error.details)) return null;
  return isPackagePreview(error.details) ? error.details : null;
}

export function installErrorKey(code: InstallErrorCode): string {
  return `packages.errors.${code}`;
}
