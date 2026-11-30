# Implementation plan

How the current code compares with [ARCHITECTURE.md](ARCHITECTURE.md), and the order to close the gaps. Based on a review of the previous ARMpool repo (kept as `ARMpool_old`) and the sibling `forgepool` folder (including `chatpool` and `smelter`).

## Current state vs target

| Design piece | What exists | Gap |
|---|---|---|
| Hardened pod | Podman flags (non-root, caps dropped, limits) and `ARMpool_old/k8s/armpool-pod.yaml` | No gVisor, no read-only root, no NetworkPolicy, `emptyDir` storage is lost on restart, the pod only runs `status` |
| Listener (open, close, copy) | None; `armpool.sh` runs one `podman run` per task | Build |
| MAS in Rust | Two Python MAS servers (`ARMpool_old/mas`, `forgepool/mcp/mas_server.py`) and Smelter (Rust, axum, SSE) | Merge into one Rust MAS, starting from Smelter |
| Unified chat, SSE, SQLite | `forgepool/mcp/chat_bridge.py` (Python, port 7431, SSE), the chat UI, `chatpool_mcp.py` | Port into MAS, add per-agent identity |
| MCP over HTTP with OAuth | Everything is stdio; Smelter's HTTP MCP has no auth | Add |
| Keycloak and roles | A simple token registry (`.armpool/iam_registry.json`) | Build |
| Filtering proxy and allowlist | None | Build |
| Locker and quotas | `ARMpool_old/mas/mas/armlocker` (vault, IAM, quota) | Reuse as the MAS locker |
| Plugins, virtual displays, backups | Plugin adapters are stubs, no displays, manual backups | Build |

## Conflicts with the security goal

- `armpool.sh` mounts the host's D-Bus session socket into the container. A read-only mount does not stop a process sending messages over it.
- The image bundles the `agy` binary and projects Google credentials into the container. In the target design agy is a collaborator on the host and in-pod agents are offline models. Removing both shrinks the image.
- The default `run` command has open network access.

## Order of work

1. Architecture docs in this repo (this commit).
2. Fix the isolation holes: remove the D-Bus mount, the `agy` binary and the credentials; default to no network.
3. Rust MAS core: chat database, SSE, MCP over HTTP, starting from Smelter and the chatpool schema.
4. In-pod listener and the k8s pod with gVisor and persistent storage.
5. Filtering proxy, then Keycloak and roles, then backups.

Status: step 1 done. Steps 2 onward are not started.
