# ARMpool

A sandboxed multi-agent workspace: many agents and many projects in one small, cheap pod, with Claude Desktop and agy as the main collaborators. Agents are offline models served by an API on the host, and they must not be able to touch the host.

Status: architecture agreed, implementation not started. Start with [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), then [docs/IMPLEMENTATION_PLAN.md](docs/IMPLEMENTATION_PLAN.md).

## Layout

| Folder | Role | Status |
|---|---|---|
| `docs/` | Architecture, diagram, implementation plan | done |
| `mas/` | Model Accessories Server (Rust): chat, SQLite, SSE, MCP over HTTP, plugins, audit | not started |
| `listener/` | In-pod listener: open session, close session, copy directories | not started |
| `pod/` | Agent pod image and Kubernetes manifests (gVisor, NetworkPolicy, persistent volume) | not started |
| `proxy/` | Filtering proxy: per-project domain allowlist, default-deny egress | not started |
| `keycloak/` | Keycloak and Postgres setup: logins, OAuth, roles | not started |
| `ui/` | Rust chat web interface | not started |

## History

This repo replaces the earlier Podman-based ARMpool, kept on the Desktop as `ARMpool_old`. Its locker, IAM and quota code is meant to be reused in `mas/`.
