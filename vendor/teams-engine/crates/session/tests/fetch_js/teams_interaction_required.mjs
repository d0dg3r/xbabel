// Teams web records InteractionRequired after a failed renewal and the refresh token cannot renew the
// session either: the page answers as Microsoft would, so the app opens the sign-in.
import { acquire, expect, staleUser, teamsAuthState, tokenEndpointFails } from './harness.mjs';

const outcome = await acquire(
  [...staleUser(), teamsAuthState('InteractionRequired')],
  tokenEndpointFails('invalid_request', 'AADSTS9002327: Tokens issued for the Single-Page Application client-type may only be redeemed via cross-origin requests.'),
);
expect(outcome.noToken, `expected no token, got ${JSON.stringify(outcome)}`);
expect(
  /^interaction_required/.test(outcome.refreshError || ''),
  `expected a sign-in request, got ${outcome.refreshError}`,
);
