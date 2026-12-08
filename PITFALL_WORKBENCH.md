# Rebuild the PITFALL workbench

CHARTER carries PITFALL's pinned source and complete history. Build the workbench in a detached checkout of the original revision so its Git-based custody checks see the same tree as the original qualification.

```powershell
git worktree add --detach ../pitfall-workbench b8a1bc91c1f66da2c1990b82dc10fbbfbdca8fd5
Set-Location ../pitfall-workbench
python browser/doctrine-workbench/build-core.py --bindgen <path-to-wasm-bindgen-0.2.127>
python browser/doctrine-workbench/build-preview.py
```

The browser tree is under `target/doctrine-preview/PITFALL`. Follow the project's [build and packaging guide](projects/pitfall/browser/doctrine-workbench/BUILD.md) for test serving, source receipts, and package replay. The detached build passed all 64 native and WASM comparison cases on Windows. The original [controlled package and qualification run](https://github.com/giodl73-repo/PITFALL/actions/runs/41589113187) remains available to authorized users under its original access rules.
