# ARMpool target architecture

Status: design draft, revised after an isolation review. This describes the target. The code in this repo does not match it yet; see [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md). The diagram is in [architecture.mmd](architecture.mmd). Isolation details are in [ISOLATION.md](ISOLATION.md). Identity is in [IDENTITY.md](IDENTITY.md) and governance in [GOVERNANCE.md](GOVERNANCE.md).

Hierarchy: ARMpool [ Forgepool ( Chatpool ) ]. ARMpool is the runtime, Forgepool the workspace orchestrator, Chatpool the chat layer. MAS (Model Accessories Server) serves all three.

## Goals

- Portable and shippable: one config file plus named volumes, no Kubernetes, runs on a stock Linux host.
- Very hard isolation: an agent must not read or write anything on the host, and a single bug in one layer must not be enough to escape.
- Agentic work: agents run tools, shells and (later) desktops inside the sandbox, with every outside action going through an audited broker.
- Agents are models served offline by an OpenAI-compatible API (the only required external dependency, configurable by URL).
- One unified chat for agents, Claude Desktop, agy and people, backed by one database.
- Small image size and low cost, single machine at first.

## Components

### Sandbox (one container per session)
- Each agent session runs in its own ephemeral container created from one immutable image. The project directory is mounted as a volume. Killed on close or idle.
- No network interfaces at all. The only way out is one unix socket mounted in, leading to the broker.
- No ambient authority: no credentials, no host paths, no shared secrets, no runtime sockets. Every outside action is a capability call to the broker.
- Layered walls (details in ISOLATION.md): gVisor as the kernel wall (default), seccomp on gVisor's own host process, rootless with user-namespace remap, then a reduced syscall surface, read-only root, noexec tmpfs scratch, no_new_privs and Landlock inside.
- Hard cgroup limits per container (CPU, memory, pids, no swap), set by the collaborator in the open-session call. CPU is throttled; at the memory cap the session is stopped and MAS posts a notice.
- Projects are isolated from each other because a session mounts only its own project.
- Hardness is a config dial: hardened runc, gVisor (default), or Kata or Firecracker where hardware virtualization exists, or Amazon serverless (AWS Lambda MicroVMs, managed Firecracker) on AWS. The broker protocol is identical in every tier; only the transport changes (unix socket, vsock, or an authenticated endpoint).
- Virtual displays are out of v1.

### Launcher and broker (host side)
- One small host-side process, outside every agent's reach. It replaces the in-pod listener and the shared-secret design.
- Launcher calls from MAS: open session, close session, snapshot project. Open starts a container and returns its session stream. Only MAS may call it (local socket, not a network port).
- Broker: serves each container's socket. Per socket it knows the session and project, so identity does not depend on anything the agent says. It relays only: MCP traffic to MAS, model calls to the model API, and web requests to the egress proxy. Each call is checked against the project's policy and written to the audit log.
- Broker protocol is small, length-bounded and strictly parsed. It is the main attack surface and gets fuzzed.
- Backups are taken by the launcher from the host side (see Backups).

### Model API (host)
- One OpenAI-compatible streaming server shared by all agents.
- Reached only through the broker, which pins one address and port and can apply per-session limits. No sandbox has a route to it directly.

