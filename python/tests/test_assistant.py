# Copyright (c) 2026 Kevin J. Rice
"""Assistant metadata is available through the package resource API."""

import importlib.resources
from pathlib import Path


def test_assistant_resource_matches_documentation() -> None:
    """Given the package, when its resource is opened, then it equals the documented catalog."""
    documented = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    resource = importlib.resources.files("pyrmathconjunction").joinpath("assistant.json")
    assert resource.read_bytes() == documented.read_bytes()
