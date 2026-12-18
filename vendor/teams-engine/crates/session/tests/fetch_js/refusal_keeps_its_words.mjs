// Teams web asks to sign in again and Microsoft refuses the refresh token with its own reason
// (an expired SPA refresh token): that reason reaches the app unchanged, because the Hub acts
// on AADSTS700084.
import { acquire, expect, staleUser, teamsAuthState, tokenEndpointFails } from './harness.mjs';

const outcome = await acquire(
  [...staleUser(), teamsAuthState('LoginError')],
  tokenEndpointFails('invalid_grant', 'AADSTS700084: The refresh token was issued to a single page app (SPA).'),
);
expect(outcome.noToken, `expected no token, got ${JSON.stringify(outcome)}`);
expect(
  /AADSTS700084/.test(outcome.refreshError || ''),
  `expected Microsoft's refusal, got ${outcome.refreshError}`,
);
