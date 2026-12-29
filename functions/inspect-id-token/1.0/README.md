# Inspect ID Token

Decodes an OpenID Connect ID token, checks that its `iss` and `aud` claims match the values you
expect, and returns the claims. **It does not verify the token's signature:** only use it on a token
received straight from the provider's token endpoint over TLS, for example from
[Exchange Code for Tokens](../../exchange-code-for-tokens/1.0/README.md), whose README lists the
configuration values.

**Status:** used on a canvas in a complete login flow against a Microsoft Entra ID tenant. That run
used an earlier build: since then a `schema-model` parameter was added, so that the Block Store
generates the Schema Model option. That build has not run on a canvas yet.

## The `claims` output: finding out what fields your provider actually sends

The `claims` output can be typed via a **Schema Model** so later steps can bind
directly to fields like `claims.email` instead of going through a JSON Path step. But which
fields actually exist depends entirely on your provider, your requested scopes, and (for Entra)
any optional claims configured in the app registration — there's no universal answer.

**The fastest way to find out:** add a **Log Message** step right after this step in
your flow, log the `claims` output, and run the login flow once for real. The log will show you
the exact JSON your provider actually returned — build your Schema Model from that, not from
guessing.

### Starter reference: common Microsoft Entra ID token claims

Confirmed from a real Entra ID token (tenant with `openid profile email` scopes, default
optional claims) — a reasonable starting point for an Entra Schema Model, not a guarantee your
own tenant/scope/optional-claims configuration produces the exact same set:

| Claim | Type | Notes |
|---|---|---|
| `email` | Text | User's email address |
| `preferred_username` | Text | Usually the same as `email`, but not guaranteed to be |
| `name` | Text | Display name |
| `sub` | Text | Stable, unique identifier for this user *for this app* — good for a primary key |
| `oid` | Text | The user's object ID in the tenant — stable across apps, unlike `sub` |
| `tid` | Text | Tenant ID |
| `groups` | Array (Text) | Group *object IDs* (GUIDs), not names — resolving to human-readable group names needs a separate Microsoft Graph call, it's not in the token |

Also present but rarely useful for application logic: `aio`, `rh`, `uti` (internal/opaque
tokens), `sid` (session ID), `ver` (token version), `iat`/`nbf` (issued-at/not-before
timestamps). `iss` and `aud` are already checked by the step itself and don't need to be in your
Schema Model.
