use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::Value;
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum FieldKind {
    Bool,
    U32,
    Text,
    Style,
    Template,
    Padding,
    BoxKind,
    Align,
    ColorSystemMode,
    ColorTheme,
    FormatTheme,
    TextMarkup,
    OptionColumns,
    OptionHelpSections,
    CommandColumns,
    CommandHelpSections,
    Styles,
    ColumnWidthRatio,
    OptionGroups,
    CommandGroups,
}

impl FieldKind {
    fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "bool" => Self::Bool,
            "u32" => Self::U32,
            "text" => Self::Text,
            "style" => Self::Style,
            "template" => Self::Template,
            "padding" => Self::Padding,
            "box" => Self::BoxKind,
            "align" => Self::Align,
            "ColorSystemMode" => Self::ColorSystemMode,
            "ColorTheme" => Self::ColorTheme,
            "FormatTheme" => Self::FormatTheme,
            "TextMarkup" => Self::TextMarkup,
            "list<OptionColumn>" => Self::OptionColumns,
            "list<OptionHelpSection>" => Self::OptionHelpSections,
            "list<CommandColumn>" => Self::CommandColumns,
            "list<CommandHelpSection>" => Self::CommandHelpSections,
            "list<style>" => Self::Styles,
            "[u32?,u32?]" => Self::ColumnWidthRatio,
            "list<OptionGroup>" => Self::OptionGroups,
            "list<CommandGroup>" => Self::CommandGroups,
            _ => return None,
        })
    }

    fn stem(self) -> &'static str {
        match self {
            Self::Bool => "Bool",
            Self::U32 => "U32",
            Self::Text => "Text",
            Self::Style => "Style",
            Self::Template => "Template",
            Self::Padding => "Padding",
            Self::BoxKind => "BoxKind",
            Self::Align => "Align",
            Self::ColorSystemMode => "ColorSystemMode",
            Self::ColorTheme => "ColorTheme",
            Self::FormatTheme => "FormatTheme",
            Self::TextMarkup => "TextMarkup",
            Self::OptionColumns => "OptionColumnList",
            Self::OptionHelpSections => "OptionHelpSectionList",
            Self::CommandColumns => "CommandColumnList",
            Self::CommandHelpSections => "CommandHelpSectionList",
            Self::Styles => "StyleList",
            Self::ColumnWidthRatio => "ColumnWidthRatio",
            Self::OptionGroups => "OptionGroupList",
            Self::CommandGroups => "CommandGroupList",
        }
    }

    fn payload_type(self) -> &'static str {
        match self {
            Self::Bool => "u8",
            Self::U32
            | Self::BoxKind
            | Self::Align
            | Self::ColorSystemMode
            | Self::ColorTheme
            | Self::FormatTheme
            | Self::TextMarkup => "u32",
            Self::Text | Self::Style | Self::Template => "RichClickConfigUtf8ViewDescriptor",
            Self::Padding => "RichClickConfigPaddingDescriptor",
            Self::OptionColumns => "RichClickConfigOptionColumnSliceDescriptor",
            Self::OptionHelpSections => "RichClickConfigOptionHelpSectionSliceDescriptor",
            Self::CommandColumns => "RichClickConfigCommandColumnSliceDescriptor",
            Self::CommandHelpSections => "RichClickConfigCommandHelpSectionSliceDescriptor",
            Self::Styles => "RichClickConfigStyleSliceDescriptor",
            Self::ColumnWidthRatio => "RichClickConfigColumnWidthRatioDescriptor",
            Self::OptionGroups => "RichClickConfigOptionGroupSliceDescriptor",
            Self::CommandGroups => "RichClickConfigCommandGroupSliceDescriptor",
        }
    }
}

#[derive(Clone, Debug)]
struct Field {
    id: u32,
    path: String,
    schema_type: String,
    kind: FieldKind,
    nullable: bool,
    default_json: String,
    limit_json: Option<String>,
    validators: Vec<String>,
    preset_owner: String,
}

#[derive(Default)]
struct Node {
    children: BTreeMap<String, Node>,
    field: Option<Field>,
}

#[derive(Clone, Copy)]
enum TreeFlavor {
    Input,
    Patch,
    Resolved,
}

#[derive(Clone, Copy, Debug)]
struct WireLayout {
    size: u32,
    align: u32,
}

#[derive(Debug)]
struct LayoutAssertion {
    name: String,
    layout: WireLayout,
    fields: Vec<(String, u32)>,
}

fn main() {
    let codegen_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let crate_dir = codegen_dir.parent().expect("FFI crate parent");
    let schema_path = crate_dir.join("../schema/rich_click_config.json");
    let schema_bytes = fs::read(&schema_path).expect("read schema");
    let output = generate(&schema_bytes).unwrap_or_else(|error| panic!("invalid schema: {error}"));
    let formatted = rustfmt_generated(output).expect("rustfmt generated descriptor");
    let destination = crate_dir.join("src/config_descriptor_generated.rs");
    match std::env::args().nth(1).as_deref() {
        None => fs::write(&destination, formatted).expect("write generated descriptor"),
        Some("--check") => {
            let checked_in = fs::read(&destination).expect("read checked-in generated descriptor");
            assert_eq!(
                checked_in, formatted,
                "generated config descriptor drift; run generate-config-descriptor"
            );
        }
        Some(argument) => panic!("unknown generator argument {argument:?}"),
    }
}

fn rustfmt_generated(output: String) -> Result<Vec<u8>, String> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("spawn rustfmt: {error}"))?;
    child
        .stdin
        .take()
        .ok_or("rustfmt stdin unavailable")?
        .write_all(output.as_bytes())
        .map_err(|error| format!("write rustfmt input: {error}"))?;
    let result = child
        .wait_with_output()
        .map_err(|error| format!("wait for rustfmt: {error}"))?;
    if !result.status.success() {
        return Err(format!(
            "rustfmt failed: {}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    Ok(result.stdout)
}

fn generate(schema_bytes: &[u8]) -> Result<String, String> {
    let schema: Value = serde_json::from_slice(schema_bytes)
        .map_err(|error| format!("parse canonical schema: {error}"))?;
    let values = schema
        .get("fields")
        .and_then(Value::as_array)
        .ok_or("schema fields must be an array")?;
    for (path, label) in [
        (
            &["classifications", "implemented", "count"][..],
            "implemented",
        ),
        (
            &["classifications", "projected_leaf_count"][..],
            "projected",
        ),
    ] {
        let count = integer_at(&schema, path)?;
        if count != values.len() as u64 {
            return Err(format!(
                "{label} count {count} does not match {} fields",
                values.len()
            ));
        }
    }
    let pending = integer_at(&schema, &["classifications", "pending", "count"])?;
    if pending != 0 {
        return Err(format!("pending field count must be zero, found {pending}"));
    }
    let major = u16::try_from(integer_at(&schema, &["schema", "major"])?)
        .map_err(|_| "schema major exceeds u16")?;
    let minor = u16::try_from(integer_at(&schema, &["schema", "minor"])?)
        .map_err(|_| "schema minor exceeds u16")?;
    let enums = parse_enums(&schema)?;
    validate_required_enums(&enums)?;
    validate_exact_enum_values(&enums)?;
    validate_enum_constant_names(&enums)?;

    let mut root = Node::default();
    let mut fields = Vec::with_capacity(values.len());
    let mut ids = BTreeSet::new();
    let mut paths = BTreeSet::new();
    for value in values {
        if value.get("status").and_then(Value::as_str) != Some("implemented") {
            return Err("every generated field must have implemented status".into());
        }
        let raw_id = value
            .get("id")
            .and_then(Value::as_u64)
            .ok_or("field id must be unsigned")?;
        let id = u32::try_from(raw_id).map_err(|_| "field id exceeds u32")?;
        if !ids.insert(id) {
            return Err(format!("duplicate field id {id}"));
        }
        let path = value
            .get("key")
            .and_then(Value::as_str)
            .ok_or("field key must be a string")?
            .to_owned();
        validate_field_identifiers(&path)?;
        if !paths.insert(path.clone()) {
            return Err(format!("duplicate field path {path}"));
        }
        let schema_type = value
            .get("type")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("field {path} type must be a string"))?
            .to_owned();
        let kind = FieldKind::parse(&schema_type)
            .ok_or_else(|| format!("unknown field type {schema_type:?} at {path}"))?;
        let nullable = value
            .get("nullable")
            .and_then(Value::as_bool)
            .ok_or_else(|| format!("field {path} nullable must be Boolean"))?;
        let default = value
            .get("default")
            .ok_or_else(|| format!("field {path} is missing default"))?;
        validate_value(default, kind, nullable, &enums, &path)?;
        validate_value_against_limit(default, kind, &schema, &path)?;
        let default_json = serde_json::to_string(default)
            .map_err(|error| format!("serialize default for {path}: {error}"))?;
        let limit = value.get("limit");
        validate_limit(limit, kind, &schema, &path)?;
        validate_value_against_limit(default, kind, &schema, &path)?;
        let limit_json = limit
            .map(serde_json::to_string)
            .transpose()
            .map_err(|error| format!("serialize limit for {path}: {error}"))?;
        let validators = parse_field_validators(value, kind, &path)?;
        let preset_owner = value
            .get("preset_owner")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("field {path} preset_owner must be a string"))?;
        if !matches!(preset_owner, "baseline" | "color" | "format") {
            return Err(format!(
                "field {path} has unknown preset_owner {preset_owner:?}"
            ));
        }
        let field = Field {
            id,
            path,
            schema_type,
            kind,
            nullable,
            default_json,
            limit_json,
            validators,
            preset_owner: preset_owner.to_owned(),
        };
        if !field.path.starts_with("theme.") {
            insert(&mut root, &field.path, field.clone())?;
        }
        fields.push(field);
    }
    fields.sort_by_key(|field| field.id);
    for (index, field) in fields.iter().enumerate() {
        let expected = u32::try_from(index + 1).map_err(|_| "too many fields")?;
        if field.id != expected {
            return Err(format!(
                "field IDs must be contiguous from 1: expected {expected}, found {}",
                field.id
            ));
        }
    }
    validate_theme_fields(&fields)?;
    validate_generated_name_collisions(&root)?;
    validate_schema_metadata(&schema, &fields, &enums)?;

    let hash_bytes: [u8; 32] = Sha256::digest(schema_bytes).into();
    let hash = hash_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let mut output = String::new();
    writeln!(
        output,
        "//! @generated from `schema/rich_click_config.json`; do not edit by hand."
    )
    .unwrap();
    writeln!(output, "//! Schema SHA-256: {hash}\n").unwrap();
    writeln!(output, "use std::mem::size_of;").unwrap();
    writeln!(output, "use std::ptr;\n").unwrap();
    emit_state_constants(&mut output);
    emit_payloads(&mut output);

    let kinds = fields
        .iter()
        .filter(|field| !field.path.starts_with("theme."))
        .map(|field| field.kind)
        .collect::<BTreeSet<_>>();
    let nullable_kinds = fields
        .iter()
        .filter(|field| !field.path.starts_with("theme.") && field.nullable)
        .map(|field| field.kind)
        .collect::<BTreeSet<_>>();
    for kind in kinds {
        emit_cell(&mut output, kind, true);
        emit_cell(&mut output, kind, false);
    }
    for kind in nullable_kinds {
        emit_optional_resolved(&mut output, kind);
    }

    emit_tree(
        &mut output,
        &root,
        &[],
        TreeFlavor::Input,
        "RichClickConfigInputLedgerDescriptor",
    );
    emit_tree(
        &mut output,
        &root,
        &[],
        TreeFlavor::Patch,
        "RichClickConfigDeltaPatchDescriptor",
    );
    emit_tree(
        &mut output,
        &root,
        &[],
        TreeFlavor::Resolved,
        "RichClickResolvedConfigFieldsDescriptor",
    );
    emit_top_level(&mut output, major, minor);
    output = output.replace("pub(crate)", "pub");
    emit_enum_inventory(&mut output, &enums);
    emit_field_inventory(
        &mut output,
        &schema,
        &fields,
        &hash,
        hash_bytes,
        major,
        minor,
    );
    emit_layout_assertions(&mut output, &root, &fields)?;
    emit_generated_tests(&mut output, &fields);
    Ok(output)
}

