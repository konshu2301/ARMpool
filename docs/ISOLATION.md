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

## Firecracker tier (self-hosted)

- The launcher starts one Firecracker microVM per session, run under the jailer with its own user, cgroup and seccomp filter.
- The guest gets a minimal kernel and a read-only root image built from the same sandbox image as the container tiers. The project volume is attached as a separate block device.
- No network device is attached. The broker is reached over the per-VM vsock, which replaces the unix socket. The broker keys each connection to its session record by the VM's vsock context id.
- Snapshots and restore use Firecracker's snapshot feature, so the launcher's backup and "pause a session" flows work without guest cooperation.
- Hosts need `/dev/kvm`. Bare-metal EC2 instances are the known option on AWS; any Linux host with KVM works, including a local machine. Whether regular instance types with nested virtualization are acceptable is an open item.
- Cost of owning it: host patching, capacity, kernel and rootfs builds, and jailer setup are the operator's job.

## Amazon serverless tier (Lambda MicroVMs)

- AWS Lambda MicroVMs is a managed service built on Firecracker. Each session gets an isolated kernel, memory space and disk state.
- A MicroVM can keep full memory and disk state for up to 8 hours, suspends when idle and resumes on demand. The launcher controls launch, suspend, resume and terminate.
- Each MicroVM has its own URL with JWE-based authentication. There is no unix socket or vsock to the host, so the broker is reached over that authenticated endpoint (see Broker transport).
- Why it is a tier and not the base design: it exists only on AWS, and the 8-hour state limit and AWS's networking and image model apply.
- Details not yet verified against the AWS documentation: image format, how to block or restrict outbound network, per-session limits, regions and pricing. These are open items; none of the design above depends on them being favourable until confirmed.

## Broker transport

The broker protocol (frames, auth, audit stamping) is identical in every tier. Only the transport differs:

| Tier | Transport | Session key |
|---|---|---|
| 1, 2 (containers) | unix socket | socket path |
| 3 (Firecracker) | vsock | VM context id |
| 4 (Lambda MicroVMs) | authenticated HTTPS endpoint, broker side | the MicroVM's issued credential |

In tier 4 the sandbox cannot be given a direct path to host services, so the broker runs in AWS next to the MicroVMs and keeps the same rule: the sandbox's only way out is the broker.

## Tests that must pass

- Egress: from inside, host ports, private ranges, metadata addresses and the internet all fail except through the broker.
- Capability: no file, socket or env var in the sandbox gives access to host paths or credentials.
- Cross-project: a session cannot see another project's volume.
- Broker fuzzing: malformed, oversized and out-of-order frames never crash or bypass policy.
- Limits: memory cap stops the session, CPU is throttled, fork bombs hit the pids limit.
- Backup: a snapshot restores onto a fresh volume.
- Tripwire: touching a canary kills the session and writes an audit entry.
- Transport parity: the same broker test suite passes unchanged over unix socket, vsock and the authenticated endpoint.
- Tier 4 egress: from inside a MicroVM, nothing is reachable except the broker, including AWS metadata and other AWS services, unless the policy allows it.

## Honest limit

No sandbox is escape-proof. The stack is bounded by gVisor and host kernel bugs, and by the broker's correctness. A VM tier (Firecracker, or Lambda MicroVMs on AWS) is the upgrade where hardware virtualization is available. In tier 4 the isolation boundary is operated by AWS, so its guarantees are AWS's and the audit trail must live outside the MicroVM.
