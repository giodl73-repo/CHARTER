$ErrorActionPreference = 'Stop'

function Assert-Contains {
  param(
    [string]$Path,
    [string]$Needle
  )

  $text = Get-Content -Raw -LiteralPath $Path
  if ($text.IndexOf($Needle, [StringComparison]::Ordinal) -lt 0) {
    throw "Missing expected text in ${Path}: ${Needle}"
  }
}

Assert-Contains 'PITFALLS.md' '## PT-PF-04: Solved knowledge is deleted'
Assert-Contains 'PITFALLS.md' '**Status:** MITIGATED'
Assert-Contains 'PITFALLS.md' 'PITFALL103'
Assert-Contains 'PITFALLS.md' 'test_solved_pitfall_without_retention_anchor_warns'

Assert-Contains 'INVARIANTS.md' 'PT-I-06: Solved Pitfalls Keep Retention Anchors'
Assert-Contains 'INVARIANTS.md' 'PT-PF-04'
Assert-Contains 'docs/solved-memory-retention.md' '`PT-PF-04`'
Assert-Contains 'docs/solved-memory-retention.md' '`PITFALL103`'
Assert-Contains 'SPEC.md' 'Solved and superseded entries should keep a retention anchor'
Assert-Contains 'docs/adoption-guide.md' 'Retain SOLVED and SUPERSEDED pitfalls'

Assert-Contains '.roles/ROLE.md' '## PITFALL gates'
Assert-Contains '.roles/ROLE.md' '`PT-PF-04`'
Assert-Contains '.roles/ROLE.md' 'Doctrine Steward; Evidence Auditor; Adopter Advocate; Simplicity Skeptic'

Assert-Contains 'crates/pitfall-core/src/lib.rs' 'PITFALL103'
Assert-Contains 'tools/check_pitfall.py' 'lacks retention evidence'
Assert-Contains 'tests/test_check_pitfall.py' 'test_superseded_pitfall_translation_note_preserves_memory'

Write-Host 'PITFALL solved memory retention check passed.'
