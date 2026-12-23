// A stale IC3 access token whose refresh token carries the same past expiresOn
// must still be offered to the token endpoint. The live cache stamps that
// expiry from the access token, so skipping it yields "no fresh token" with
// no refresh error.

import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = dirname(fileURLToPath(import.meta.url));
const asks = readFileSync(join(root, '../assets/asks_for_sign_in.js'), 'utf8');
const source = readFileSync(join(root, '../assets/fetch.js'), 'utf8')
  .replace('__UNSEAL__', 'async () => []')
  .replace('__ASKS_FOR_SIGN_IN__', asks);
const acquire = eval(source);

const past = String(Math.floor(Date.now() / 1000) - 42_000);
const store = new Map([
  ['msal.active-account-filters', JSON.stringify({ homeAccountId: 'user.tenant' })],
  ['msal.accesstoken', JSON.stringify({
    credentialType: 'AccessToken',
    tokenType: 'Bearer',
    homeAccountId: 'user.tenant',
    realm: 'tenant',
    clientId: '11111111-1111-1111-1111-111111111111',
    secret: 'stale-access',
    target: 'https://ic3.teams.office.com/Teams.AccessAsUser.All',
    expiresOn: past,
  })],
  ['msal.refreshtoken', JSON.stringify({
    credentialType: 'RefreshToken',
    homeAccountId: 'user.tenant',
    clientId: '11111111-1111-1111-1111-111111111111',
    secret: 'refresh-secret',
    expiresOn: past,
    lastUpdatedAt: String(Date.now() - 45_000 * 1000),
  })],
]);

globalThis.localStorage = {
  get length() { return store.size; },
  key(index) { return [...store.keys()][index] ?? null; },
  getItem(key) { return store.get(key) ?? null; },
};
globalThis.document = { visibilityState: 'visible', cookie: '' };
globalThis.window = {};

const calls = [];
globalThis.fetch = async (url) => {
  const target = String(url);
  calls.push(target);
  if (target.includes('/oauth2/v2.0/token')) {
    return {
      ok: true,
      status: 200,
      json: async () => ({
        access_token: 'renewed-access',
        expires_in: 3600,
        scope: 'https://ic3.teams.office.com/Teams.AccessAsUser.All',
      }),
    };
  }
  return {
    ok: true,
    status: 200,
    text: async () => '{}',
    headers: { get: () => null },
  };
};

const outcome = await acquire({
  requests: [{
    method: 'GET',
    url: 'https://ic3.teams.office.com/v1/users/ME/conversations',
    headers: {},
    anonymous: false,
  }],
  resource: 'https://ic3.teams.office.com',
  scope: 'Teams.AccessAsUser.All',
  marginMs: 120_000,
  concurrency: 1,
  maxBytes: 1000,
  forceRefresh: false,
  nestedApp: null,
  tenant: null,
});

const refreshed = calls.some((url) => url.includes('/oauth2/v2.0/token'));
if (!refreshed || !outcome.results) {
  const page = outcome.page
    ? `page ${outcome.page.visibility}, ${outcome.page.plain} plain / ${outcome.page.sealed} sealed cache entries (${outcome.page.opened} opened)`
    : 'no page';
  console.error(`no fresh token for https://ic3.teams.office.com/Teams.AccessAsUser.All [${page}]`);
  console.error(`token endpoint called: ${refreshed}`);
  process.exit(1);
}

if (outcome.results[0].status !== 200) {
  console.error(`chat request status ${outcome.results[0].status}`);
  process.exit(1);
}
