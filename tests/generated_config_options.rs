use rich_click_rs::generated_config::{
    resolve, Align, BoxKind, ColorTheme, ConfigErrorCode, FormatTheme, Ledger, OptionColumn,
    OptionHelpSection, OptionsPanelPatch, OptionsPatch, OptionsPromptPatch, OptionsStylesPatch,
    OptionsTablePatch, Padding, Patch, RichClickConfigBuilder, RichClickConfigInput,
    RichClickConfigPatch, StyleSpec, ThemePreset,
};

#[test]
fn options_inventory_and_default_are_exact() {
    let config = RichClickConfigBuilder::default().build();
    let options = config.options();
    assert_eq!(options.styles().long_name().as_str(), "bold cyan");
    assert_eq!(options.styles().negative_long_name(), &None);
    assert_eq!(options.styles().short_name().as_str(), "bold green");
    assert_eq!(options.styles().argument_name().as_str(), "bold cyan");
    assert_eq!(options.styles().metavar().as_str(), "bold yellow");
    assert_eq!(options.styles().appended_metavar().as_str(), "dim yellow");
    assert_eq!(options.styles().appended_range(), &None);
    assert_eq!(options.panel().box_kind(), BoxKind::Rounded);
    assert_eq!(options.panel().padding().values(), [0, 1, 0, 1]);
    assert_eq!(options.panel().align(), Align::Left);
    assert!(options.panel().expand());
    assert!(!options.table().show_lines());
    assert_eq!(options.table().leading(), 0);
    assert!(!options.table().pad_edge());
    assert_eq!(options.table().padding().values(), [0, 1, 0, 1]);
    assert!(!options.table().collapse_padding());
    assert!(options.table().expand());
    assert_eq!(options.table().box_kind(), None);
    assert!(options.table().row_styles().is_empty());
    assert_eq!(
        options.table().columns(),
        &[
            OptionColumn::Required,
            OptionColumn::OptLong,
            OptionColumn::OptShort,
            OptionColumn::Metavar,
            OptionColumn::Help,
        ]
    );
    assert_eq!(
        options.table().help_sections(),
        &[
            OptionHelpSection::Help,
            OptionHelpSection::Deprecated,
            OptionHelpSection::Envvar,
            OptionHelpSection::Default,
            OptionHelpSection::Required,
        ]
    );
    assert!(!options.prompt().show());
    assert_eq!(options.prompt().normal(), "[prompt]");
    assert_eq!(options.prompt().confirm(), "[prompt (confirm)]");
    assert_eq!(options.prompt().hidden(), "[prompt (hidden)]");
    assert_eq!(
        options.prompt().confirm_hidden(),
        "[prompt (confirm, hidden)]"
    );
    assert_eq!(options.show_metavars_column(), None);
    assert_eq!(options.append_metavars_to_help(), None);
}

#[test]
fn all_color_and_format_presets_are_independent() {
    let cases = [
        (ColorTheme::Default, "bold cyan", "dim", ""),
        (
            ColorTheme::Solarized,
            "#2aa198",
            "dim #268bd2",
            "#268bd2 not dim",
        ),
        (
            ColorTheme::Nord,
            "#5e81ac",
            "dim #5e81ac",
            "#5e81ac not dim",
        ),
        (ColorTheme::Magenta2, "bold magenta", "dim magenta", ""),
    ];
    for (color, long_name, border, title) in cases {
        let resolved = resolve(&RichClickConfigInput {
            theme: ThemePreset {
                color,
                format: FormatTheme::Box,
            },
            ..Default::default()
        })
        .unwrap();
        assert_eq!(resolved.options().styles().long_name().as_str(), long_name);
        assert_eq!(resolved.options().panel().border_style().as_str(), border);
        assert_eq!(resolved.options().panel().title_style().as_str(), title);
        assert_eq!(resolved.options().table().border_style().as_str(), border);
    }

    let cases = [
        (FormatTheme::Box, BoxKind::Rounded, [0, 1, 0, 1], true, 5),
        (
            FormatTheme::Nu,
            BoxKind::Horizontals,
            [0, 0, 0, 0],
            false,
            4,
        ),
        (FormatTheme::Slim, BoxKind::Minimal, [0, 1, 0, 1], false, 3),
        (
            FormatTheme::Modern,
            BoxKind::Horizontals,
            [0, 2, 0, 1],
            false,
            4,
        ),
    ];
    for (format, panel_box, table_padding, table_expand, column_count) in cases {
        let resolved = resolve(&RichClickConfigInput {
            theme: ThemePreset {
                color: ColorTheme::Nord,
                format,
            },
            ..Default::default()
        })
        .unwrap();
        assert_eq!(resolved.options().panel().box_kind(), panel_box);
        assert_eq!(resolved.options().table().padding().values(), table_padding);
        assert_eq!(resolved.options().table().expand(), table_expand);
        assert_eq!(resolved.options().table().columns().len(), column_count);
        assert_eq!(resolved.options().styles().long_name().as_str(), "#5e81ac");
    }
}