fn integer_at(schema: &Value, path: &[&str]) -> Result<u64, String> {
    let mut current = schema;
    for component in path {
        current = current
            .get(*component)
            .ok_or_else(|| format!("missing property {}", path.join(".")))?;
    }
    current
        .as_u64()
        .ok_or_else(|| format!("property {} must be unsigned", path.join(".")))
}

fn enum_name(kind: FieldKind) -> Option<&'static str> {
    Some(match kind {
        FieldKind::BoxKind => "box_kind",
        FieldKind::Align => "align",
        FieldKind::ColorSystemMode => "color_system_mode",
        FieldKind::ColorTheme => "color_theme",
        FieldKind::FormatTheme => "format_theme",
        FieldKind::TextMarkup => "text_markup",
        FieldKind::OptionColumns => "option_column",
        FieldKind::OptionHelpSections => "option_help_section",
        FieldKind::CommandColumns => "command_column",
        FieldKind::CommandHelpSections => "command_help_section",
        _ => return None,
    })
}

fn validate_value(
    value: &Value,
    kind: FieldKind,
    nullable: bool,
    enums: &BTreeMap<String, Vec<(u32, String)>>,
    path: &str,
) -> Result<(), String> {
    if value.is_null() {
        return nullable
            .then_some(())
            .ok_or_else(|| format!("non-nullable field {path} has a null value"));
    }
    let invalid = || format!("value for {path} does not match its canonical type");
    match kind {
        FieldKind::Bool => value.as_bool().map(|_| ()).ok_or_else(invalid),
        FieldKind::U32 => value
            .as_u64()
            .filter(|number| *number <= u32::MAX as u64)
            .map(|_| ())
            .ok_or_else(invalid),
        FieldKind::Text | FieldKind::Style => value.as_str().map(|_| ()).ok_or_else(invalid),
        FieldKind::Template => value
            .as_str()
            .filter(|text| text.match_indices("{}").count() == 1)
            .map(|_| ())
            .ok_or_else(invalid),
        FieldKind::Padding => {
            let axes = value.as_array().ok_or_else(invalid)?;
            if axes.len() != 4
                || axes
                    .iter()
                    .any(|axis| axis.as_u64().is_none_or(|number| number > u32::MAX as u64))
            {
                return Err(invalid());
            }
            Ok(())
        }
        FieldKind::ColumnWidthRatio => {
            let parts = value.as_array().ok_or_else(invalid)?;
            if parts.len() != 2
                || parts.iter().all(Value::is_null)
                || parts.iter().any(|part| {
                    !part.is_null()
                        && part
                            .as_u64()
                            .is_none_or(|number| number == 0 || number > u32::MAX as u64)
                })
            {
                return Err(invalid());
            }
            Ok(())
        }
        FieldKind::Styles => {
            let entries = value.as_array().ok_or_else(invalid)?;
            if entries.iter().any(|entry| entry.as_str().is_none()) {
                return Err(invalid());
            }
            Ok(())
        }
        FieldKind::OptionColumns
        | FieldKind::OptionHelpSections
        | FieldKind::CommandColumns
        | FieldKind::CommandHelpSections => {
            let enum_name = enum_name(kind).expect("enum-list kind");
            let entries = value.as_array().ok_or_else(invalid)?;
            let mut unique = BTreeSet::new();
            for entry in entries {
                let name = entry.as_str().ok_or_else(invalid)?;
                if !enums[enum_name].iter().any(|candidate| candidate.1 == name)
                    || !unique.insert(name)
                {
                    return Err(format!("invalid or duplicate {enum_name} value at {path}"));
                }
            }
            Ok(())
        }
        FieldKind::OptionGroups | FieldKind::CommandGroups => {
            let entries = value.as_array().ok_or_else(invalid)?;
            if !entries.is_empty() {
                return Err(format!(
                    "schema defaults and presets cannot contain graph-bound groups at {path}"
                ));
            }
            Ok(())
        }
        _ if enum_name(kind).is_some() => {
            let enum_name = enum_name(kind).expect("guarded enum kind");
            let name = value.as_str().ok_or_else(invalid)?;
            if !enums[enum_name].iter().any(|entry| entry.1 == name) {
                return Err(format!("unknown {enum_name} value {name:?} at {path}"));
            }
            Ok(())
        }
        _ => Err(invalid()),
    }
}

fn parse_field_validators(
    field: &Value,
    kind: FieldKind,
    path: &str,
) -> Result<Vec<String>, String> {
    let values = field
        .get("validators")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("field {path} validators must be an array"))?;
    let validators = values
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("field {path} validator must be a string"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let expected: &[&str] = match kind {
        FieldKind::Bool | FieldKind::ColumnWidthRatio => &[],
        FieldKind::U32 => &["unsigned_32", "dimension_bound"],
        FieldKind::Text => &["strict_utf8", "max_bytes"],
        FieldKind::Style => &["strict_utf8", "max_bytes", "rich_style_grammar"],
        FieldKind::Template => &["strict_utf8", "max_bytes", "exactly_one_replacement_token"],
        FieldKind::Padding => &["four_axis", "dimension_bound"],
        FieldKind::Styles => &["replace_as_unit", "max_items"],
        FieldKind::OptionColumns
        | FieldKind::OptionHelpSections
        | FieldKind::CommandColumns
        | FieldKind::CommandHelpSections => &["replace_as_unit", "max_items", "closed_enum_domain"],
        FieldKind::OptionGroups | FieldKind::CommandGroups => {
            &["replace_as_unit", "max_items", "closed_enum_domain"]
        }
        _ => &["closed_enum_domain"],
    };
    if validators.iter().map(String::as_str).collect::<Vec<_>>() != expected {
        return Err(format!(
            "field {path} validators must be {expected:?}, found {validators:?}"
        ));
    }
    Ok(validators)
}

fn validate_limit(
    limit: Option<&Value>,
    kind: FieldKind,
    schema: &Value,
    path: &str,
) -> Result<(), String> {
    let expected = match kind {
        FieldKind::U32 => Some(format!(
            "{{\"maximum\":{}}}",
            integer_at(schema, &["limits", "dimension"])?
        )),
        FieldKind::Text | FieldKind::Template => Some(format!(
            "{{\"bytes\":{}}}",
            integer_at(schema, &["limits", "text_bytes"])?
        )),
        FieldKind::Style => Some(format!(
            "{{\"bytes\":{}}}",
            integer_at(schema, &["limits", "style_bytes"])?
        )),
        FieldKind::Padding => Some(format!(
            "{{\"axes\":4,\"maximum\":{}}}",
            integer_at(schema, &["limits", "dimension"])?
        )),
        FieldKind::Styles => Some(format!(
            "{{\"items\":{}}}",
            integer_at(schema, &["limits", "row_styles"])?
        )),
        FieldKind::OptionColumns
        | FieldKind::OptionHelpSections
        | FieldKind::CommandColumns
        | FieldKind::CommandHelpSections => Some(format!(
            "{{\"items\":{}}}",
            integer_at(schema, &["limits", "list_items"])?
        )),
        FieldKind::OptionGroups | FieldKind::CommandGroups => Some(format!(
            "{{\"items\":{}}}",
            integer_at(schema, &["limits", "groups"])?
        )),
        _ => None,
    };
    let actual = limit
        .map(serde_json::to_string)
        .transpose()
        .map_err(|error| format!("serialize limit for {path}: {error}"))?;
    if actual != expected {
        return Err(format!(
            "field {path} limit must be {expected:?}, found {actual:?}"
        ));
    }
    Ok(())
}

