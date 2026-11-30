# listener

Small process inside the agent pod. MAS calls it on one internal port; it is the only way MAS acts inside the pod.

Calls: open session, close session, copy directories.

- Only MAS may reach the port, and every call carries a shared secret in a file readable only by the listener's OS user.
- Applies CPU and memory caps when a session opens.
- Watches each project's changelog; an entry ending with `^$$$^` on its own line triggers a zip backup sent to MAS.
- On restore, refuses any path that points outside the project directory.

Status: not started.
