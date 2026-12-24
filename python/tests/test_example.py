# Copyright (c) 2026 Kevin J. Rice
"""Check the documented Python example and the public API table."""

import re
import subprocess
import sys
from pathlib import Path

import pyrmathconjunction as rc

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: Path, example: str) -> str:
    """Extract a nonempty text block immediately after the expected-output marker."""
    text = document.read_text(encoding="utf-8")
    marker = f"<!-- expected output of {example} -->"
    assert text.count(marker) == 1
    match = re.match(r"\s*```text\n([^`]+)```", text.split(marker, 1)[1])
    assert match is not None, f"missing nonempty output block in {document}"
    assert match[1].strip(), f"empty output block in {document}"
    return match[1]


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    expected = output_block(ROOT / "docs/python.md", "python/examples/example.py")
    assert expected == output_block(ROOT / "docs/c-api.md", "capi/examples/example.c")
    result = (
        subprocess.run(  # The checked-in example runs with the current interpreter.
            [sys.executable, "python/examples/example.py"],
            cwd=ROOT,
            check=True,
            capture_output=True,
            text=True,
            timeout=10,
        )
    )
    assert result.stdout == expected
    assert not result.stderr


def test_document_sections_and_api_table() -> None:
    """Given the guide, when inspected, then its sections and API table cover the exports."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in (
        "Status",
        "Why pyo3, and the ctypes fallback",
        "Setup",
        "API",
        "Threads",
        "Equal bits",
        "Example",
    ):
        assert f"## {section}\n" in text
    api = text.split("## API\n", 1)[1].split("\n## ", 1)[0]
    table = api.split("| Python names |", 1)[1].split("\n\n", 1)[0]
    names = {
        name
        for line in table.splitlines()
        if line.startswith("|")
        for name in re.findall(r"`([^`]+)`", line.split("|")[1])
    }
    assert names == set(rc.__all__)
