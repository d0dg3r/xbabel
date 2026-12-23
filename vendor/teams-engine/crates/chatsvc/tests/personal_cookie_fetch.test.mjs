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
