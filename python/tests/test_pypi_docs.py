# Copyright (c) 2026 Kevin J. Rice
"""Check the documents that the PyPI sidebar links to."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-conjunction/blob/main/"
INSTALL = "docs/python-install.md"
WHEELS = "docs/python-wheels.md"
NOTES = "docs/python-notes.md"
DOCS = (INSTALL, WHEELS, NOTES)


def read(name: str) -> str:
    """Return the text of one file of the repository."""
    return (ROOT / name).read_text(encoding="utf-8")


def blocks(name: str) -> list[str]:
    """Return the Python blocks of a document that must run."""
    found = re.findall(r"^```python\n(.*?)^```", read(name), re.DOTALL | re.MULTILINE)
    return [code for code in found if code.split("\n", 1)[0] != "# not run"]


@pytest.mark.parametrize("name", DOCS)
def test_title_links_and_words(name: str) -> None:
    """Given a document, when read, then it has a title, good links and no repository text."""
    text = read(name)
    assert text.startswith("# ")
    for link in re.findall(r"\]\(([^)]*)\)", text):
        target = link.split("#", 1)[0]
        if target and "://" not in target:
            assert ((ROOT / name).parent / target).is_file(), link
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in text


def test_project_urls_and_readme_links() -> None:
    """Given pyproject.toml and the README, when read, then they link the documents."""
    urls = tomllib.loads(read("python/pyproject.toml"))["project"]["urls"]
    wanted = {"Install": INSTALL, "Wheels": WHEELS, "Python notes": NOTES}
    wanted["Changelog"] = "CHANGELOG.md"
    for key, name in wanted.items():
        assert urls[key] == BASE + name
        assert (ROOT / name).is_file()
    readme = read("python/README.md")
    for name in DOCS:
        assert f"({BASE}{name})" in readme


def test_install_facts() -> None:
    """Given the install guide, when read, then it has the commands and names of the sources."""
    text = read(INSTALL)
    project = tomllib.loads(read("python/pyproject.toml"))["project"]
    build = re.search(r"maturin build [^)]*", read("tools/gate.sh"))
    assert build is not None
    for part in (
        "\npip install pyrmathconjunction\n",
        project["requires-python"],
        "python3 -m venv .venv",
        "py -m venv .venv",
        build[0],
        "RICEMATH_CONJUNCTION_LIB",
        "LibraryNotFoundError",
        "pip uninstall pyrmathconjunction",
    ):
        assert part in text, part


def test_wheel_table_matches_the_workflow() -> None:
    """Given the wheel notes, when read, then the platform table and local build job exist."""
    text = read(".github/workflows/wheels.yml")
    assert "LIB_PYTHON_PACKAGE: pyrmathconjunction" in text
    assert "runs-on: ${{ matrix.os }}" in text
    assert "/.github/workflows/" not in text
    rows = [line for line in read(WHEELS).splitlines() if line.startswith("| ")]
    assert len(rows) == 7
    pairs = (
        ("ubuntu-24.04", "x86_64"),
        ("ubuntu-24.04-arm", "aarch64"),
        ("macos-15-intel", "x86_64"),
        ("macos-15", "arm64"),
        ("windows-2022", "AMD64"),
    )
    for runner, arch in pairs:
        assert any(f"`{runner}`" in row and f"| {arch} |" in row for row in rows), (
            runner
        )


@pytest.mark.parametrize(
    ("name", "code"),
    [(name, code) for name in (INSTALL, NOTES) for code in blocks(name)],
)
def test_python_blocks_run(name: str, code: str) -> None:
    """Given a Python block of a document, when it runs, then there is no error."""
    result = subprocess.run(  # The checked-in block runs with the current interpreter.
        [sys.executable, "-"],
        input=code,
        cwd=ROOT,
        check=False,
        capture_output=True,
        text=True,
        timeout=20,
    )
    assert result.returncode == 0, (name, result.stderr)
