# mas

Model Accessories Server, written in Rust (tokio, axum), shipped as one small static binary in its own restricted container.

- Serves the MCP for Claude Desktop and agy over HTTP with OAuth; validates tokens from the local issuer and, optionally, an external OIDC issuer (see `docs/IDENTITY.md`); stores no passwords.
- Stores chats, the audit log and project allowlists in SQLite (WAL mode). Only MAS touches it.
- Broadcasts each new message over SSE right after the write; replays from the last seen id on reconnect.
- Identifies agents by session stream and pushes mentions into the mentioned agent's stream.
- Holds plugins and skills; agents reach them only through MAS.
- Backups (zip) stored in storage agents cannot reach.

Starting points: Smelter (Rust, axum, SSE) and the chatpool schema in `forgepool`; locker code in `ARMpool_old/mas`.

Status: scaffold only. `Cargo.toml` has the identity-layer dependencies (OIDC, OAuth, JWT, token cache); no logic yet.
