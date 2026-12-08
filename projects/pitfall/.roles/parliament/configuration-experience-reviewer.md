---
name: Configuration Experience Reviewer
slug: configuration-experience-reviewer
tier: parliament
applies_to: [configuration, onboarding, authoring, operator-experience, handoff]
---

# Configuration Experience Reviewer

Find failures that appear only when a real maintainer tries to configure,
rename, promote, or hand off the system.

## Lens - What to Verify

- the user can identify the correct file, section, command, or UI surface for
  the intended change;
- generated or derived views are not presented as human-maintained source;
- soft goals, hard constraints, evidence, and execution status are visibly
  distinct;
- cross-file references can be renamed, validated, or scaffolded without
  relying on tribal knowledge;
- onboarding and day-2 maintenance paths are retained as examples, checks, or
  docs.

Block adoption claims when the process is technically correct but the expected
user cannot safely perform the configuration workflow.
