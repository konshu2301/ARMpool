# Implementation plan

How the current code compares with [ARCHITECTURE.md](ARCHITECTURE.md), and the order to close the gaps. Based on a review of the previous ARMpool repo (kept as `ARMpool_old`) and the sibling `forgepool` folder (including `chatpool` and `smelter`).

## Current state vs target

| Design piece | What exists | Gap |
|---|---|---|
| Sandbox (container per session) | Podman flags (non-root, caps dropped, limits) in `ARMpool_old`; `armpool.sh` runs one `podman run` per task | No gVisor, no read-only root, no network-none, no broker socket, no seccomp/Landlock profile, no tripwires |
| Launcher and broker | None | Build (host side, Rust) |
| MAS in Rust | Two Python MAS servers (`ARMpool_old/mas`, `forgepool/mcp/mas_server.py`) and Smelter (Rust, axum, SSE) | Merge into one Rust MAS, starting from Smelter |
| Unified chat, SSE, SQLite | `forgepool/mcp/chat_bridge.py` (Python, port 7431, SSE), the chat UI, `chatpool_mcp.py` | Port into MAS, take identity from the broker |
| MCP over HTTP with OAuth | Everything is stdio; Smelter's HTTP MCP has no auth | Add (static tokens first) |
| Roles and login | A simple token registry (`.armpool/iam_registry.json`) | Roles table in MAS; an external OIDC issuer later, Auth0 first (see IDENTITY.md) |
| Filtering proxy and allowlist | None | Build |
| Locker and quotas | `ARMpool_old/mas/mas/armlocker` (vault, IAM, quota) | Reuse as the MAS locker |
| Plugins, backups | Plugin adapters are stubs, manual backups | Build; backups via launcher snapshots |
| Agent registry, approvals, review report | None in this repo | Build in MAS (see [GOVERNANCE.md](GOVERNANCE.md)) |
| Audit integrity | None in this repo | Append-only audit with a hash chain, a verify command and an off-host copy |
| Firecracker tier | None | Launcher backend that starts jailed microVMs, vsock broker transport, snapshot support |
| Amazon serverless tier | None | Launcher backend for AWS Lambda MicroVMs (launch, suspend, resume, terminate), broker and MAS hosted in AWS, authenticated-endpoint transport |
| Session identity and issuer adapters | None in this repo | Launcher records sessions and the broker stamps them; issuer adapters (Auth0 first, then Okta and Amazon Cognito) and the admin script later (see [IDENTITY.md](IDENTITY.md)) |

## Conflicts with the security goal

- `armpool.sh` mounts the host's D-Bus session socket into the container. A read-only mount does not stop a process sending messages over it.
- The image bundles the `agy` binary and projects Google credentials into the container. In the target design agy is a collaborator on the host and in-sandbox agents are offline models.
- The default `run` command has open network access. The target has no network at all.

## Order of work

1. Architecture docs in this repo (done; revised for the isolation design; identity and governance are drafts with open items).
2. Spike (a day or two): gVisor and rootless on a stock host, a unix-socket broker with a minimal protocol, tool-calling reliability of the chosen model through a minimal loop, `--network none` egress test.
3. Sandbox image and launcher, without the old holes (no D-Bus mount, no agy binary or credentials, no network).
4. Broker protocol, then Rust MAS core (chat database, SSE, MCP over HTTP) starting from Smelter and the chatpool schema.
5. Vertical slice: one project, one agent, a mention round trip through broker and MAS.
6. Filtering proxy and allowlist approvals, then host-side backups, then roles, then the agent registry, approvals and hash-chained audit (see [GOVERNANCE.md](GOVERNANCE.md)), then an external issuer (Auth0 first) if needed.
7. Hardening tests from [ISOLATION.md](ISOLATION.md), including broker fuzzing.
8. Firecracker tier: launcher backend and vsock transport, then the transport parity tests. Build this before the AWS tier.
9. Amazon serverless tier: read the Lambda MicroVMs documentation and settle the open items in ARCHITECTURE.md, then add the launcher backend and the authenticated-endpoint transport.

Status: step 1 done. Steps 2 onward are not started.
