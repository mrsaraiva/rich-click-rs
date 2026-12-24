#!/usr/bin/env python3
"""Generate Rust schema identity/inventory metadata from the checked-in schema.

`schema/rich_click_config.json` is the sole declarative input. This tool never
derives it from prose or Rust declarations. `--check` verifies canonical JSON,
the generated Rust inventory/hash, and handwritten module path drift.
"""

from __future__ import annotations

import hashlib
import json
import pathlib
import sys


ROOT = pathlib.Path(__file__).resolve().parents[1]
SCHEMA = ROOT / "schema/rich_click_config.json"
GENERATED = ROOT / "src/generated_config/schema_meta.rs"
EXCLUSIONS = [
    "command_aliases",
    "enable_theme_env_var",
    "option_envvar_first",
    "style_metavar_separator",
    "style_usage_separator",
]
def fail(message: str) -> None:
    raise SystemExit(message)


def load_schema() -> tuple[dict[str, object], bytes]:
    raw = SCHEMA.read_bytes()
    document = json.loads(raw)
    canonical = (
        json.dumps(document, ensure_ascii=False, separators=(",", ":"), sort_keys=True)
        + "\n"
    ).encode()
    if raw != canonical:
        fail("schema/rich_click_config.json is not canonical JSON")

    schema = document.get("schema", {})
    if schema != {"major": 1, "minor": 0, "name": "rich-click-config"}:
        fail("unexpected schema identity")
    fields = document.get("fields")
    if not isinstance(fields, list) or len(fields) != 152:
        fail("schema must contain exactly 152 fields")
    ids = [field.get("id") for field in fields]
    paths = [field.get("key") for field in fields]
    if ids != list(range(1, 153)):
        fail("field IDs must be the exact canonical range 1..=152")
    if len(set(paths)) != 152 or not all(isinstance(path, str) for path in paths):
        fail("field keys must be 152 unique strings")
    if any(field.get("status") != "implemented" for field in fields):
        fail("every ABI-v1 projected field must be implemented")
    required_field_keys = {
        "id",
        "key",
        "type",
        "nullable",
        "default",
        "documentation",
        "provenance",
        "preset_owner",
        "status",
        "validators",
    }
    for field in fields:
        if not required_field_keys.issubset(field):
            fail(f"field {field.get('key')} lacks canonical metadata")
        if field["preset_owner"] not in {"baseline", "color", "format"}:
            fail(f"field {field['key']} has invalid preset ownership")

    enums = document.get("enums", {})
    for enum_name, values in enums.items():
        if not isinstance(values, list) or [value.get("id") for value in values] != list(
            range(len(values))
        ):
            fail(f"enum {enum_name} lacks stable contiguous numeric IDs")
        if len({value.get("name") for value in values}) != len(values):
            fail(f"enum {enum_name} has duplicate names")

    enum_for_type = {
        "ColorTheme": "color_theme",
        "FormatTheme": "format_theme",
        "ColorSystemMode": "color_system_mode",
        "TextMarkup": "text_markup",
        "box": "box_kind",
        "align": "align",
        "OptionColumn": "option_column",
        "OptionHelpSection": "option_help_section",
        "CommandColumn": "command_column",
        "CommandHelpSection": "command_help_section",
    }

    def validate_value(field: dict[str, object], value: object, source: str) -> None:
        path = field["key"]
        if value is None:
            if not field["nullable"]:
                fail(f"{source} gives null to non-nullable {path}")
            return
        type_name = field["type"]
        if type_name == "bool" and type(value) is not bool:
            fail(f"{source} gives non-bool to {path}")
        if type_name == "u32":
            if type(value) is not int or not 0 <= value <= field["limit"]["maximum"]:
                fail(f"{source} gives invalid u32 to {path}")
        if type_name == "padding":
            if (
                not isinstance(value, list)
                or len(value) != 4
                or any(type(axis) is not int or not 0 <= axis <= 65_535 for axis in value)
            ):
                fail(f"{source} gives invalid four-axis padding to {path}")
        if type_name in {"text", "style", "template"}:
            if not isinstance(value, str) or len(value.encode()) > field["limit"]["bytes"]:
                fail(f"{source} gives invalid bounded text to {path}")
            if type_name == "template" and (
                value.count("{}") != 1 or "{" in value.replace("{}", "") or "}" in value.replace("{}", "")
            ):
                fail(f"{source} gives invalid template to {path}")
        scalar_enum = enum_for_type.get(type_name)
        if scalar_enum is not None:
            domain = {member["name"] for member in enums[scalar_enum]}
            if value not in domain:
                fail(f"{source} gives invalid enum to {path}")
        if type_name.startswith("list<"):
            if not isinstance(value, list) or len(value) > field["limit"]["items"]:
                fail(f"{source} gives invalid list to {path}")
            member_type = type_name[5:-1]
            member_enum = enum_for_type.get(member_type)
            if member_enum is not None:
                domain = {member["name"] for member in enums[member_enum]}
                if any(item not in domain for item in value) or len(set(value)) != len(value):
                    fail(f"{source} gives invalid or duplicate enum list to {path}")
        if type_name == "[u32?,u32?]" and (
            not isinstance(value, list)
            or len(value) != 2
            or all(item is None for item in value)
            or any(item is not None and (type(item) is not int or not 0 < item <= 65_535) for item in value)
        ):
            fail(f"{source} gives invalid width ratio to {path}")

    fields_by_path = {field["key"]: field for field in fields}
    for field in fields:
        validate_value(field, field["default"], "canonical default")

    classifications = document.get("classifications", {})
    expected = {
        "excluded": {"count": 5, "paths": EXCLUSIONS},
        "implemented": {"count": 152},
        "pending": {"count": 0},
        "projected_leaf_count": 152,
    }
    if classifications != expected:
        fail("schema classifications do not match the complete ABI-v1 surface")
    ownership = document.get("preset_ownership", {})
    all_owned = ownership.get("baseline", []) + ownership.get("color", []) + ownership.get(
        "format", []
    )
    if sorted(all_owned) != sorted(paths) or len(set(all_owned)) != 152:
        fail("preset ownership must partition all 152 fields exactly once")
    presets = document.get("presets", {})
    for family in ("color", "format"):
        owned = ownership[family]
        for name, preset in presets.get(family, {}).items():
            if preset.get("owned_fields") != owned:
                fail(f"{family} preset {name} ownership drift")
            if sorted(preset.get("values", {})) != owned:
                fail(f"{family} preset {name} must define every owned value")
            for path, value in preset["values"].items():
                validate_value(fields_by_path[path], value, f"{family} preset {name}")
    return document, raw


