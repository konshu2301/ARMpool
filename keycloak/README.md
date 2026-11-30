# keycloak

Keycloak in its own container, with Postgres.

- Issues logins and OAuth tokens for the chat interface, Claude Desktop and agy.
- Roles: admin, collaborator, viewer.
- Needs trusted hosts and allowed scopes configured so Claude Desktop and agy can register dynamically.
- Postgres lives in the MAS container with its own storage and OS user. Not backed up.

Status: not started.
