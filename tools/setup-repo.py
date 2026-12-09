"""Add CHARTER's starter files to a repository without overwriting its files."""

import argparse
from pathlib import Path


TEMPLATE = Path(__file__).resolve().parents[1] / "templates" / "repo-starter"
FILES = ("README.md", "AGENTS.md", "ACCEPTANCE.md", ".roles/ROLE.md")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path, help="New or existing repository directory")
    args = parser.parse_args()
    root = args.destination.resolve()
    paths = [(relative, root / relative, (TEMPLATE / relative).read_bytes()) for relative in FILES]

    for relative, destination, _ in paths:
        if not destination.resolve().is_relative_to(root):
            parser.error(f"Starter path points outside the destination: {relative}")
        if destination.exists() and not destination.is_file():
            parser.error(f"Expected a regular file at {destination}")
        if destination.parent.exists() and not destination.parent.is_dir():
            parser.error(f"Expected a directory at {destination.parent}")

    for _, destination, content in paths:
        destination.parent.mkdir(parents=True, exist_ok=True)
        try:
            with destination.open("xb") as output:
                output.write(content)
        except FileExistsError:
            print(f"Kept {destination}")
        else:
            print(f"Added {destination}")


if __name__ == "__main__":
    main()
