# Isolation design

Goal: even if one layer has a bug, an agent cannot reach the host. Remove host-side surface instead of filtering it.

## Layers

1. No network. The container has no interfaces (`--network none`). One unix socket is mounted in, leading to the host-side broker. Nothing depends on firewall rules holding.
2. No ambient authority. No credentials, host paths or shared secrets in the sandbox. Every outside action is a capability call checked against project policy and logged by the broker. This also audits shell commands and model calls.
3. gVisor as the kernel wall. Agent syscalls hit a userspace kernel that touches the host through a small syscall set.
4. Seccomp on gVisor's own host-side process, so a gVisor bug still faces a tight allowlist.
5. Rootless plus user-namespace remap. A full escape lands as an unprivileged host user with no capabilities, mounts or valuable files.
6. Inside the sandbox: deny io_uring, bpf, userfaultfd, ptrace, perf and nested namespaces; read-only root; `noexec,nosuid,nodev` tmpfs scratch; no_new_privs; Landlock on agent processes.
7. One ephemeral container per session from an immutable image, project mounted as a volume. Hard cgroup limits (CPU, memory, pids, no swap). Killed on idle.
8. Host-side backups only. Agents cannot forge or touch snapshots.
9. Tripwires: canary files outside allowed paths, syscall-denial logging, and auto-kill plus an audit entry on any hit.

## Hardness dial

The launcher is runtime-agnostic. Tiers, weakest to strongest:

| Tier | Runtime | Needs |
|---|---|---|
| 1 | hardened runc (layers 1, 2, 5-9) | any Linux |
| 2 (default) | gVisor `runsc` (adds 3, 4) | runsc installed |
| 3 | Firecracker microVM, self-hosted (hardware VM boundary) | a host with `/dev/kvm`, such as bare-metal EC2 or a local Linux box |
| 3 (alt) | Kata (hardware VM boundary) | hardware virtualization |
| 4 | Amazon serverless: AWS Lambda MicroVMs (managed Firecracker) | an AWS account |

The broker socket protocol is the same in every tier, including the planned Firecracker and Amazon serverless tiers.

## Tests that must pass

- Egress: from inside, host ports, private ranges, metadata addresses and the internet all fail except through the broker.
- Capability: no file, socket or env var in the sandbox gives access to host paths or credentials.
- Cross-project: a session cannot see another project's volume.
- Broker fuzzing: malformed, oversized and out-of-order frames never crash or bypass policy.
- Limits: memory cap stops the session, CPU is throttled, fork bombs hit the pids limit.
- Backup: a snapshot restores onto a fresh volume.
- Tripwire: touching a canary kills the session and writes an audit entry.

## Honest limit

No sandbox is escape-proof. The stack is bounded by gVisor and host kernel bugs, and by the broker's correctness. A VM tier is the upgrade where hardware virtualization is available.
