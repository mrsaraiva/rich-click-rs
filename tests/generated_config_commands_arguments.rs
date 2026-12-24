use rich_click_rs::generated_config::{
    Align, ArgumentsPatch, BoxKind, ColorTheme, CommandColumn, CommandHelpSection,
    CommandWidthRatio, CommandsPatch, ConfigErrorCode, FormatTheme, Ledger, Padding, Patch,
    RichClickConfigBuilder, RichClickConfigInput, RichClickConfigPatch, StyleSpec, ThemePreset,
};

#[test]
fn canonical_command_and_argument_defaults_are_exact() {
    let resolved = RichClickConfigBuilder::default().build();
    let commands = resolved.commands();
    assert_eq!(commands.styles().name().as_str(), "bold cyan");
    assert_eq!(commands.styles().alias().as_str(), "bold green");
    assert_eq!(commands.styles().help().as_str(), "");
    assert_eq!(commands.panel().box_kind(), BoxKind::Rounded);
    assert_eq!(commands.panel().border_style().as_str(), "dim");
    assert_eq!(commands.panel().help_style().as_str(), "dim");
    assert_eq!(commands.panel().title_style().as_str(), "");
    assert_eq!(commands.panel().padding().values(), [0, 1, 0, 1]);
    assert_eq!(commands.panel().align(), Align::Left);
    assert!(commands.panel().expand());
    assert!(!commands.table().show_lines());
    assert_eq!(commands.table().leading(), 0);
    assert!(!commands.table().pad_edge());
    assert_eq!(commands.table().padding().values(), [0, 1, 0, 1]);
    assert!(!commands.table().collapse_padding());
    assert!(commands.table().expand());
    assert_eq!(commands.table().box_kind(), None);
    assert!(commands.table().row_styles().is_empty());
    assert_eq!(commands.table().border_style().as_str(), "dim");
    assert_eq!(commands.table().column_width_ratio(), None);
    assert_eq!(
        commands.table().columns(),
        vec![
            CommandColumn::Name,
            CommandColumn::Aliases,
            CommandColumn::Help
        ]
    );
    assert_eq!(
        commands.table().help_sections(),
        vec![CommandHelpSection::Help, CommandHelpSection::Deprecated]
    );
    assert_eq!(commands.show(), None);
    assert!(!commands.use_short_help());
    assert!(!commands.show_aliases_in_help_text());

    let arguments = resolved.arguments();
    assert_eq!(arguments.show(), None);
    assert_eq!(arguments.panel().box_kind(), BoxKind::Rounded);
    assert_eq!(arguments.panel().padding().values(), [0, 1, 0, 1]);
    assert_eq!(arguments.table().padding().values(), [0, 2, 0, 2]);
    assert!(arguments.table().collapse_padding());
    assert!(!arguments.table().expand());
}

#[test]
fn format_presets_are_explicit_and_argument_table_remains_canonical() {
    let cases = [
        (
            FormatTheme::Box,
            BoxKind::Rounded,
            [0, 1, 0, 1],
            [0, 1, 0, 1],
            true,
            3,
        ),
        (
            FormatTheme::Nu,
            BoxKind::Horizontals,
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            false,
            3,
        ),
        (
            FormatTheme::Slim,
            BoxKind::Minimal,
            [0, 0, 0, 1],
            [0, 1, 0, 1],
            false,
            2,
        ),
        (
            FormatTheme::Modern,
            BoxKind::Horizontals,
            [0, 0, 0, 0],
            [0, 2, 0, 1],
            true,
            3,
        ),
    ];
    for (format, panel_box, panel_padding, table_padding, table_expand, column_count) in cases {
        let input = RichClickConfigInput {
            theme: ThemePreset {
                color: ColorTheme::Default,
                format,
            },
            ..Default::default()
        };
        let resolved = RichClickConfigBuilder::new(input).unwrap().build();
        assert_eq!(resolved.commands().panel().box_kind(), panel_box);
        assert_eq!(
            resolved.commands().panel().padding().values(),
            panel_padding
        );
        assert_eq!(
            resolved.commands().table().padding().values(),
            table_padding
        );
        assert_eq!(resolved.commands().table().expand(), table_expand);
        assert_eq!(resolved.commands().table().columns().len(), column_count);
        assert_eq!(resolved.arguments().panel().box_kind(), panel_box);
        assert_eq!(
            resolved.arguments().panel().padding().values(),
            panel_padding
        );
        assert_eq!(
            resolved.arguments().table().padding().values(),
            [0, 2, 0, 2]
        );
        assert!(resolved.arguments().table().collapse_padding());
        assert!(!resolved.arguments().table().expand());
    }
}

