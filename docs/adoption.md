# Adopt PACT On One Task

Start with one project and one real outcome, not a portfolio migration. PACT can
be used for software, research, creative work, or operations. The examples here
are synthetic; they are not imported project history or evidence of efficacy.

## Minimal Setup

Place the [charter template](../skills/pact/assets/CHARTER.md) at
`.pact/CHARTER.md` in the owning project, or make that file a pointer to the
existing charter. Put one [work agreement](../skills/pact/assets/WORK.md) under
`.pact/work/`. Existing work packages can remain authoritative; link them instead
of copying their promises. Record the convention revision being adopted.

The agent drafts from the user's request, labels its assumptions, and asks only
questions that materially affect outcome, responsibility, compatibility, cost,
or side effects. Do not require another "yes" for an already explicit bounded
request. Do not treat exploratory brainstorming as implementation authorization.

A small fix may be this short, with the following fields filled rather than
left as placeholders:

> P-017 r1, project Widgets, charter r2. Request: reject empty names on save;
> interpretation: validate in the existing server handler, with no schema change.
> Confirmation: owner request in issue 17, dated YYYY-MM-DD; analysis and code
> only, no deploy. A1: empty names rejected; A2: valid saves unchanged. Native
> regression test names and exact revision/results go here. Delivery in-progress;
> acceptance pending. No amendments or unresolved material questions.

## Agent Routing

Add a short instruction to the project's existing agent entrypoint, subject to
its own conventions:

```text
For scoped work, read the named project's .pact/CHARTER.md and active pact.
Preserve request versus interpretation. Propose material amendments before
crossing scope. Reconcile evidence against promises; do not self-approve intent.
If no pact exists, draft only when the work benefits from one; do not infer
authorization from a template or create one for every message.
```

The [portable skill](../skills/pact/SKILL.md) includes its own templates. Read it
directly or place its complete directory in the chosen agent's supported skill
location following that agent's current setup instructions. No specific agent
version, automatic loading, or obedience is guaranteed. No global configuration
is modified by adopting this repository.

## Multi-project And Cross-repo Work

A coordination workspace can hold `projects/<name>/.pact/` while code remains in
external repositories. Its session points to the active pact. Code PRs reference
the same agreement or an authorized public scope summary, not a private transcript.
Distinguish an informational pointer from an owner-authorized scoped extract:
the latter names project/pact revision, covered promises, approving authority and
decision source, permitted actions, limits and amendment notification. That
extract suffices for its scope without access to unrelated private records.
A public convention does not make private pacts public. Local path mappings stay
local; shared references name project, pact ID/revision, repository and commit
where available. Missing access is an explicit limitation.

Keep one authority per promise. A cross-repo pact names owners and participating
repos. Distinct deliverables may use linked pacts; do not infer permission for
the second repo from the first repo's agreement. Explicit user instructions
supersede a stale pact; record the amendment without rewriting the old request.

## Closeout And Removal

Report supported, contradicted, and not-demonstrated promises against the exact
pact/source revisions, with failed and unrun checks visible. Owner acceptance is
separate. Measure overhead and misunderstanding/rework, not the number of pacts.
Removing PACT requires no code migration: retain agreements as ordinary project
history and remove only the explicitly adopted routing instruction.
