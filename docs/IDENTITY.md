# ARMpool identity

Status: design, agreed in discussion. Nothing here is implemented; `mas/` has only the dependency scaffold. The sandbox runtime (see [ISOLATION.md](ISOLATION.md)) is still being decided, so this document does not depend on it.

## Identity types

| Type | Runs | Identity from | Credentials held by |
|---|---|---|---|
| Human | Browser | External issuer login (optional) or static token (offline default) | The person |
| Coauthor agent (Claude Desktop, agy) | Host, outside any sandbox | A client at the external issuer acting for the human who approved it, or static token | The agent app, as an OAuth client of MAS |
| Forgepool agent | Sandbox session | Session identity plus an agent identity at the external issuer | The broker only, never the sandbox |
| MCP tool (plugin) | MAS | Its own plugin id; a client at the external issuer when it calls out | MAS locker |

Every action is logged as a chain: human, agent, session, tool.

## Two identity sources

1. **Session identity (local, always on, works offline).** When the launcher creates a sandbox it records the session id, project, agent id, image digests and start time. The broker maps each sandbox's socket to that record, so nothing the agent says counts as identity. With a microVM sandbox (Firecracker), the per-VM vsock socket is the key. Firecracker does not issue identities; the launcher is the attestor. The broker can mint short-lived signed session assertions from the record.
2. **External issuer (optional).** Any standards-compliant OIDC issuer can be configured: Okta, Auth0, Amazon Cognito or a self-hosted server. It holds who each agent is, who owns it, and which scopes it may have. Okta is the reference case in this document and the others have their own sections. No single vendor is required.

## Rules

- The sandbox never holds a token. The broker holds the issuer credentials, does any token exchange, and keeps tokens in memory until they expire.
- Delegated access: when a person starts a session, the broker exchanges their identity for a scoped token so the agent acts on their behalf. Unattended runs use machine access.
- A call is allowed only if the session is alive, was started by our launcher, and a token with the needed scope can be obtained for that agent.
- MAS validates tokens from every configured issuer (the local broker issuer and any configured external issuer) through OIDC discovery and JWKS, and stamps each message and audit entry with the agent id and the session id.
- Roles for people: admin, collaborator, viewer, mapped from issuer groups or from the roles table. Agent scopes come from the issuer (chat, per-plugin tools, web fetch). Domain allowlists stay in MAS.
- Revocation: short token lifetimes, plus the launcher kills an agent's sessions when the agent is deactivated.
- Offline default: static bearer tokens and a roles table in MAS. No external issuer is ever required to run ARMpool.
- Keycloak is no longer the default plan; it remains one option under Self-hosted issuers. `keycloak/` is kept only as a marker.

## What each part needs, and what is free

Checked 10 December 2026. Vendor limits change; recheck before relying on them.

| Part | Needs | Local (free) | Okta | Auth0 |
|---|---|---|---|---|
| Human login | OIDC login, roles | Static tokens, roles table | Free developer tenant for testing; production use not checked | Free up to 25,000 users |
| Coauthor agents to MAS | OAuth for the MCP endpoint | Static token | Agent features need an Okta for AI Agents subscription | Auth for MCP included on the free plan |
| Forgepool agent identity | Client credentials per agent type | Session assertions | Agent registry: same subscription | Free up to 1,000 machine-to-machine tokens |
| Agent acts for a person | Token exchange | The broker records who started the session | Cross App Access must be enabled on the tenant; agent features need the subscription | Custom Token Exchange is not on the free plan |
| Plugins calling third-party APIs for a user | Token vault | MAS locker | Subscription | Token Vault limited to 2 on free; unlimited needs the AI Agents add-on |
| Session identity | Attestation | Free | Not needed | Not needed |
| Audit | Record of actions | Our SQLite audit log | Its own logs | One day of retention on free |
| Revocation | Kill sessions on deactivation | Launcher | Event hooks (to verify) | Log streams or Actions (to verify) |

Paid on both: the delegated "agent acts for a person" token exchange, agent governance at scale, and unlimited third-party token vaulting.

Free path: the local issuer covers session identity, audit and static-token access. Auth0 free covers human login, MCP auth and a small token vault. The broker's own stamping replaces paid delegation, and the locker replaces the token vault.

## Okta pieces

- Register agents under Directory > AI agents.
- Delegated flow is an OAuth token exchange (RFC 8693, Cross App Access); machine access covers unattended agents.
- Optional registration by URL (CIMD) with a per-agent key held by the broker.
- Plugins register as OAuth clients where they call Okta-protected APIs.
- Needs a subscription to Okta for AI Agents.

## Okta: developer tenant and SDK

- Developer tenant: sign up for the Okta Integrator Free Plan on the Okta developer site. If Cross App Access is not enabled on it, request enablement from developers@okta.com. Some agent features need an Okta for AI Agents subscription, so check what the free tenant actually offers. Production use is paid.
- SDKs: Okta publishes management SDKs (Java, Python, Node, Go and others), all built from the official OpenAPI spec (`okta-management-openapi-spec`). No Rust SDK was found.
- The SDKs cover the management API (agents, apps, groups), not the runtime OAuth flows. Okta itself points to a separate OAuth or OIDC library for authentication.
- Plan: runtime flows stay on the standard crates in `mas/`, with no vendor SDK in the part agents depend on. Admin tasks (register an agent, deactivate it on revocation) use the official Python SDK in a small admin script outside the broker. The script is not written yet. A Rust client generated from the OpenAPI spec is a later option.