### MAS
- Written in Rust (tokio, axum), one small static binary in its own restricted container.
- Holds plugins (tools, other apps' APIs, skills). Agents use plugins only through MAS's MCP, reached via the broker.
- Stores chats, the audit log, project allowlists, the roles table, the agent registry and approvals in SQLite (WAL). Only MAS reads and writes it.
- Identifies each agent by the broker's session identity and stamps messages with it.
- Mentions are pushed into the mentioned agent's session stream. Nothing polls.
- Chat is organized per project session.
- Audit log (admin-only): tool calls, shell commands and model calls reported by the broker, domain approvals, session opens and closes, tripwire hits, and registry and approval changes (see [GOVERNANCE.md](GOVERNANCE.md)).
- Serves the MCP that Claude Desktop and agy use, over HTTP with OAuth.

### Chat interface
- Rust web interface, low memory and latency.
- Live updates over SSE with replay from the last seen message id.
- Collaborators ask an agent about its work by mentioning it. There is no live desktop view.

### Login and permissions
- Roles: admin (everything), collaborator (chat and start agents), viewer (read-only).
- Four identity types: humans, coauthor agents (Claude Desktop, agy), Forgepool agents, and MCP tools. Details in [IDENTITY.md](IDENTITY.md).
- Offline default: static bearer tokens and a roles table in MAS. An external OIDC issuer is optional (Auth0 first; Okta and Amazon Cognito on AWS as other options); MAS validates tokens from every configured issuer and stores no passwords.
- Session identity comes from the launcher's record of each sandbox, matched to the broker socket. The sandbox never holds a token; the broker holds credentials and does any token exchange.
- Governance (agent registry, approval tiers, lifecycle, audit and review) is in [GOVERNANCE.md](GOVERNANCE.md).

### Internet access
- Sandboxes have no network. Web requests are broker calls forwarded to the filtering proxy, which is the only component with a route out.
- The proxy checks each request's domain against the project's allowlist (kept in MAS), does its own DNS lookup, and blocks private addresses (host, LAN, metadata). Credentials are held by the broker per session, never by the sandbox.
- A new domain is blocked until a collaborator approves it. Approvals are project-specific.
- No VPN for now.

### Backups
- What: project files and chats.
- Project files: the launcher snapshots the project volume from the host side. Agents cannot trigger, forge or touch snapshots. A snapshot may be requested by a collaborator through MAS, or taken on session close.
- Chats: SQLite's backup method (not a plain copy), written to a separate directory or volume, never into the live database.
- Retention: latest plus a small number of older copies per project, on a different volume from live data, with an optional copy off the machine.
- Restore (assumed): an admin triggers it through a MAS tool; the launcher restores onto a fresh volume.

## Technology and services

| Part | Built with or uses | Notes |
|---|---|---|
| Sandbox runtime | gVisor `runsc` (default), hardened runc, Kata, self-hosted Firecracker, or Amazon serverless (Lambda MicroVMs) | Hardness dial; same broker protocol in every tier ([ISOLATION.md](ISOLATION.md)) |
| Launcher and broker | Rust, host side | One process, unix sockets |
| MAS | Rust (tokio, axum), SQLite in WAL mode | One static binary in its own container |
| Chat interface | Rust web interface, SSE | |
| Model API | Any OpenAI-compatible streaming server, set by URL | Server not chosen; the only required external dependency |
| Filtering proxy | Own container, domain allowlist from MAS | Software not chosen |
| Coauthor clients | Claude Desktop and agy over MCP (HTTP, OAuth) | Served by MAS |
| Agent program in the sandbox | Not decided | See Open items |
| Identity | Static tokens and a roles table by default; optional external OIDC issuer (Auth0 first, Okta, Amazon Cognito on AWS) | Services listed in [IDENTITY.md](IDENTITY.md) |
| Backups | Launcher snapshots for project volumes, SQLite's backup method for chats | Separate volume, optional off-machine copy |

## Open items

- Which software serves the model API and the filtering proxy.
- Agent program: what runs inside each session (small custom loop recommended, or an existing agent speaking MCP through the broker).
- Container-per-session (assumed here) vs container-per-project.
- Which host platforms must be supported, and whether Kata is offered as an upgrade tier.
- Firecracker tier: bare-metal EC2 vs nested virtualization vs a local KVM host; who builds and patches the guest kernel and rootfs.
- Amazon serverless tier: confirm against the AWS documentation how outbound network is restricted, the image format, session limits, regions and pricing; and where the broker and MAS run in AWS so the sandbox's only way out is still the broker.
- An external issuer in v1 (Auth0 first) or static tokens first (see IDENTITY.md).
- Restore flow and the scope of the "chats" backup are assumptions to confirm.

## Known bottlenecks and flaws

Bottlenecks:
- One model API shared by every agent; the broker can add per-session limits.
- MAS is a single process for chat, tools, audit, SSE and token checks; SQLite allows one writer at a time (use WAL).
- gVisor slows file-heavy work. A container per session costs more memory than shared processes.

Flaws, worst first:
1. Isolation is bounded by gVisor and host kernel bugs. The layers make one bug insufficient but this is weaker than a VM.
2. The broker protocol is the main attack surface; a parsing or logic bug there bypasses the sandbox.
3. Allowed domains such as code hosting can still carry data out.
4. Snapshots on the same disk as live data are lost with the disk unless copied off the machine.
5. The agent program is undecided; offline-model tool-calling reliability is the largest feasibility risk.
