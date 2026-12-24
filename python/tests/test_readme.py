# Copyright (c) 2026 Kevin J. Rice
"""Check the package page that PyPI shows: its examples, links, sections and metadata."""

import re
import subprocess
import sys
import textwrap
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
STUB = (PACKAGE / "pyrmathconjunction" / "__init__.pyi").read_text(encoding="utf-8")
SECTIONS = [
    "Install",
    "Quick start",
    "Functions",
    "Geometry of the close pass",
    "Frames and covariances in RTN",
    "Uncertainty of the position",
    "Probability of collision",
    "Normal distribution",
    "Screening filters",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
]
PARTS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")
# An example block, then the output block after it. Both can be indented in a list item.
PAIR = re.compile(
    r"^(?P<ind> *)```python\n(?P<code>.*?)^(?P=ind)```\n\s*Output:\n\s*"
    r"^(?P=ind)```text\n(?P<out>.*?)^(?P=ind)```$",
    re.DOTALL | re.MULTILINE,
)


def functions() -> list[str]:
    """Return the public function names of the type stubs, without the `_f32` forms."""
    names = list(dict.fromkeys(re.findall(r"^def (\w+)\(", STUB, re.MULTILINE)))
    return [name for name in names if not name.endswith("_f32")]


def test_examples_output_matches() -> None:
    """Given the README, when each Python example runs, then it prints the output after it."""
    pairs = list(PAIR.finditer(README))
    assert len(pairs) >= len(functions()) + 3
    assert README.count("```python") == len(pairs)
    for pair in pairs:
        indent = pair["ind"]
        code = textwrap.dedent(pair["code"])
        out_lines = pair["out"].splitlines(keepends=True)
        expected = "".join(line.removeprefix(indent) for line in out_lines)
        result = (
            subprocess.run(  # The checked-in example runs with the current interpreter.
                [sys.executable, "-"],
                input=code,
                cwd=PACKAGE,
                check=True,
                capture_output=True,
                text=True,
                timeout=20,
            )
        )
        assert result.stdout == expected, code


def test_sections() -> None:
    """Given the README, when read, then it has the title, the sections and the pip command."""
    assert README.startswith("# pyrmathconjunction\n")
    assert README.splitlines()[2].startswith("**Languages:**")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == SECTIONS
    assert "\npip install pyrmathconjunction\n" in README
    assert "\n<!-- user-page -->" in README


def test_each_function_has_a_section() -> None:
    """Given the type stubs, when compared with the README, then each function has its parts."""
    pattern = r"^### `(\w+)`\n(.*?)(?=^#{2,3} |\Z)"
    sections = dict(re.findall(pattern, README, re.DOTALL | re.MULTILINE))
    assert sorted(sections) == sorted(functions())
    for name, body in sections.items():
        for part in PARTS:
            assert f"- **{part}:**" in body, (name, part)
        assert f"`{name}_f32(...)`" in body
        assert re.search(rf"`{name}\(.*\) -> \w+`", body), name


def test_links_are_absolute_and_text_is_for_users() -> None:
    """Given the README, when read, then each link is absolute or inside the page."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    assert links
    base = "https://github.com/ricemath/ricemath-conjunction/"
    assert all(link.startswith(("https://", "#")) for link in links)
    anchors = set(functions())
    assert all(link[1:] in anchors for link in links if link.startswith("#"))
    external = [x for x in links if "justanyone" not in x and x[0] != "#"]
    assert all(link.startswith(base) for link in external)
    for text in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        assert text not in README


def test_metadata() -> None:
    """Given pyproject.toml, when read, then it has a plain description, keywords and links."""
    project = tomllib.loads((PACKAGE / "pyproject.toml").read_text(encoding="utf-8"))[
        "project"
    ]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["keywords"]
    wanted = {"Homepage", "Documentation", "Repository", "Issues", "Changelog"}
    assert wanted <= set(project["urls"])
    assert not any(c.startswith("License ::") for c in project["classifiers"])
