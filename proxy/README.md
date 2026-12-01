# proxy

Filtering proxy in its own container. It is the only component with a route out; sandboxes reach it only through the broker.

- Checks each request's domain against the project's allowlist, kept in MAS.
- Does its own DNS lookup and blocks private addresses (host, LAN, metadata).
- Credentials are held by the broker per session, not by the sandbox.
- A new domain is blocked until a collaborator approves it; approvals are project-specific.
- No VPN for now; it can be added later as the upstream.

Status: not started.
