# Copyright (c) 2026 Kevin J. Rice
"""Check the package page that PyPI shows: its example, links, text and metadata."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")


def test_example_output_matches() -> None:
    """Given the README, when its first Python block runs, then it prints the next block."""
    match = re.search(r"```python\n(.*?)```.*?```text\n(.*?)```", README, re.DOTALL)
    assert match is not None
    result = subprocess.run(  # The checked-in example runs with the current interpreter.
        [sys.executable, "-"],
        input=match[1],
        cwd=PACKAGE.parent,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert result.stdout == match[2]


def test_sections() -> None:
    """Given the README, when read, then it has the title, the sections and the pip command."""
    assert README.startswith("# pyrmathconjunction\n")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "\npip install pyrmathconjunction\n" in README


def test_links_are_absolute_and_text_is_for_users() -> None:
    """Given the README, when read, then each link is absolute and no repository text occurs."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    assert links
    assert all(link.startswith("https://") for link in links)
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README


def test_metadata() -> None:
    """Given pyproject.toml, when read, then it names the README file and the project links."""
    project = tomllib.loads((PACKAGE / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])
