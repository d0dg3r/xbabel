import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';

const script = readFileSync(new URL('../assets/personal_cookie_fetch.js', import.meta.url), 'utf8');
const AsyncFunction = (async () => {}).constructor;
const OBJECT = 'https://eu-api.asm.skype.com/v1/objects/0-weu-d1-abc/views/original';

const token = (target, secret) => JSON.stringify({
  credentialType: 'AccessToken', tokenType: 'Bearer', target, secret,
  expiresOn: String(Math.floor(Date.now() / 1000) + 3600),
});

/** Runs the script on a signed-in Personal page. Returns its answer and the last request. */
async function run(args, answer = () => new Response('hello')) {
  const entries = [
    token('https://auth.fl.teams.microsoft.com/.default', 'auth-bearer'),
    token('https://mtsvc.fl.teams.microsoft.com/.default', 'mt-bearer'),
  ];
  const localStorage = {
    length: entries.length, key: (index) => index, getItem: (index) => entries[index],
  };
  let request;
  const fetch = async (url, init) => {
    if (url.endsWith('/authz/consumer')) {
      return Response.json({skypeToken: {skypetoken: 'skype-secret', expiresIn: 3600}});
    }
    request = {url, headers: init.headers};
    return answer();
  };
  const result = await new AsyncFunction('args', 'window', 'localStorage', 'fetch', script)(
    {method: 'GET', headers: {}, ...args}, {}, localStorage, fetch,
  );
  return {result, request};
}

const download = {binary: true, authMode: 'skype_token', maxBytes: 8};

test('a media object gets its own token whatever stands behind the path', async () => {
  for (const url of [OBJECT, `${OBJECT}?a=/api/mt/`, `${OBJECT}#/api/mt/`]) {
    const {request} = await run({url, ...download});
    assert.equal(request.headers.Authorization, 'skype_token skype-secret', url);
  }
});

test('the middle tier on teams.live.com still gets its bearer', async () => {
  const {request} = await run({url: 'https://teams.live.com/api/mt/beta/users/searchUsers'});
  assert.equal(request.headers.Authorization, 'Bearer mt-bearer');
});

test('a download stops above the limit of the caller, with and without a stated length', async () => {
  assert.equal((await run({url: OBJECT, ...download})).result.status, 200);
  for (const headers of [{}, {'Content-Length': '9'}]) {
    const {result} = await run({url: OBJECT, ...download}, () => new Response('nine char', {headers}));
    assert.equal(result.status, 413);
    assert.equal(result.body.base64, undefined);
  }
});

/** Runs the script once on a page with this storage. `window` keeps what the page cached before. */
async function runOn(store, window, url = 'https://teams.live.com/api/mt/beta/me') {
  const localStorage = {
    get length() { return store.size; },
    key: (index) => [...store.keys()][index],
    getItem: (key) => store.get(key) ?? null,
  };
  const seen = [];
  const fetch = async (target, init) => {
    seen.push([target.split('/').pop(), init.headers.Authorization ?? null, init.headers['X-Skypetoken'] ?? null]);
    return target.endsWith('/authz/consumer')
      ? Response.json({skypeToken: {skypetoken: `skype for ${init.headers.Authorization}`, expiresIn: 3600}})
      : Response.json({});
  };
  const result = await new AsyncFunction('args', 'window', 'localStorage', 'fetch', script)(
    {method: 'GET', headers: {}, url}, window, localStorage, fetch,
  );
  return {result, seen};
}

const owned = (target, secret, homeAccountId) =>
  JSON.stringify({...JSON.parse(token(target, secret)), homeAccountId});
const twoAccounts = () => new Map([
  ['auth-a', owned('https://auth.fl.teams.microsoft.com/.default', 'auth-a', 'home-a')],
  ['mt-a', owned('https://mtsvc.fl.teams.microsoft.com/.default', 'mt-a', 'home-a')],
  ['auth-b', owned('https://auth.fl.teams.microsoft.com/.default', 'auth-b', 'home-b')],
  ['mt-b', owned('https://mtsvc.fl.teams.microsoft.com/.default', 'mt-b', 'home-b')],
]);

test('an account switch on the page never reuses the tokens of the account before', async () => {
  const store = twoAccounts();
  const window = {};
  for (const name of ['b', 'a']) {
    store.set('msal.active-account-filters', JSON.stringify({homeAccountId: `home-${name}`}));
    const {seen} = await runOn(store, window);
    assert.deepEqual(seen, [
      ['consumer', `Bearer auth-${name}`, null],
      ['me', `Bearer mt-${name}`, `skype for Bearer auth-${name}`],
    ]);
  }
});

test('two accounts without an active one get no token at all', async () => {
  const {result, seen} = await runOn(twoAccounts(), {});
  assert.equal(result.status, 0);
  assert.match(result.body, /ambiguous/);
  assert.deepEqual(seen, []);
});
