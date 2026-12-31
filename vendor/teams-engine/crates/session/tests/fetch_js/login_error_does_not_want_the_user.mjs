// A LoginError stays the older sign-in request. It does not say Microsoft wants the user.
import { acquire, expect, staleUser, teamsAuthState, tokenEndpointFails } from './harness.mjs';

const outcome = await acquire(
  [...staleUser(), teamsAuthState('LoginError')],
  tokenEndpointFails(
    'invalid_request',
    'AADSTS9002327: Tokens issued for the Single-Page Application client-type may only be redeemed via cross-origin requests.',
  ),
);
expect(outcome.noToken, `expected no token, got ${JSON.stringify(outcome)}`);
expect(
  (outcome.refreshError || '').includes('Teams web asks to sign in again'),
  `expected a sign-in request, got ${outcome.refreshError}`,
);
expect(
  !(outcome.refreshError || '').includes('Microsoft wants the user'),
  `LoginError must not say Microsoft wants the user, got ${outcome.refreshError}`,
);
