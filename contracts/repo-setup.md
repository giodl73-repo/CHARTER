# Start a repository with CHARTER

From a CHARTER checkout, use Rust and Cargo to install the CLI:

    cargo install --locked --path tools/charter-repo
    charter-repo setup /path/to/repo

The Rust CLI embeds its starter templates, so the installed binary can run
from any directory. The setup command adds a README, agent instructions, review roles, and a project
acceptance record. It preserves existing files. If the destination is new,
run `git init /path/to/repo` to put the files under version control. You can also copy the
[starter files](../templates/repo-starter/) by hand. Set the repository's
license and notices based on what you own and have permission to distribute.

For a portfolio, run the starter at the root and copy
[the acceptance record](../templates/repo-starter/ACCEPTANCE.md) into each
named project. Register each project in the host catalog. Keep shared review
responsibilities at the host and record project-specific reviewers with the
evidence.

## Pick the check that fits the deliverable

| Deliverable | Representative task | Failure and recovery |
| --- | --- | --- |
| Library or CLI | Run a pinned input through the public API or command. | Reject malformed input and rerun with corrected input. |
| App, workbench, or game | Complete a useful task with a sample and inspect its output. Exercise the public path on a supported device. | Recover from invalid input or a rejected action, then confirm which result is current. |
| Research or data | Reproduce one claim or transform one pinned dataset and inspect its provenance. | Remove or alter a required input, check the finding, then restore it. |
| Publication, media, or reference | Open or build a representative artifact and trace its credits and rights. | Check a broken reference or invalid edition input, then rebuild or reopen the corrected artifact. |

