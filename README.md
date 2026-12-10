# ARMpool

A sandboxed multi-agent workspace: agents are offline models served by an API on the host, each session runs in its own network-less, layered-isolation container, and every outside action goes through an audited host-side broker. Claude Desktop and agy are the main collaborators. Goals: portable, shippable, very hard isolation.

Status: architecture revised, implementation not started. Start with [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), then [docs/ISOLATION.md](docs/ISOLATION.md), [docs/IDENTITY.md](docs/IDENTITY.md) and [docs/IMPLEMENTATION_PLAN.md](docs/IMPLEMENTATION_PLAN.md).

## Layout

| Folder | Role | Status |
|---|---|---|
| `docs/` | Architecture, isolation design, diagram, implementation plan | done |
| `pod/` | Sandbox image and container profile (one container per session) | not started |
| `listener/` | Host-side launcher and broker | not started |
| `mas/` | Model Accessories Server (Rust): chat, SQLite, SSE, MCP over HTTP, plugins, audit | not started |
| `proxy/` | Filtering proxy: per-project domain allowlist | not started |
| `keycloak/` | Marker only; Keycloak is one optional self-hosted issuer (see `docs/IDENTITY.md`); static tokens first | marker |
| `ui/` | Rust chat web interface | not started |

## History

This repo replaces the earlier Podman-based ARMpool, kept on the Desktop as `ARMpool_old`. Its locker, IAM and quota code is meant to be reused in `mas/`.
