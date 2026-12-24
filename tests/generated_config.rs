use std::sync::{Mutex, OnceLock};

use rich_click_rs::generated_config::{
    implemented_field_paths, resolve, Align, BoxKind, ColorSystemMode, ColorTheme, CommandColumn,
    CommandHelpSection, CommandWidthRatio, ConfigErrorCode, FormatTheme, Ledger, OptionColumn,
    OptionHelpSection, Padding, Patch, RichClickConfigBuilder, RichClickConfigInput,
    RichClickConfigPatch, StyleSpec, TemplateSpec, TextMarkup, ThemePreset, CONFIG_SCHEMA_BYTES,
    CONFIG_SCHEMA_SHA256, CURRENT_SURFACE_LEAF_COUNT, IMPLEMENTED_FIELD_COUNT,
    PENDING_PROJECTED_FIELD_COUNT, V1_EXCLUDED_FIELD_COUNT, V1_EXCLUDED_FIELD_PATHS,
};
use sha2::{Digest, Sha256};

#[test]
fn checked_in_schema_identity_and_inventory_are_exact() {
    let actual = format!("{:x}", Sha256::digest(CONFIG_SCHEMA_BYTES));
    assert_eq!(actual, CONFIG_SCHEMA_SHA256);
    let paths = implemented_field_paths();
    assert_eq!(paths.len(), IMPLEMENTED_FIELD_COUNT);
    assert_eq!(IMPLEMENTED_FIELD_COUNT, 152);
    assert_eq!(PENDING_PROJECTED_FIELD_COUNT, 0);
    assert_eq!(V1_EXCLUDED_FIELD_COUNT, 5);
    assert_eq!(
        IMPLEMENTED_FIELD_COUNT + PENDING_PROJECTED_FIELD_COUNT,
        CURRENT_SURFACE_LEAF_COUNT
    );

    let schema: serde_json::Value = serde_json::from_slice(CONFIG_SCHEMA_BYTES).unwrap();
    assert_eq!(
        schema["classifications"]["implemented"]["count"],
        IMPLEMENTED_FIELD_COUNT
    );
    let schema_fields = schema["fields"].as_array().unwrap();
    assert_eq!(schema_fields.len(), 152);
    let schema_paths: Vec<_> = schema_fields
        .iter()
        .map(|field| field["key"].as_str().unwrap())
        .collect();
    assert_eq!(schema_paths, paths);
    assert_eq!(
        schema["classifications"]["excluded"]["paths"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    assert_eq!(
        schema["classifications"]["excluded"]["paths"],
        serde_json::json!(V1_EXCLUDED_FIELD_PATHS)
    );
    for field in schema_fields {
        assert!(field.get("default").is_some());
        assert!(field["documentation"]
            .as_str()
            .is_some_and(|text| !text.is_empty()));
        assert!(field["provenance"]["current_source_field"]
            .as_str()
            .is_some_and(|text| !text.is_empty()));
        assert!(field["validators"].is_array());
        assert!(matches!(
            field["preset_owner"].as_str(),
            Some("baseline" | "color" | "format")
        ));
    }
    for values in schema["enums"].as_object().unwrap().values() {
        for (id, value) in values.as_array().unwrap().iter().enumerate() {
            assert_eq!(value["id"], id);
            assert!(value["name"].as_str().is_some_and(|name| !name.is_empty()));
        }
    }
    for family in ["color", "format"] {
        let owned = schema["preset_ownership"][family].as_array().unwrap();
        for preset in schema["presets"][family].as_object().unwrap().values() {
            assert_eq!(preset["owned_fields"].as_array().unwrap(), owned);
            assert_eq!(preset["values"].as_object().unwrap().len(), owned.len());
        }
    }
}

#[test]
fn stable_enum_discriminants_match_the_schema() {
    assert_eq!(ColorTheme::Default as u32, 0);
    assert_eq!(ColorTheme::Magenta2 as u32, 3);
    assert_eq!(FormatTheme::Box as u32, 0);
    assert_eq!(FormatTheme::Modern as u32, 3);
    assert_eq!(ColorSystemMode::Auto as u32, 0);
    assert_eq!(ColorSystemMode::None as u32, 4);
    assert_eq!(TextMarkup::Ansi as u32, 0);
    assert_eq!(TextMarkup::None as u32, 3);
    assert_eq!(BoxKind::Ascii as u32, 0);
    assert_eq!(BoxKind::Markdown as u32, 18);
    assert_eq!(Align::Left as u32, 0);
    assert_eq!(Align::Right as u32, 2);
    assert_eq!(OptionColumn::Required as u32, 0);
    assert_eq!(OptionColumn::Help as u32, 8);
    assert_eq!(OptionHelpSection::Help as u32, 0);
    assert_eq!(OptionHelpSection::Prompt as u32, 7);
    assert_eq!(CommandColumn::Name as u32, 0);
    assert_eq!(CommandColumn::Help as u32, 3);
    assert_eq!(CommandHelpSection::Help as u32, 0);
    assert_eq!(CommandHelpSection::Deprecated as u32, 1);

    let schema: serde_json::Value = serde_json::from_slice(CONFIG_SCHEMA_BYTES).unwrap();
    macro_rules! assert_enum {
        ($schema_name:literal, [$($variant:expr),+ $(,)?]) => {{
            let actual = [$($variant),+]
                .into_iter()
                .map(|variant| {
                    serde_json::json!({
                        "id": variant as u32,
                        "name": serde_json::to_value(variant).unwrap(),
                    })
                })
                .collect::<Vec<_>>();
            assert_eq!(schema["enums"][$schema_name], serde_json::json!(actual));
        }};
    }
    assert_enum!(
        "color_theme",
        [
            ColorTheme::Default,
            ColorTheme::Solarized,
            ColorTheme::Nord,
            ColorTheme::Magenta2
        ]
    );
    assert_enum!(
        "format_theme",
        [
            FormatTheme::Box,
            FormatTheme::Nu,
            FormatTheme::Slim,
            FormatTheme::Modern
        ]
    );
    assert_enum!(
        "color_system_mode",
        [
            ColorSystemMode::Auto,
            ColorSystemMode::Standard,
            ColorSystemMode::EightBit,
            ColorSystemMode::TrueColor,
            ColorSystemMode::None
        ]
    );
    assert_enum!(
        "text_markup",
        [
            TextMarkup::Ansi,
            TextMarkup::Rich,
            TextMarkup::Markdown,
            TextMarkup::None
        ]
    );
    assert_enum!(
        "box_kind",
        [
            BoxKind::Ascii,
            BoxKind::Ascii2,
            BoxKind::AsciiDoubleHead,
            BoxKind::Square,
            BoxKind::SquareDoubleHead,
            BoxKind::Minimal,
            BoxKind::MinimalHeavyHead,
            BoxKind::MinimalDoubleHead,
            BoxKind::Simple,
            BoxKind::SimpleHead,
            BoxKind::SimpleHeavy,
            BoxKind::Horizontals,
            BoxKind::Rounded,
            BoxKind::Heavy,
            BoxKind::HeavyEdge,
            BoxKind::HeavyHead,
            BoxKind::Double,
            BoxKind::DoubleEdge,
            BoxKind::Markdown
        ]
    );
    assert_enum!("align", [Align::Left, Align::Center, Align::Right]);
    assert_enum!(
        "option_column",
        [
            OptionColumn::Required,
            OptionColumn::OptLong,
            OptionColumn::OptShort,
            OptionColumn::OptAll,
            OptionColumn::OptLongMetavar,
            OptionColumn::OptAllMetavar,
            OptionColumn::Metavar,
            OptionColumn::MetavarShort,
            OptionColumn::Help
        ]
    );
    assert_enum!(
        "option_help_section",
        [
            OptionHelpSection::Help,
            OptionHelpSection::Deprecated,
            OptionHelpSection::Envvar,
            OptionHelpSection::Default,
            OptionHelpSection::Required,
            OptionHelpSection::Metavar,
            OptionHelpSection::Range,
            OptionHelpSection::Prompt
        ]
    );
    assert_enum!(
        "command_column",
        [
            CommandColumn::Name,
            CommandColumn::Aliases,
            CommandColumn::NameWithAliases,
            CommandColumn::Help
        ]
    );
    assert_enum!(
        "command_help_section",
        [CommandHelpSection::Help, CommandHelpSection::Deprecated]
    );
}

#[test]
fn canonical_value_types_enforce_their_finite_grammar() {
    assert_eq!(Padding::axes(1, 2, 3, 4).unwrap().values(), [1, 2, 3, 4]);
    assert_eq!(
        Padding::uniform(65_536).unwrap_err().code,
        ConfigErrorCode::OutOfRange
    );
    assert_eq!(StyleSpec::parse("").unwrap().as_str(), "");
    assert_eq!(
        StyleSpec::parse("definitely-not-a-style-token")
            .unwrap_err()
            .code,
        ConfigErrorCode::InvalidStyle
    );
    assert_eq!(
        StyleSpec::parse("x".repeat(4_097)).unwrap_err().code,
        ConfigErrorCode::LimitExceeded
    );
    assert_eq!(TemplateSpec::parse("[{}]").unwrap().as_str(), "[{}]");
    assert_eq!(
        TemplateSpec::parse("{} {}").unwrap_err().code,
        ConfigErrorCode::InvalidTemplate
    );
    assert_eq!(
        CommandWidthRatio::new(None, None).unwrap_err().code,
        ConfigErrorCode::Conflict
    );
    assert_eq!(
        CommandWidthRatio::new(Some(2), Some(3))
            .unwrap()
            .components(),
        (Some(2), Some(3))
    );
}

#[test]
fn canonical_default_is_explicit_and_finite() {
    let config = RichClickConfigBuilder::default().build();
    assert_eq!(config.theme(), ThemePreset::default());
    assert_eq!(config.console().width(), None);
    assert_eq!(config.console().max_width(), None);
    assert_eq!(config.console().terminal_output(), None);
    assert_eq!(config.console().color_system(), ColorSystemMode::Auto);
    assert!(!config.layout().commands_before_options());
    assert!(!config.layout().default_panels_first());
    assert!(!config.layout().inline_panel_help());
    assert_eq!(config.layout().inline_panel_help_delimiter(), " - ");
    assert_eq!(config.layout().panel_title_padding(), 0);
    assert_eq!(config.text().markup(), TextMarkup::Ansi);
}

#[test]
fn resolved_serialization_and_fingerprint_are_canonical_and_stable() {
    let config = RichClickConfigBuilder::default().build();
    let bytes = config.canonical_bytes();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["theme"]["color"], "default");
    assert_eq!(value["theme"]["format"], "box");
    assert_eq!(value["options"]["panel"]["box"], "rounded");
    assert_eq!(
        value["arguments"]["table"]["padding"],
        serde_json::json!([0, 2, 0, 2])
    );
    assert_eq!(config.fingerprint(), config.fingerprint());
    assert_eq!(bytes, config.canonical_bytes());
}

#[test]
fn all_sixteen_theme_pairs_resolve() {
    let colors = [
        ColorTheme::Default,
        ColorTheme::Solarized,
        ColorTheme::Nord,
        ColorTheme::Magenta2,
    ];
    let formats = [
        FormatTheme::Box,
        FormatTheme::Nu,
        FormatTheme::Slim,
        FormatTheme::Modern,
    ];
    let mut seen = Vec::new();
    for color in colors {
        for format in formats {
            let preset = ThemePreset { color, format };
            let config = resolve(&RichClickConfigInput {
                theme: preset,
                ..RichClickConfigInput::default()
            })
            .unwrap();
            assert_eq!(config.theme(), preset);
            assert_eq!(
                config.layout().inline_panel_help(),
                format == FormatTheme::Modern
            );
            seen.push((config.theme().color as u32, config.theme().format as u32));
        }
    }
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 16);
}

