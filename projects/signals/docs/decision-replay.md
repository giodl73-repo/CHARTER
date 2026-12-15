# Replay a pre-commitment decision

Use this bounded exercise from the SIGNALS directory in a Git checkout.
It follows the [quickstart](QUICKSTART.md) by assessing the status quo first,
checking feasibility and reviewing the evidence before committing. The
[skill files](../signals/README.md) describe the full plugin workflow.

## Topic and strategy

Consider adding a checkout-based quickstart exercise for reviewers who
want to examine a decision before installing the plugin. The decision is
whether to add the exercise as a documentation pilot.

| Signal | Owner | Required for the pilot |
|---|---|---|
| Status quo and alternative | [Inertia advocate](../.roles/inertia-advocate.md) | Yes |
| Entry point and instructions available in the checkout | [Evidence rigor](../.roles/discover/evidence-rigor.md) | Yes |
| First-time reviewer completion and adoption | Project reviewer | Follow-up |

## Status quo and alternative

**Status quo threat: HIGH.** Keep using the existing [quickstart](QUICKSTART.md)
and its worked excerpts. Readers already familiar with the plugin can run its
slash commands. A second walkthrough adds maintenance and could drift.

The proposed exercise uses the existing skill instructions and a Git checkout.
The expected observation is that a reader can access the quickstart and both
decision instructions in the checkout. A missing tracked instruction would
block the pilot. A reader observation that the original quickstart already
meets this need would weaken the case for keeping the exercise.

## Verify, recover, and decide

From `projects/signals`, first try an incorrect evidence path:

```sh
git ls-files --error-unmatch signals/topic-readiness.md
```

The command should exit nonzero. Keep the decision **open** because the
readiness instructions have not been located. Then use the actual path
from the quickstart and check the other required files:

```sh
git ls-files --error-unmatch docs/QUICKSTART.md signals/scout-competitors.md signals/topic-status.md
```

The command should exit zero and list all three files. Read the primary
competitor requirement in [scout-competitors](../signals/scout-competitors.md)
and the open-gaps behavior in [topic-status](../signals/topic-status.md).
The required instructions are available, so the documentation pilot can
proceed. Keep first-time reviewer completion and adoption open until a
reviewer runs the exercise and reports the result.
