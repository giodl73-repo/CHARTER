# BICK Rust workspace architecture

BICK defines four crate roles. Use the report to compare a workspace with
the convention before adopting it as a CI gate.

| Role | Responsibility | Allowed direct dependencies on workspace members |
| --- | --- | --- |
| Binary | Compose implementations and adapt a process or WASM entry point | Implementation, Contract, Kit |
| Implementation | Own behavior and concrete adapters | Contract, Kit |
| Contract | Own shared interfaces and data that cross component boundaries | Kit |
| Kit | Provide workspace-independent helpers | None |

An implementation that calls a peer through a shared interface can depend
on the contract, while the entry point selects and connects both
implementations. Use the roles for boundaries the workspace actually
needs. A crate count alone gives little evidence about coupling.

The role model and adoption approach draw on Bas Brekelmans's account of
[shaping the Copilot Cowork workspace](https://commandline.microsoft.com/how-we-built-copilot-cowork-python-to-rust-migration/#lesson-5-shape-the-codebase-for-parallel-work).
The reported maximum depth of three was a project-specific gate.

## Roles for frozen workspace members

Prefer declaring roles in the package manifest. When an imported or frozen
member manifest has to remain byte-identical, declare its role by Cargo
package name in the owning workspace manifest.

```toml
[workspace.metadata.bick.roles]
frozen-kernel = "kit"
```

BICK reports the workspace declaration as the role source and applies the
same dependency rules. Names must resolve to workspace members. If the
member also declares a role, both declarations must agree. Separate Cargo
workspaces need their own declarations.

When the workspace root manifest itself must remain byte-identical, place
`bick-roles.json` next to its `Cargo.toml`.

```json
{
  "schema": "charter.bick.roles.v1",
  "roles": { "frozen-adapter": "binary" }
}
```

Use Cargo package names and the same four crate roles. BICK rejects unknown
members and conflicting declarations. When roles agree, the report credits
package metadata first, then workspace metadata, then the role file. The
usual role checks and dependency rules apply to all three sources.

## Run the review

Install the CLI from the CHARTER root, then pass a workspace directory or
a Cargo manifest. Run separately for each independent workspace.

    cargo install --locked --path tools/charter-repo
    charter-repo bick /path/to/workspace
    charter-repo bick /path/to/Cargo.toml --json

For a Git checkout with multiple workspaces, use discovery:

    charter-repo bick /path/to/checkout --discover --json --enforce

Discovery examines tracked Cargo manifests under the supplied directory.
Cargo resolves member manifests to their workspace root, and BICK audits
each distinct root once. Separate browser, adapter, vendor, and replay
workspaces are included if their manifests are tracked. Use a narrower
directory or the single-workspace form when reviewing only one delivery
surface. Untracked build artifacts and uninitialized submodule contents
are outside this scan.

Use repeatable `--exclude <relative-path>` options to omit named
manifests or directory trees from discovery. For example:

    charter-repo bick /path/to/checkout --discover --enforce --exclude vendor/example

An exclusion acts on the tracked manifest list. Cargo still resolves all
members of an included workspace. BICK lists omitted manifests in text
output and in the JSON `excluded_manifests` field. Invalid or unmatched
paths, and exclusions that remove every manifest, return exit code 2.
Record the excluded paths when publishing an enforcement result.

Discovery JSON contains `workspaces`, `errors`, and a `summary` with
the number of audited and blocked workspaces, blocking findings,
discovery errors, and cross-workspace edges to review. Text output includes
the same counts. An unresolved manifest or
failed workspace audit returns exit code 2 while retaining reports from the
other workspaces. Completed discovery returns exit code 1 with
`--enforce` when any workspace has a blocking finding.

For discovered workspaces with frozen source trees, put
`bick-discovery-roles.json` at the Git checkout root:

```json
{
  "schema": "charter.bick.discovery-roles.v1",
  "workspaces": {
    "projects/example/Cargo.toml": {
      "example-core": "implementation"
    }
  }
}
```

Keys are repository-relative workspace root manifests. A discovery
role must agree with any existing Cargo or workspace sidecar declaration.
Discovery reports stale manifest keys and unknown package names as errors.
Explicitly excluded workspace roots need no validation. A single-workspace
audit still uses the declarations local to that workspace.

When both ends of a normal path dependency are in the discovered
workspaces, the report also compares their roles. It matches the target's
canonical Cargo manifest and package name. Text reports label these
edges `cross-workspace-path`; JSON lists them in `cross_workspace_edges`
with both workspace paths, the declared or inferred roles, and
`allowed_by_role`. These comparisons are advisory. Enforcement and
dependency-chain depth still use each workspace's internal graph.
Dependencies outside the discovered workspaces remain external-path
advisories.

The report explains each role assignment in text and in the JSON
`role_basis` field. Treat an implementation fallback as a starting point.
For example, a reusable verifier with no internal dependencies can be a kit
even if its existing package name ends in `-core`. Review its responsibility
before declaring the role. The per-crate internal normal dependency count makes
that part of the kit review visible. The report also counts the packages,
internal normal dependency edges, and parsed Rust files. It measures the
longest chain in packages across the combined normal dependency graph. It shows
one longest path in dependency order, also available in JSON as
`longest_internal_normal_chain_packages`. Ties yield one reproducible path.
A cycle in combined declarations can span incompatible targets or features.
In that case the chain is undefined (JSON null). The metric is advisory,
and a Cargo build trace provides evidence for a particular target and features. It identifies
disallowed edges and includes the source manifest and the role basis for both
endpoints. Each disallowed pair also lists its normal declarations, including
manifest keys for renamed dependencies, target conditions and optionality.
Optional declarations list features that directly activate the dependency
under `direct_activation_features` in JSON and in the text report. This uses
the manifest key, including aliases, and counts `dep:key` and `key/feature`
entries. The optional `indirect_activation_features` field lists local
features that activate the dependency by enabling another local feature.
The report also sets `activated_by_local_default` on optional declarations
and displays the result in text. When the dependency is active, the
`local_default_activation_path` field and the text report show one shortest
path from `default` through local feature aliases to the activating Cargo
feature entry. Ties are resolved lexically. Target conditions, feature
unification, and the selected entry point still require a Cargo graph
check. Weak `key?/feature` entries alone cannot activate the dependency.
For a finding with an optional declaration, `source_consumer_feature_requests`
and the text report list direct workspace normal consumers of the declaring
package. Each request shows its alias, target condition, optionality, default
feature setting, and explicit features. These are manifest requests. Use Cargo
to confirm which requests unify for a selected build.
Enforcement includes all declared normal edges.
For an implementation-to-implementation violation, the report lists the
target's internal production dependencies when it has any. JSON records
them in `target_internal_normal_dependencies`. Each of those edges would
violate the kit role if the target were reclassified. The list uses the
same declared normal edges as enforcement, including optional and
target-specific dependencies.

The report marks production references in exact Cargo binary entry points
in text and in `possible_binary_root_references`. It follows module declarations
among scanned files and records reachable binary helpers in
`possible_binary_module_references` and reachable library files in
`possible_library_references`. A shared module can appear in both lists.
These optional fields describe syntax-based reachability. Verify the selected
Cargo targets and features, including modules supplied by macros or generation,
before moving a dependency.

The optional JSON field `possible_source_references` lists scanned Rust files
with imports, extern crate declarations, or qualified paths that start with a
matching manifest key. These syntactic matches can include local names or
feature-gated code. Macro expansion and Rust name resolution are outside this
scan. Use the paths to find call sites and validate the affected targets.
The optional `possible_test_only_references` field identifies files whose
detected matches all sit behind explicit `#[cfg(test)]` scopes. The check
recognizes a scanned file's inner attribute and attributes on inline modules,
free functions, imports, and extern crate declarations. Treat compound
conditions and out-of-line module declarations as manual review cases.
This evidence leaves enforcement tied to Cargo's declared dependency graph.
Check whether any supported target or feature uses the dependency. Remove
unused declarations and move test- or example-only dependencies to
dev-dependencies. If an implementation only reads fields that the entry point already
has, consider passing those values directly. Extract a contract when multiple
implementations share an interface or boundary type. Check whether a public trait or function already exposes the dependency type. Inventory callers and preserve its API or record an explicit migration.
Packages with both Cargo binary and library targets receive an advisory. It
lists target names, required binary features, library crate types, and workspace
packages declaring a normal dependency on them. Review
those callers and check published or cross-workspace usage before deciding
where the library API belongs. A WASM library with multiple crate types alone does not trigger it.
A binary role without a Cargo binary or cdylib target receives an advisory.
Review the entry point, including whether a host supplies it. Cargo examples
do not count as runtime entry points.

It also flags public traits and public structs with common boundary names
such as Request, Response, Command, and Event when declared outside a
contract. Review whether each declaration actually crosses a component
boundary before moving it.

Declare the reviewed role in each member's Cargo manifest:

    [package.metadata.bick]
    role = "contract"

Valid values are binary, implementation (or impl), contract, and kit.
Once a workspace has adopted BICK, run:

    charter-repo bick /path/to/workspace --enforce

Enforcement fails for missing declarations and disallowed edges between
declared roles. Contract candidates and normal path or Git dependencies outside the audited
workspace remain advisory. Review a Git dependency at the revision selected
by the caller's lockfile. BICK names the package and leaves the source URL
in Cargo's metadata. The check uses
declared normal dependencies between workspace members, including
optional and target-specific declarations. Text and JSON reports list the
workspace packages declared as dev or build dependencies, including when
the same package is also declared as a normal dependency. The normal graph
and enforcement exclude dev and build declarations. External packages,
macro-generated declarations, and effective public visibility require
separate review. The scan covers Rust files under src and explicit
runtime target roots. When a library root contains only public re-exports, BICK
asks reviewers to check which import paths callers still rely on before removing
the library. This observation does not change dependency enforcement. Source
findings are recommendations, and tests
still establish interface and behavior parity.

BICK flags public traits and public structs or enums named like requests,
responses, commands, or events as candidates for contract review. Confirm
that the type crosses a crate boundary before moving it.

## Bakeoff

Compare the existing layout, a core with CLI and WASM adapters, and BICK
on the same representative GAUGE changes. Use RPLAN as a smaller native
control. For each variant, measure the longest internal dependency chain,
the packages affected by a contract edit, and the number of packages
touched by the same behavior change. Keep native and applicable WASM
outputs equivalent on accepted and rejected fixtures before adopting a
variant. Report results on pinned inputs and promote the enforcement gate
after owner review.

[RPLAN audit and I/O bakeoff](bick/rplan-io-boundary.md)

For a disallowed edge, BICK can report files with public imports and public
extern-crate declarations whose root matches a Cargo dependency name or alias.
The scan excludes explicitly test-gated re-exports. JSON lists these under
`dependency.possible_public_reexports`. Review the matched source and downstream
callers before removing an import path. The scan uses Rust syntax and Cargo
names, so confirm name resolution and feature activation during review.

The per-file `dependency.possible_reexport_only_references` list identifies
files where every detected production reference to the edge comes from a
public re-export. Explicitly test-gated uses can coexist in those files.
This list is advisory. Check other matching files and downstream consumers
before moving the re-export or removing the dependency.

The `dependency.possible_other_production_references` list identifies files
with a detected production use beyond the public re-exports. This includes
files with both a public re-export and a runtime call through the re-exported
name. Explicit names and aliases are matched within the file. This is a syntax
match and can overcount shadowed names or miss glob imports and uses elsewhere.

The optional `dependency.possible_other_production_locations` object lists the
same evidence by workspace-relative file path. Each entry contains sorted,
unique positions with one-based `line` and `column` values. Private imports
are located at the matched dependency token. Uses through a detected public
re-export are located at the binding use. The text report shows the count and
positions for each file. These are possible source matches, so inspect the
surrounding syntax before changing a dependency. The existing file lists and
manifest enforcement rules retain their behavior.

Test-only evidence includes references inside ordinary `#[test]` functions
and items with a `cfg` predicate that requires `test` in every enabled
configuration. For example, `all(test, windows)` qualifies, while
`any(test, feature = "tools")` can also enable production references.