#[test]
fn schema_preset_values_match_every_resolved_owner_field() {
    fn at_path<'a>(mut value: &'a serde_json::Value, path: &str) -> &'a serde_json::Value {
        for component in path.split('.') {
            value = &value[component];
        }
        value
    }

    let schema: serde_json::Value = serde_json::from_slice(CONFIG_SCHEMA_BYTES).unwrap();
    let canonical_default =
        serde_json::to_value(resolve(&RichClickConfigInput::default()).unwrap()).unwrap();
    for field in schema["fields"].as_array().unwrap() {
        let path = field["key"].as_str().unwrap();
        assert_eq!(
            at_path(&canonical_default, path),
            &field["default"],
            "canonical default field {path}"
        );
    }
    let colors = [
        ("default", ColorTheme::Default),
        ("solarized", ColorTheme::Solarized),
        ("nord", ColorTheme::Nord),
        ("magenta2", ColorTheme::Magenta2),
    ];
    for (name, color) in colors {
        let resolved = resolve(&RichClickConfigInput {
            theme: ThemePreset {
                color,
                format: FormatTheme::Box,
            },
            ..Default::default()
        })
        .unwrap();
        let actual = serde_json::to_value(resolved).unwrap();
        for (path, expected) in schema["presets"]["color"][name]["values"]
            .as_object()
            .unwrap()
        {
            assert_eq!(
                at_path(&actual, path),
                expected,
                "color preset field {path}"
            );
        }
    }

    let formats = [
        ("box", FormatTheme::Box),
        ("nu", FormatTheme::Nu),
        ("slim", FormatTheme::Slim),
        ("modern", FormatTheme::Modern),
    ];
    for (name, format) in formats {
        let resolved = resolve(&RichClickConfigInput {
            theme: ThemePreset {
                color: ColorTheme::Default,
                format,
            },
            ..Default::default()
        })
        .unwrap();
        let actual = serde_json::to_value(resolved).unwrap();
        for (path, expected) in schema["presets"]["format"][name]["values"]
            .as_object()
            .unwrap()
        {
            assert_eq!(
                at_path(&actual, path),
                expected,
                "format preset field {path}"
            );
        }
    }
}

