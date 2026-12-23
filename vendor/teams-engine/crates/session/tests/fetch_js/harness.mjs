// Runs assets/fetch.js in node against a made-up Teams web localStorage and token endpoint.
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = dirname(fileURLToPath(import.meta.url));

export const pastExpiry = () => String(Math.floor(Date.now() / 1000) - 42_000);

// A signed-in user whose IC3 access token and refresh token both carry a past expiry.
export const staleUser = () => [
  ['msal.active-account-filters', JSON.stringify({ homeAccountId: 'user.tenant' })],
  ['msal.accesstoken', JSON.stringify({
    credentialType: 'AccessToken',
    tokenType: 'Bearer',
    homeAccountId: 'user.tenant',
    realm: 'tenant',
    clientId: '11111111-1111-1111-1111-111111111111',
    secret: 'stale-access',
    target: 'https://ic3.teams.office.com/Teams.AccessAsUser.All',
    expiresOn: pastExpiry(),
  })],
  ['msal.refreshtoken', JSON.stringify({
    credentialType: 'RefreshToken',
    homeAccountId: 'user.tenant',
    clientId: '11111111-1111-1111-1111-111111111111',
    secret: 'refresh-secret',
    expiresOn: pastExpiry(),
    lastUpdatedAt: String(Date.now() - 45_000 * 1000),
  })],
];

// Teams web's own auth state for that user, carrying the given state name.
export const teamsAuthState = (state) => [
  'tmp.auth.v1.user.tenant.UserAuthState.UserAuthState',
  JSON.stringify({ authState: state }),
];

// The token endpoint as AAD answers a refresh it will not serve.
export const tokenEndpointFails = (error, description) => async () => ({
  ok: false,
  status: 400,
  json: async () => ({ error, error_description: description }),
});

export async function acquire(entries, tokenEndpoint) {
  const asks = readFileSync(join(root, '../../assets/asks_for_sign_in.js'), 'utf8');
  const source = readFileSync(join(root, '../../assets/fetch.js'), 'utf8')
    .replace('__UNSEAL__', 'async () => []')
    .replace('__ASKS_FOR_SIGN_IN__', asks);
  const run = eval(source);
  const store = new Map(entries);
  globalThis.localStorage = {
    get length() { return store.size; },
    key(index) { return [...store.keys()][index] ?? null; },
    getItem(key) { return store.get(key) ?? null; },
  };
  globalThis.document = { visibilityState: 'visible', cookie: '' };
  globalThis.window = {};
  globalThis.fetch = async (url, options) => {
    if (String(url).includes('/oauth2/v2.0/token')) return tokenEndpoint(url, options);
    return { ok: true, status: 200, text: async () => '{}', headers: { get: () => null } };
  };
  return run({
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
}

export function expect(condition, message) {
  if (!condition) {
    console.error(message);
    process.exit(1);
  }
}
