# mas

Model Accessories Server, written in Rust (tokio, axum), shipped as one small static binary in its own restricted container.

- Serves the MCP for Claude Desktop and agy over HTTP with OAuth; validates tokens from the local issuer and, optionally, an external OIDC issuer (Auth0 first; Okta and Amazon Cognito are other options; see `docs/IDENTITY.md`); stores no passwords.
- Stores chats, the audit log, project allowlists, the roles table, the agent registry and approvals in SQLite (WAL mode). Only MAS touches it.
- Broadcasts each new message over SSE right after the write; replays from the last seen id on reconnect.
- Identifies agents by session stream and pushes mentions into the mentioned agent's stream.
- Holds plugins and skills; agents reach them only through MAS.
- Chat backups use SQLite's backup method (not a plain copy) and go to a separate volume that agents cannot reach. Project snapshots are taken by the launcher.

Starting points: Smelter (Rust, axum, SSE) and the chatpool schema in `forgepool`; locker code in `ARMpool_old/mas`.

Status: scaffold only. `Cargo.toml` has the identity-layer dependencies (OIDC, OAuth, JWT, token cache); no logic yet.
