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


if __name__ == "__main__":
    unittest.main()