fn validate_value_against_limit(
    value: &Value,
    kind: FieldKind,
    schema: &Value,
    path: &str,
) -> Result<(), String> {
    if value.is_null() {
        return Ok(());
    }
    let dimension = integer_at(schema, &["limits", "dimension"])? as usize;
    let text_bytes = integer_at(schema, &["limits", "text_bytes"])? as usize;
    let style_bytes = integer_at(schema, &["limits", "style_bytes"])? as usize;
    let row_styles = integer_at(schema, &["limits", "row_styles"])? as usize;
    let list_items = integer_at(schema, &["limits", "list_items"])? as usize;
    let groups = integer_at(schema, &["limits", "groups"])? as usize;
    let maximum = match kind {
        FieldKind::U32 | FieldKind::Padding | FieldKind::ColumnWidthRatio => Some(dimension),
        _ => None,
    };
    let exceeded = match kind {
        FieldKind::U32 => value
            .as_u64()
            .is_some_and(|number| number as usize > maximum.unwrap()),
        FieldKind::Padding => value.as_array().is_some_and(|axes| {
            axes.iter().any(|axis| {
                axis.as_u64()
                    .is_some_and(|number| number as usize > maximum.unwrap())
            })
        }),
        FieldKind::ColumnWidthRatio => value.as_array().is_some_and(|parts| {
            parts.iter().any(|part| {
                part.as_u64()
                    .is_some_and(|number| number as usize > maximum.unwrap())
            })
        }),
        FieldKind::Text | FieldKind::Template => {
            value.as_str().is_some_and(|text| text.len() > text_bytes)
        }
        FieldKind::Style => value.as_str().is_some_and(|text| text.len() > style_bytes),
        FieldKind::Styles => value.as_array().is_some_and(|items| {
            items.len() > row_styles
                || items
                    .iter()
                    .any(|item| item.as_str().is_some_and(|style| style.len() > style_bytes))
        }),
        FieldKind::OptionColumns
        | FieldKind::OptionHelpSections
        | FieldKind::CommandColumns
        | FieldKind::CommandHelpSections => value
            .as_array()
            .is_some_and(|items| items.len() > list_items),
        FieldKind::OptionGroups | FieldKind::CommandGroups => {
            value.as_array().is_some_and(|items| items.len() > groups)
        }
        _ => false,
    };
    if exceeded {
        return Err(format!(
            "default or preset value for {path} exceeds its declared limit"
        ));
    }
    Ok(())
}

fn validate_schema_metadata(
    schema: &Value,
    fields: &[Field],
    enums: &BTreeMap<String, Vec<(u32, String)>>,
) -> Result<(), String> {
    let expected_limits: Value = serde_json::from_str(
        r#"{"config_bytes":1048576,"dimension":65535,"group_item_references":65536,"group_items":4096,"groups":1024,"list_items":4096,"row_styles":256,"style_bytes":4096,"text_bytes":65535}"#,
    )
    .expect("static limits JSON");
    if schema.get("limits") != Some(&expected_limits) {
        return Err("global limits do not match the frozen v1 limits".into());
    }
    if integer_at(
        schema,
        &["validators", "aggregate", "canonical_config_bytes"],
    )? != integer_at(schema, &["limits", "config_bytes"])?
    {
        return Err("aggregate validator does not match config_bytes".into());
    }
    if schema
        .pointer("/validators/validation_order")
        .and_then(Value::as_str)
        != Some("ascending_field_id_then_declared_cross_field_order")
    {
        return Err("unexpected validation order".into());
    }
    let expected_cross_fields: Value = serde_json::from_str(
        r#"[{"fields":["console.width","console.max_width"],"id":"console_width_lte_max_width"},{"fields":["commands.show","commands.table.columns"],"id":"commands_columns_nonempty_when_shown"}]"#,
    )
    .expect("static cross-field JSON");
    if schema.pointer("/validators/cross_field") != Some(&expected_cross_fields) {
        return Err("cross-field validator inventory is incomplete or reordered".into());
    }

    validate_preset_ownership(schema, fields)?;
    validate_presets(schema, fields, enums)?;
    validate_theme_combinations(schema, enums)?;
    Ok(())
}

fn string_array<'a>(value: &'a Value, context: &str) -> Result<Vec<&'a str>, String> {
    value
        .as_array()
        .ok_or_else(|| format!("{context} must be an array"))?
        .iter()
        .map(|entry| {
            entry
                .as_str()
                .ok_or_else(|| format!("{context} entries must be strings"))
        })
        .collect()
}

fn validate_preset_ownership(schema: &Value, fields: &[Field]) -> Result<(), String> {
    let ownership = schema
        .get("preset_ownership")
        .and_then(Value::as_object)
        .ok_or("preset_ownership must be an object")?;
    let actual_keys = ownership
        .keys()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let expected_keys = ["baseline", "color", "format"]
        .into_iter()
        .collect::<BTreeSet<_>>();
    if actual_keys != expected_keys {
        return Err("preset_ownership must contain baseline, color, and format".into());
    }
    let field_paths = fields
        .iter()
        .map(|field| field.path.as_str())
        .collect::<BTreeSet<_>>();
    let mut assigned = BTreeMap::new();
    for (owner, raw_paths) in ownership {
        for path in string_array(raw_paths, &format!("preset_ownership.{owner}"))? {
            if !field_paths.contains(path) {
                return Err(format!(
                    "preset owner {owner} references unknown field {path}"
                ));
            }
            if assigned.insert(path, owner.as_str()).is_some() {
                return Err(format!("field {path} has multiple preset owners"));
            }
        }
    }
    if assigned.len() != fields.len() {
        return Err("preset ownership does not cover every field exactly once".into());
    }
    for field in fields {
        if assigned.get(field.path.as_str()).copied() != Some(field.preset_owner.as_str()) {
            return Err(format!("preset_owner mismatch for {}", field.path));
        }
    }
    Ok(())
}

fn validate_presets(
    schema: &Value,
    fields: &[Field],
    enums: &BTreeMap<String, Vec<(u32, String)>>,
) -> Result<(), String> {
    let presets = schema
        .get("presets")
        .and_then(Value::as_object)
        .ok_or("presets must be an object")?;
    let keys = presets.keys().map(String::as_str).collect::<BTreeSet<_>>();
    if keys != ["color", "format", "resolution"].into_iter().collect() {
        return Err("presets must contain color, format, and resolution only".into());
    }
    let resolution = string_array(&presets["resolution"], "presets.resolution")?;
    if resolution != ["baseline", "color", "format", "ledger"] {
        return Err("preset resolution order is not frozen v1 order".into());
    }
    let by_path = fields
        .iter()
        .map(|field| (field.path.as_str(), field))
        .collect::<BTreeMap<_, _>>();
    for (owner, enum_key) in [("color", "color_theme"), ("format", "format_theme")] {
        let variants = enums[enum_key]
            .iter()
            .map(|entry| entry.1.as_str())
            .collect::<BTreeSet<_>>();
        let owner_presets = presets[owner]
            .as_object()
            .ok_or_else(|| format!("presets.{owner} must be an object"))?;
        if owner_presets
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>()
            != variants
        {
            return Err(format!("presets.{owner} does not cover its enum exactly"));
        }
        let owned_paths = string_array(
            &schema["preset_ownership"][owner],
            &format!("preset_ownership.{owner}"),
        )?;
        for variant in variants {
            let preset = owner_presets[variant]
                .as_object()
                .ok_or_else(|| format!("preset {owner}.{variant} must be an object"))?;
            if preset.keys().map(String::as_str).collect::<BTreeSet<_>>()
                != ["owned_fields", "values"].into_iter().collect()
            {
                return Err(format!("preset {owner}.{variant} has unknown metadata"));
            }
            if string_array(&preset["owned_fields"], "preset owned_fields")? != owned_paths {
                return Err(format!("preset {owner}.{variant} ownership list drifted"));
            }
            let values = preset["values"]
                .as_object()
                .ok_or_else(|| format!("preset {owner}.{variant}.values must be an object"))?;
            if values.keys().map(String::as_str).collect::<BTreeSet<_>>()
                != owned_paths.iter().copied().collect()
            {
                return Err(format!("preset {owner}.{variant} values are incomplete"));
            }
            for (path, value) in values {
                let field = by_path[path.as_str()];
                validate_value(value, field.kind, field.nullable, enums, path)?;
                validate_value_against_limit(value, field.kind, schema, path)?;
            }
        }
    }
    Ok(())
}

