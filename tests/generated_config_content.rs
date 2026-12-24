use rich_click_rs::generated_config::{
    resolve, ColorTheme, ConfigErrorCode, FormatTheme, Ledger, Padding, Patch,
    RichClickConfigBuilder, RichClickConfigInput, RichClickConfigPatch, StyleSpec, TemplateSpec,
    ThemePreset,
};

#[test]
fn canonical_content_defaults_are_explicit() {
    let resolved = resolve(&RichClickConfigInput::default()).unwrap();

    assert_eq!(resolved.usage().style().as_str(), "yellow");
    assert_eq!(resolved.usage().command_style().as_str(), "bold");
    assert_eq!(resolved.usage().padding().values(), [1, 1, 1, 1]);
    assert_eq!(resolved.text().header().content(), None);
    assert_eq!(resolved.text().header().padding().values(), [1, 1, 0, 1]);
    assert_eq!(resolved.help_text().style().as_str(), "dim");
    assert_eq!(
        resolved.errors().panel().box_kind(),
        Some(rich_click_rs::generated_config::BoxKind::Rounded)
    );
    assert_eq!(
        resolved.errors().parameter_source_template().as_str(),
        " (from {})"
    );
    assert_eq!(
        resolved.strings().aliases_template().as_str(),
        "Aliases: {}"
    );
    let encoded = serde_json::to_value(&resolved).unwrap();
    assert_eq!(encoded["errors"]["panel"]["box"], "rounded");
    assert!(encoded["errors"]["panel"].get("box_kind").is_none());
}

#[test]
fn color_and_format_presets_recompute_owned_content_fields() {
    let cases = [
        (
            ColorTheme::Default,
            FormatTheme::Box,
            "yellow",
            "red",
            [1, 1, 1, 1],
            "[default: {}]",
        ),
        (
            ColorTheme::Solarized,
            FormatTheme::Nu,
            "#b58900",
            "#dc322f",
            [0, 1, 1, 1],
            "(Default: {})",
        ),
        (
            ColorTheme::Nord,
            FormatTheme::Slim,
            "#ebcb8b",
            "#bf616a",
            [0, 0, 1, 0],
            "[default={}]",
        ),
        (
            ColorTheme::Magenta2,
            FormatTheme::Modern,
            "magenta",
            "red",
            [1, 2, 1, 2],
            "[default={}]",
        ),
    ];
    for (color, format, usage, error, padding, default_template) in cases {
        let resolved = resolve(&RichClickConfigInput {
            theme: ThemePreset { color, format },
            ..RichClickConfigInput::default()
        })
        .unwrap();
        assert_eq!(resolved.usage().style().as_str(), usage);
        assert_eq!(resolved.errors().panel().border_style().as_str(), error);
        assert_eq!(resolved.usage().padding().values(), padding);
        assert_eq!(
            resolved.strings().default_template().as_str(),
            default_template
        );
    }
}

#[test]
fn explicit_empty_false_null_and_reset_remain_distinct() {
    let mut builder = RichClickConfigBuilder::default();
    builder
        .apply_patch(RichClickConfigPatch {
            text: rich_click_rs::generated_config::TextPatch {
                header: rich_click_rs::generated_config::HeaderTextPatch {
                    content: Patch::Value(String::new()),
                    ..Default::default()
                },
                emojis: Patch::Value(false),
                paragraph_linebreaks: Patch::Null,
                ..Default::default()
            },
            errors: rich_click_rs::generated_config::ErrorsPatch {
                suggestion: Patch::Null,
                ..Default::default()
            },
            ..Default::default()
        })
        .unwrap();
    assert_eq!(builder.resolved().text().header().content(), Some(""));
    assert_eq!(builder.resolved().text().emojis(), Some(false));
    assert_eq!(builder.resolved().text().paragraph_linebreaks(), None);

    builder
        .apply_patch(RichClickConfigPatch {
            text: rich_click_rs::generated_config::TextPatch {
                header: rich_click_rs::generated_config::HeaderTextPatch {
                    content: Patch::Inherit,
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        })
        .unwrap();
    assert_eq!(builder.resolved().text().header().content(), None);
}

#[test]
fn content_validation_is_bounded_and_reports_the_canonical_path() {
    let mut input = RichClickConfigInput::default();
    input.ledger.errors.aborted_text = Ledger::Value("x".repeat(65_536));
    let error = resolve(&input).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::LimitExceeded);
    assert_eq!(error.path, "errors.aborted_text");

    input.ledger.errors.aborted_text = Ledger::Inherit;
    input.ledger.usage.padding = Ledger::Null;
    let error = resolve(&input).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::NullNotAllowed);
    assert_eq!(error.path, "usage.padding");
}

#[test]
fn style_template_and_padding_conveniences_are_strict() {
    assert_eq!(StyleSpec::parse("bold cyan").unwrap().as_str(), "bold cyan");
    assert_eq!(
        TemplateSpec::parse("before {} after").unwrap().as_str(),
        "before {} after"
    );
    assert_eq!(Padding::uniform(2).unwrap().values(), [2, 2, 2, 2]);
    assert_eq!(
        TemplateSpec::parse("missing").unwrap_err().code,
        ConfigErrorCode::InvalidTemplate
    );
    assert_eq!(
        TemplateSpec::parse("{} {}").unwrap_err().code,
        ConfigErrorCode::InvalidTemplate
    );
    assert_eq!(
        StyleSpec::parse("x".repeat(4_097)).unwrap_err().code,
        ConfigErrorCode::LimitExceeded
    );
}
