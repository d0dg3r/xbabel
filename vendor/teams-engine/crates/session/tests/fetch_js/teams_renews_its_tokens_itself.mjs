// A browser without any refresh token whose user is still signed in: Teams web renews the access
// token itself a little later, so the page names that reason and does not ask for a sign-in.
import { acquire, expect, staleUser, tokenEndpointFails } from './harness.mjs';

const withoutRefreshToken = staleUser().filter(([key]) => key !== 'msal.refreshtoken');
const outcome = await acquire(
  withoutRefreshToken,
  tokenEndpointFails('unexpected', 'no refresh token should be offered'),
);
expect(outcome.noToken, `expected no token, got ${JSON.stringify(outcome)}`);
expect(
  outcome.refreshError === 'Teams web renews its tokens itself',
  `expected the renewal reason, got ${outcome.refreshError}`,
);
