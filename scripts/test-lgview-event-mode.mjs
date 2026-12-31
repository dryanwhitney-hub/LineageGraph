import assert from 'node:assert/strict';
import {
  normalizeCachePolicy,
  isLgviewExpired,
  resolveEffectiveCachePolicy,
  resolveEffectiveExpiresAt,
  encryptLgviewPayload,
  serializeLgviewEnvelope,
  parseLgviewEnvelope,
  decryptLgviewEnvelope,
} from '../src/viewer/shared/lgviewFormat.ts';

function makeBasePayload(overrides = {}) {
  return {
    meta: {
      treeId: 'lg_test_event',
      titleDe: 'Familientreffen Test',
      titleEn: 'Reunion Test',
      defaultLang: 'de',
      exportDateIso: '2026-09-01',
      appVersion: '0.3.5',
      privacyLevel: 'full',
      filteredLivingCount: 0,
      creatorName: 'Host',
      creatorEmail: 'host@example.com',
      creatorPhone: '',
      enableFeedbackForm: true,
      viewerBaseUrl: 'https://example.com/viewer/',
      ...overrides,
    },
    rootNode: {
      id: '@I1@',
      henry_code: '1',
      name: 'Anna Muster',
      first_name: 'Anna',
      last_name: 'Muster',
      sex: 'F',
      branch: 'Ahnin',
      generation: 1,
      birth_date: '1900',
      birth_place: 'Berlin',
      baptism_date: '',
      baptism_place: '',
      death_date: '1980',
      death_place: 'Berlin',
      occupation: '',
      religion: '',
      residence: '',
      notes: '',
      father: '',
      mother: '',
      spouses: [],
      path_stopped: false,
      continued_code: '',
      continued_name: '',
      children: [],
    },
    branches: [],
  };
}

// 1. normalizeCachePolicy
assert.equal(normalizeCachePolicy('persistent'), 'persistent');
assert.equal(normalizeCachePolicy('until_expiry'), 'until_expiry');
assert.equal(normalizeCachePolicy('ram_only'), 'ram_only');
assert.equal(normalizeCachePolicy('unknown'), 'persistent');
assert.equal(normalizeCachePolicy(undefined), 'persistent');
assert.equal(normalizeCachePolicy(null), 'persistent');

// 2. isLgviewExpired
const now = Date.parse('2026-09-10T12:00:00.000Z');
assert.equal(isLgviewExpired(undefined, now), false);
assert.equal(isLgviewExpired('', now), false);
assert.equal(isLgviewExpired('not-a-date', now), false);
assert.equal(isLgviewExpired('2026-09-10T12:00:01.000Z', now), false);
assert.equal(isLgviewExpired('2026-09-10T11:59:59.000Z', now), true);

// 3. Tamper resistance: envelope cannot downgrade encrypted cachePolicy
assert.equal(
  resolveEffectiveCachePolicy({ cachePolicy: 'ram_only' }, { cachePolicy: 'persistent' }),
  'ram_only'
);
assert.equal(
  resolveEffectiveCachePolicy({ cachePolicy: 'until_expiry' }, { cachePolicy: 'persistent' }),
  'until_expiry'
);
assert.equal(
  resolveEffectiveCachePolicy({ cachePolicy: 'persistent' }, { cachePolicy: 'ram_only' }),
  'ram_only'
);
assert.equal(resolveEffectiveCachePolicy({}, {}), 'persistent');

// 4. Tamper resistance: envelope cannot extend encrypted expiresAtIso
const earlier = '2026-09-12T23:59:00.000Z';
const later = '2099-01-01T00:00:00.000Z';
assert.equal(
  resolveEffectiveExpiresAt({ expiresAtIso: earlier }, { expiresAtIso: later }),
  earlier
);
assert.equal(
  resolveEffectiveExpiresAt({ expiresAtIso: later }, { expiresAtIso: earlier }),
  earlier
);
assert.equal(
  resolveEffectiveExpiresAt({ expiresAtIso: earlier }, undefined),
  earlier
);
assert.equal(resolveEffectiveExpiresAt({}, {}), undefined);

// 5. Full WebCrypto round-trip: until_expiry
{
  const expIso = '2026-09-14T21:59:00.000Z';
  const payload = makeBasePayload({
    cachePolicy: 'until_expiry',
    expiresAtIso: expIso,
    eventModeLabel: 'Familientreffen 2026',
  });
  const env = await encryptLgviewPayload(payload, 'Atlas-Cedar-421');
  assert.equal(env.cachePolicy, 'until_expiry');
  assert.equal(env.expiresAtIso, expIso);
  assert.equal(env.eventModeLabel, 'Familientreffen 2026');

  const roundTripEnv = parseLgviewEnvelope(serializeLgviewEnvelope(env));
  // Simulate attacker tampering with unencrypted header to remove expiry/policy
  const tampered = { ...roundTripEnv };
  delete tampered.cachePolicy;
  tampered.expiresAtIso = later;

  const { payload: decrypted } = await decryptLgviewEnvelope(tampered, 'Atlas-Cedar-421');
  assert.equal(decrypted.meta.cachePolicy, 'until_expiry');
  assert.equal(decrypted.meta.expiresAtIso, expIso);
  assert.equal(decrypted.meta.eventModeLabel, 'Familientreffen 2026');
  assert.equal(resolveEffectiveCachePolicy(decrypted.meta, tampered), 'until_expiry');
  assert.equal(resolveEffectiveExpiresAt(decrypted.meta, tampered), expIso);
  assert.equal(
    isLgviewExpired(resolveEffectiveExpiresAt(decrypted.meta, tampered), Date.parse('2026-09-15T00:00:00.000Z')),
    true
  );
}

// 6. Full WebCrypto round-trip: ram_only
{
  const payload = makeBasePayload({
    cachePolicy: 'ram_only',
    eventModeLabel: 'Strenger Event-Test',
  });
  const env = await encryptLgviewPayload(payload, 'Coral-River-777');
  assert.equal(env.cachePolicy, 'ram_only');
  assert.equal(env.expiresAtIso, undefined);

  const tampered = { ...env, cachePolicy: 'persistent' };
  const { payload: decrypted } = await decryptLgviewEnvelope(tampered, 'Coral-River-777');
  assert.equal(decrypted.meta.cachePolicy, 'ram_only');
  assert.equal(resolveEffectiveCachePolicy(decrypted.meta, tampered), 'ram_only');
}

// 7. Standard persistent export omits optional cachePolicy field on envelope
{
  const payload = makeBasePayload({ cachePolicy: 'persistent' });
  const env = await encryptLgviewPayload(payload, 'Maple-North-123');
  assert.equal('cachePolicy' in env, false);
  assert.equal('expiresAtIso' in env, false);
}

console.log('✓ All WP 1 lgview event-mode & tamper-resistance tests passed!');
