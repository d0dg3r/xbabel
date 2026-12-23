// Teams web records InteractionRequired and has already dropped the refresh token: nothing is left
// to offer, and the page still answers with the sign-in request instead of no reason at all.
import { acquire, expect, staleUser, teamsAuthState, tokenEndpointFails } from './harness.mjs';

const withoutRefreshToken = staleUser().filter(([key]) => key !== 'msal.refreshtoken');
const outcome = await acquire(
  [...withoutRefreshToken, teamsAuthState('InteractionRequired')],
  tokenEndpointFails('unexpected', 'no refresh token should be offered'),
);
expect(outcome.noToken, `expected no token, got ${JSON.stringify(outcome)}`);
expect(
  outcome.refreshError === 'interaction_required: Teams web asks to sign in again',
  `expected a sign-in request, got ${outcome.refreshError}`,
);
