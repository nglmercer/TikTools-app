import { test } from 'node:test';
import assert from 'node:assert/strict';
import { verifyProviderGraph } from '../../../scripts/verify-tls-providers.mjs';

const aws = `tiktools-tls v4.7.0 (/app)|aws-lc-rs
rustls v0.23.49|std,tls12,aws-lc-rs,aws_lc_rs
rustls v0.23.49|std,tls12,aws-lc-rs,aws_lc_rs (*)
aws-lc-rs v1.19.0|
ring v0.17.14|`;
const ring = `tiktools-tls v4.7.0 (/app)|ring
rustls v0.23.49|std,tls12,ring
ring v0.17.14|`;

test('checks isolated providers and ignores unrelated ring uses and duplicate tree rows', () => {
  assert.doesNotThrow(() => verifyProviderGraph(aws, 'aws-lc-rs'));
  assert.doesNotThrow(() => verifyProviderGraph(ring, 'ring'));
});

test('rejects missing, mixed and multiple versions of the rustls provider', () => {
  assert.throws(() => verifyProviderGraph(aws, 'ring'), /only ring/);
  assert.throws(() => verifyProviderGraph(ring.replace(',ring', ',ring,aws_lc_rs'), 'ring'), /only ring/);
  assert.throws(() => verifyProviderGraph(ring.replace('tls12,ring', 'tls12'), 'ring'), /only ring/);
  assert.throws(() => verifyProviderGraph(`${ring}\nrustls v0.22.1|ring`, 'ring'), /only ring/);
});

test('rejects transitive AWS-LC packages in the ring-only binary graph', () => {
  assert.throws(() => verifyProviderGraph(`${ring}\naws-lc-sys v0.41.0|`, 'ring'), /includes an AWS-LC package/);
});