#[test]
fn option_presence_preserves_false_zero_empty_and_null() {
    let mut input = RichClickConfigInput::default();
    input.ledger.options.panel.expand = Ledger::Value(false);
    input.ledger.options.table.leading = Ledger::Value(0);
    input.ledger.options.table.help_sections = Ledger::Value(Vec::new());
    input.ledger.options.prompt.normal = Ledger::Value(String::new());
    input.ledger.options.show_metavars_column = Ledger::Value(false);
    input.ledger.options.append_metavars_to_help = Ledger::Null;
    input.ledger.options.styles.negative_long_name = Ledger::Value(StyleSpec::parse("").unwrap());

    let resolved = resolve(&input).unwrap();
    assert!(!resolved.options().panel().expand());
    assert_eq!(resolved.options().table().leading(), 0);
    assert!(resolved.options().table().help_sections().is_empty());
    assert_eq!(resolved.options().prompt().normal(), "");
    assert_eq!(resolved.options().show_metavars_column(), Some(false));
    assert_eq!(resolved.options().append_metavars_to_help(), None);
    assert_eq!(
        resolved
            .options()
            .styles()
            .negative_long_name()
            .as_ref()
            .unwrap()
            .as_str(),
        ""
    );
}

#[test]
fn option_patch_reset_re_resolves_against_new_preset() {
    let mut builder = RichClickConfigBuilder::default();
    builder
        .apply_patch(RichClickConfigPatch {
            options: OptionsPatch {
                styles: OptionsStylesPatch {
                    long_name: Patch::Value(StyleSpec::parse("bold red").unwrap()),
                    ..Default::default()
                },
                panel: OptionsPanelPatch {
                    expand: Patch::Value(false),
                    ..Default::default()
                },
                table: OptionsTablePatch {
                    leading: Patch::Value(3),
                    ..Default::default()
                },
                prompt: OptionsPromptPatch {
                    normal: Patch::Value("ask".to_owned()),
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        })
        .unwrap();
    builder
        .set_preset(ThemePreset {
            color: ColorTheme::Nord,
            format: FormatTheme::Modern,
        })
        .unwrap();
    assert_eq!(
        builder.resolved().options().styles().long_name().as_str(),
        "bold red"
    );
    assert!(!builder.resolved().options().panel().expand());

    builder
        .apply_patch(RichClickConfigPatch {
            options: OptionsPatch {
                styles: OptionsStylesPatch {
                    long_name: Patch::Inherit,
                    ..Default::default()
                },
                panel: OptionsPanelPatch {
                    expand: Patch::Inherit,
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        })
        .unwrap();
    assert_eq!(
        builder.resolved().options().styles().long_name().as_str(),
        "#5e81ac"
    );
    assert!(builder.resolved().options().panel().expand());
    assert_eq!(builder.resolved().options().table().leading(), 3);
    assert_eq!(builder.resolved().options().prompt().normal(), "ask");
}

#[test]
fn malformed_option_lists_and_dimensions_are_rejected() {
    let mut input = RichClickConfigInput::default();
    input.ledger.options.table.columns =
        Ledger::Value(vec![OptionColumn::Help, OptionColumn::Help]);
    let error = resolve(&input).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::Conflict);
    assert_eq!(error.path, "options.table.columns");

    input.ledger.options.table.columns = Ledger::Value(Vec::new());
    assert_eq!(resolve(&input).unwrap_err().code, ConfigErrorCode::Conflict);

    input.ledger.options.table.columns = Ledger::Inherit;
    input.ledger.options.table.help_sections =
        Ledger::Value(vec![OptionHelpSection::Help, OptionHelpSection::Help]);
    assert_eq!(resolve(&input).unwrap_err().code, ConfigErrorCode::Conflict);

    input.ledger.options.table.help_sections = Ledger::Inherit;
    input.ledger.options.table.leading = Ledger::Value(65_536);
    assert_eq!(
        resolve(&input).unwrap_err().code,
        ConfigErrorCode::OutOfRange
    );
}

#[test]
fn row_style_limit_and_required_nulls_are_rejected_atomically() {
    let style = StyleSpec::parse("").unwrap();
    let mut input = RichClickConfigInput::default();
    input.ledger.options.table.row_styles = Ledger::Value(vec![style; 257]);
    assert_eq!(
        resolve(&input).unwrap_err().code,
        ConfigErrorCode::LimitExceeded
    );

    input.ledger.options.table.row_styles = Ledger::Inherit;
    input.ledger.options.panel.box_kind = Ledger::Null;
    let error = resolve(&input).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::NullNotAllowed);
    assert_eq!(error.path, "options.panel.box");

    let mut builder = RichClickConfigBuilder::default();
    let before = builder.input().clone();
    let error = builder
        .apply_patch(RichClickConfigPatch {
            options: OptionsPatch {
                prompt: OptionsPromptPatch {
                    normal: Patch::Value("changed".to_owned()),
                    ..Default::default()
                },
                panel: OptionsPanelPatch {
                    box_kind: Patch::Null,
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        })
        .unwrap_err();
    assert_eq!(error.path, "options.panel.box");
    assert_eq!(builder.input(), &before);
}

#[test]
fn resolved_options_serialize_with_canonical_nested_keys() {
    let value = serde_json::to_value(RichClickConfigBuilder::default().build()).unwrap();
    assert_eq!(value["options"]["panel"]["box"], "rounded");
    assert_eq!(value["options"]["table"]["columns"][0], "required");
    assert_eq!(value["options"]["styles"]["long_name"], "bold cyan");
    assert_eq!(value["options"]["prompt"]["show"], false);
}

#[test]
fn four_axis_padding_override_is_retained_exactly() {
    let mut input = RichClickConfigInput::default();
    input.ledger.options.table.padding = Ledger::Value(Padding::axes(1, 2, 3, 4).unwrap());
    assert_eq!(
        resolve(&input)
            .unwrap()
            .options()
            .table()
            .padding()
            .values(),
        [1, 2, 3, 4]
    );
}
