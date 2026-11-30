# proxy

Filtering proxy in its own container; the only way out for agents.

- Checks each request's domain against the project's allowlist, kept in MAS.
- Does its own DNS lookup and blocks private addresses (host, LAN, metadata).
- Per-project proxy credential.
- A new domain is blocked until a collaborator approves it; approvals are project-specific.
- No VPN for now; it can be added later as the upstream.

Status: not started.
