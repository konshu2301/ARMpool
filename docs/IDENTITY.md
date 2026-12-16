# ARMpool identity

Status: design, agreed in discussion. Nothing here is implemented; `mas/` has only the dependency scaffold. The sandbox runtime (see [ISOLATION.md](ISOLATION.md)) is still being decided, so this document does not depend on it.

## Identity types

| Type | Runs | Identity from | Credentials held by |
|---|---|---|---|
| Human | Browser | Login at the external issuer (Auth0 first; optional) or static token (offline default) | The person |
| Coauthor agent (Claude Desktop, agy) | Host, outside any sandbox | A client at the external issuer (Auth0 first) acting for the human who approved it, or static token | The agent app, as an OAuth client of MAS |
| Forgepool agent | Sandbox session | Session identity plus an agent identity at the external issuer (an Auth0 machine-to-machine client or an Okta AI agent) | The broker only, never the sandbox |
| MCP tool (plugin) | MAS | Its own plugin id; a client at the external issuer when it calls out | MAS locker |

Every action is logged as a chain: human, agent, session, tool.

## Two identity sources

1. **Session identity (local, always on, works offline).** When the launcher creates a sandbox it records the session id, project, agent id, image digests and start time. The broker maps each sandbox's socket to that record, so nothing the agent says counts as identity. With a microVM sandbox (Firecracker), the per-VM vsock socket is the key. Firecracker does not issue identities; the launcher is the attestor. The broker can mint short-lived signed session assertions from the record. Assertions use SPIFFE-style ids, so a SPIRE server could take over attestation later. With Amazon serverless (Lambda MicroVMs) there is no vsock; the key is the credential the launcher obtains for that MicroVM's authenticated endpoint, and the launcher still records the session and acts as the attestor.
2. **External issuer (optional).** Any standards-compliant OIDC issuer can be configured. It holds who each agent is, who owns it, and which scopes it may have. The planned ones are Auth0 (first to try), Okta (reference case) and Amazon Cognito on AWS (token exchange tests); see Services used. No single vendor is required (see Issuer contract).

## Rules

- The sandbox never holds a token. The broker holds the issuer credentials, does any token exchange, and keeps tokens in memory until they expire.
- Delegated access: when a person starts a session, the broker exchanges their identity for a scoped token so the agent acts on their behalf. Unattended runs use machine access.
- A call is allowed only if the session is alive, was started by our launcher, and a token with the needed scope can be obtained for that agent.
- MAS validates tokens from every configured issuer (the local broker issuer and any configured external issuer) through OIDC discovery and JWKS, and stamps each message and audit entry with the agent id and the session id.
- Roles for people: admin, collaborator, viewer, mapped from issuer groups or from the roles table. Agent scopes come from the issuer (chat, per-plugin tools, web fetch). Domain allowlists stay in MAS.
- Revocation: short token lifetimes, plus the launcher kills an agent's sessions when the agent is deactivated.
- Who registers agents, approves scopes and reviews access: see [GOVERNANCE.md](GOVERNANCE.md).
- Offline default: static bearer tokens and a roles table in MAS. No external issuer is ever required to run ARMpool.

## Issuer contract

What an external issuer must or may provide:

- Required: OIDC discovery and JWKS, so MAS can validate its tokens.
- Machine access: the client credentials grant, one client per agent type (not per session). The broker caches tokens until they expire.
- Delegated access (optional): OAuth token exchange (RFC 8693). With an actor token, the issued token carries an `act` claim naming the agent. No refresh token is returned, so the broker caches the exchanged token. Without it, the broker stamps who started the session (see [GOVERNANCE.md](GOVERNANCE.md)).
- Client registration (optional): dynamic or URL-based, so Claude Desktop and agy can register. Plugins register as OAuth clients where they call protected APIs.
- Revocation: short token lifetimes plus a signal when an agent is deactivated (event hook or polling, to verify).
- Self-hosted issuers (Keycloak, Ory Hydra and others) work if they meet this contract. Verify token exchange support before choosing one.

Admin tasks (register an agent, deactivate it on revocation) run in a small admin script outside the broker, through the issuer's management API. The script is not written yet. Runtime flows use the standard crates in `mas/`, with no vendor SDK in the part agents depend on.

## Services used

Local services are always on. External services are optional, and none is needed to run ARMpool.