Sources: https://developer.okta.com/docs/guides/ai-agent-token-exchange/-/main/ and https://github.com/okta/okta-management-openapi-spec

## Auth0 (first external issuer to try)

- Free plan: no credit card, up to 25,000 users, 1,000 machine-to-machine authentications, Auth for MCP included, a token vault limited to 2, and one day of log retention.
- Use it for human login, MCP auth and the first two third-party APIs (Google, GitHub and similar).
- Not on the free plan: Custom Token Exchange (the delegated flow). Unlimited token vaulting needs the AI Agents add-on, which adds 50% to the base price.
- Use one machine-to-machine client per agent type, not per session, and cache tokens until they expire.
- Untested: Claude Desktop's OAuth flow against Auth0.

Source: https://auth0.com/pricing

## Amazon Cognito (optional, for testing delegated token exchange)

- Cognito added OAuth 2.0 token exchange (RFC 8693) in November 2026. With an actor token, the issued token carries an `act` claim naming the agent, so downstream services can tell agent requests from direct user requests. It needs the Essentials or Plus feature plan.
- Cost: Essentials includes 10,000 free monthly users for direct and social sign-in, but only 50 for SAML or OIDC federated users. Machine-to-machine token requests have no free tier. Whether token exchange calls are billed separately was not found; watch the bill during testing.
- Limits: no `may_act` claim, exchanged tokens come with no refresh token (cache them), and it needs an AWS account.
- Subject and actor tokens can also come from an external OIDC or SAML issuer registered on the user pool, so a login at another issuer (for example Auth0) can be exchanged here.
- Use: try the delegated flow. Without it, the broker stamps the session identity, which costs nothing.

Sources: https://docs.aws.amazon.com/cognito/latest/developerguide/cognito-user-pools-token-exchange.html and https://aws.amazon.com/cognito/pricing/

## agentgateway (optional MCP front door)

- Open source (Apache 2.0), a Linux Foundation project, written in Rust. It handles MCP and A2A traffic with MCP OAuth, tool-level RBAC and token exchange, and can run standalone on one machine. It is still in active development.
- It is a gateway, not a registry. The registry is a separate open-source project, agentregistry. Enterprise features are in a paid Solo distribution.
- It overlaps with the broker. At most, place it in front of MAS for Claude Desktop and agy. The broker stays the only path out of any sandbox.

Sources: https://solo.io/agentgateway and https://agentgateway.dev/docs

## Nango (optional third-party credential layer)

- Open source under the Elastic License 2.0: self-hosting is allowed, reselling it as a service is not.
- The free self-hosted edition covers managed OAuth and the API proxy. Functions, syncs, webhooks and the MCP server need Enterprise self-hosting or Nango Cloud.
- It overlaps with the MAS locker. Adopt it when plugins need three or more third-party APIs, since Auth0's free token vault covers two.
- Placement: host side, behind the broker. Plugins reach it through MAS. It is never reachable from a sandbox, because it would hold every third-party credential.

Sources: https://github.com/nangohq/nango and https://dev.to/nangohq/best-self-hosted-api-integration-platforms-for-ai-agents-42lm

## Self-hosted issuers (optional)

For an external issuer without a vendor:

- Keycloak: Apache-2.0, a CNCF project, the most complete and the heaviest to run.
- Ory Hydra (with Kratos): Apache-2.0, headless OAuth2 and OIDC. We would build the login screens in our own chat UI. The lightest fit.
- Zitadel: AGPL-3.0, which can create obligations if modified and offered over a network.
- Authentik: MIT core, with a separate licence for its enterprise folder.
- Authelia: a small login portal; its OIDC support is still marked beta.

Before choosing one, verify that it supports token exchange for the delegated flow.

Licence source (written by a competing vendor): https://authgear.com/post/best-open-source-identity-providers

## Workload identity

Session assertions use SPIFFE-style ids, so a SPIRE server could take over attestation later.

## Libraries (`mas/Cargo.toml`)

Standard OAuth and OIDC crates, not a vendor SDK. The token exchange is a plain form POST.

- `openidconnect`, `oauth2`: discovery, JWKS, token requests (they bring `reqwest` with rustls; no OpenSSL).
- `jsonwebtoken` (aws_lc_rs backend): verify tokens, sign client assertions.
- `moka`: token and JWKS cache with expiry.
- `secrecy`, `zeroize`: keep tokens and keys out of logs and wipe them from memory.
- `serde`, `serde_json`, `thiserror`, `time`, `url`, `tokio`.

## Open items

- Delegated versus machine access per agent type.
- Revocation signal from Okta: event hooks or polling (to verify).
- Where the per-agent signing key lives: host file with strict permissions, or TPM.
- Failure mode when the external issuer is unreachable: external calls fail closed; decide what local actions continue.
- Which external issuer, org and plan.
- Claude Desktop's OAuth flow against Auth0 (untested).
- Whether Cognito bills token exchange calls.
- Token exchange support in the chosen self-hosted issuer.
