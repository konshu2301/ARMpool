# ARMpool identity

Status: design, agreed in discussion. Nothing here is implemented; `mas/` has only the dependency scaffold. The sandbox runtime (see [ISOLATION.md](ISOLATION.md)) is still being decided, so this document does not depend on it.

## Identity types

| Type | Runs | Identity from | Credentials held by |
|---|---|---|---|
| Human | Browser | Okta login (optional) or static token (offline default) | The person |
| Coauthor agent (Claude Desktop, agy) | Host, outside any sandbox | Okta AI agent acting for the human who approved it, or static token | The agent app, as an OAuth client of MAS |
| Forgepool agent | Sandbox session | Session identity plus Okta AI agent | The broker only, never the sandbox |
| MCP tool (plugin) | MAS | Its own plugin id; an Okta OAuth client when it calls out | MAS locker |

Every action is logged as a chain: human, agent, session, tool.

## Two identity sources

1. **Session identity (local, always on, works offline).** When the launcher creates a sandbox it records the session id, project, agent id, image digests and start time. The broker maps each sandbox's socket to that record, so nothing the agent says counts as identity. With a microVM sandbox (Firecracker), the per-VM vsock socket is the key. Firecracker does not issue identities; the launcher is the attestor. The broker can mint short-lived signed session assertions from the record.
2. **Okta (optional).** Each coauthor agent and Forgepool agent is registered as an Okta AI agent. Okta holds who the agent is, who owns it, and which scopes it may have.

## Rules

- The sandbox never holds a token. The broker holds the Okta credentials, does the token exchange, and keeps tokens in memory until they expire.
- Delegated access: when a person starts a session, the broker exchanges their identity for a scoped token so the agent acts on their behalf. Unattended runs use machine access.
- A call is allowed only if the session is alive, was started by our launcher, and a token with the needed scope can be obtained for that agent.
- MAS validates tokens from every configured issuer (the local broker issuer and Okta) through OIDC discovery and JWKS, and stamps each message and audit entry with the agent id and the session id.
- Roles for people: admin, collaborator, viewer, mapped from Okta groups or from the roles table. Agent scopes come from Okta (chat, per-plugin tools, web fetch). Domain allowlists stay in MAS.
- Revocation: short token lifetimes, plus the launcher kills an agent's sessions when the agent is deactivated.
- Offline default: static bearer tokens and a roles table in MAS. Okta is never required to run ARMpool.
- Okta replaces Keycloak in the plan. `keycloak/` is kept only as a marker.

## Okta pieces

- Register agents under Directory > AI agents.
- Delegated flow is an OAuth token exchange (RFC 8693, Cross App Access); machine access covers unattended agents.
- Optional registration by URL (CIMD) with a per-agent key held by the broker.
- Plugins register as OAuth clients where they call Okta-protected APIs.
- Needs a subscription to Okta for AI Agents.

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
- Failure mode when Okta is unreachable: external calls fail closed; decide what local actions continue.
- Which Okta org and plan.