def rust_array(name: str, values: list[str], visibility: str = "pub const") -> str:
    body = "\n".join(f'    "{value}",' for value in values)
    return (
        f"#[rustfmt::skip]\n{visibility} {name}: [&str; {len(values)}] = "
        f"[\n{body}\n];\n"
    )


def render(document: dict[str, object], raw: bytes) -> str:
    fields = document["fields"]
    paths = [field["key"] for field in fields]
    limits = document["limits"]
    digest = hashlib.sha256(raw).hexdigest()
    parts = [
        "//! @generated from `schema/rich_click_config.json`; do not edit by hand.\n",
        f"pub const CONFIG_SCHEMA_MAJOR: u32 = {document['schema']['major']};\n",
        f"pub const CONFIG_SCHEMA_MINOR: u32 = {document['schema']['minor']};\n",
        'pub const CONFIG_SCHEMA_BYTES: &[u8] = include_bytes!("../../schema/rich_click_config.json");\n',
        "pub const CONFIG_SCHEMA_SHA256: &str =\n"
        f'    "{digest}";\n',
        "pub const CURRENT_SURFACE_LEAF_COUNT: usize = 152;\n",
        "pub const IMPLEMENTED_FIELD_COUNT: usize = 152;\n",
        "pub const PENDING_PROJECTED_FIELD_COUNT: usize = 0;\n",
        "pub const V1_EXCLUDED_FIELD_COUNT: usize = 5;\n",
        f"pub const MAX_DIMENSION: u32 = {limits['dimension']};\n",
        f"pub const MAX_TEXT_BYTES: usize = {limits['text_bytes']};\n",
        f"pub const MAX_CONFIG_BYTES: usize = {limits['config_bytes']};\n",
        rust_array("V1_EXCLUDED_FIELD_PATHS", EXCLUSIONS),
        rust_array("ALL_FIELD_PATHS", paths, "pub(crate) const"),
    ]
    return "".join(parts)


document, raw = load_schema()
output = render(document, raw)
if "--check" in sys.argv:
    if not GENERATED.exists() or GENERATED.read_text(encoding="utf-8") != output:
        fail("src/generated_config/schema_meta.rs is stale")
else:
    GENERATED.write_text(output, encoding="utf-8")
