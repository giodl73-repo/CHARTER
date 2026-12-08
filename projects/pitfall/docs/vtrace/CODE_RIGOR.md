# Code Rigor

| ID | Rule | Verification |
|---|---|---|
| CR-001 | Public models use explicit enums and structs; invalid states are rejected at parsing boundaries. | API and negative tests |
| CR-002 | Findings use stable codes and carry source context. | golden JSON tests |
| CR-003 | Filesystem paths are normalized, repository-contained, and never fetched remotely. | traversal and source review |
| CR-004 | Parsing is deterministic and does not depend on locale, time, or registry state. | repeated tests |
| CR-005 | Errors remain observable; no broad catch or success fallback. | failure-path tests |
| CR-006 | Dependencies require a named V1 capability and compatible license. | manifest review |
| CR-007 | Core validation is separated from CLI rendering. | package/API review |
| CR-008 | Rust parity is measured against retained Python fixtures before deletion. | parity matrix |

## Quality Gates

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p pitfall-cli -- . --format json
git diff --check
```