#[test]
fn color_presets_are_explicit_for_commands_and_arguments() {
    let cases = [
        (ColorTheme::Default, "bold cyan", "bold green", "dim", ""),
        (
            ColorTheme::Solarized,
            "#2aa198",
            "#859900",
            "dim #268bd2",
            "#268bd2 not dim",
        ),
        (
            ColorTheme::Nord,
            "#5e81ac",
            "#a3be8c",
            "dim #5e81ac",
            "#5e81ac not dim",
        ),
        (
            ColorTheme::Magenta2,
            "bold magenta",
            "magenta",
            "dim magenta",
            "",
        ),
    ];
    for (color, name, alias, border, title) in cases {
        let input = RichClickConfigInput {
            theme: ThemePreset {
                color,
                format: FormatTheme::Box,
            },
            ..Default::default()
        };
        let resolved = RichClickConfigBuilder::new(input).unwrap().build();
        assert_eq!(resolved.commands().styles().name().as_str(), name);
        assert_eq!(resolved.commands().styles().alias().as_str(), alias);
        assert_eq!(resolved.commands().panel().border_style().as_str(), border);
        assert_eq!(resolved.commands().panel().title_style().as_str(), title);
        assert_eq!(resolved.arguments().panel().border_style().as_str(), border);
        assert_eq!(resolved.arguments().table().border_style().as_str(), border);
    }
}

#[test]
fn preset_changes_preserve_command_override_ledger() {
    let mut builder = RichClickConfigBuilder::default();
    let custom = StyleSpec::parse("bold red").unwrap();
    let mut patch = RichClickConfigPatch::default();
    patch.commands.styles.name = Patch::Value(custom.clone());
    builder.apply_patch(patch).unwrap();
    builder
        .set_preset(ThemePreset {
            color: ColorTheme::Nord,
            format: FormatTheme::Slim,
        })
        .unwrap();
    assert_eq!(builder.resolved().commands().styles().name(), &custom);
    assert_eq!(
        builder.resolved().commands().styles().alias().as_str(),
        "#a3be8c"
    );
    assert_eq!(
        builder.input().ledger.commands.styles.name,
        Ledger::Value(custom)
    );
}

#[test]
fn command_and_argument_presence_states_round_trip_and_reset() {
    let mut builder = RichClickConfigBuilder::default();
    let mut patch = RichClickConfigPatch::default();
    patch.commands.show = Patch::Value(false);
    patch.commands.panel.expand = Patch::Value(false);
    patch.commands.table.box_kind = Patch::Value(BoxKind::Markdown);
    patch.commands.table.row_styles = Patch::Value(vec![
        StyleSpec::parse("dim").unwrap(),
        StyleSpec::parse("").unwrap(),
    ]);
    patch.commands.table.columns = Patch::Value(Vec::new());
    patch.arguments.show = Patch::Null;
    patch.arguments.panel.padding = Patch::Value(Padding::ZERO);
    builder.apply_patch(patch).unwrap();

    assert_eq!(builder.resolved().commands().show(), Some(false));
    assert!(!builder.resolved().commands().panel().expand());
    assert_eq!(
        builder.resolved().commands().table().box_kind(),
        Some(BoxKind::Markdown)
    );
    assert!(builder.resolved().commands().table().columns().is_empty());
    assert_eq!(builder.resolved().arguments().show(), None);
    assert_eq!(
        builder.resolved().arguments().panel().padding(),
        Padding::ZERO
    );

    let mut reset = RichClickConfigPatch::default();
    reset.commands.show = Patch::Inherit;
    reset.commands.panel.expand = Patch::Inherit;
    reset.commands.table.box_kind = Patch::Null;
    reset.commands.table.columns = Patch::Inherit;
    reset.arguments.panel.padding = Patch::Inherit;
    builder.apply_patch(reset).unwrap();
    assert_eq!(builder.resolved().commands().show(), None);
    assert!(builder.resolved().commands().panel().expand());
    assert_eq!(builder.resolved().commands().table().box_kind(), None);
    assert_eq!(builder.resolved().commands().table().columns().len(), 3);
    assert_eq!(
        builder.resolved().arguments().panel().padding().values(),
        [0, 1, 0, 1]
    );
}

