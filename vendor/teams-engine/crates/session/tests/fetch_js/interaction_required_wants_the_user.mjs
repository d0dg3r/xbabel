// InteractionRequired, and the Microsoft sign-in host answers: the page says Microsoft wants the user.
import { acquire, expect, staleUser, teamsAuthState, tokenEndpointFails } from './harness.mjs';

const outcome = await acquire(
  [...staleUser(), teamsAuthState('InteractionRequired')],
  tokenEndpointFails(
    'invalid_request',
    'AADSTS9002327: Tokens issued for the Single-Page Application client-type may only be redeemed via cross-origin requests.',
  ),
);
expect(outcome.noToken, `expected no token, got ${JSON.stringify(outcome)}`);
expect(
  (outcome.refreshError || '').includes('Microsoft wants the user'),
  `expected Microsoft wants the user, got ${outcome.refreshError}`,
);