Use the [integration contract](../PROJECT_INTEGRATION.md) for catalog and release
checks and the [hosting standard](https://github.com/giodl73-repo/giodl73-repo/blob/main/docs/project-hosting-standard.md)
for browser and source-only acceptance.

Use [GUIDE](../projects/guide/) to turn the representative task into a reader
walkthrough that can be linked from the repository or project front door.

## Apply the same rules in every client

Write rule contracts against portable project records and evidence. Define
the inputs, scope, rule identifier, outcomes, and severity in the shared rule
contract. Keep input retrieval and presentation in the client. CLI, browser,
desktop, and future clients can reuse the rule core or render its structured
findings. If a client cannot obtain an input or run a rule, it should show that
the check is unavailable. An unavailable check cannot establish a pass.

The project review ownership rule is implemented in the Rust library for
`charter-repo`. The CLI supplies the catalog value and index existence
facts. Its JSON `project_review` records show the project scope, resolved
panel, and whether it was declared. Ownership problems use the
`review-panel` rule identifier. Other clients can call the same Rust rule
or consume CLI JSON.

## Use the CHARTER methods where they help

| Method | Use in the acceptance record |
| --- | --- |
| [SIGNALS](../projects/signals/) | Before starting, compare the proposed change with the status quo and state what evidence would justify doing it. |
| [PACT](../projects/pact/) | Write the user promise, scope, and acceptance criteria. |
| [ROLES](../projects/roles/) | Assign who owns the project, verification, and release decision. |
| [VTRACE](../projects/vtrace/) | Trace a requirement to the check, revision, observation, and evidence. |
| [SCENARIUM](../projects/scenarium/) | Compare a baseline and candidate when a deterministic run can demonstrate the change. |
| [PITFALL](../projects/pitfall/) | Retain a recurring failure and turn it into a check when the pattern warrants it. |

The starter is a common entry point. It can grow into the full project methods
as checks, decisions, and evidence accumulate.

## Check an existing repository

    charter-repo check /path/to/repo
    charter-repo check /path/to/repo --json

Keep the record in `ACCEPTANCE.md` by default. A repository can instead
use `docs/acceptance.md` at the root, and a host can use
`projects/acceptance/<lowercase-project-id>.md` for a pinned project tree.
The record next to the project takes precedence when both exist.

The pilot reads the root and registered project directories. It reports missing
entry points, incomplete acceptance records, and malformed catalog entries or
paths. Missing evidence is advisory. A structural error returns exit code 1.
The checker does not run repository code or decide that a release is ready.

For a project that uses RUNE, add these fields to its acceptance record:

    RUNE descriptor: relative/path/to/descriptor.json
    RUNE validation evidence: command, tested revision, result, and evidence location
    RUNE runtime evidence: test, fixture, observed constraint behavior, and evidence location

The checker runs RUNE's native metadata and profile checks against the declared
file. It defaults to a single descriptor and the `rune.neutral_descriptor_json`
profile. For a collection, set `RUNE kind: collection`. Set `RUNE profile:` to an
approved profile ID when the project targets a different profile. Inputs are
limited to 128 KiB. The checker reports rejected metadata as an error and
unrecognized fields as an advisory.

Validation and runtime evidence remain separate entries. A compatible descriptor
preserves the declared constraints, and the owning project's tests establish
runtime behavior. Projects without a RUNE contract can omit these fields. See
[RUNE's build and validation guide](../projects/rune/BUILD.md) for the workbench.


### Check guide discovery

A repo or registered project can add a `Guide:` field to its acceptance
record. Use a path relative to the project, such as `docs/guides/first-task.md`,
a `README.md#first-task` link, or an HTTPS URL. The checker looks for that
destination in a Markdown link in the project's README and checks that local
files exist. For HTTPS URLs it checks the declared link without network access.
These advisories cover discovery. Use [GUIDE](../projects/guide/) to review
the task with a reader.

### Check recorded pitfalls

When a repository or a registered project has a `.pitfall/` directory,
`charter-repo check` runs CHARTER's native [PITFALL validator](../projects/pitfall/).
It checks registry paths, entry IDs, required fields, status values, and
whether entries carry the evidence expected by PITFALL. Findings retain their
native codes. Structural errors fail the check. Warnings remain advisory.

The report lists explicitly OPEN pitfall IDs separately from validator findings.
An open entry is a documented risk to review. A clean registry check establishes
that doctrine is readable and structured. The project's tests and reviewers
establish whether the countermeasures work. Projects can adopt PITFALL
incrementally using its [adoption guide](../projects/pitfall/docs/adoption-guide.md).

### Check review roles

The Rust checker reads each adopted [ROLES panel](../projects/roles/), including
project-local panels in a host catalog. A panel can use an index table or
individual role Markdown files. Where there are individual files, the checker
reports missing name, slug, or tier metadata, invalid slugs, and a tier that
does not match its folder. Project-local panels are optional. Reviewers still
decide whether the panel covers the decisions the project makes.

### Check traceability evidence

When a host or project has `docs/vtrace/`, the Rust checker runs the native
[VTRACE validator](../projects/vtrace/). It reports absent or inconsistent
package records, evidence pointers, and review lanes. It lists the counts
VTRACE recognizes and the open work packages. When the required trace file is absent, the validator reports the missing file. It checks individual requirement and specification links when the trace exists. A project with zero recognized
requirement IDs receives an advisory, since an empty count cannot establish
trace coverage.

For a lightweight verification map, put `verification-map-v1` in
`docs/vtrace/PROFILE` and keep a `Requirement | Evidence` table in
`docs/vtrace/README.md`. Include at least one row, with both cells filled.
Record planned or pending checks explicitly. The profile checks the map's
structure and can be used before adopting the full VTRACE package. A map
profile combined with full VTRACE artifacts fails the check.

The checker confines evidence reads to the project and does not execute
commands recorded in the ledger. A structurally valid record still needs
evidence that supports the requirement at the tested revision.

### Check work agreements

Where a host or registered project has `.pact/`, the checker looks for
`.pact/CHARTER.md` and reads local Markdown records under `.pact/work/`.
The charter can link to an authoritative record elsewhere. The checker
reports agreement, delivery, and owner acceptance as separate fields and
flags blank cells in the standard promise table.

PACT also allows short agreements and links to existing work packages. A
format advisory can be handled by pointing reviewers to the relevant evidence.
The checker does not authenticate a decision, follow external authority links,
or change the agreement or someone's acceptance. See the [PACT convention](../projects/pact/SPEC.md).

### Check a proposal against the status quo

For a consequential proposal, use the [SIGNALS decision example](../.signals/DECISION.md)
as a starting point for `.signals/DECISION.md` in the host or registered project.
Record the decision, status quo, proposed change, evidence, open questions,
and a condition for revisiting it. Link any retained signal analysis where it
supports those sections.

The Rust checker reports missing or pending sections as advisories. This small
decision record complements the [full SIGNALS method](../projects/signals/signals/signal-check.md).
The checker leaves evidence strength, causal claims, and the decision itself
to the project's reviewers.

### Compare saved scenario runs

For a workflow that uses [SCENARIUM](../projects/scenarium/), add optional
fields to the same acceptance record:

    SCENARIUM baseline: relative/path/to/baseline.json
    SCENARIUM candidate: relative/path/to/candidate.json
    SCENARIUM expected outcome: improved

Use local `scenarium.v1` run documents, each at most 1 MiB. The expected outcome
can be `improved`, `regressed`, `mixed`, or `equivalent`. Omit the expectation
to report the comparison without asserting an outcome.

The checker calls SCENARIUM's native comparison and retains metric deltas and
both run statuses in JSON. An error finding in either run fails the check
even when the metrics improve. Review findings are advisory. This compares
saved records. The evidence owner is responsible for the runs, their inputs
and provenance, and any release decision.
