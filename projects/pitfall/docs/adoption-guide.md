# Adopting PITFALL

## 1. Index before rewriting

Create `.pitfall/PITFALL.md` and link existing principles, invariants, and pitfalls in
their current locations. Record a local namespace and owner for each document.

## 2. Classify entries by the question they answer

| If the entry answers... | Use |
|---|---|
| How should we decide? | Principle |
| What property must remain true? | Invariant |
| How does this class of system fail? | Pitfall |

Move goals to plans, one-time decisions to ADRs, incidents to postmortems, and
numeric evaluation criteria to rubrics.

The V1 triad is intentionally complete for doctrine, but not complete for all
project records:

| Need | Keep it as |
|---|---|
| Work to schedule | Issue, wave, pulse, or work package |
| One decision and its alternatives | ADR or decision record |
| One incident timeline | Postmortem |
| Numeric artifact scoring | Rubric or scorecard |
| Mission-to-evidence chain | VTRACE |
| Reviewer authority | ROLES |
| Reusable failure memory | Pitfall |

If a new idea does not answer one of the three doctrine questions, link it from
PITFALL evidence instead of adding a fourth doctrine type.

## 2a. Start with the common pitfall families

Portfolio adoption through 92 indexed repositories found 1478 doctrine entries
and 529 pitfall entries. A heading-profile sample of 456 pitfall entries shows
that most useful pitfalls are not exotic bugs; they are repeated boundary,
evidence, validation, and promotion failures.

Use these families as prompts when adding a new repo:

| Family | Sample count | Open sample | What to look for | Good countermeasure |
|---|---:|---:|---|---|
| Validation and proof gaps | 238 | 62 | Green tests, stale proof commands, expected-failure cases, diagnostics, platform drift, formatter or static-analysis debt. | Retained proof command, negative fixture, named diagnostic, CI/local validation list, and linked invariant. |
| Dependency and consumer ownership drift | 237 | 81 | A downstream repo, adapter, shared kernel, submodule, or consumer starts inheriting policy it does not own. | Boundary statement, consumer-owned acceptance gate, compatibility canary, and explicit handoff owner. |
| Claim or authority overreach | 210 | 85 | Evidence is phrased as legal, clinical, financial, civic, compliance, approval, certification, award, hiring, lending, SLA, or customer-impact authority. | Nonclaim labels, role review, claim owner, release gate, and public wording check. |
| Role, review, or governance drift | 201 | 75 | Templates, panels, rubrics, or review gates look current or universal when they are local, stale, or unresolved. | Dated review record, local role names, unresolved dissent, and refresh trigger. |
| Schema, API, or contract drift | 158 | 49 | URI, selector, JSON, event, registry, parser, adapter, or metadata shapes change without consumer rehearsal. | Versioned contract, typed validator, compatibility fixture, and migration note. |
| Evidence custody and provenance drift | 143 | 49 | Source references, hashes, receipts, manifests, third-party rights, publisher records, or input locks become stale or ambiguous. | Source-custody status, digest check, manifest refresh, license boundary, and proof packet. |
| Synthetic, fixture, or prototype overclaim | 131 | 48 | Seeded simulations, demos, local fixtures, prototypes, or first-public runs are treated as real-corpus or customer evidence. | Seed/run labels, fixture tier, customer-approved corpus gate, and explicit synthetic limitation. |
| AI or provider grounding boundary | 78 | 28 | Generated prose is treated as cited or measured because it was prompted with grounded context. | `Estimated` label, `grounded false`, source list, provider swap-point note, and output test. |
| Performance, scale, or generalization overclaim | 65 | 26 | Local speed, benchmark, accuracy, scale, or national/general claims outgrow the measured corpus. | Bounded benchmark fixture, named corpus, confidence/sensitivity note, and no-generalization language. |
| Security, privacy, or safety side effects | 30 | 11 | Secrets, prohibited content, network effects, authorization, privacy, or operator safety rely on convention rather than enforcement. | Fail-closed validator, no-network/no-secret fixture, operator/safety gate, and side-effect inventory. |
| User-mode configuration failure | portfolio catch-up | open class | The system is technically coherent, but a maker, operator, auditor, or partner cannot safely find, edit, validate, or hand off the configuration. | User task fixture, generated-view rule, rename/scaffold command, onboarding path, and clear soft-goal versus hard-constraint labels. |

