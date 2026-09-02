# PITFALL Role Index

PITFALL changes use four core review lenses and category-triggered specialist
lenses.

| File | Role | Primary concern |
|---|---|---|
| [Doctrine Steward](parliament/doctrine-steward.md) | Doctrine Steward | Semantic separation and lifecycle coherence |
| [Evidence Auditor](parliament/evidence-auditor.md) | Evidence Auditor | Honest status, proof, enforcement, and test links |
| [Adopter Advocate](stakeholders/adopter-advocate.md) | Adopter Advocate | Incremental adoption and local ownership |
| [Simplicity Skeptic](parliament/simplicity-skeptic.md) | Simplicity Skeptic | Small V1 and deletion of unpaid structure |

Specialist lenses are required when a change touches their category:

| File | Role | Primary concern |
|---|---|---|
| [Validation Engineer](parliament/validation-engineer.md) | Validation Engineer | Retained proof, expected failures, diagnostics, and platform checks |
| [Boundary Authority Reviewer](parliament/boundary-authority-reviewer.md) | Boundary Authority Reviewer | Claim strength, customer/public language, and domain authority boundaries |
| [Integration Custodian](parliament/integration-custodian.md) | Integration Custodian | Consumer, dependency, compatibility, migration, and handoff boundaries |
| [Source Custody Reviewer](parliament/source-custody-reviewer.md) | Source Custody Reviewer | Provenance, source status, manifests, receipts, rights, and licenses |
| [AI Grounding Reviewer](parliament/ai-grounding-reviewer.md) | AI Grounding Reviewer | Generated-output labels, provider swap-points, and prompt/evidence separation |
| [Safety Privacy Reviewer](parliament/safety-privacy-reviewer.md) | Safety Privacy Reviewer | Security, privacy, safety, secrets, prohibited content, and side effects |
| [Configuration Experience Reviewer](parliament/configuration-experience-reviewer.md) | Configuration Experience Reviewer | User-mode configuration, wayfinding, onboarding, generated views, and handoff |

## Productive tensions

| Pulls | Against | Because |
|---|---|---|
| Doctrine Steward | Adopter Advocate | Semantic consistency can demand migrations that disrupt useful local forms. |
| Evidence Auditor | Doctrine Steward | Strong evidence requirements can turn guidance into a heavy compliance system. |
| Simplicity Skeptic | Evidence Auditor | A smaller contract can omit evidence fields needed to prevent status inflation. |

Adopter impact and local ownership block before expanding the convention.
Evidence claims block before publication. Resolve remaining scope disputes by
retaining the smallest field set that distinguishes the three artifact types and
supports an executable checker.

## Review order

1. Doctrine Steward classifies the proposed semantic contract.
2. Adopter Advocate checks it against existing repository forms.
3. Evidence Auditor verifies lifecycle and proof claims.
4. Simplicity Skeptic rejects fields or types without repeated evidence.
5. Category-triggered specialist lenses review the risk families touched by the
   change.

## Portfolio Pitfall Category Coverage

The portfolio taxonomy does not require every role on every change. Use core
lenses on PITFALL contract changes, then add specialist lenses when a category
is in scope. Domain expertise still remains with each adopting repo's own roles.

| Pitfall family | Primary PITFALL lens | Required local supplement |
|---|---|---|
| Validation and proof gaps | Validation Engineer | Test, release, or platform owner for the affected repo. |
| Dependency and consumer ownership drift | Integration Custodian | Upstream/downstream owner or integration reviewer. |
| Claim or authority overreach | Boundary Authority Reviewer | Domain authority reviewer such as legal, clinical, civic, finance, safety, or compliance where relevant. |
| Role, review, or governance drift | Doctrine Steward | Local governance or role owner. |
| Schema, API, or contract drift | Integration Custodian | Consumer, compatibility, or migration owner. |
| Evidence custody and provenance drift | Source Custody Reviewer | Source, license, or publisher custodian. |
| Synthetic, fixture, or prototype overclaim | Boundary Authority Reviewer | Customer, release, or research owner. |
| AI or provider grounding boundary | AI Grounding Reviewer | Provider/integration owner for generated-output surfaces. |
| Performance, scale, or generalization overclaim | Evidence Auditor | Benchmark, research, or corpus owner. |
| Security, privacy, or safety side effects | Safety Privacy Reviewer | Security, privacy, safety, or operator owner; PITFALL records the failure memory but does not replace specialist review. |
| User-mode configuration failure | Configuration Experience Reviewer | Product, docs, design, support, or target-user representative for the affected workflow. |

Add another PITFALL role only if a repeated category cannot be reviewed by one
of these lenses without expanding the V1 contract. Prefer local specialists
cited in evidence, VTRACE rows, or repo-local role reviews whenever the issue is
domain authority rather than PITFALL structure.

## PITFALL gates

| Pitfall | Gate | Required roles |
|---|---|---|
| `PT-PF-04` | Solved memory retention. Changes to lifecycle vocabulary, checker warnings, templates, or adoption guidance must preserve solved and superseded pitfall entries with a test, evidence link, or translation/supersession note; deletion remains a review and Git-history concern. | Doctrine Steward; Evidence Auditor; Adopter Advocate; Simplicity Skeptic |
