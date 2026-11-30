# pod

Agent pod image and Kubernetes manifests.

- One pod, one OS, many agents and projects; small image.
- gVisor runtime class; non-root, read-only root filesystem, no capabilities, no host mounts, no runtime sockets, no cluster credentials.
- Persistent volume for project directories. No host folders.
- NetworkPolicy: default-deny egress; allow only the filtering proxy, MAS and the host model API.
- One virtual display per agent or project, started on demand, with resource caps.

Open: k3s or k0s; cluster inside a VM or a MicroVM runtime to meet the host-escape goal; the agent program.

Status: not started.
