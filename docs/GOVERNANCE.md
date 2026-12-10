# ARMpool governance

Status: design, proposed in discussion and not yet agreed in full (see Open items). Nothing here is implemented; `mas/` has only the dependency scaffold.

Governance covers who may create an agent, what it may do, who approves risky grants, how access ends, and how anyone can check afterwards. It is built from the launcher, broker and MAS described in [ARCHITECTURE.md](ARCHITECTURE.md) and [IDENTITY.md](IDENTITY.md), and needs no vendor product. An external issuer (Auth0, Okta or Amazon Cognito on AWS; see IDENTITY.md) can be added underneath it later. Login, roles for people and token handling stay in IDENTITY.md.

## Principles

- Every agent has a named human owner and an expiry date.
- Default deny: a call is refused unless a rule allows it.
- Agents never change their own scopes, the policy, the registry or the audit log.
- Risky grants need a human approval that is logged and expires.
- Access ends by default. Renewing it is a decision.
- Every action can be traced as the chain human, agent, session, tool.

## Registry

MAS keeps an `agents` table in SQLite, next to the roles table. It covers coauthor agents, Forgepool agents and plugins. People stay in the roles table.

| Field | Meaning |
|---|---|
| id | Agent or plugin id |
| type | coauthor, forgepool or plugin |
| owner | The human accountable for it (for a plugin, the admin who installed it) |
| purpose | One line on what it is for |
| scopes | What it may do: chat, per-plugin tools, web fetch and so on (see Policy and approvals) |
| status | registered, active, suspended or revoked |
| created_by, created_at | Who registered it and when |
| expires_at | When access lapses unless renewed |
| last_used_at | Updated from the audit log, used by the review |

Rules:

- Registration fails without an owner, a purpose and an expiry.
- Only an admin acting through a human session can register, activate, change or retire an agent. The broker and the agents have no write path to this table.
- With an external issuer (Auth0, Okta or Amazon Cognito), the issuer holds the agent's client and scopes, and this table mirrors owner, purpose, expiry and status. The review reads the mirror. How the two are kept in step is an open item.

## Policy and approvals

Policy:

- Scope definitions and the default scopes per agent type live in a policy file under version control, so every change is a reviewed commit. MAS loads it. The file location and the reload step are open items.
- Default deny. The per-call check in IDENTITY.md (session alive, started by our launcher, a token with the needed scope) is the enforcement point. Governance decides what the scopes are and who may change them.
- A policy engine such as Cedar or OPA is a later option if the file becomes hard to manage. It is not needed to start.

Approval tiers:

| Tier | Examples | Who approves |
|---|---|---|
| 0, pre-granted | Chat in its own session; model calls; plugins marked low-risk | Nobody; granted by agent type in the policy file |
| 1, project | A new egress domain for a project | A collaborator, as already set in [ARCHITECTURE.md](ARCHITECTURE.md); the approval is project-specific |
| 2, admin | First use of a third-party API for a person; anything that reads or writes the locker; raising an agent's scopes | An admin |

Approval records:

- Each approval is a row: subject, scope or resource, tier, approver, time, expiry and reason.
- Approvals expire. After expiry the call is refused until someone approves it again.
- Until delegated token exchange is adopted, the approval record plus the broker's stamp of who started the session is the record that an agent acted for a person.
- Whether an approver may approve a grant for their own agent is an open item.

## Lifecycle

| State | Meaning |
|---|---|
| registered | Created and recorded. No access until an admin activates it. |
| active | May run within its scopes and approvals. |
| suspended | No new sessions. Running sessions are killed. Can be reactivated. |
| revoked | Permanent. A new registration is needed. |

Rules:

- Expiry: when `expires_at` passes, the agent is treated as suspended until an admin renews it. Scopes and approvals have their own expiry.
- Suspend: the launcher kills the agent's sessions. Short token lifetimes close the gap for tokens already issued.
- Revoke: as suspend, permanently, and the broker drops any cached tokens for the agent. With an external issuer, the admin script (not written yet; Okta's Python SDK is the plan, see IDENTITY.md) deactivates the agent there too. Equivalent steps for Auth0 and Cognito are still to define.
- Revoking a person revokes every agent they own.
- Every state change is an audit entry with the admin who made it.

## Separation of duties

- Agents, coauthor and Forgepool alike, cannot edit their own scopes, the policy file, the registry, approvals or the audit log. The sandbox has no write path to any of them, and the broker only relays.
- Changing any of those needs a human admin session, and the change is itself audited.
- A plugin cannot widen its own scopes or those of the agent that called it.
- This is why the broker stays the only way out of a sandbox (see [ISOLATION.md](ISOLATION.md)).

## Audit

- Every action is logged as human, agent, session, tool, in the MAS audit log (SQLite, admin-only; [ARCHITECTURE.md](ARCHITECTURE.md) lists what it already holds). Governance adds registry changes, activations, suspensions, revocations, approvals and policy reloads.
- Append-only: MAS only inserts. No code path updates or deletes rows.
- Hash chain: each row stores a hash of its content and the previous row's hash, so an edit or deletion made outside MAS can be detected by a verify command (not written yet).
- Proposed: if a row cannot be written, the call is refused.
- Off-host copy: export the log on a schedule, since this log is the record of truth.

## Review loop

- On a schedule (monthly is proposed), MAS produces an admin-only report. Per agent: owner, status, expiry, last used, scopes granted versus scopes actually used since the last review, and approvals that expired or were self-approved.
- Actions from the report: trim unused scopes, suspend agents with no activity past a set age, and fix agents with no owner or past expiry.
- The report only suggests. An admin acts, and the action is logged.

## Failure mode

- Registry, policy and audit are local, so they do not depend on an external issuer.
- External issuer unreachable: external calls fail closed. Which local actions continue is still open (see IDENTITY.md).
- Audit log cannot be written: the call is refused (proposed above).
- Registry or policy unreadable: all agent calls are denied until it is fixed.

## Open items

- Whether a person may approve a Tier 2 grant for their own agent: never, or allowed but marked self-approved in the log and the review.
- Who the admin is when there is only one user, and how a second admin is added.
- Default lifetimes for approvals and agent registrations.
- Policy file location, the reload step, and when to move to Cedar or OPA.
- Source of truth for scopes with an external issuer. IDENTITY.md says scopes come from the issuer, while this document keeps owner, purpose, expiry and status in MAS. Decide how the two stay in step.
- Whether new egress domains stay a collaborator approval or move to Tier 2.
- The inactivity age after which an unused agent is suspended.
- Whether launcher backups include the audit log, and where the off-host copy goes.
- Which local actions continue when the external issuer is unreachable (also in IDENTITY.md).
