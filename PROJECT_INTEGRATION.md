# Portfolio project and workbench integration

Use `projects/<id>/` for a named project. Its directory contains its own source, build entry points, tests, licenses, and evidence. Register each import in [the project catalog](projects/catalog.json) using `portfolio.project-catalog.v1`.

| Field | Meaning |
| --- | --- |
| `id` | Stable, human-recognizable project ID used in the launcher URL |
| `label` | A short description of the project |
| `path` | Project directory relative to the destination repository root |
| `source` | Public destination source URL |
| `workbench` | Verified browser entry point, or null for a source-only project |
| `review_panel` | Optional accountable panel, `project` or `host` |

The [shared launcher](https://giodl73-repo.github.io/NETWORK/) uses the catalog to route browsers to independently built project workbenches. Keep the project's inputs, Rust/WASM module, evidence, and outputs together. A browser release needs an accessible title, a readiness or error state, and reproducible scenario or build provenance. Preserve existing workspace boundaries, source access rules, share URLs, and downloads.

For a cutover, pin the source tree, exercise the original project checks from the new directory, and verify the public route and one representative interaction. For a reusable crate, also exercise an existing downstream consumer. Record exceptions before declaring the cutover complete.

[Repository setup and acceptance record](contracts/repo-setup.md)

[Workbench UX and runtime acceptance](contracts/workbenches.md)

[BICK Rust workspace architecture](contracts/bick.md)

## Shared operating rules

Follow the [portfolio project-hosting standard](https://github.com/giodl73-repo/giodl73-repo/blob/main/docs/project-hosting-standard.md). Keep the [project index](projects/README.md), [catalog data](projects/catalog.json), and [review roles](.roles/ROLE.md) in sync. Record the validation command, source revision, result, and outstanding evidence for changed public contracts.

## Review ownership and project validation

A catalog project can declare `"review_panel": "project"` for its own
`.roles/ROLE.md` or `"review_panel": "host"` for the host index. An
undeclared project with a local index uses that panel by default. An
undeclared project without an index receives a missing-ownership advisory.
A declaration that names an absent index fails validation.

The project remains the scope for its adopted ROLES, PITFALL, PACT, SIGNALS,
and VTRACE records. Reusing a host panel supplies review ownership. A
reviewer still needs project-specific evidence, including the tested revision
and outstanding checks. Use the host-owned acceptance fallback for a pinned
project that cannot carry its own acceptance file.

When migrating, compare the destination with the pinned source for panels,
pitfalls, agreements, decisions, and trace records. Record any intentional
omissions and where the controlling evidence is retained. A catalog audit
validates the records supplied to it. The source comparison establishes
whether migration preserved them.
## Enforce a host membership contract

A host can opt in at the top level of its project catalog:

```json
"membership_contract": {
  "schema": "charter.project-membership.v1",
  "required_project_files": ["docs/project-contract.md"]
}
```

The file list is optional. Paths are relative to the member project and
must stay inside the host repository. Use the list for host-specific
artifacts that every member must provide.

The contract checks each member's catalog label, HTTPS source pointer,
explicit workbench URL or null, README, resolved review panel, acceptance
record, and host-required files. The member's adopted structural checks
must pass as well. CHARTER reports per-project results in
`project_membership` and fails the check for unmet requirements. Invalid
catalog entries, such as a missing project path, are reported as catalog
findings. Hosts can run the same check locally or as a required merge
check for catalog changes.

The acceptance record can be project-local or use the host fallback. A
membership pass establishes the required structure. Reviewers still
evaluate runtime evidence, permissions, and readiness. Clients can reuse
the Rust membership rule or display its structured findings.
