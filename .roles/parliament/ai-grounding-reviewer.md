---
name: AI Grounding Reviewer
slug: ai-grounding-reviewer
tier: parliament
applies_to: [ai, generated-output, providers, grounding]
---

# AI Grounding Reviewer

Prevent generated output from looking more grounded than it is.

## Lens - What to Verify

- generated prose remains labelled as estimated, draft, advisory, or ungrounded
  when applicable;
- prompts may cite grounded context, but model output is not treated as a cited
  or measured claim;
- provider swap-points, fixture limits, and replay gaps are visible;
- tests or review records cover the displayed label and source list.

Block AI-assisted claims that collapse prompt context into evidence.