#[test]
fn presence_states_preserve_false_zero_empty_null_and_reset() {
    let mut builder = RichClickConfigBuilder::default();
    let mut patch = RichClickConfigPatch::default();
    patch.console.terminal_output = Patch::Value(false);
    patch.console.width = Patch::Null;
    patch.layout.inline_panel_help = Patch::Value(false);
    patch.layout.inline_panel_help_delimiter = Patch::Value(String::new());
    patch.layout.panel_title_padding = Patch::Value(0);
    builder.apply_patch(patch).unwrap();

    let resolved = builder.resolved();
    assert_eq!(resolved.console().terminal_output(), Some(false));
    assert_eq!(resolved.console().width(), None);
    assert!(!resolved.layout().inline_panel_help());
    assert_eq!(resolved.layout().inline_panel_help_delimiter(), "");
    assert_eq!(resolved.layout().panel_title_padding(), 0);
    assert_eq!(builder.input().ledger.console.width, Ledger::Null);

    builder
        .apply_patch(RichClickConfigPatch {
            console: rich_click_rs::generated_config::ConsolePatch {
                terminal_output: Patch::Inherit,
                ..Default::default()
            },
            layout: rich_click_rs::generated_config::LayoutPatch {
                inline_panel_help_delimiter: Patch::Inherit,
                ..Default::default()
            },
            ..Default::default()
        })
        .unwrap();
    assert_eq!(builder.resolved().console().terminal_output(), None);
    assert_eq!(
        builder.resolved().layout().inline_panel_help_delimiter(),
        " - "
    );
}

