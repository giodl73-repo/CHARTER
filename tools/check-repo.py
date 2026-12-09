"""Report CHARTER adoption gaps without changing the target repository."""

import argparse
from collections import Counter
import json
from pathlib import Path
import re


def check(root):
    findings = []

    def add(level, scope, rule, action):
        findings.append(dict(level=level, scope=scope, rule=rule, action=action))

    def local_path(base, value, scope):
        if not isinstance(value, str) or not value:
            add("error", scope, "path", "Provide a nonempty relative path.")
            return None
        path = (base / value).resolve()
        if Path(value).is_absolute() or not path.is_relative_to(root):
            add("error", scope, "path", f"Keep this path inside the repository: {value}")
            return None
        return path

    def read(path, scope):
        if not path.resolve().is_relative_to(root):
            add("error", scope, "path", "Keep evidence and catalog files inside the repository.")
            return None
        try:
            return path.read_text(encoding="utf-8-sig")
        except (OSError, UnicodeError) as error:
            add("error", scope, "read", str(error))
            return None

    def acceptance(directory, scope):
        record = directory / "ACCEPTANCE.md"
        if not record.is_file():
            add("missing", scope, "acceptance", "Copy the CHARTER acceptance template and link existing checks.")
            return
        text = read(record, scope)
        if text is None:
            return
        fields = dict(re.findall(r"^([\w -]+):[ \t]*(.*)$", text, re.MULTILINE))
        for name in ("Tested revision", "Reviewer and review date", "Decision and open evidence"):
            if fields.get(name, "").strip().lower() in ("", "pending"):
                add("missing", scope, "record-field", f"Record {name.lower()} in ACCEPTANCE.md.")
        for label in ("One useful task", "One failure and recovery"):
            row = re.search(rf"^\|\s*{label}\s*\|([^\n]+)", text, re.MULTILINE)
            if not row or any(cell.strip().lower() in ("", "pending") for cell in row[1].rstrip().rstrip("|").split("|")):
                add("missing", scope, "verification", f"Record the steps, expected result and observed evidence for: {label.lower()}.")
        if any(name.startswith("RUNE ") for name in fields):
            descriptor = fields.get("RUNE descriptor", "").strip()
            path = local_path(directory, descriptor, scope) if descriptor else None
            if path is None or not path.is_file():
                add("missing", scope, "rune-descriptor", "Link the local RUNE descriptor using a path relative to ACCEPTANCE.md.")
            for name in ("RUNE validation evidence", "RUNE runtime evidence"):
                if fields.get(name, "").strip().lower() in ("", "pending"):
                    add("missing", scope, "rune-evidence", f"Record {name.lower()} separately in ACCEPTANCE.md.")

    for name in ("README.md", ".roles/ROLE.md"):
        path = local_path(root, name, "root")
        if path is not None and not path.is_file():
            add("missing", "root", "entry-point", f"Add {name} or point reviewers to the equivalent convention.")
    acceptance(root, "root")

    catalog = root / "projects" / "catalog.json"
    if not catalog.is_file():
        return findings
    text = read(catalog, "catalog")
    if text is None:
        return findings
    try:
        doc = json.loads(text)
    except ValueError as error:
        add("error", "catalog", "json", f"Fix the catalog JSON: {error}")
        return findings
    if not isinstance(doc, dict) or doc.get("schema") != "portfolio.project-catalog.v1" or not isinstance(doc.get("projects"), list):
        add("error", "catalog", "schema", "Use portfolio.project-catalog.v1 and a projects list.")
        return findings
    used_ids = set()
    for entry in doc["projects"]:
        if not isinstance(entry, dict) or not isinstance(entry.get("id"), str) or not entry["id"].strip():
            add("error", "catalog", "project-id", "Give every entry a stable project ID.")
            continue
        scope = entry["id"]
        if scope.casefold() in used_ids:
            add("error", scope, "project-id", "Keep only one entry per project ID.")
            continue
        used_ids.add(scope.casefold())
        directory = local_path(root, entry.get("path"), scope)
        if directory is None:
            continue
        if not directory.is_dir():
            add("error", scope, "project-path", "Correct the catalog path or restore the registered project directory.")
            continue
        if not (directory / "README.md").is_file():
            add("missing", scope, "entry-point", "Add or link a project quickstart with a representative example.")
        acceptance(directory, scope)
    return findings


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("repository", type=Path)
    parser.add_argument("--json", action="store_true", help="Emit findings and counts as JSON")
    args = parser.parse_args()
    root = args.repository.resolve()
    if not root.is_dir():
        parser.error("Repository directory does not exist")
    findings = check(root)
    counts = dict(Counter(item["level"] for item in findings))
    if args.json:
        print(json.dumps({"findings": findings, "counts": counts}, indent=2))
    else:
        for item in findings:
            print(f'{item["level"]}: {item["scope"]} [{item["rule"]}] {item["action"]}')
        print(f'{len(findings)} finding(s). Review the evidence for correctness and release readiness.')
    return 1 if counts.get("error") else 0


if __name__ == "__main__":
    raise SystemExit(main())
