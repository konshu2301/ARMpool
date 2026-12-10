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

1. **Session identity (local, always on, works offline).** When the launcher creates a sandbox it records the session id, project, agent id, image digests and start time. The broker maps each sandbox's socket to that record, so nothing the agent says counts as identity. With a microVM sandbox (Firecracker), the per-VM vsock socket is the key. Firecracker does not issue identities; the launcher is the attestor. The broker can mint short-lived signed session assertions from the record. Assertions use SPIFFE-style ids, so a SPIRE server could take over attestation later.
2. **External issuer (optional).** Any standards-compliant OIDC issuer can be configured. It holds who each agent is, who owns it, and which scopes it may have. No single vendor is required (see Issuer contract).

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

Reference case, Okta:

- Agents are registered under Directory > AI agents.
- The delegated flow is RFC 8693 token exchange (Cross App Access); machine access covers unattended agents.
- Optional registration by URL (CIMD) with a per-agent key held by the broker.
- Okta's management SDKs (Python, Java, Node, Go) are generated from its OpenAPI spec and cover management, not runtime OAuth. No Rust SDK exists, so the admin script uses the Python SDK. A Rust client generated from the spec is a later option.

## Optional components

Placement rules only. Neither is needed to start.

- MCP gateway (for example agentgateway): at most in front of MAS for Claude Desktop and agy. The broker stays the only path out of any sandbox.
- Third-party credential layer (for example Nango): host side, behind the broker, reached by plugins only through MAS and never from a sandbox, because it would hold every third-party credential. Adopt it only if the MAS locker cannot cover the plugins' third-party APIs.

## Libraries (`mas/Cargo.toml`)

Standard OAuth and OIDC crates, not a vendor SDK. The token exchange is a plain form POST.

- `openidconnect`, `oauth2`: discovery, JWKS, token requests (they bring `reqwest` with rustls; no OpenSSL).
- `jsonwebtoken` (aws_lc_rs backend): verify tokens, sign client assertions.
- `moka`: token and JWKS cache with expiry.
- `secrecy`, `zeroize`: keep tokens and keys out of logs and wipe them from memory.
- `serde`, `serde_json`, `thiserror`, `time`, `url`, `tokio`.

## Open items

- Delegated versus machine access per agent type.
- Revocation signal from the issuer: event hooks or polling (to verify).
- Where the per-agent signing key lives: host file with strict permissions, or TPM.
- Failure mode when the external issuer is unreachable: external calls fail closed; decide what local actions continue.
- Which external issuer to adopt first, if any (static tokens come first).
- Claude Desktop's OAuth flow against the chosen issuer (untested).
- Token exchange support in the chosen issuer.
