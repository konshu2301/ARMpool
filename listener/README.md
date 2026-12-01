# listener (launcher and broker)

Host-side process that replaces the earlier in-pod listener. Folder name kept for now. It runs outside every sandbox.

Launcher (called only by MAS, over a local socket):
- open session: start a sandbox container, apply limits, return the session stream.
- close session: stop and remove it.
- snapshot project: back up the project volume from the host side.

Broker (one unix socket per sandbox):
- Knows the session and project for each socket, so identity does not rely on the agent.
- Relays only MCP traffic to MAS, model calls to the model API, and web requests to the filtering proxy.
- Checks each call against project policy and reports it to MAS for the audit log.
- Small, length-bounded, strictly parsed protocol; fuzzed.

Status: not started.
