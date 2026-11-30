# ARMpool target architecture

Status: design draft, agreed step by step in a design discussion. This describes the target. The code in this repo does not match it yet; see [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md). The diagram is in [architecture.mmd](architecture.mmd).

Hierarchy: ARMpool [ Forgepool ( Chatpool ) ]. ARMpool is the runtime, Forgepool the workspace orchestrator, Chatpool the chat layer. MAS (Model Accessories Server) serves all three.

## Goals

- Small image size and low cost, single machine at first.
- Strong sandbox: agents must not read or write anything on the host.
- Stronger goal, not yet met: even if an agent escapes the sandbox, it must have no way to run commands on the host.
- Agents are models served offline by an API on the host.
- One unified chat for agents, Claude Desktop, agy and people, backed by one database.

## Components

### Runtime
- Single-machine Kubernetes with a gVisor runtime class for the agent pod. k3s is recorded; k0s was proposed as a leaner alternative and is undecided.
- Current scale: one pod, many agents, one model API. Multi-pod is out of scope.

### Agent pod
- One pod, one OS, many agents and many projects.
- gVisor plus baseline hardening: non-root, read-only root filesystem, no capabilities, no privileged mode, no host mounts, no runtime sockets, no cluster credentials.
- Project directories live on the pod's own persistent volume. No host folders are mounted.
- All projects are open to all agents (no per-project OS users).
- One virtual display per agent or project for desktop and UI testing, started on demand, with resource caps.
- Agents run freely once started and join a chat only when mentioned.
- CPU and memory caps are set by the collaborator in the open-session call. CPU is throttled; at the memory cap the agent is stopped. MAS posts a notice in the session chat.

### In-pod listener
- Three calls from MAS on one internal port: open session, close session, copy directories.
- Open session starts an agent for a session and returns its session stream. Close session stops it. A project can have many sessions, opened and closed independently.
- Only MAS can reach the port, and every call carries a shared secret kept in a file only the listener's OS user can read.
- Runs the copy command on request and sends zip archives to MAS. MAS has no shell in the pod.

### Model API (host)
- One OpenAI-compatible streaming server shared by all agents, with prefix caching and continuous batching.
- Reached over TCP at one allowed host address and port. Everything else on the host is blocked.

### MAS
- Written in Rust (tokio, axum), one small static binary in its own restricted container next to the pod.
- Holds plugins (tools, other apps' APIs, the agent desktop, skills). The plugins directory is inside the MAS container; agents use plugins only through MAS's MCP.
- Stores chats, the audit log and project allowlists in SQLite. Only MAS reads and writes it.
- Identifies each agent by its session stream and stamps messages with that identity.
- Mentions are pushed into the mentioned agent's session stream. Nothing polls.
- Chat is organized per project session. A session holds as many agents as collaborators create, plus collaborators.
- Audit log (admin-only): tool calls through MAS, domain approval requests and answers, session opens and closes.
- Serves the MCP that Claude Desktop and agy use, over HTTP with OAuth.

### Chat interface
- Rust web interface, chosen for low memory and latency.
- Live updates over SSE. MAS broadcasts each message right after writing it to SQLite. A reconnecting page sends its last seen message id and MAS replays what it missed.
- Collaborators ask an agent about its desktop by mentioning it. There is no live desktop view.

### Login and permissions
- Keycloak in its own container issues logins and OAuth tokens. MAS only validates tokens.
- Keycloak's data is in a Postgres instance inside the MAS container, with its own storage and OS user.
- Roles: admin (everything), collaborator (chat and start agents), viewer (read-only).
- Keycloak needs trusted hosts and allowed scopes so Claude Desktop and agy can register dynamically.

### Internet access
- Default-deny egress. The pod can reach only the filtering proxy, MAS and the model API.
- A small filtering proxy in its own container is the only way out. It checks each request's domain against the project's allowlist (kept in MAS), does its own DNS lookup, blocks private addresses (host, LAN, metadata) and uses a per-project credential.
- A new domain is blocked until a collaborator approves it. Approvals are project-specific.
- No VPN for now; it can be added later as the proxy's upstream.

### Backups
- What: project files (zip) and chats (MAS's SQLite). Keycloak's database is not backed up.
- Trigger: a "full commit" is an entry in the project's changelog file (not git) ending with `^$$$^` alone on its own line. The listener watches the file, zips the project and sends it to MAS. Everything stays local.
- Retention: only the latest backup per project. No chat notices on success or failure.
- Storage: inside the MAS container, in storage agents cannot reach.
- Restore (assumed): an admin triggers it through a MAS tool, which sends the zip back to the listener. The listener must refuse any path outside the project directory.
- SQLite copies must use SQLite's backup method, not a plain file copy.

## Open items

- Agent program: what runs inside each session (a small custom loop, or an existing agent pointed at the host model API).
- k3s or k0s.
- Host isolation: the stronger goal needs the cluster inside a VM, or a MicroVM runtime for the agent pod.
- Restore flow and the scope of "chats" backup are assumptions to confirm.

## Known bottlenecks and flaws

Bottlenecks:
- One model API shared by every agent, with no per-agent limits.
- MAS is a single process for chat, tools, audit, SSE, token checks and backups; SQLite allows one writer at a time. Use WAL mode.
- gVisor slows file-heavy work, and browsers on virtual displays use a lot of memory.
- Footprint: Kubernetes, Keycloak (a JVM), Postgres, MAS and the proxy are heavy for a small, cheap setup.

Flaws, worst first:
1. The host-escape goal is not met while the cluster runs directly on the host.
2. With one shared OS and open projects, one prompt-injected agent can read or change every project, take other projects' proxy credentials and edit any changelog.
3. The per-project allowlist is advisory because credentials can be borrowed. Allowed domains such as code hosting can still carry data out.
4. Backups are easy to skip or poison: the marker is forgeable, only one copy is kept, no notices are sent, copies share the live disk, and Keycloak's database is not backed up.
5. Audit gaps: shell commands and model calls are not logged.
6. The agent program is undecided.
