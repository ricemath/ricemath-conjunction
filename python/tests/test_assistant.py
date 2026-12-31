# Copyright (c) 2026 Kevin J. Rice
"""Assistant metadata is available through the package resource API."""

import importlib.resources
import json
from pathlib import Path


def test_assistant_resource_matches_documentation() -> None:
    """Given the package, when its resource is opened, then it equals the documented catalog."""
    documented = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    resource = importlib.resources.files("pyrmathconjunction").joinpath("assistant.json")
    assert resource.read_bytes() == documented.read_bytes()


def test_assistant_records_have_field_objects() -> None:
    """Given record results, when the catalog is read, then examples contain their named fields."""
    resource = importlib.resources.files("pyrmathconjunction").joinpath("assistant.json")
    catalog = json.loads(resource.read_text(encoding="utf-8"))
    for entry in catalog["functions"]:
        result = entry["example"]["result"]
        assert not isinstance(result, str), entry["function"]
        if isinstance(result, dict):
            assert set(result) == {field["name"] for field in entry["outputs"]}
