# Exchange Code for Tokens

Exchanges an OAuth 2.0 / OpenID Connect authorization code for tokens at the identity provider's
token endpoint, and returns the access token and ID token. Use it together with
[Inspect ID Token](../../inspect-id-token/1.0/README.md) to build an SSO login with any OIDC
provider (Microsoft Entra, Google, Okta, Auth0, ...).

**Status:** used on a canvas in a complete login flow against a Microsoft Entra ID tenant. That run
used an earlier build: since then the output record was renamed to `betty-flat-output`, so that the
Block Store gives each token its own output. That build has not run on a canvas yet.

## Configuration values you'll need

All of these are genuinely independent, provider-supplied values — there's no way to derive
one from another while staying provider-agnostic, so plan on configuring all of them per
provider you integrate with:

- **Token endpoint**, **Authorization endpoint**, **Issuer** — three separate URLs from your
  provider's OIDC configuration (for Entra, its own `.well-known/openid-configuration` document
  lists all three for your tenant).
- **Client ID** / **Client Secret** — from your app registration. Client ID is also what you use
  for `inspect-id-token`'s "Expected Audience" — per the OIDC spec, an ID token's `aud` claim is
  always the requesting client's ID, so this is one Configuration value reused in two places, not
  two separate ones.
- **Redirect URI** — your Betty Blocks app's own callback URL, registered with the provider.
- **Scopes** — used when building the authorization redirect URL (typically `openid profile
  email` or similar).

## Known limitations

- **Only `client_secret_post` is supported** (the client secret is sent in the token request
  body). There is no `client_secret_basic` (HTTP Basic auth header) support, which some Okta or
  Auth0 app configurations expect.
- **No PKCE.** Not required for a confidential client (the only client type this step supports),
  though current guidance (RFC 9700) recommends it for all clients.
- **CSRF protection (`state`) is the flow builder's responsibility.** The step does not generate,
  send or validate `state`. Put it in the authorization redirect URL yourself, store it, and check
  it on the callback before calling this step.
- The component test only checks that the component links and exports its interface: the token
  request itself is not covered against a mocked provider.