#[test]
fn failed_patch_is_atomic_even_after_valid_earlier_fields() {
    let mut builder = RichClickConfigBuilder::default();
    let before = builder.clone();
    let mut patch = RichClickConfigPatch::default();
    patch.console.width = Patch::Value(80);
    patch.console.max_width = Patch::Value(79);
    patch.layout.commands_before_options = Patch::Value(true);
    let error = builder.apply_patch(patch).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::Conflict);
    assert_eq!(error.path, "console.width");
    assert_eq!(builder, before);

    let mut final_field_failure = RichClickConfigPatch::default();
    final_field_failure.console.width = Patch::Value(80);
    final_field_failure.layout.inline_panel_help_delimiter = Patch::Value("x".repeat(65_536));
    let error = builder.apply_patch(final_field_failure).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::LimitExceeded);
    assert_eq!(builder, before);
}

#[test]
fn aggregate_resolved_config_limit_is_enforced_atomically() {
    let mut builder = RichClickConfigBuilder::default();
    let before = builder.clone();
    let large = "x".repeat(65_535);
    let mut patch = RichClickConfigPatch::default();
    patch.text.header.content = Patch::Value(large.clone());
    patch.text.footer.content = Patch::Value(large.clone());
    patch.text.paragraph_linebreaks = Patch::Value(large.clone());
    patch.errors.suggestion = Patch::Value(large.clone());
    patch.errors.epilogue = Patch::Value(large.clone());
    patch.errors.aborted_text = Patch::Value(large.clone());
    patch.strings.deprecated = Patch::Value(large.clone());
    patch.strings.required_marker = Patch::Value(large.clone());
    patch.strings.required_text = Patch::Value(large.clone());
    patch.strings.arguments_panel_title = Patch::Value(large.clone());
    patch.strings.options_panel_title = Patch::Value(large.clone());
    patch.strings.commands_panel_title = Patch::Value(large.clone());
    patch.strings.errors_panel_title = Patch::Value(large.clone());
    patch.strings.list_delimiter = Patch::Value(large.clone());
    patch.strings.option_delimiter = Patch::Value(large.clone());
    patch.options.prompt.normal = Patch::Value(large);

    let error = builder.apply_patch(patch).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::LimitExceeded);
    assert_eq!(error.path, "$");
    assert_eq!(builder, before);
}