fn validate_theme_combinations(
    schema: &Value,
    enums: &BTreeMap<String, Vec<(u32, String)>>,
) -> Result<(), String> {
    let actual = string_array(schema.get("themes").ok_or("themes are required")?, "themes")?;
    let expected = enums["color_theme"]
        .iter()
        .flat_map(|color| {
            enums["format_theme"]
                .iter()
                .map(move |format| format!("{}-{}", color.1, format.1))
        })
        .collect::<Vec<_>>();
    if actual != expected.iter().map(String::as_str).collect::<Vec<_>>() {
        return Err("themes must be the ordered color x format Cartesian product".into());
    }
    Ok(())
}

fn parse_enums(schema: &Value) -> Result<BTreeMap<String, Vec<(u32, String)>>, String> {
    let object = schema
        .get("enums")
        .and_then(Value::as_object)
        .ok_or("schema enums must be an object")?;
    let mut inventory = BTreeMap::new();
    for (enum_name, raw_entries) in object {
        let raw_entries = raw_entries
            .as_array()
            .ok_or_else(|| format!("enum {enum_name} must be an array"))?;
        let mut entries = Vec::with_capacity(raw_entries.len());
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        for raw in raw_entries {
            let id = u32::try_from(
                raw.get("id")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| format!("enum {enum_name} id must be unsigned"))?,
            )
            .map_err(|_| format!("enum {enum_name} id exceeds u32"))?;
            let name = raw
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("enum {enum_name} name must be a string"))?
                .to_owned();
            if !ids.insert(id) || !names.insert(name.clone()) {
                return Err(format!("duplicate enum entry in {enum_name}"));
            }
            entries.push((id, name));
        }
        entries.sort_by_key(|entry| entry.0);
        for (expected, entry) in (0u32..).zip(&entries) {
            if entry.0 != expected {
                return Err(format!(
                    "enum {enum_name} IDs must be contiguous from 0: expected {expected}, found {}",
                    entry.0
                ));
            }
        }
        inventory.insert(enum_name.clone(), entries);
    }
    Ok(inventory)
}

fn validate_required_enums(enums: &BTreeMap<String, Vec<(u32, String)>>) -> Result<(), String> {
    const REQUIRED: [&str; 10] = [
        "align",
        "box_kind",
        "color_system_mode",
        "color_theme",
        "command_column",
        "command_help_section",
        "format_theme",
        "option_column",
        "option_help_section",
        "text_markup",
    ];
    let actual = enums.keys().map(String::as_str).collect::<BTreeSet<_>>();
    let required = REQUIRED.into_iter().collect::<BTreeSet<_>>();
    if actual != required {
        return Err(format!(
            "enum inventory mismatch: expected {required:?}, found {actual:?}"
        ));
    }
    Ok(())
}

fn validate_exact_enum_values(enums: &BTreeMap<String, Vec<(u32, String)>>) -> Result<(), String> {
    let expected: [(&str, &[&str]); 10] = [
        ("align", &["left", "center", "right"]),
        (
            "box_kind",
            &[
                "ascii",
                "ascii2",
                "ascii-double-head",
                "square",
                "square-double-head",
                "minimal",
                "minimal-heavy-head",
                "minimal-double-head",
                "simple",
                "simple-head",
                "simple-heavy",
                "horizontals",
                "rounded",
                "heavy",
                "heavy-edge",
                "heavy-head",
                "double",
                "double-edge",
                "markdown",
            ],
        ),
        (
            "color_system_mode",
            &["auto", "standard", "eight-bit", "true-color", "none"],
        ),
        ("color_theme", &["default", "solarized", "nord", "magenta2"]),
        (
            "command_column",
            &["name", "aliases", "name-with-aliases", "help"],
        ),
        ("command_help_section", &["help", "deprecated"]),
        ("format_theme", &["box", "nu", "slim", "modern"]),
        (
            "option_column",
            &[
                "required",
                "opt-long",
                "opt-short",
                "opt-all",
                "opt-long-metavar",
                "opt-all-metavar",
                "metavar",
                "metavar-short",
                "help",
            ],
        ),
        (
            "option_help_section",
            &[
                "help",
                "deprecated",
                "envvar",
                "default",
                "required",
                "metavar",
                "range",
                "prompt",
            ],
        ),
        ("text_markup", &["ansi", "rich", "markdown", "none"]),
    ];
    let mut count = 0;
    for (enum_name, names) in expected {
        let actual = &enums[enum_name];
        count += names.len();
        if actual.len() != names.len()
            || actual
                .iter()
                .zip(names)
                .enumerate()
                .any(|(id, (actual, expected_name))| {
                    actual.0 != id as u32 || actual.1 != *expected_name
                })
        {
            return Err(format!("enum {enum_name} does not match frozen v1 values"));
        }
    }
    if count != 62 {
        return Err("internal frozen enum inventory is not 62 values".into());
    }
    Ok(())
}

fn validate_enum_constant_names(
    enums: &BTreeMap<String, Vec<(u32, String)>>,
) -> Result<(), String> {
    let mut symbols = BTreeSet::new();
    for (enum_name, values) in enums {
        for (_, value_name) in values {
            let symbol = format!(
                "RICH_CLICK_CONFIG_{}_{}",
                screaming_snake(enum_name),
                screaming_snake(value_name)
            );
            if !symbols.insert(symbol.clone()) {
                return Err(format!("duplicate generated enum constant {symbol}"));
            }
        }
    }
    Ok(())
}

fn validate_theme_fields(fields: &[Field]) -> Result<(), String> {
    let theme = fields
        .iter()
        .filter(|field| field.path.starts_with("theme."))
        .collect::<Vec<_>>();
    if theme.len() != 2
        || theme[0].path != "theme.color"
        || theme[0].kind != FieldKind::ColorTheme
        || theme[0].nullable
        || theme[1].path != "theme.format"
        || theme[1].kind != FieldKind::FormatTheme
        || theme[1].nullable
    {
        return Err("theme must be required concrete color and format fields".into());
    }
    Ok(())
}

fn validate_field_identifiers(path: &str) -> Result<(), String> {
    const RUST_RESERVED: &[&str] = &[
        "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
        "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
        "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub",
        "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "try",
        "type", "typeof", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
    ];
    const C_RESERVED: &[&str] = &[
        "_Alignas",
        "_Alignof",
        "_Atomic",
        "_Bool",
        "_Complex",
        "_Generic",
        "_Imaginary",
        "_Noreturn",
        "_Static_assert",
        "_Thread_local",
        "auto",
        "break",
        "case",
        "char",
        "const",
        "continue",
        "default",
        "do",
        "double",
        "else",
        "enum",
        "extern",
        "float",
        "for",
        "goto",
        "if",
        "inline",
        "int",
        "long",
        "register",
        "restrict",
        "return",
        "short",
        "signed",
        "sizeof",
        "static",
        "struct",
        "switch",
        "typedef",
        "union",
        "unsigned",
        "void",
        "volatile",
        "while",
    ];
    for component in path.split('.') {
        let normalized = rust_name(component);
        let mut chars = component.chars();
        let first = chars
            .next()
            .ok_or_else(|| format!("empty field component in {path}"))?;
        if !(first.is_ascii_alphabetic() || first == '_')
            || !chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
            || component.starts_with('_')
            || RUST_RESERVED.contains(&normalized)
            || C_RESERVED.contains(&normalized)
        {
            return Err(format!(
                "field component {component:?} is not a portable Rust/C identifier"
            ));
        }
    }
    Ok(())
}

fn validate_generated_name_collisions(root: &Node) -> Result<(), String> {
    fn visit(
        node: &Node,
        prefix: &mut Vec<String>,
        type_names: &mut BTreeSet<String>,
    ) -> Result<(), String> {
        let mut member_names = BTreeSet::new();
        for name in node.children.keys() {
            let normalized = rust_name(name).to_owned();
            if !member_names.insert(normalized.clone()) {
                return Err(format!(
                    "generated member collision at {} for {normalized}",
                    prefix.join(".")
                ));
            }
        }
        for (name, child) in &node.children {
            if child.field.is_none() {
                prefix.push(name.clone());
                for flavor in [TreeFlavor::Input, TreeFlavor::Patch, TreeFlavor::Resolved] {
                    let generated = tree_name(prefix, flavor, "unused-root");
                    if !type_names.insert(generated.clone()) {
                        return Err(format!("generated descriptor type collision: {generated}"));
                    }
                }
                visit(child, prefix, type_names)?;
                prefix.pop();
            }
        }
        Ok(())
    }
    visit(root, &mut Vec::new(), &mut BTreeSet::new())
}

fn insert(root: &mut Node, path: &str, field: Field) -> Result<(), String> {
    let components = path.split('.').collect::<Vec<_>>();
    if components.is_empty() || components.iter().any(|component| component.is_empty()) {
        return Err(format!("invalid field path {path:?}"));
    }
    let mut current = root;
    for component in &components[..components.len() - 1] {
        if current.field.is_some() {
            return Err(format!("field path {path} extends a leaf"));
        }
        if current
            .children
            .keys()
            .any(|existing| existing != component && rust_name(existing) == rust_name(component))
        {
            return Err(format!("normalized member collision in field path {path}"));
        }
        current = current.children.entry((*component).to_owned()).or_default();
    }
    let leaf_name = components.last().expect("nonempty path");
    if current
        .children
        .keys()
        .any(|existing| existing != leaf_name && rust_name(existing) == rust_name(leaf_name))
    {
        return Err(format!("normalized member collision in field path {path}"));
    }
    let leaf = current.children.entry((*leaf_name).to_owned()).or_default();
    if leaf.field.is_some() || !leaf.children.is_empty() {
        return Err(format!("field path {path} conflicts with an existing node"));
    }
    leaf.field = Some(field);
    Ok(())
}