| Service | Role in the build | Runs | Status |
|---|---|---|---|
| Launcher and broker | Session identity, token holding and exchange, per-call checks | Host | Local, required |
| MAS | Token validation, roles table, agent registry, locker for third-party credentials | Host container | Local, required |
| Auth0 | First external issuer to try | Cloud | Optional |
| Okta | Reference case for agent registration and delegated access | Cloud | Optional |
| Amazon Cognito (AWS) | Test bed for RFC 8693 token exchange | Cloud (AWS account) | Optional, test only |
| agentgateway | MCP gateway in front of MAS | Host | Optional, not needed to start |
| Nango | Credential layer for plugins' third-party APIs | Host, behind the broker | Optional |
| Keycloak, Ory Hydra | Self-hosted issuers that meet the issuer contract | Host | Optional |

### Auth0 (first external issuer to try)

- Human login for the chat UI. MAS validates the tokens through OIDC discovery and JWKS.
- MCP auth: Claude Desktop and agy sign in to MAS's MCP endpoint through Auth0, with MAS as the resource server. Claude Desktop's OAuth flow against Auth0 is untested, so try it first.
- Forgepool agents: one machine-to-machine client per agent type, not per session. The broker caches the token until it expires.
- Plugins: Auth0's token vault covers the first third-party APIs (Google, GitHub and similar). Past that, use the MAS locker or Nango.
- Delegated access: Auth0's custom token exchange is plan-dependent and not in its entry plan. Without it the broker stamps who started the session (see [GOVERNANCE.md](GOVERNANCE.md)).

### Okta (reference case)

- Agents are registered as AI agents under Directory > AI agents.
- The delegated flow is RFC 8693 token exchange (Cross App Access); machine access covers unattended agents.
- Optional registration by URL (CIMD) with a per-agent key held by the broker. Plugins register as OAuth clients where they call Okta-protected APIs.
- Admin script: Okta's management SDKs (Python, Java, Node, Go) are generated from its OpenAPI spec and cover management, not runtime OAuth. No Rust SDK exists, so the script (register an agent, deactivate it on revocation) uses the Python SDK. A Rust client generated from the spec is a later option.
- Revocation signal: event hooks or polling (to verify).

### Amazon Cognito (AWS)

- Purpose: test the delegated flow. Cognito does RFC 8693 token exchange through its token endpoint or the GetDerivedToken API. With an actor token, the issued token carries an `act` claim naming the agent, so downstream services can tell agent requests from direct user requests.
- Using an Auth0 login as the subject token: Cognito accepts tokens from an OIDC provider registered on the user pool, but that user must already exist as a linked user in the pool (an exchange never creates one), and the request must name the provider.
- Limits: no `may_act` claim. The issued token carries only scopes that both the subject token and the app client allow, never outlives the subject token, and comes with no refresh token, so the broker caches it until it expires.
- Setup: an AWS account, Cognito's Essentials or Plus feature plan, and token exchange enabled on the app client. MAS validates Cognito tokens like any other OIDC issuer.

### agentgateway and Nango (optional)

- agentgateway: an MCP gateway, placed at most in front of MAS for Claude Desktop and agy. The broker stays the only path out of any sandbox.
- Nango: a credential layer for plugins' third-party APIs, host side behind the broker. Plugins reach it only through MAS, never from a sandbox, because it would hold every third-party credential. Adopt it only if the MAS locker cannot cover them.

## Libraries (`mas/Cargo.toml`)

Standard OAuth and OIDC crates, not a vendor SDK. The token exchange is a plain form POST.

- `openidconnect`, `oauth2`: discovery, JWKS, token requests (they bring `reqwest` with rustls; no OpenSSL).
- `jsonwebtoken` (aws_lc_rs backend): verify tokens, sign client assertions.
- `moka`: token and JWKS cache with expiry.
- `secrecy`, `zeroize`: keep tokens and keys out of logs and wipe them from memory.
- `serde`, `serde_json`, `thiserror`, `time`, `url`, `tokio`.

## Open items

- Delegated versus machine access per agent type.
- Revocation signal from the issuer (Okta event hooks, Auth0 Actions or log streams, or polling), to verify.
- Where the per-agent signing key lives: host file with strict permissions, or TPM.
- Failure mode when the external issuer is unreachable: external calls fail closed; decide what local actions continue.
- Whether to adopt an external issuer in v1 (Auth0 is the first to try) or start with static tokens only.
- Claude Desktop's OAuth flow against Auth0 (untested).
- Delegated flow: Cognito token exchange with an Auth0 subject token (to test), or the broker stamps the session identity instead.
