"""The package carries assistant.json, equal to docs/assistant/functions.json."""

import json
from importlib.resources import files
from pathlib import Path

DOCS = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


def test_package_has_assistant_json_equal_to_the_docs() -> None:
    """The copy in the installed package is the file of docs/assistant/."""
    copy = files("pyrmathastroobs").joinpath("assistant.json").read_bytes()
    assert copy == DOCS.read_bytes()
    data = json.loads(copy)
    assert data["functions"], "no function entry"
    assert [e["function"] for e in data["functions"]] == sorted(
        e["function"] for e in data["functions"]
    )
