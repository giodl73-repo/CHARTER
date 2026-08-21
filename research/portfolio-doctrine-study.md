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