Counts are multi-label: one pitfall can belong to more than one family. That is
expected. Prefer the family that tells the maintainer what to do next.

For each new repo, ask:

1. What would a customer, paper, demo, or downstream repo overclaim?
2. Which proof is currently manual, stale, negative-only, or not retained?
3. Which source, hash, fixture, schema, or review record could drift silently?
4. Which generated or AI-assisted output might look more grounded than it is?
5. Which neighboring repo might accidentally inherit this repo's policy?
6. Which configuration workflow would a realistic user perform incorrectly even
   if the underlying process model is sound?

## 3. Stabilize identities

Choose a short repository or domain prefix and assign IDs without renumbering
existing entries. Examples: `DP-01`, `FP-04`, `MD-I-03`.

## 4. Make evidence honest

- Add a decision rule or test to principles.
- Add a claim, status, and test or enforcement mechanism to invariants.
- Add a pattern, structural countermeasure, status, and evidence to pitfalls.
- Add domain and detection-difficulty context to new pitfalls; improve legacy
  catalogs incrementally when warnings identify useful gaps.
- Use OPEN or PARTIAL when proof is incomplete.
- Retain SOLVED and SUPERSEDED pitfalls. Each surviving solved or superseded
  entry should keep a test, evidence link, or translation/supersession note; the
  validators warn when that retention anchor is missing.

## 5. Review through local roles

The technical owner checks semantic correctness. An evidence reviewer checks
claims and test links. An adopter or operator checks whether the doctrine helps
real decisions. A simplicity reviewer rejects fields that do not pay for
themselves.

For portfolio-scale adoption, add category-triggered specialist lenses from
`.roles/ROLE.md` when the change touches validation, authority, integration,
source custody, AI grounding, safety/privacy side effects, or user-mode
configuration experience.

The Craftworks Dynamics and workspace-authoring review is the reference case
for configuration experience. It showed that solution ALM can be structurally
well covered while common users still fail on wayfinding, generated-looking
summary tables, ASCII diagram edits, role/skill/task cross-references, and the
boundary between wishes, hard constraints, status, and audit evidence.

The follow-on portfolio catch-up found the same family outside Craftworks. Use
these subpatterns as prompts when reviewing configuration-heavy repositories:

- Generated or derived surfaces can look like editable source truth, as in
  PROOF `SC-05`, FLETCH `FLETCH-PF-06`, and Formarium/LEXICON `FRM-PF-06`.
- Review views, approvals, and governed records can be mistaken for authority
  to change production behavior, as in WITNESS `WIT-PF-06`, LATTICE
  `LAT-PF-06`, STEWARD `STW-PF-06`, KILN, and RUNE.
- Panel summaries can look like the next authoring command, as in SCENE
  `SCENE-PF-06`, PROSE `PROSE-PF-06`, and SCORE `SCORE-PF-06`.
- Operator-state affordances can be the positive control, as in AMAZE
  `AMZ-PF-03` and `AMZ-PF-04`.

Count a later repair as a PITFALL-led improvement only when it cites the
pitfall ID, names the repaired user action or configuration surface, and keeps a
validation artifact that can be rerun or reviewed.

## 6. Validate

```powershell
cargo run -q -p pitfall-cli -- C:\path\to\repository
cargo run -q -p pitfall-cli -- C:\path\to\repository --format json
```

The checker verifies discoverability and structural contracts. It cannot decide
whether a principle is wise, an invariant is true, or a countermeasure is
sufficient.

The Rust parser accepts heading-based entries and compact invariant tables.
Repository-local lifecycle words remain visible in `status_raw`; known PITFALL
terms also receive a typed canonical status.

## Migration examples

- ICELINES can index `design/INVARIANTS.md` and `design/PITFALLS.md` without
  moving either file.
- FERRIS can index `docs/governance/ENGINEERING_PRINCIPLES.md`.
- BISECT can register multiple domain-specific pitfall documents under one
  namespace or separate namespaces.
- PROOF and MDPath can preserve their mirrored doctrine while declaring which
  repository owns each canonical file.
