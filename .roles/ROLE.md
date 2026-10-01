# PACT Review Panel

Review the active pact before the proposed implementation. These are lenses,
not extra human owners. Record reviewer identity, exposure, findings, disposition,
and remaining limits. A role pass never confirms an owner's request or amendment.

| Role | Question | Definition |
|---|---|---|
| Intent steward | Does the proposal preserve the request and surface consequential ambiguity? | [Role](parliament/intent-steward.md) |
| Boundary reviewer | Does it reuse the existing owner rather than introduce parallel authority? | [Role](parliament/boundary-reviewer.md) |
| Evidence skeptic | Can a polished record falsely imply delivery, approval, or freshness? | [Role](parliament/evidence-skeptic.md) |
| Adoption minimalist | Can an ordinary small task use this without expensive ceremony? | [Role](parliament/adoption-minimalist.md) |

Use these four lenses for convention changes. For substantial design and initial
publication, request fresh agents for an intent/adoption lane and a
boundary/evidence lane. They may share model/tool blind spots; this is internal
agent review, not independent human validation or security isolation.
If unavailable, record same-agent review honestly and leave independent review
pending. Resolve actionable major findings before publishing the affected claim.
Consult [doctrine](../.pitfall/PITFALL.md) and [trace](../docs/vtrace/TRACE.md)
rather than copying them into role files.
