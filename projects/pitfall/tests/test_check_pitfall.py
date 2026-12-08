from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from tools.check_pitfall import validate


class CheckPitfallTests(unittest.TestCase):
    def make_repo(self) -> Path:
        root = Path(tempfile.mkdtemp())
        (root / ".pitfall").mkdir()
        (root / "design").mkdir()
        (root / ".pitfall" / "PITFALL.md").write_text(
            "\n".join(
                [
                    "# Index",
                    "",
                    "| Namespace | Type | File | Owner |",
                    "|---|---|---|---|",
                    "| `app` | `pitfalls` | [Pitfalls](../design/PITFALLS.md) | Team |",
                ]
            ),
            encoding="utf-8",
        )
        (root / "design" / "PITFALLS.md").write_text(
            "\n".join(
                [
                    "# Pitfalls",
                    "",
                    "## APP-PF-01: Hidden fallback",
                    "",
                    "**Pattern:** Failure becomes success.",
                    "",
                    "**Domain:** Error handling.",
                    "",
                    "**Why it is hard to catch:** The result looks successful.",
                    "",
                    "**Structural solution:** Return a typed error.",
                    "",
                    "**Status:** SOLVED",
                    "",
                    "**Test:** tests/test_errors.py",
                ]
            ),
            encoding="utf-8",
        )
        return root

    def test_valid_repository_passes(self) -> None:
        errors, _warnings = validate(self.make_repo())
        self.assertEqual([], errors)

    def test_missing_linked_file_fails(self) -> None:
        root = self.make_repo()
        (root / "design" / "PITFALLS.md").unlink()
        errors, _warnings = validate(root)
        self.assertTrue(any("does not exist" in error for error in errors))

    def test_entry_contract_failures_are_reported(self) -> None:
        root = self.make_repo()
        (root / "design" / "PITFALLS.md").write_text(
            "# Pitfalls\n\n## APP-PF-01: Vague\n", encoding="utf-8"
        )
        errors, _warnings = validate(root)
        self.assertTrue(any("requires 'Pattern'" in error for error in errors))
        self.assertTrue(any("requires 'Status'" in error for error in errors))

    def test_multiline_and_existing_aliases_pass(self) -> None:
        root = self.make_repo()
        (root / "design" / "PITFALLS.md").write_text(
            "\n".join(
                [
                    "# Pitfalls",
                    "",
                    "## APP-PF-01 — Hidden fallback",
                    "",
                    "**Description:** Failure becomes",
                    "success.",
                    "",
                    "**Domain:** Error handling.",
                    "",
                    "**Why it's hard to catch:** It looks successful.",
                    "",
                    "**Structural solution required:** Return a typed error.",
                    "",
                    "**Status:** SOLVED",
                    "",
                    "**Test required:** tests/test_errors.py",
                ]
            ),
            encoding="utf-8",
        )
        errors, warnings = validate(root)
        self.assertEqual([], errors)
        self.assertEqual([], warnings)

    def test_duplicate_ids_fail(self) -> None:
        root = self.make_repo()
        index = root / ".pitfall" / "PITFALL.md"
        index.write_text(
            index.read_text(encoding="utf-8")
            + "\n| `app` | `pitfalls` | [More](../design/MORE.md) | Team |\n",
            encoding="utf-8",
        )
        (root / "design" / "MORE.md").write_text(
            (root / "design" / "PITFALLS.md").read_text(encoding="utf-8"),
            encoding="utf-8",
        )
        errors, _warnings = validate(root)
        self.assertTrue(any("duplicate entry" in error for error in errors))

    def test_compact_invariant_table_passes(self) -> None:
        root = self.make_repo()
        (root / ".pitfall" / "PITFALL.md").write_text(
            "\n".join(
                [
                    "# Index",
                    "",
                    "| Namespace | Type | File | Owner |",
                    "|---|---|---|---|",
                    "| `app` | `invariants` | [Invariants](../design/INVARIANTS.md) | Team |",
                ]
            ),
            encoding="utf-8",
        )
        (root / "design" / "INVARIANTS.md").write_text(
            "\n".join(
                [
                    "# Invariants",
                    "",
                    "| ID | Domain | Invariant | Status | Notes |",
                    "|---|---|---|---|---|",
                    "| APP-I-1 | API | Errors remain visible. | HOLDS | integration test |",
                ]
            ),
            encoding="utf-8",
        )
        errors, warnings = validate(root)
        self.assertEqual([], errors)
        self.assertEqual([], warnings)

    def test_solved_pitfall_without_retention_anchor_warns(self) -> None:
        root = self.make_repo()
        (root / "design" / "PITFALLS.md").write_text(
            "\n".join(
                [
                    "# Pitfalls",
                    "",
                    "## APP-PF-01: Hidden fallback",
                    "",
                    "**Pattern:** Failure becomes success.",
                    "",
                    "**Domain:** Error handling.",
                    "",
                    "**Why it is hard to catch:** The result looks successful.",
                    "",
                    "**Structural solution:** Return a typed error.",
                    "",
                    "**Status:** SOLVED",
                ]
            ),
            encoding="utf-8",
        )
        errors, warnings = validate(root)
        self.assertEqual([], errors)
        self.assertTrue(
            any("lacks retention evidence" in warning for warning in warnings)
        )

    def test_superseded_pitfall_translation_note_preserves_memory(self) -> None:
        root = self.make_repo()
        (root / "design" / "PITFALLS.md").write_text(
            "\n".join(
                [
                    "# Pitfalls",
                    "",
                    "## APP-PF-01: Hidden fallback",
                    "",
                    "**Pattern:** Failure becomes success.",
                    "",
                    "**Domain:** Error handling.",
                    "",
                    "**Why it is hard to catch:** The result looks successful.",
                    "",
                    "**Structural solution:** Replaced by the typed error boundary.",
                    "",
                    "**Status:** SUPERSEDED",
                    "",
                    "**Translation note:** APP-PF-02 preserves the same failure memory.",
                ]
            ),
            encoding="utf-8",
        )
        errors, warnings = validate(root)
        self.assertEqual([], errors)
        self.assertFalse(
            any("lacks retention evidence" in warning for warning in warnings)
        )


if __name__ == "__main__":
    unittest.main()
