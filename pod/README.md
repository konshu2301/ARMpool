# pod (sandbox)

Sandbox image and container profile. One ephemeral container or microVM per agent session. Folder name kept from the earlier pod design.

- One immutable, small image.
- No network interfaces. One unix socket to the host broker is the only way out.
- No credentials, host paths, shared secrets or runtime sockets inside.
- gVisor by default; Firecracker microVMs and Amazon serverless (Lambda MicroVMs) are the stronger tiers (see ISOLATION.md); rootless with user-namespace remap; seccomp, read-only root, `noexec,nosuid,nodev` tmpfs, no_new_privs, Landlock; io_uring, bpf, userfaultfd, ptrace and perf denied.
- Project directory mounted as a volume; hard cgroup limits (CPU, memory, pids, no swap).
- Canary files as tripwires.

See [../docs/ISOLATION.md](../docs/ISOLATION.md).

Open: the agent program; container-per-session vs per-project.

Status: not started.
