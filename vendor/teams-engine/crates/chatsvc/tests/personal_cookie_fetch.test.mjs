import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';

const read = (path) => readFileSync(new URL(path, import.meta.url), 'utf8');
const tokenCache = read('../../session/assets/token_cache.js')
  .replace('__UNSEAL__', () => read('../../session/assets/unseal.js'));
const script = read('../assets/personal_cookie_fetch.js').replace('__TOKEN_CACHE__', () => tokenCache);
const AsyncFunction = (async () => {}).constructor;
const sealedPage = new Function(`${read('../../session/tests/sealed_page.js')}; return sealedPage;`)();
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
    token('https://groupssvc.fl.teams.microsoft.com/.default', 'groups-bearer'),
  ];
  const localStorage = {
    length: entries.length, key: (index) => String(index), getItem: (index) => entries[index],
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

test('a sealed token cache is opened for a request', async () => {
  const entry = (host, secret) =>
    [secret, JSON.parse(owned(`https://${host}.fl.teams.microsoft.com/.default`, secret, 'home-a'))];
  await sealedPage([entry('auth', 'auth-a'), entry('mtsvc', 'mt-a')]);
  const sealed = globalThis.localStorage;
  const store = new Map(Array.from({length: sealed.length}, (_, index) => sealed.key(index))
    .map((key) => [key, sealed.getItem(key)]));
  const {result, seen} = await runOn(store, {});
  assert.equal(result.status, 200);
  assert.deepEqual(seen, [
    ['consumer', 'Bearer auth-a', null],
    ['me', 'Bearer mt-a', 'skype for Bearer auth-a'],
  ]);
});

/** Three requests on a page whose `mtsvc` token ran out: two at once, one later. */
async function renewed(renewal) {
  const expired = {...JSON.parse(owned('https://mtsvc.fl.teams.microsoft.com/.default', 'old', 'user.tenant')),
    expiresOn: String(Math.floor(Date.now() / 1000) - 60)};
  const refresh = (secret, homeAccountId) => JSON.stringify({
    credentialType: 'RefreshToken', secret, clientId: 'client', homeAccountId,
    expiresOn: String(Math.floor(Date.now() / 1000) + 3600),
  });
  const store = new Map([
    ['auth', owned('https://auth.fl.teams.microsoft.com/.default', 'auth', 'user.tenant')],
    ['old', JSON.stringify(expired)],
    ['other', refresh('other', 'other.tenant')],
    ['mine', refresh('mine', 'user.tenant')],
    ['msal.active-account-filters', JSON.stringify({homeAccountId: 'user.tenant'})],
  ]);
  const localStorage = {
    get length() { return store.size; },
    key: (index) => [...store.keys()][index],
    getItem: (key) => store.get(key) ?? null,
  };
  const window = {};
  const asked = [];
  const fetch = async (url, init) => {
    if (url.endsWith('/authz/consumer')) return Response.json({skypeToken: {skypetoken: 'skype', expiresIn: 3600}});
    if (url.includes('/oauth2/')) {
      asked.push([url, init.body.get('refresh_token'), init.body.get('scope').split(' ')[0]]);
      return renewal();
    }
    asked.push([url.split('/').pop(), init.headers.Authorization]);
    return Response.json({});
  };
  const go = (name) => new AsyncFunction('args', 'window', 'localStorage', 'fetch', script)(
    {method: 'GET', headers: {}, url: `https://teams.live.com/api/mt/${name}`}, window, localStorage, fetch);
  const answers = [...await Promise.all([go('a'), go('b')]), await go('c')];
  return {statuses: answers.map((answer) => answer.status), asked, stored: [...store.values()].join(), answers};
}

const RENEWAL = [
  'https://login.microsoftonline.com/tenant/oauth2/v2.0/token', 'mine',
  'https://mtsvc.fl.teams.microsoft.com/teams.mt.readwrite',
];

test('an expired token is renewed once for all requests and stays in the page', async () => {
  const {statuses, asked, stored, answers} =
    await renewed(() => Response.json({access_token: 'new', expires_in: 3600}));
  assert.deepEqual(statuses, [200, 200, 200]);
  assert.deepEqual(asked, [RENEWAL, ['a', 'Bearer new'], ['b', 'Bearer new'], ['c', 'Bearer new']]);
  assert.ok(!stored.includes('"new"'), 'not written to the page storage');
  assert.ok(!JSON.stringify(answers).includes('Bearer new'), 'not handed to Rust');
});

test('a refused renewal is not asked again with every request', async () => {
  const {statuses, asked} = await renewed(() => new Response('{}', {status: 400}));
  assert.deepEqual(statuses, [0, 0, 0]);
  assert.deepEqual(asked, [RENEWAL]);
});

test('a secret inside an answer never reaches Rust', async () => {
  const {result} = await run({url: 'https://teams.live.com/api/csa/x'},
    () => Response.json({chats: [{id: 'a', skypeToken: 'x', deep: {access_token: 'y', name: 'Ada'}}]}));
  assert.deepEqual(result.body, {chats: [{id: 'a', deep: {name: 'Ada'}}]});
});

test('the relay grant of a call keeps its password, every other answer loses it', async () => {
  const grant = () => Response.json(
    {tokens: [{realm: 'r', username: 'u', password: 'p', secret: 's'}], expires: 60});
  const body = async (url) => (await run({url}, grant)).result.body;
  assert.deepEqual(await body('https://edge.skype.com/trap/tokens'),
    {tokens: [{realm: 'r', username: 'u', password: 'p'}], expires: 60});
  for (const url of [
    'https://edge.skype.com/trap/tokens/other',
    'https://teams.live.com/api/csa/x?a=https://edge.skype.com/trap/tokens',
  ]) {
    assert.deepEqual(await body(url), {tokens: [{realm: 'r', username: 'u'}], expires: 60}, url);
  }
});

test('a picture without a stated limit stops at five megabytes', async () => {
  const big = () => new Response(new Uint8Array(5 * 1024 * 1024 + 1));
  const {result} = await run({url: OBJECT, binary: true, authMode: 'skype_token'}, big);
  assert.equal(result.status, 413);
});

test('a created chat brings its id from the Location header', async () => {
  const url = 'https://teams.live.com/api/groups/v1/threads';
  const location = 'https://msgapi.teams.live.com/v1/threads/19%3Auni01_new%40thread.v2';
  for (const body of [null, '{}']) {
    const {result, request} = await run({url, method: 'POST', body: {members: []}},
      () => new Response(body, {status: 201, headers: {Location: location}}));
    assert.equal(result.status, 201);
    assert.deepEqual(result.body, {location});
    assert.equal(request.headers.Authorization, 'Bearer groups-bearer');
    assert.equal(request.headers['X-Skypetoken'], 'skype-secret');
  }
  const message = await run({url: 'https://teams.live.com/api/chatsvc/consumer/v1/threads/19%3Aa/messages', method: 'POST', body: {}},
    () => new Response('{"OriginalArrivalTime":1}', {status: 201, headers: {Location: location}}));
  assert.deepEqual(message.result.body, {OriginalArrivalTime: 1});
});
