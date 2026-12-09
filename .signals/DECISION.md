# CHARTER repository checker adoption

## Decision

Pilot a small SIGNALS decision record alongside the repository checker.
Revisit adoption after a maintainer uses the record to make or revise a real
project decision.

## Status quo

Maintainers review proposals in project plans and pull requests, then consult
the existing SIGNALS prompts when a decision warrants deeper analysis. That
avoids another required file and preserves project-specific judgment. The
baseline comparison and evidence gaps may be hard to find later.

## Proposed change

Offer an optional record that keeps the baseline, proposed change, evidence,
uncertainties, and revisit condition together. The Rust checker identifies
missing sections and leaves the decision with its owner.

## Evidence

[Existing pilot runs](../context/waves/2026-12-08-portfolio-foundation/WAVE.md)
show that structural repository checks can surface concrete documentation
gaps. They do not measure whether a SIGNALS decision record improves decisions.
[The SIGNALS comparison method](../projects/signals/signals/discover-compare.md)
supplies the baseline-first approach.

## Open questions

Whether maintainers use the record when priorities change, and whether the
added upkeep is worth the clarity, are unmeasured.

## Revisit when

Review after one actual proposal is revised, deferred, or accepted using this
format. Keep the format if the record makes the reason and supporting evidence
easier to recover.
