# PITFALL Role Index

PITFALL changes use four active review lenses.

| File | Role | Primary concern |
|---|---|---|
| [Doctrine Steward](parliament/doctrine-steward.md) | Doctrine Steward | Semantic separation and lifecycle coherence |
| [Evidence Auditor](parliament/evidence-auditor.md) | Evidence Auditor | Honest status, proof, enforcement, and test links |
| [Adopter Advocate](stakeholders/adopter-advocate.md) | Adopter Advocate | Incremental adoption and local ownership |
| [Simplicity Skeptic](parliament/simplicity-skeptic.md) | Simplicity Skeptic | Small V1 and deletion of unpaid structure |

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