fn emit_state_constants(output: &mut String) {
    writeln!(
        output,
        "pub(crate) const RICH_CLICK_CONFIG_STATE_ABSENT: u32 = 0;"
    )
    .unwrap();
    writeln!(
        output,
        "pub(crate) const RICH_CLICK_CONFIG_STATE_INHERIT: u32 = 1;"
    )
    .unwrap();
    writeln!(
        output,
        "pub(crate) const RICH_CLICK_CONFIG_STATE_NULL: u32 = 2;"
    )
    .unwrap();
    writeln!(
        output,
        "pub(crate) const RICH_CLICK_CONFIG_STATE_VALUE: u32 = 3;\n"
    )
    .unwrap();
}

fn emit_payloads(output: &mut String) {
    output.push_str(
        r#"#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct RichClickConfigUtf8ViewDescriptor {
    pub(crate) data: *const u8,
    pub(crate) len: u64,
}

impl Default for RichClickConfigUtf8ViewDescriptor {
    fn default() -> Self {
        Self { data: ptr::null(), len: 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct RichClickConfigPaddingDescriptor {
    pub(crate) axes: [u32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct RichClickConfigOptionalU32Descriptor {
    pub(crate) present: u8,
    pub(crate) reserved_u8: [u8; 3],
    pub(crate) value: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct RichClickConfigColumnWidthRatioDescriptor {
    pub(crate) first: RichClickConfigOptionalU32Descriptor,
    pub(crate) second: RichClickConfigOptionalU32Descriptor,
}

"#,
    );
    for (name, element) in [
        ("OptionColumn", "u32"),
        ("OptionHelpSection", "u32"),
        ("CommandColumn", "u32"),
        ("CommandHelpSection", "u32"),
        ("Style", "RichClickConfigUtf8ViewDescriptor"),
        ("U64", "u64"),
    ] {
        emit_slice(output, name, element);
    }
    emit_optional(output, "Utf8View", "RichClickConfigUtf8ViewDescriptor");
    emit_optional(output, "Bool", "u8");
    emit_group(output, "Option");
    emit_group(output, "Command");
    emit_slice(
        output,
        "OptionGroup",
        "RichClickConfigOptionGroupDescriptor",
    );
    emit_slice(
        output,
        "CommandGroup",
        "RichClickConfigCommandGroupDescriptor",
    );
}

fn emit_slice(output: &mut String, name: &str, element: &str) {
    writeln!(output, "#[repr(C)]\n#[derive(Clone, Copy, Debug)]").unwrap();
    writeln!(
        output,
        "pub(crate) struct RichClickConfig{name}SliceDescriptor {{"
    )
    .unwrap();
    writeln!(
        output,
        "    pub(crate) data: *const {element},\n    pub(crate) len: u64,\n}}"
    )
    .unwrap();
    writeln!(
        output,
        "impl Default for RichClickConfig{name}SliceDescriptor {{"
    )
    .unwrap();
    writeln!(
        output,
        "    fn default() -> Self {{ Self {{ data: ptr::null(), len: 0 }} }}\n}}\n"
    )
    .unwrap();
}

fn emit_optional(output: &mut String, name: &str, payload: &str) {
    writeln!(output, "#[repr(C)]\n#[derive(Clone, Copy, Debug, Default)]").unwrap();
    writeln!(
        output,
        "pub(crate) struct RichClickConfigOptional{name}Descriptor {{"
    )
    .unwrap();
    writeln!(
        output,
        "    pub(crate) present: u8,\n    pub(crate) reserved_u8: [u8; 7],"
    )
    .unwrap();
    writeln!(
        output,
        "    pub(crate) value: {payload},\n    pub(crate) reserved: [u64; 2],\n}}\n"
    )
    .unwrap();
}

fn emit_group(output: &mut String, kind: &str) {
    writeln!(output, "#[repr(C)]\n#[derive(Clone, Copy, Debug)]").unwrap();
    writeln!(
        output,
        "pub(crate) struct RichClickConfig{kind}GroupDescriptor {{"
    )
    .unwrap();
    output.push_str(
        "    pub(crate) abi_size: u32,\n    pub(crate) reserved_u32: u32,\n    pub(crate) command_graph_fingerprint: [u8; 32],\n    pub(crate) target_command_id: u64,\n    pub(crate) name: RichClickConfigUtf8ViewDescriptor,\n    pub(crate) item_ids: RichClickConfigU64SliceDescriptor,\n    pub(crate) help: RichClickConfigOptionalUtf8ViewDescriptor,\n    pub(crate) inline_help_in_title: RichClickConfigOptionalBoolDescriptor,\n    pub(crate) title_style: RichClickConfigOptionalUtf8ViewDescriptor,\n    pub(crate) help_style: RichClickConfigOptionalUtf8ViewDescriptor,\n    pub(crate) reserved: [u64; 4],\n}\n",
    );
    writeln!(
        output,
        "impl Default for RichClickConfig{kind}GroupDescriptor {{"
    )
    .unwrap();
    output.push_str("    fn default() -> Self {\n        Self {\n");
    output.push_str("            abi_size: size_of::<Self>() as u32,\n            reserved_u32: 0,\n            command_graph_fingerprint: [0; 32],\n            target_command_id: 0,\n            name: RichClickConfigUtf8ViewDescriptor::default(),\n            item_ids: RichClickConfigU64SliceDescriptor::default(),\n            help: RichClickConfigOptionalUtf8ViewDescriptor::default(),\n            inline_help_in_title: RichClickConfigOptionalBoolDescriptor::default(),\n            title_style: RichClickConfigOptionalUtf8ViewDescriptor::default(),\n            help_style: RichClickConfigOptionalUtf8ViewDescriptor::default(),\n            reserved: [0; 4],\n        }\n    }\n}\n\n");
}

fn emit_cell(output: &mut String, kind: FieldKind, input: bool) {
    let role = if input { "Input" } else { "Patch" };
    let name = format!("RichClickConfig{}{role}CellDescriptor", kind.stem());
    let payload = kind.payload_type();
    writeln!(output, "#[repr(C)]\n#[derive(Clone, Copy, Debug)]").unwrap();
    writeln!(output, "pub(crate) struct {name} {{").unwrap();
    writeln!(
        output,
        "    pub(crate) state: u32,\n    pub(crate) reserved_u32: u32,"
    )
    .unwrap();
    writeln!(
        output,
        "    pub(crate) value: {payload},\n    pub(crate) reserved: [u64; 2],\n}}"
    )
    .unwrap();
    writeln!(
        output,
        "impl Default for {name} {{\n    fn default() -> Self {{\n        Self {{"
    )
    .unwrap();
    let state = if input {
        "RICH_CLICK_CONFIG_STATE_INHERIT"
    } else {
        "RICH_CLICK_CONFIG_STATE_ABSENT"
    };
    writeln!(
        output,
        "            state: {state},\n            reserved_u32: 0,"
    )
    .unwrap();
    writeln!(output, "            value: {payload}::default(),\n            reserved: [0; 2],\n        }}\n    }}\n}}\n").unwrap();
}

fn emit_optional_resolved(output: &mut String, kind: FieldKind) {
    let name = format!("RichClickConfigOptional{}ResolvedDescriptor", kind.stem());
    writeln!(output, "#[repr(C)]\n#[derive(Clone, Copy, Debug, Default)]").unwrap();
    writeln!(output, "pub(crate) struct {name} {{").unwrap();
    writeln!(
        output,
        "    pub(crate) present: u8,\n    pub(crate) reserved_u8: [u8; 7],"
    )
    .unwrap();
    writeln!(output, "    pub(crate) value: {},", kind.payload_type()).unwrap();
    writeln!(output, "    pub(crate) reserved: [u64; 2],\n}}\n").unwrap();
}

fn emit_tree(
    output: &mut String,
    node: &Node,
    prefix: &[String],
    flavor: TreeFlavor,
    root_name: &str,
) {
    for (name, child) in &node.children {
        if child.field.is_none() {
            let mut nested = prefix.to_vec();
            nested.push(name.clone());
            emit_tree(output, child, &nested, flavor, root_name);
        }
    }
    let name = tree_name(prefix, flavor, root_name);
    writeln!(
        output,
        "#[repr(C)]\n#[derive(Clone, Copy, Debug, Default)]\npub(crate) struct {name} {{"
    )
    .unwrap();
    for (child_name, child) in &node.children {
        let ty = if let Some(field) = &child.field {
            leaf_type(field, flavor)
        } else {
            let mut nested = prefix.to_vec();
            nested.push(child_name.clone());
            tree_name(&nested, flavor, root_name)
        };
        writeln!(output, "    pub(crate) {}: {ty},", rust_name(child_name)).unwrap();
    }
    writeln!(output, "}}\n").unwrap();
}

fn tree_name(prefix: &[String], flavor: TreeFlavor, root_name: &str) -> String {
    if prefix.is_empty() {
        return root_name.to_owned();
    }
    let mut name = "RichClick".to_owned();
    for component in prefix {
        name.push_str(&pascal_case(component));
    }
    name.push_str(match flavor {
        TreeFlavor::Input => "ConfigInputLedgerDescriptor",
        TreeFlavor::Patch => "ConfigDeltaPatchDescriptor",
        TreeFlavor::Resolved => "ResolvedConfigDescriptor",
    });
    name
}

fn leaf_type(field: &Field, flavor: TreeFlavor) -> String {
    match flavor {
        TreeFlavor::Input => format!("RichClickConfig{}InputCellDescriptor", field.kind.stem()),
        TreeFlavor::Patch => format!("RichClickConfig{}PatchCellDescriptor", field.kind.stem()),
        TreeFlavor::Resolved if field.nullable => {
            format!(
                "RichClickConfigOptional{}ResolvedDescriptor",
                field.kind.stem()
            )
        }
        TreeFlavor::Resolved => field.kind.payload_type().to_owned(),
    }
}

fn emit_top_level(output: &mut String, major: u16, minor: u16) {
    output.push_str(
        "#[repr(C)]\n#[derive(Clone, Copy, Debug, Default)]\npub(crate) struct RichClickConfigThemePresetDescriptor {\n    pub(crate) color: u32,\n    pub(crate) format: u32,\n}\n\n",
    );
    output.push_str("#[repr(C)]\n#[derive(Clone, Copy, Debug)]\npub(crate) struct RichClickConfigThemePresetPatchDescriptor {\n    pub(crate) state: u32,\n    pub(crate) reserved_u32: u32,\n    pub(crate) value: RichClickConfigThemePresetDescriptor,\n    pub(crate) reserved: [u64; 2],\n}\nimpl Default for RichClickConfigThemePresetPatchDescriptor {\n    fn default() -> Self {\n        Self { state: RICH_CLICK_CONFIG_STATE_ABSENT, reserved_u32: 0, value: RichClickConfigThemePresetDescriptor::default(), reserved: [0; 2] }\n    }\n}\n\n");
    emit_root(
        output,
        "RichClickConfigInputDescriptor",
        "theme_preset",
        "RichClickConfigThemePresetDescriptor",
        "ledger",
        "RichClickConfigInputLedgerDescriptor",
        major,
        minor,
    );
    emit_root(
        output,
        "RichClickConfigPatchDescriptor",
        "theme_preset",
        "RichClickConfigThemePresetPatchDescriptor",
        "patch",
        "RichClickConfigDeltaPatchDescriptor",
        major,
        minor,
    );
    emit_root(
        output,
        "RichClickResolvedConfigDescriptor",
        "theme_preset",
        "RichClickConfigThemePresetDescriptor",
        "resolved",
        "RichClickResolvedConfigFieldsDescriptor",
        major,
        minor,
    );
}

#[allow(clippy::too_many_arguments)]
fn emit_root(
    output: &mut String,
    name: &str,
    first_name: &str,
    first_type: &str,
    second_name: &str,
    second_type: &str,
    major: u16,
    minor: u16,
) {
    writeln!(
        output,
        "#[repr(C)]\n#[derive(Clone, Copy, Debug)]\npub(crate) struct {name} {{"
    )
    .unwrap();
    writeln!(output, "    pub(crate) abi_size: u32,\n    pub(crate) schema_major: u16,\n    pub(crate) schema_minor: u16,\n    pub(crate) reserved: [u64; 4],").unwrap();
    writeln!(output, "    pub(crate) {first_name}: {first_type},\n    pub(crate) {second_name}: {second_type},\n}}").unwrap();
    writeln!(
        output,
        "impl Default for {name} {{\n    fn default() -> Self {{\n        Self {{"
    )
    .unwrap();
    writeln!(output, "            abi_size: size_of::<Self>() as u32,\n            schema_major: {major},\n            schema_minor: {minor},\n            reserved: [0; 4],").unwrap();
    writeln!(output, "            {first_name}: {first_type}::default(),\n            {second_name}: {second_type}::default(),\n        }}\n    }}\n}}\n").unwrap();
}

fn emit_enum_inventory(output: &mut String, enums: &BTreeMap<String, Vec<(u32, String)>>) {
    output.push_str("#[derive(Clone, Copy, Debug, Eq, PartialEq)]\npub(crate) struct RichClickConfigEnumConstant {\n    pub(crate) enum_name: &'static str,\n    pub(crate) value_name: &'static str,\n    pub(crate) value: u32,\n}\n\n");
    for (enum_name, values) in enums {
        for (value, value_name) in values {
            writeln!(
                output,
                "pub const RICH_CLICK_CONFIG_{}_{}: u32 = {value};",
                screaming_snake(enum_name),
                screaming_snake(value_name)
            )
            .unwrap();
        }
    }
    let count = enums.values().map(Vec::len).sum::<usize>();
    writeln!(
        output,
        "\npub(crate) const GENERATED_CONFIG_ENUM_VALUE_COUNT: u32 = {count};"
    )
    .unwrap();
    output.push_str(
        "pub(crate) const GENERATED_CONFIG_ENUM_VALUES: &[RichClickConfigEnumConstant] = &[\n",
    );
    for (enum_name, values) in enums {
        for (value, value_name) in values {
            writeln!(output, "    RichClickConfigEnumConstant {{ enum_name: {enum_name:?}, value_name: {value_name:?}, value: {value} }},").unwrap();
        }
    }
    output.push_str("];\n\n");
}

fn emit_field_inventory(
    output: &mut String,
    schema: &Value,
    fields: &[Field],
    hash: &str,
    hash_bytes: [u8; 32],
    major: u16,
    minor: u16,
) {
    output.push_str("#[derive(Clone, Copy, Debug, Eq, PartialEq)]\npub(crate) struct RichClickConfigFieldInfo {\n    pub(crate) id: u32,\n    pub(crate) path: &'static str,\n    pub(crate) schema_type: &'static str,\n    pub(crate) nullable: bool,\n    pub(crate) default_json: &'static str,\n    pub(crate) limit_json: Option<&'static str>,\n    pub(crate) validators: &'static [&'static str],\n    pub(crate) preset_owner: &'static str,\n}\n\n");
    writeln!(
        output,
        "pub(crate) const GENERATED_CONFIG_SCHEMA_SHA256: &str = {hash:?};"
    )
    .unwrap();
    writeln!(
        output,
        "pub(crate) const GENERATED_CONFIG_SCHEMA_SHA256_BYTES: [u8; 32] = {hash_bytes:?};"
    )
    .unwrap();
    writeln!(
        output,
        "pub(crate) const GENERATED_CONFIG_SCHEMA_MAJOR: u16 = {major};"
    )
    .unwrap();
    writeln!(
        output,
        "pub(crate) const GENERATED_CONFIG_SCHEMA_MINOR: u16 = {minor};"
    )
    .unwrap();
    writeln!(
        output,
        "pub(crate) const GENERATED_CONFIG_FIELD_COUNT: u32 = {};",
        fields.len()
    )
    .unwrap();
    for key in [
        "config_bytes",
        "dimension",
        "group_item_references",
        "group_items",
        "groups",
        "list_items",
        "row_styles",
        "style_bytes",
        "text_bytes",
    ] {
        let value = integer_at(schema, &["limits", key]).expect("validated global limit");
        writeln!(
            output,
            "pub const GENERATED_CONFIG_LIMIT_{}: u64 = {value};",
            screaming_snake(key)
        )
        .unwrap();
    }
    let themes = string_array(&schema["themes"], "themes").expect("validated themes");
    writeln!(
        output,
        "pub(crate) const GENERATED_CONFIG_THEME_COUNT: u32 = {};",
        themes.len()
    )
    .unwrap();
    writeln!(
        output,
        "pub(crate) const GENERATED_CONFIG_THEMES: &[&str] = &{:?};",
        themes
    )
    .unwrap();
    output.push_str("pub(crate) const GENERATED_CONFIG_FIELDS: &[RichClickConfigFieldInfo] = &[\n");
    for field in fields {
        let validators = field
            .validators
            .iter()
            .map(|validator| format!("{validator:?}"))
            .collect::<Vec<_>>()
            .join(", ");
        let limit = field
            .limit_json
            .as_ref()
            .map_or_else(|| "None".to_owned(), |value| format!("Some({value:?})"));
        writeln!(output, "    RichClickConfigFieldInfo {{ id: {}, path: {:?}, schema_type: {:?}, nullable: {}, default_json: {:?}, limit_json: {limit}, validators: &[{validators}], preset_owner: {:?} }},", field.id, field.path, field.schema_type, field.nullable, field.default_json, field.preset_owner).unwrap();
    }
    output.push_str("];\n\n");
}

fn align_up(value: u32, alignment: u32) -> u32 {
    value.div_ceil(alignment) * alignment
}

fn add_layout(
    layouts: &mut BTreeMap<String, WireLayout>,
    assertions: &mut Vec<LayoutAssertion>,
    name: &str,
    fields: Vec<(String, WireLayout)>,
) -> Result<WireLayout, String> {
    let alignment = fields.iter().map(|field| field.1.align).max().unwrap_or(1);
    let mut offset = 0;
    let mut offsets = Vec::with_capacity(fields.len());
    for (field_name, layout) in fields {
        offset = align_up(offset, layout.align);
        offsets.push((field_name, offset));
        offset = offset
            .checked_add(layout.size)
            .ok_or("descriptor layout size overflow")?;
    }
    let layout = WireLayout {
        size: align_up(offset, alignment),
        align: alignment,
    };
    if layouts.insert(name.to_owned(), layout).is_some() {
        return Err(format!("duplicate descriptor layout {name}"));
    }
    assertions.push(LayoutAssertion {
        name: name.to_owned(),
        layout,
        fields: offsets,
    });
    Ok(layout)
}

fn scalar_layout(name: &str) -> WireLayout {
    match name {
        "u8" => WireLayout { size: 1, align: 1 },
        "u16" => WireLayout { size: 2, align: 2 },
        "u32" => WireLayout { size: 4, align: 4 },
        "u64" | "pointer" => WireLayout { size: 8, align: 8 },
        _ => panic!("unknown scalar layout {name}"),
    }
}

fn add_common_layouts(
    layouts: &mut BTreeMap<String, WireLayout>,
    assertions: &mut Vec<LayoutAssertion>,
) -> Result<(), String> {
    let u8_layout = scalar_layout("u8");
    let u32_layout = scalar_layout("u32");
    let u64_layout = scalar_layout("u64");
    let pointer = scalar_layout("pointer");
    let utf8 = add_layout(
        layouts,
        assertions,
        "RichClickConfigUtf8ViewDescriptor",
        vec![("data".into(), pointer), ("len".into(), u64_layout)],
    )?;
    let padding = add_layout(
        layouts,
        assertions,
        "RichClickConfigPaddingDescriptor",
        vec![("axes".into(), WireLayout { size: 16, align: 4 })],
    )?;
    let optional_u32 = add_layout(
        layouts,
        assertions,
        "RichClickConfigOptionalU32Descriptor",
        vec![
            ("present".into(), u8_layout),
            ("reserved_u8".into(), WireLayout { size: 3, align: 1 }),
            ("value".into(), u32_layout),
        ],
    )?;
    add_layout(
        layouts,
        assertions,
        "RichClickConfigColumnWidthRatioDescriptor",
        vec![
            ("first".into(), optional_u32),
            ("second".into(), optional_u32),
        ],
    )?;
    for name in [
        "OptionColumn",
        "OptionHelpSection",
        "CommandColumn",
        "CommandHelpSection",
        "Style",
        "U64",
        "OptionGroup",
        "CommandGroup",
    ] {
        add_layout(
            layouts,
            assertions,
            &format!("RichClickConfig{name}SliceDescriptor"),
            vec![("data".into(), pointer), ("len".into(), u64_layout)],
        )?;
    }
    let optional_utf8 = add_layout(
        layouts,
        assertions,
        "RichClickConfigOptionalUtf8ViewDescriptor",
        vec![
            ("present".into(), u8_layout),
            ("reserved_u8".into(), WireLayout { size: 7, align: 1 }),
            ("value".into(), utf8),
            ("reserved".into(), WireLayout { size: 16, align: 8 }),
        ],
    )?;
    let optional_bool = add_layout(
        layouts,
        assertions,
        "RichClickConfigOptionalBoolDescriptor",
        vec![
            ("present".into(), u8_layout),
            ("reserved_u8".into(), WireLayout { size: 7, align: 1 }),
            ("value".into(), u8_layout),
            ("reserved".into(), WireLayout { size: 16, align: 8 }),
        ],
    )?;
    let u64_slice = layouts["RichClickConfigU64SliceDescriptor"];
    for kind in ["Option", "Command"] {
        let name = format!("RichClickConfig{kind}GroupDescriptor");
        add_layout(
            layouts,
            assertions,
            &name,
            vec![
                ("abi_size".into(), u32_layout),
                ("reserved_u32".into(), u32_layout),
                (
                    "command_graph_fingerprint".into(),
                    WireLayout { size: 32, align: 1 },
                ),
                ("target_command_id".into(), u64_layout),
                ("name".into(), utf8),
                ("item_ids".into(), u64_slice),
                ("help".into(), optional_utf8),
                ("inline_help_in_title".into(), optional_bool),
                ("title_style".into(), optional_utf8),
                ("help_style".into(), optional_utf8),
                ("reserved".into(), WireLayout { size: 32, align: 8 }),
            ],
        )?;
    }
    let _ = padding;
    Ok(())
}

fn payload_layout(kind: FieldKind, layouts: &BTreeMap<String, WireLayout>) -> WireLayout {
    match kind {
        FieldKind::Bool => scalar_layout("u8"),
        FieldKind::U32
        | FieldKind::BoxKind
        | FieldKind::Align
        | FieldKind::ColorSystemMode
        | FieldKind::ColorTheme
        | FieldKind::FormatTheme
        | FieldKind::TextMarkup => scalar_layout("u32"),
        _ => layouts[kind.payload_type()],
    }
}

fn add_leaf_layouts(
    layouts: &mut BTreeMap<String, WireLayout>,
    assertions: &mut Vec<LayoutAssertion>,
    fields: &[Field],
) -> Result<(), String> {
    let u8_layout = scalar_layout("u8");
    let u32_layout = scalar_layout("u32");
    let reserved = WireLayout { size: 16, align: 8 };
    let kinds = fields
        .iter()
        .filter(|field| !field.path.starts_with("theme."))
        .map(|field| field.kind)
        .collect::<BTreeSet<_>>();
    for kind in kinds {
        let payload = payload_layout(kind, layouts);
        for role in ["Input", "Patch"] {
            add_layout(
                layouts,
                assertions,
                &format!("RichClickConfig{}{role}CellDescriptor", kind.stem()),
                vec![
                    ("state".into(), u32_layout),
                    ("reserved_u32".into(), u32_layout),
                    ("value".into(), payload),
                    ("reserved".into(), reserved),
                ],
            )?;
        }
    }
    let nullable = fields
        .iter()
        .filter(|field| !field.path.starts_with("theme.") && field.nullable)
        .map(|field| field.kind)
        .collect::<BTreeSet<_>>();
    for kind in nullable {
        let payload = payload_layout(kind, layouts);
        add_layout(
            layouts,
            assertions,
            &format!("RichClickConfigOptional{}ResolvedDescriptor", kind.stem()),
            vec![
                ("present".into(), u8_layout),
                ("reserved_u8".into(), WireLayout { size: 7, align: 1 }),
                ("value".into(), payload),
                ("reserved".into(), reserved),
            ],
        )?;
    }
    Ok(())
}

fn add_tree_layouts(
    node: &Node,
    prefix: &[String],
    flavor: TreeFlavor,
    root_name: &str,
    layouts: &mut BTreeMap<String, WireLayout>,
    assertions: &mut Vec<LayoutAssertion>,
) -> Result<WireLayout, String> {
    let mut fields = Vec::new();
    for (name, child) in &node.children {
        let layout = if let Some(field) = &child.field {
            let type_name = leaf_type(field, flavor);
            if matches!(flavor, TreeFlavor::Resolved) && !field.nullable {
                payload_layout(field.kind, layouts)
            } else {
                layouts[&type_name]
            }
        } else {
            let mut nested = prefix.to_vec();
            nested.push(name.clone());
            add_tree_layouts(child, &nested, flavor, root_name, layouts, assertions)?
        };
        fields.push((rust_name(name).to_owned(), layout));
    }
    add_layout(
        layouts,
        assertions,
        &tree_name(prefix, flavor, root_name),
        fields,
    )
}

fn emit_layout_assertions(
    output: &mut String,
    root: &Node,
    fields: &[Field],
) -> Result<(), String> {
    let mut layouts = BTreeMap::new();
    let mut assertions = Vec::new();
    add_common_layouts(&mut layouts, &mut assertions)?;
    add_leaf_layouts(&mut layouts, &mut assertions, fields)?;
    for (flavor, root_name) in [
        (TreeFlavor::Input, "RichClickConfigInputLedgerDescriptor"),
        (TreeFlavor::Patch, "RichClickConfigDeltaPatchDescriptor"),
        (
            TreeFlavor::Resolved,
            "RichClickResolvedConfigFieldsDescriptor",
        ),
    ] {
        add_tree_layouts(root, &[], flavor, root_name, &mut layouts, &mut assertions)?;
    }
    let u16_layout = scalar_layout("u16");
    let u32_layout = scalar_layout("u32");
    let reserved = WireLayout { size: 32, align: 8 };
    let theme = add_layout(
        &mut layouts,
        &mut assertions,
        "RichClickConfigThemePresetDescriptor",
        vec![("color".into(), u32_layout), ("format".into(), u32_layout)],
    )?;
    let theme_patch = add_layout(
        &mut layouts,
        &mut assertions,
        "RichClickConfigThemePresetPatchDescriptor",
        vec![
            ("state".into(), u32_layout),
            ("reserved_u32".into(), u32_layout),
            ("value".into(), theme),
            ("reserved".into(), WireLayout { size: 16, align: 8 }),
        ],
    )?;
    for (name, theme_layout, body_name, body_field) in [
        (
            "RichClickConfigInputDescriptor",
            theme,
            "RichClickConfigInputLedgerDescriptor",
            "ledger",
        ),
        (
            "RichClickConfigPatchDescriptor",
            theme_patch,
            "RichClickConfigDeltaPatchDescriptor",
            "patch",
        ),
        (
            "RichClickResolvedConfigDescriptor",
            theme,
            "RichClickResolvedConfigFieldsDescriptor",
            "resolved",
        ),
    ] {
        let body_layout = layouts[body_name];
        add_layout(
            &mut layouts,
            &mut assertions,
            name,
            vec![
                ("abi_size".into(), u32_layout),
                ("schema_major".into(), u16_layout),
                ("schema_minor".into(), u16_layout),
                ("reserved".into(), reserved),
                ("theme_preset".into(), theme_layout),
                (body_field.into(), body_layout),
            ],
        )?;
    }
    writeln!(
        output,
        "pub(crate) const GENERATED_CONFIG_DESCRIPTOR_LAYOUT_COUNT: u32 = {};",
        assertions.len()
    )
    .unwrap();
    output.push_str("#[cfg(test)]\nmod generated_layout_tests {\n    use super::*;\n    use std::mem::{align_of, offset_of, size_of};\n    #[test]\n    fn every_descriptor_layout_matches_the_frozen_64_bit_c_abi() {\n        assert_eq!(size_of::<*const u8>(), 8, \"v1 generated descriptors currently require a 64-bit target\");\n");
    for assertion in &assertions {
        writeln!(
            output,
            "        assert_eq!(size_of::<{}>(), {});",
            assertion.name, assertion.layout.size
        )
        .unwrap();
        writeln!(
            output,
            "        assert_eq!(align_of::<{}>(), {});",
            assertion.name, assertion.layout.align
        )
        .unwrap();
        for (field, offset) in &assertion.fields {
            writeln!(
                output,
                "        assert_eq!(offset_of!({}, {}), {});",
                assertion.name, field, offset
            )
            .unwrap();
        }
    }
    writeln!(
        output,
        "        assert_eq!(GENERATED_CONFIG_DESCRIPTOR_LAYOUT_COUNT, {});\n    }}\n}}\n",
        assertions.len()
    )
    .unwrap();
    Ok(())
}

fn emit_generated_tests(output: &mut String, fields: &[Field]) {
    let field_count = fields.len();
    writeln!(output, "#[cfg(test)]\nmod tests {{\n    use super::*;\n    #[test]\n    fn inventories_are_exact_and_contiguous() {{").unwrap();
    writeln!(output, "        assert_eq!(GENERATED_CONFIG_FIELD_COUNT, {field_count});\n        assert_eq!(GENERATED_CONFIG_FIELDS.len(), {field_count});").unwrap();
    output.push_str("        for (index, field) in GENERATED_CONFIG_FIELDS.iter().enumerate() {\n            assert_eq!(field.id as u64, index as u64 + 1);\n        }\n");
    writeln!(output, "        assert_eq!(GENERATED_CONFIG_ENUM_VALUES.len() as u32, GENERATED_CONFIG_ENUM_VALUE_COUNT);\n        let hash = GENERATED_CONFIG_SCHEMA_SHA256_BYTES.iter().map(|byte| format!(\"{{byte:02x}}\")).collect::<String>();\n        assert_eq!(hash, GENERATED_CONFIG_SCHEMA_SHA256);\n    }}").unwrap();
    output.push_str("    #[test]\n    fn defaults_distinguish_constructor_and_delta_presence() {\n        let input = RichClickConfigInputDescriptor::default();\n        let patch = RichClickConfigPatchDescriptor::default();\n        assert_eq!(input.theme_preset.color, RICH_CLICK_CONFIG_COLOR_THEME_DEFAULT);\n        assert_eq!(input.theme_preset.format, RICH_CLICK_CONFIG_FORMAT_THEME_BOX);\n        assert_eq!(patch.theme_preset.state, RICH_CLICK_CONFIG_STATE_ABSENT);\n        assert_eq!(patch.theme_preset.value.color, RICH_CLICK_CONFIG_COLOR_THEME_DEFAULT);\n        assert_eq!(patch.theme_preset.value.format, RICH_CLICK_CONFIG_FORMAT_THEME_BOX);\n");
    for field in fields
        .iter()
        .filter(|field| !field.path.starts_with("theme."))
    {
        let path = field
            .path
            .split('.')
            .map(rust_name)
            .collect::<Vec<_>>()
            .join(".");
        writeln!(
            output,
            "        assert_eq!(input.ledger.{path}.state, RICH_CLICK_CONFIG_STATE_INHERIT);"
        )
        .unwrap();
        writeln!(
            output,
            "        assert_eq!(patch.patch.{path}.state, RICH_CLICK_CONFIG_STATE_ABSENT);"
        )
        .unwrap();
    }
    output.push_str("        assert_eq!(input.abi_size, size_of::<RichClickConfigInputDescriptor>() as u32);\n        assert_eq!(patch.abi_size, size_of::<RichClickConfigPatchDescriptor>() as u32);\n    }\n}\n");
}

fn pascal_case(value: &str) -> String {
    value
        .split(['_', '-'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            let mut output = String::new();
            if let Some(first) = chars.next() {
                output.extend(first.to_uppercase());
            }
            output.extend(chars);
            output
        })
        .collect()
}

fn screaming_snake(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect()
}

fn rust_name(value: &str) -> &str {
    match value {
        "box" => "box_kind",
        "default" => "default_value",
        _ => value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canonical_schema() -> Vec<u8> {
        let codegen_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        fs::read(codegen_dir.join("../../schema/rich_click_config.json")).expect("read schema")
    }

    #[test]
    fn canonical_schema_generates_three_type_specific_trees() {
        let output = generate(&canonical_schema()).expect("generate canonical descriptor");
        assert!(output.contains("struct RichClickConfigInputDescriptor"));
        assert!(output.contains("struct RichClickConfigPatchDescriptor"));
        assert!(output.contains("struct RichClickResolvedConfigDescriptor"));
        assert!(output.contains("RichClickConfigBoolInputCellDescriptor"));
        assert!(output.contains("RichClickConfigStylePatchCellDescriptor"));
        assert!(output.contains("RichClickConfigOptionalBoxKindResolvedDescriptor"));
        assert!(!output.contains("RichClickConfigCellDescriptor"));
        let descriptor_count = output.matches("#[repr(C)]").count();
        assert!(output.contains(&format!(
            "GENERATED_CONFIG_DESCRIPTOR_LAYOUT_COUNT: u32 = {descriptor_count}"
        )));
    }

    #[test]
    fn rejects_pending_duplicate_noncontiguous_and_unknown_type() {
        let schema = serde_json::from_slice::<Value>(&canonical_schema()).expect("parse schema");
        let mut pending = schema.clone();
        pending["classifications"]["pending"]["count"] = Value::from(1);
        assert!(generate(&serde_json::to_vec(&pending).unwrap()).is_err());
        let mut duplicate = schema.clone();
        duplicate["fields"][1]["id"] = duplicate["fields"][0]["id"].clone();
        assert!(generate(&serde_json::to_vec(&duplicate).unwrap()).is_err());
        let mut noncontiguous = schema.clone();
        noncontiguous["fields"][1]["id"] = Value::from(500);
        assert!(generate(&serde_json::to_vec(&noncontiguous).unwrap()).is_err());
        let mut unknown = schema;
        unknown["fields"][0]["type"] = Value::from("opaque-platform-value");
        assert!(generate(&serde_json::to_vec(&unknown).unwrap()).is_err());
    }

    #[test]
    fn rejects_incomplete_rich_metadata_and_identifier_collisions() {
        let schema = serde_json::from_slice::<Value>(&canonical_schema()).expect("parse schema");

        let mut missing_default = schema.clone();
        missing_default["fields"][0]
            .as_object_mut()
            .unwrap()
            .remove("default");
        assert!(generate(&serde_json::to_vec(&missing_default).unwrap()).is_err());

        let mut malformed_default = schema.clone();
        malformed_default["fields"][4]["default"] = Value::from("false");
        assert!(generate(&serde_json::to_vec(&malformed_default).unwrap()).is_err());

        let mut wrong_limit = schema.clone();
        wrong_limit["fields"][1]["limit"]["maximum"] = Value::from(65_534);
        assert!(generate(&serde_json::to_vec(&wrong_limit).unwrap()).is_err());

        let mut missing_validator = schema.clone();
        missing_validator["fields"][0]["validators"] = Value::Array(Vec::new());
        assert!(generate(&serde_json::to_vec(&missing_validator).unwrap()).is_err());

        let mut wrong_owner = schema.clone();
        wrong_owner["fields"][0]["preset_owner"] = Value::from("color");
        assert!(generate(&serde_json::to_vec(&wrong_owner).unwrap()).is_err());

        let mut missing_theme = schema.clone();
        missing_theme["themes"].as_array_mut().unwrap().pop();
        assert!(generate(&serde_json::to_vec(&missing_theme).unwrap()).is_err());

        let mut incomplete_preset = schema.clone();
        incomplete_preset["presets"]["color"]["default"]["values"]
            .as_object_mut()
            .unwrap()
            .remove("usage.style");
        assert!(generate(&serde_json::to_vec(&incomplete_preset).unwrap()).is_err());

        let mut illegal_identifier = schema.clone();
        illegal_identifier["fields"][0]["key"] = Value::from("bad-name.field");
        assert!(generate(&serde_json::to_vec(&illegal_identifier).unwrap()).is_err());

        let mut member_collision = schema.clone();
        let field = member_collision["fields"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|field| field["key"] == "options.panel.help_style")
            .unwrap();
        field["key"] = Value::from("options.panel.box_kind");
        assert!(
            generate(&serde_json::to_vec(&member_collision).unwrap())
                .unwrap_err()
                .contains("normalized member collision")
        );

        let mut type_collision = schema;
        type_collision["fields"][0]["key"] = Value::from("help__text.synthetic");
        assert!(
            generate(&serde_json::to_vec(&type_collision).unwrap())
                .unwrap_err()
                .contains("generated descriptor type collision")
        );
    }

    #[test]
    fn rejects_enum_names_that_collide_as_c_constants() {
        let mut enums = BTreeMap::new();
        enums.insert(
            "sample".to_owned(),
            vec![(0, "same-name".to_owned()), (1, "same_name".to_owned())],
        );
        assert!(validate_enum_constant_names(&enums).is_err());
    }
}
