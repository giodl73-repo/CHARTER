# Portfolio Doctrine Study

## Question

Do repeated repository practices justify a shared convention for principles,
invariants, and pitfalls?

## Evidence

An August 2026 filename audit of the TRACKER portfolio found:

- six canonical `PRINCIPLES.md` files;
- four canonical `INVARIANTS.md` files;
- three canonical `PITFALLS.md` files;
- five additional domain-split BISECT pitfall catalogs;
- principles embedded in FERRIS and STEWARD under repository-specific names;
- sixteen rubric files, which form a related but distinct scoring system.

Representative contracts:

| Repository | Form | Useful precedent |
|---|---|---|
| ICELINES | Invariants and pitfalls | Stable domain IDs, explicit lifecycle, solved failures retained, test links |
| BISECT | Domain pitfall library | Pattern, domain, detection difficulty, structural solution, proof, test |
| FERRIS | Engineering principles | Rationale, decision rule, prototype gate, role review |
| PROOF | Invariants and pitfalls | Explicit distinction between what must hold and how failure occurs |
| SIGNALS | Principles | Decision guidance connected to operational architecture |
| STACK-AND-TRACK | Principles | Each principle includes a test and failure example |
| CERES | Principles | Principle-to-role, rubric, and promotion-gate relationships |
| HUNT | Principles | Lessons promoted from expert review and failed tests |
| STEWARD | Principles and pitfalls | Paired positive and negative platform doctrine |

## Finding

The common capability is not a universal doctrine catalog. The repeated need is
a portable way to discover local doctrine, distinguish its three semantic
types, preserve stable identities and lifecycle, and link claims to evidence.

## Portfolio-scale pitfall families

The August 2026 adoption wave later expanded the evidence base to 92 indexed
repositories with 1478 doctrine entries and 529 pitfall entries. A
heading-profile sample of 456 pitfall entries showed that repeated failures
cluster around a small number of practical families:

| Family | Sample count | Open sample | Research interpretation |
|---|---:|---:|---|
| Validation and proof gaps | 238 | 62 | Green tests routinely miss stale commands, missing expected-failure checks, platform drift, formatter drift, static-analysis debt, and weak diagnostics. |
| Dependency and consumer ownership drift | 237 | 81 | Repos often fail when a downstream consumer, adapter, shared kernel, or submodule inherits policy it should only consume by contract. |
| Claim or authority overreach | 210 | 85 | Evidence is easily promoted into legal, clinical, civic, financial, compliance, approval, certification, award, hiring, lending, SLA, or customer-impact language. |
| Role, review, or governance drift | 201 | 75 | Panels, rubrics, templates, and review gates become stale or universalized unless local ownership and dissent are preserved. |
| Schema, API, or contract drift | 158 | 49 | URI, selector, JSON, event, parser, adapter, registry, and metadata shapes need consumer fixtures and migration notes. |
| Evidence custody and provenance drift | 143 | 49 | Source references, hashes, receipts, manifests, third-party rights, publisher records, and input locks drift without explicit custody checks. |
| Synthetic, fixture, or prototype overclaim | 131 | 48 | Seeded simulations, demos, local fixtures, prototypes, and first-public runs are often mistaken for real-corpus or customer evidence. |
| AI or provider grounding boundary | 78 | 28 | Generated prose can look cited or measured when it was only prompted with grounded context. |
| Performance, scale, or generalization overclaim | 65 | 26 | Local speed, benchmark, accuracy, scale, or national/general claims often outgrow the measured corpus. |
| Security, privacy, or safety side effects | 30 | 11 | Secrets, prohibited content, network effects, authorization, privacy, and operator safety need fail-closed gates rather than convention alone. |
| User-mode configuration failure | portfolio catch-up | 9 new entries / 4 existing coverage, plus giodl73-repo rename/link drift | Craftworks Dynamics and workspace-authoring research showed the family; the catch-up added or confirmed coverage across PROOF, WITNESS, STEWARD, LATTICE, FLETCH, SIGNALS, Formarium/LEXICON, SCENE, PROSE, SCORE, AMAZE, KILN, and RUNE, and the public front-door adoption added stale public pointer risk. |

The categories are multi-label. Their research value is that they convert
apparently repo-specific defects into reusable prompts for future adoption:
what can be overclaimed, what proof is not retained, what source or contract can
drift, what generated output may look grounded, and which neighboring repo may
inherit the wrong policy. The configuration-experience lens adds one more
prompt: which configuration action a target user will perform incorrectly even
when the underlying lifecycle, deployment, and validation primitives are
technically correct.

## Configuration catch-up evidence

The configuration-experience family became more valuable once it was used as a
portfolio review lens rather than only a Craftworks finding. The follow-on scan
found four recurring subpatterns:

- Source or derived-surface confusion: PROOF `SC-05`, FLETCH `FLETCH-PF-06`,
  and Formarium/LEXICON `FRM-PF-06` cover cases where generated summaries,
  caches, or renamed local paths can be mistaken for the editable source.
- Review or authority confusion: WITNESS `WIT-PF-06`, LATTICE `LAT-PF-06`,
  STEWARD `STW-PF-06`, plus existing KILN and RUNE entries cover cases where
  review mode, templates, or governed records look like production controls.
- Summary-to-command confusion: SCENE `SCENE-PF-06`, PROSE `PROSE-PF-06`, and
  SCORE `SCORE-PF-06` cover cases where a generated panel summary is mistaken
  for the correct next edit, revision, or composition action.
- Operator-state positive controls: AMAZE `AMZ-PF-03` and `AMZ-PF-04` show
  that explicit state visibility and reset semantics can already mitigate this
  family when designed as first-class user operations.

For research accounting, a bug or improvement should be counted as
PITFALL-discovered only when the review first names the pitfall family or ID,
the follow-up change repairs a specific user action or configuration surface,
and the validation evidence is retained in the repo or TRACKER wave record.

## V1 boundary

PITFALL standardizes Principles, Invariants, and Pitfalls only. Rubrics already
have a distinct numeric-evaluation purpose. ADRs, postmortems, patterns, and
lessons should remain local until repeated portfolio use demonstrates a stable
contract that is not reducible to the V1 triad.

## External comparison

Architecture Decision Records preserve the context and consequences of one
decision; PITFALL principles instead guide repeated decisions. Google SRE's
postmortem practice preserves incident learning and preventive actions; PITFALL
pitfalls promote recurring failure mechanisms into reusable repository memory.
Both precedents support immutable history, explicit review, and action-linked
evidence rather than a mutable advice page.
