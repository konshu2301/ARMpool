# keycloak

Keycloak in its own container, with Postgres.

- Issues logins and OAuth tokens for the chat interface, Claude Desktop and agy.
- Roles: admin, collaborator, viewer.
- Needs trusted hosts and allowed scopes configured so Claude Desktop and agy can register dynamically.
- Postgres lives in the MAS container with its own storage and OS user. Not backed up.

Status: marker only. Keycloak is one optional self-hosted issuer among several (see `docs/IDENTITY.md`); static tokens first. This folder is kept until a self-hosted issuer is chosen.