#[test]
fn command_list_and_dimension_failures_are_atomic() {
    let mut builder = RichClickConfigBuilder::default();
    let before = builder.clone();

    let mut duplicate = RichClickConfigPatch::default();
    duplicate.commands.table.columns = Patch::Value(vec![CommandColumn::Name, CommandColumn::Name]);
    let error = builder.apply_patch(duplicate).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::Conflict);
    assert_eq!(error.path, "commands.table.columns");
    assert_eq!(builder, before);

    let mut duplicate_help = RichClickConfigPatch::default();
    duplicate_help.commands.table.help_sections = Patch::Value(vec![
        CommandHelpSection::Deprecated,
        CommandHelpSection::Deprecated,
    ]);
    let error = builder.apply_patch(duplicate_help).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::Conflict);
    assert_eq!(error.path, "commands.table.help_sections");
    assert_eq!(builder, before);

    let mut empty = RichClickConfigPatch::default();
    empty.commands.table.columns = Patch::Value(Vec::new());
    let error = builder.apply_patch(empty).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::Conflict);
    assert_eq!(error.path, "commands.table.columns");
    assert_eq!(builder, before);

    let mut too_large = RichClickConfigPatch::default();
    too_large.arguments.table.leading = Patch::Value(65_536);
    let error = builder.apply_patch(too_large).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::OutOfRange);
    assert_eq!(error.path, "arguments.table.leading");
    assert_eq!(builder, before);
}

#[test]
fn ratio_and_resolved_serialization_preserve_canonical_shape() {
    let mut builder = RichClickConfigBuilder::default();
    let mut patch = RichClickConfigPatch::default();
    patch.commands.table.column_width_ratio =
        Patch::Value(CommandWidthRatio::new(Some(2), None).unwrap());
    builder.apply_patch(patch).unwrap();
    assert_eq!(
        builder
            .resolved()
            .commands()
            .table()
            .column_width_ratio()
            .unwrap()
            .components(),
        (Some(2), None)
    );

    let encoded = serde_json::to_value(builder.build()).unwrap();
    assert_eq!(encoded["commands"]["panel"]["box"], "rounded");
    assert!(encoded["commands"]["panel"].get("box_kind").is_none());
    assert_eq!(
        encoded["commands"]["table"]["column_width_ratio"],
        serde_json::json!([2, null])
    );
    assert_eq!(
        encoded["arguments"]["table"]["box"],
        serde_json::Value::Null
    );
}

#[test]
fn null_required_fields_and_row_style_limits_are_rejected() {
    let mut input = RichClickConfigInput::default();
    input.ledger.commands.panel.box_kind = Ledger::Null;
    let error = RichClickConfigBuilder::new(input).unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::NullNotAllowed);
    assert_eq!(error.path, "commands.panel.box");

    let mut patch = RichClickConfigPatch::default();
    patch.arguments.table.row_styles = Patch::Value(vec![StyleSpec::parse("").unwrap(); 257]);
    let error = RichClickConfigBuilder::default()
        .apply_patch(patch)
        .unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::LimitExceeded);
    assert_eq!(error.path, "arguments.table.row_styles");
}

#[test]
fn nested_patch_types_are_default_absent() {
    assert_eq!(CommandsPatch::default().show, Patch::Absent);
    assert_eq!(ArgumentsPatch::default().show, Patch::Absent);
}
