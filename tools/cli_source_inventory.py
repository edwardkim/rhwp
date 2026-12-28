"""Read the CLI's source registrations for the two offline reference generators."""
import json
import re
from pathlib import Path

SOURCE = Path(__file__).resolve().parents[1] / "crates/rhwp-cli/src"


def _extensions(group, variable):
    directory = SOURCE / "cli/metadata" / group
    registration = (directory / "mod.rs").read_text(encoding="utf-8")
    modules = re.findall(rf"(\w+)::extend\(&mut {variable}\);", registration)
    if not modules:
        raise ValueError(f"No {group} registrations")
    source = "\n".join((directory / f"{name}.rs").read_text(encoding="utf-8") for name in modules)
    # Rust string continuations omit the newline and leading whitespace.
    return re.sub(r"\\\n\s*", "", source)


def _validate_inventory(entries, group):
    names = {entry["name"] for entry in entries}
    if len(names) < 40 or len(names) != len(entries):
        raise ValueError(f"Incomplete or duplicated {group} inventory ({len(names)} unique names)")
    return entries


def stateless_tools():
    text = _extensions("mcp", "tools")
    pattern = r'\b(?:tool(?:_with_optional_args)?\(\s*|add_edit_tool\(\s*tools,\s*)"(hwp_\w+)",\s*("(?:\\.|[^"\\])*")'
    tools = [
        {"name": name, "description": json.loads(description)}
        for name, description in re.findall(pattern, text)
    ]
    return _validate_inventory(tools, "MCP")


def cli_commands():
    text = _extensions("capabilities", "commands")
    catalog = (SOURCE / "cli/catalog.rs").read_text(encoding="utf-8")
    specs = re.findall(
        r'\bspec\(\s*"([^"]+)",\s*Category::(\w+),\s*Visibility::(?!DispatchOnly)'
        r'.*?,\s*(?:None|Some\("[^"]+"\)),\s*(true|false),', catalog, re.S,
    )
    available = {name: (category.lower(), flag == "true") for name, category, flag in specs}
    result = []
    for name, summary in re.findall(r'\bcmd(?:_json|_gated)?\(\s*"([^"]+)",\s*("(?:\\.|[^"\\])*")', text):
        category, flag = available[name]
        result.append({"name": name, "family": category, "summary": json.loads(summary),
                       "json": flag, "kind": "json" if flag else "plain"})
    if {entry["name"] for entry in result} != set(available):
        raise ValueError("CLI catalog and capabilities differ")
    return _validate_inventory(result, "CLI")
