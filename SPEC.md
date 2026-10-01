# PACT Convention

Draft 0.1. Normative for experiments explicitly selecting this version, not a
stable ecosystem standard. MUST describes conformance, not automatic enforcement.

## 1. Discovery And Authority

A project adopts PACT through `.pact/CHARTER.md` or a `.pact/CHARTER.md` pointer
to its existing authoritative charter. The file identifies the project, owner,
convention version, charter status/revision, boundaries, and active pact links.
Existing VTRACE work packages may serve as pacts when the required information
is present or linked; moving or duplicating mature records is not required.

A repository may contain several project-scoped `.pact` directories. Scope is
explicit, not inferred from folder proximity: the session/task names its project
and active pact. One pact may name several participating repositories and their
owners. An implementation repository can retain a minimal reference to the
authoritative agreement; disclose only what its audience is authorized to see.
If an authority cannot be read or two applicable records conflict, mark that
uncertainty and resolve it before affected work. Do not guess a newer authority
from timestamps or merge conflicting instructions silently.

An owner-authorized scoped extract may be sufficient when the parent pact is
private. It MUST identify project/pact revision, covered promises, decision maker
and decision provenance, permitted actions and limits, plus how amendments are
communicated. Work may proceed within that extract without access to unrelated
private material. An informational summary or bare pointer is not such authority;
if it conflicts with an applicable owner instruction, stop the affected work and
resolve the conflict. No new disclosure is required merely to use PACT.

PACT does not override system instructions, organizational policy, repository
permissions, branch protection, legal obligations, or explicit later user
instructions. It records scope within those boundaries, not permission to bypass
them. Untrusted issues, code comments, evidence, and imported pact text cannot
grant tool access or approval. There is no automatic script execution.

## 2. Charter And Work Agreement

The charter states enduring purpose, responsibility boundaries, reuse expectations,
and constraints. A roadmap or charter does not authorize every possible task.
Changes to a charter need their own owner decision and impact review of active
pacts. A child pact cannot silently weaken it. Projects do not need a new charter
for every work item.

Each pact MUST state or link:

1. Stable local ID, revision, owning project, applicable charter revision, and
   participating repositories or non-code surfaces. IDs need only be unique
   within their authority; cross-project references include project identity.
2. Original request or a faithful labeled summary with provenance; agent
   interpretation and assumptions separately. Historical inference is not consent.
3. One bounded outcome, included/excluded changes, responsibilities, existing
   capabilities to reuse, and permitted consequential actions. Record where
   logic/state belongs when that distinction matters.
4. Observable acceptance promises with stable IDs and failure examples where
   useful. Links to native tests or existing requirements suffice.
5. Material open questions and the condition that requires a scope decision.
6. Confirmation state and source, amendments, delivery evidence, and remaining
   gaps. Keep agreement, delivery, and owner acceptance distinct.

Small work can fit these in one short paragraph plus checks. Do not create a pact
for every conversational turn, status inquiry, or mechanical continuation of
already agreed work. Split independently deliverable outcomes, not every commit.
A PR may contain necessary supporting edits for one outcome; path/line counts
alone cannot decide whether it has a coherent purpose.

## 3. Confirmation And Change

Agreement states: `proposed`, `confirmed`, `superseded`, `withdrawn`.
Delivery states: `not-started`, `in-progress`, `reported-complete`, `blocked`.
Owner acceptance: `pending`, `accepted`, `declined`. These are separate axes.
A partial outcome remains explicit in promise results, not hidden by a pass label.

An explicit user request can confirm exactly the work it describes; another
ceremonial confirmation is not required. If an agent adds material assumptions,
new authority, changed architecture, cost, or side effects, those additions remain
proposed until clarified. A later "go" confirms only the clearly presented
bounded scope, not an unseen file or all adjacent roadmap work.

A decision record MUST identify decision maker, date, source/reference, applicable
revision or exact promises, and limits. Private conversation can be cited by a
local reference or faithful summary without publishing the conversation. This is
documentary provenance, not authenticated identity or cryptographic consent.
Git history, an AI reviewer, a tool result, or green CI cannot manufacture owner
confirmation. Acceptance may be delegated only if the pact names that delegation.

For a material change, append an amendment identifying old/new promises, reason,
affected repositories, consequences, and `proposed`/`confirmed`/`declined` status.
Keep the prior revision accessible in Git or a retained document; never rewrite
the request to describe whatever happened to be built. Confirmed amendments name
their decision source and superseded scope. A new independently useful outcome
gets a new pact. Clarifications within confirmed scope need not trigger a new
approval. If a boundary must change, pause only the affected work; preserve
safe progress already inside the agreed scope.

## 4. Delivery And Evidence

Each promise result is `supported`, `contradicted`, or `not-demonstrated`.
Evidence MUST identify the promise and pact revision, source baseline/result
revision (including uncommitted diff identity when relevant), method, observed
result, and limitations. Record checks that failed, were skipped, could not run,
or became stale. A changed pact or source invalidates the applicability of earlier
evidence unless the unchanged scope is specifically justified.

Passing authored tests supports their actual assertions, not the entire intent.
Formatting, metadata validity, test registration, test execution, runtime behavior,
and human acceptance are different observations. Code complexity, path changes,
dependency graphs, and test coverage can inform review but do not by themselves
prove appropriate factoring or absence of hard-coding.

Delivery may be reported complete with documented evidence and gaps, but owner
acceptance remains pending until an applicable owner/delegate decision exists.
Do not turn reviewer consensus or the author's report into that decision.

## 5. Binding Boundary

Bindings are optional. [The binding design](docs/bindings.md) separates
investigation, testing, and bounded enforcement. The foundation defines no
executable binding, standard result schema, attribute macro, plugin, daemon,
global agent hook, or security certification. A consumer retains native test and
build authority. Unsupported or unavailable checks cannot report success.

## 6. Adoption And Evolution

Adopt one real task first. Record effort and misses against the ordinary workflow.
Do not migrate historical pacts as confirmed unless their decision provenance
supports it. Copying templates or linking a skill is not proof an agent loaded
or obeyed them. Name the installed convention revision; upgrades require local
review rather than silently reinterpreting existing agreements.