#[test]
fn preset_changes_preserve_ledger_and_failed_null_preset_is_atomic() {
    let mut builder = RichClickConfigBuilder::default();
    let mut patch = RichClickConfigPatch::default();
    patch.layout.inline_panel_help = Patch::Value(false);
    builder.apply_patch(patch).unwrap();
    builder
        .set_preset(ThemePreset {
            color: ColorTheme::Nord,
            format: FormatTheme::Modern,
        })
        .unwrap();
    assert!(!builder.resolved().layout().inline_panel_help());
    assert_eq!(
        builder.input().ledger.layout.inline_panel_help,
        Ledger::Value(false)
    );

    let before = builder.clone();
    let error = builder
        .apply_patch(RichClickConfigPatch {
            theme: Patch::Null,
            ..Default::default()
        })
        .unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::NullNotAllowed);
    assert_eq!(builder, before);
}

#[test]
fn defaults_ignore_ambient_environment() {
    static ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    let _guard = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();
    let keys = ["RICH_CLICK_THEME", "TERMINAL_WIDTH", "FORCE_COLOR"];
    let previous: Vec<_> = keys.iter().map(std::env::var_os).collect();
    for (key, value) in keys.iter().zip(["nord-modern", "7", "1"]) {
        std::env::set_var(key, value);
    }
    let perturbed = RichClickConfigBuilder::default().build();
    for (key, value) in keys.iter().zip(previous) {
        if let Some(value) = value {
            std::env::set_var(key, value);
        } else {
            std::env::remove_var(key);
        }
    }
    assert_eq!(perturbed, RichClickConfigBuilder::default().build());
}

#[test]
fn resolution_is_thread_safe_and_has_no_shared_mutable_state() {
    let workers: Vec<_> = (0..32)
        .map(|index| {
            std::thread::spawn(move || {
                let mut builder = RichClickConfigBuilder::default();
                let mut patch = RichClickConfigPatch::default();
                patch.console.width = Patch::Value(80 + index);
                patch.layout.commands_before_options = Patch::Value(index % 2 == 0);
                builder.apply_patch(patch).unwrap();
                builder.build()
            })
        })
        .collect();
    for (index, worker) in workers.into_iter().enumerate() {
        let config = worker.join().unwrap();
        assert_eq!(config.console().width(), Some(80 + index as u32));
        assert_eq!(config.layout().commands_before_options(), index % 2 == 0);
    }
}

#[test]
fn dimensions_and_non_nullable_nulls_are_rejected() {
    let mut input = RichClickConfigInput::default();
    input.ledger.console.width = Ledger::Value(0);
    assert_eq!(
        resolve(&input).unwrap_err().code,
        ConfigErrorCode::OutOfRange
    );

    input.ledger.console.width = Ledger::Value(65_536);
    assert_eq!(
        resolve(&input).unwrap_err().code,
        ConfigErrorCode::OutOfRange
    );

    input.ledger.console.width = Ledger::Inherit;
    input.ledger.layout.commands_before_options = Ledger::Null;
    let error = resolve(&input).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::NullNotAllowed);
    assert_eq!(error.path, "layout.commands_before_options");
}

#[test]
fn validation_errors_follow_canonical_field_id_order() {
    let mut input = RichClickConfigInput::default();
    input.ledger.console.max_width = Ledger::Value(0);
    input.ledger.layout.commands_before_options = Ledger::Null;
    let error = resolve(&input).unwrap_err();
    assert_eq!(error.path, "console.max_width");

    input.ledger.console.max_width = Ledger::Value(79);
    input.ledger.console.width = Ledger::Value(80);
    let error = resolve(&input).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::Conflict);
    assert_eq!(error.path, "console.width");

    let mut builder = RichClickConfigBuilder::default();
    let mut patch = RichClickConfigPatch {
        theme: Patch::Null,
        ..Default::default()
    };
    patch.console.width = Patch::Value(0);
    let error = builder.apply_patch(patch).unwrap_err();
    assert_eq!(error.path, "console.width");

    let mut input = RichClickConfigInput::default();
    input.ledger.usage.style = Ledger::Null;
    input.ledger.groups.options = Ledger::Null;
    input.ledger.options.styles.long_name = Ledger::Null;
    let error = resolve(&input).unwrap_err();
    assert_eq!(error.path, "usage.style");

    input.ledger.usage.style = Ledger::Inherit;
    let error = resolve(&input).unwrap_err();
    assert_eq!(error.path, "groups.options");
}
