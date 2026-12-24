use click::argument::Argument;
use click::command::Command;
use click::context::ContextBuilder;
use click::error::ClickError;
use click::group::{CommandCollection, CommandLike, Group};
use click::option::OptionBuilder;
use rich_click_rs::{
    generated_config::{
        implemented_field_paths, ArgumentsPatch, ConsolePatch, OptionsPatch,
        Padding as CanonicalPadding, Patch, RichClickConfigPatch,
    },
    main_rich_command_collection, CanonicalConfigBuilder, ColorSystemMode, RichCliRunner,
    RichHelpConfig, RichHelpRenderer, TextMarkup,
};
use rich_rs::{PaddingDimensions, Style};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

fn command_fixture() -> Command {
    Command::new("demo")
        .help("First line\n\nSecond paragraph")
        .epilog("EPILOG")
        .argument(Argument::new("input").required(true).build())
        .option(
            OptionBuilder::new(&["--debug", "--no-debug", "-d", "-n"])
                .bool_flag()
                .help("Toggle diagnostics")
                .build(),
        )
        .option(
            OptionBuilder::new(&["--count"])
                .metavar("INTEGER RANGE 1<=x<=9")
                .help("Number of runs")
                .build(),
        )
        .build()
}

/// Fields whose exact effect requires data carried only by the canonical
/// snapshot renderer. The legacy live-object bridge deliberately does not
/// guess these semantics from option spelling or display strings.
const SNAPSHOT_ONLY_EFFECT_PATHS: [&str; 8] = [
    "errors.suggestion_command_style",
    "groups.commands",
    "groups.options",
    "options.styles.appended_range",
    "options.styles.negative_long_name",
    "options.styles.negative_short_name",
    "strings.appended_range_template",
    "strings.range_template",
];

#[test]
fn generated_inventory_has_an_explicit_live_or_snapshot_effect_owner() {
    let implemented = implemented_field_paths();
    assert_eq!(implemented.len(), 152);
    for path in SNAPSHOT_ONLY_EFFECT_PATHS {
        assert!(
            implemented.contains(&path),
            "missing snapshot effect: {path}"
        );
    }
    assert_eq!(
        implemented
            .iter()
            .filter(|path| !SNAPSHOT_ONLY_EFFECT_PATHS.contains(path))
            .count(),
        144
    );
}

#[test]
fn generated_config_uses_explicit_repeatable_defaults() {
    let resolved = CanonicalConfigBuilder::default().build();
    let renderer = RichHelpRenderer::from_resolved(&resolved);
    let command = command_fixture();
    let context = ContextBuilder::new().info_name("demo").build();

    let first = renderer.render_command_help(&command, &context).unwrap();
    let second = renderer.render_command_help(&command, &context).unwrap();
    assert_eq!(first, second);
    assert!(first.contains("Usage:"));
}

#[test]
fn canonical_four_axis_table_padding_is_not_lossy() {
    type PatchMutation = (&'static str, fn(&mut RichClickConfigPatch));

    let group = Group::new("demo")
        .argument(Argument::new("input").help("Input").build())
        .option(OptionBuilder::new(&["--verbose"]).help("Verbose").build())
        .command(Command::new("run").help("Run").build())
        .build();
    let context = ContextBuilder::new().info_name("demo").build();
    let base_patch = RichClickConfigPatch {
        console: ConsolePatch {
            terminal_output: Patch::Value(false),
            ..ConsolePatch::default()
        },
        arguments: ArgumentsPatch {
            show: Patch::Value(true),
            ..ArgumentsPatch::default()
        },
        ..RichClickConfigPatch::default()
    };
    let mut baseline_builder = CanonicalConfigBuilder::default();
    baseline_builder.apply_patch(base_patch.clone()).unwrap();
    let baseline = RichHelpRenderer::from_resolved(&baseline_builder.build())
        .render_group_help(&group, &context)
        .unwrap();

    let cases: [PatchMutation; 3] = [
        ("options.table.padding", |patch| {
            patch.options.table.padding = Patch::Value(CanonicalPadding::axes(1, 2, 3, 4).unwrap());
        }),
        ("commands.table.padding", |patch| {
            patch.commands.table.padding =
                Patch::Value(CanonicalPadding::axes(1, 2, 3, 4).unwrap());
        }),
        ("arguments.table.padding", |patch| {
            patch.arguments.table.padding =
                Patch::Value(CanonicalPadding::axes(1, 2, 3, 4).unwrap());
        }),
    ];
    for (path, mutate) in cases {
        let mut builder = CanonicalConfigBuilder::default();
        builder.apply_patch(base_patch.clone()).unwrap();
        let mut patch = RichClickConfigPatch {
            options: OptionsPatch::default(),
            ..RichClickConfigPatch::default()
        };
        mutate(&mut patch);
        builder.apply_patch(patch).unwrap();
        let output = RichHelpRenderer::from_resolved(&builder.build())
            .render_group_help(&group, &context)
            .unwrap();
        assert_ne!(baseline, output, "canonical field was lossy: {path}");
    }
}

#[test]
fn command_collection_preserves_source_registrations_and_alias_identity() {
    let callback_count = Arc::new(AtomicUsize::new(0));
    let callback_count_inner = Arc::clone(&callback_count);
    let shared: Arc<dyn CommandLike> = Arc::new(
        Command::new("serve")
            .help("Serve content")
            .callback(move |_context| {
                callback_count_inner.fetch_add(1, Ordering::SeqCst);
                std::io::Write::write_all(
                    &mut std::io::stdout().lock(),
                    b"SOURCE_ALIAS_CALLBACK\n",
                )
                .unwrap();
                Ok(click::ClickValue::String("source-alias-result".to_owned()))
            })
            .build(),
    );
    let source = Group::new("source")
        .command_shared_with_name("serve", Arc::clone(&shared))
        .command_shared_with_name("quick-alias", shared)
        .build();
    let collection = CommandCollection::new("tools")
        .command(Command::new("status").help("Show status").build())
        .source(source)
        .build();
    let context = ContextBuilder::new().info_name("tools").build();
    let config = RichHelpConfig {
        force_terminal: Some(false),
        commands_table_column_types: vec![
            "name".to_owned(),
            "aliases".to_owned(),
            "help".to_owned(),
        ],
        ..RichHelpConfig::default()
    };

    let output = RichHelpRenderer::new(config)
        .render_command_like_help(&collection, &context)
        .unwrap();
    assert!(output.contains("status"));
    assert!(output.contains("serve"));
    assert!(output.contains("quick-alias"));
    assert!(output.contains("Serve content"));
    assert_eq!(output.matches("Serve content").count(), 1);

    let runner = RichCliRunner::new().config(renderer_config_for_collection());
    let help_result = runner.invoke(&collection, &["--help"]);
    assert_eq!(help_result.exit_code, 0);
    assert!(help_result.output.contains("status"));
    assert!(help_result.output.contains("serve"));
    assert!(help_result.output.contains("quick-alias"));
    assert_eq!(help_result.output.matches("Serve content").count(), 1);

    let alias_result = runner.invoke(&collection, &["quick-alias"]);
    assert_eq!(alias_result.exit_code, 0);
    assert!(alias_result.output.contains("SOURCE_ALIAS_CALLBACK"));
    assert_eq!(callback_count.load(Ordering::SeqCst), 1);
}

#[test]
fn command_collection_main_rejects_plain_commands_in_release_builds() {
    let command = Command::new("plain").build();
    let error = main_rich_command_collection(&command, Vec::new(), &RichHelpConfig::default())
        .expect_err("plain commands must use the command entry point");
    assert!(matches!(error, ClickError::UsageError { .. }));
}

fn renderer_config_for_collection() -> RichHelpConfig {
    RichHelpConfig {
        force_terminal: Some(false),
        commands_table_column_types: vec![
            "name".to_owned(),
            "aliases".to_owned(),
            "help".to_owned(),
        ],
        ..RichHelpConfig::default()
    }
}

#[test]
fn header_epilog_and_footer_have_ordered_observable_effects() {
    let command = command_fixture();
    let context = ContextBuilder::new().info_name("demo").build();
    let config = RichHelpConfig {
        force_terminal: Some(false),
        header_text: Some("HEADER".to_owned()),
        footer_text: Some("FOOTER".to_owned()),
        padding_header_text: PaddingDimensions::from((0, 0, 0, 0)),
        padding_epilog: PaddingDimensions::from((0, 0, 0, 0)),
        padding_footer_text: PaddingDimensions::from((0, 0, 0, 0)),
        ..RichHelpConfig::default()
    };

    let output = RichHelpRenderer::new(config)
        .render_command_help(&command, &context)
        .unwrap();
    let header = output.find("HEADER").unwrap();
    let usage = output.find("Usage:").unwrap();
    let epilog = output.find("EPILOG").unwrap();
    let footer = output.find("FOOTER").unwrap();
    assert!(header < usage && usage < epilog && epilog < footer);
}

#[test]
fn ordinary_option_styles_have_an_exact_ansi_delta() {
    let command = command_fixture();
    let context = ContextBuilder::new().info_name("demo").build();
    let baseline_config = RichHelpConfig {
        force_terminal: Some(true),
        color_system: ColorSystemMode::Standard,
        options_table_column_types: vec!["opt_all".to_owned(), "help".to_owned()],
        ..RichHelpConfig::default()
    };
    let baseline = RichHelpRenderer::new(baseline_config.clone())
        .render_command_help(&command, &context)
        .unwrap();

    let mut long_config = baseline_config.clone();
    long_config.style_option = Style::parse("red").unwrap();
    let long_patched = RichHelpRenderer::new(long_config)
        .render_command_help(&command, &context)
        .unwrap();
    assert_ne!(baseline.as_bytes(), long_patched.as_bytes());
    assert!(long_patched.contains("\u{1b}[31m"));
    assert!(long_patched.contains("--debug"));

    let mut short_config = baseline_config.clone();
    short_config.style_switch = Style::parse("magenta").unwrap();
    let short_patched = RichHelpRenderer::new(short_config)
        .render_command_help(&command, &context)
        .unwrap();
    assert_ne!(baseline.as_bytes(), short_patched.as_bytes());
    assert!(short_patched.contains("\u{1b}[35m"));
    assert!(short_patched.contains("-d"));

    let mut help_config = baseline_config;
    help_config.style_option_help = Style::parse("green").unwrap();
    let help_patched = RichHelpRenderer::new(help_config)
        .render_command_help(&command, &context)
        .unwrap();
    assert_ne!(baseline.as_bytes(), help_patched.as_bytes());
}

#[test]
fn command_help_sections_and_combined_argument_options_are_not_inert() {
    let child = Command::new("old")
        .help("Old command")
        .deprecated("use new")
        .build();
    let group = Group::new("demo")
        .argument(Argument::new("input").required(true).build())
        .option(OptionBuilder::new(&["--verbose"]).help("Verbose").build())
        .command(child)
        .build();
    let context = ContextBuilder::new().info_name("demo").build();
    let config = RichHelpConfig {
        force_terminal: Some(false),
        show_arguments: Some(true),
        group_arguments_options: true,
        commands_table_help_sections: vec!["deprecated".to_owned(), "help".to_owned()],
        ..RichHelpConfig::default()
    };

    let output = RichHelpRenderer::new(config)
        .render_group_help(&group, &context)
        .unwrap();
    assert!(output.contains("Arguments/Options"));
    let deprecated = output.find("[deprecated: use new]").unwrap();
    let help = output.find("Old command").unwrap();
    assert!(deprecated < help);
}

#[test]
fn strict_text_validation_accepts_sgr_but_rejects_terminal_mutation_and_bounds() {
    let context = ContextBuilder::new().info_name("demo").build();
    let mut config = RichHelpConfig {
        text_markup: TextMarkup::Ansi,
        ..RichHelpConfig::default()
    };
    let renderer = RichHelpRenderer::new(config.clone());
    let sgr = Command::new("demo").help("\u{1b}[31mred\u{1b}[0m").build();
    assert!(renderer.render_command_help(&sgr, &context).is_ok());

    let cursor = Command::new("demo").help("\u{1b}[2Jclear").build();
    assert!(renderer.render_command_help(&cursor, &context).is_err());

    config.text_markup = TextMarkup::None;
    let renderer = RichHelpRenderer::new(config);
    let oversized = Command::new("demo").help(&"x".repeat(65_536)).build();
    assert!(renderer.render_command_help(&oversized, &context).is_err());

    let rich = RichHelpConfig {
        text_markup: TextMarkup::Rich,
        ..RichHelpConfig::default()
    };
    let malformed = Command::new("demo").help("[bold]x[/italic]").build();
    assert!(RichHelpRenderer::new(rich)
        .render_command_help(&malformed, &context)
        .is_err());

    let poisoned_config = RichHelpConfig {
        errors_suggestion: Some("bad\u{1b}[2J".to_owned()),
        ..RichHelpConfig::default()
    };
    assert!(RichHelpRenderer::new(poisoned_config)
        .render_error(&ClickError::Abort)
        .is_err());
}

#[test]
fn error_fields_affect_unboxed_explicit_source_rendering() {
    let mut config = RichHelpConfig {
        force_terminal: Some(true),
        color_system: ColorSystemMode::Standard,
        style_errors_panel_box: None,
        errors_suggestion: Some("Try '--help' now".to_owned()),
        errors_epilogue: Some("END".to_owned()),
        padding_errors_suggestion: PaddingDimensions::from((1, 2, 0, 3)),
        padding_errors_epilogue: PaddingDimensions::from((0, 1, 1, 2)),
        errors_show_param_source: true,
        errors_param_source_format: " <{}>".to_owned(),
        ..RichHelpConfig::default()
    };
    let error = ClickError::BadParameter {
        message: "bad value".to_owned(),
        param_name: Some("--count".to_owned()),
        param_hint: None,
        ctx: None,
    };

    let baseline = RichHelpRenderer::new(config.clone())
        .render_error_with_parameter_source(&error, Some("environment"))
        .unwrap();
    config.style_errors_suggestion = Style::parse("yellow");
    let output = RichHelpRenderer::new(config)
        .render_error_with_parameter_source(&error, Some("environment"))
        .unwrap();
    assert_ne!(baseline.as_bytes(), output.as_bytes());
    assert!(output.contains("bad value <environment>"));
    assert!(output.contains("--help"));
    assert!(output.contains("END"));
    assert!(!output.contains("╭"), "null error box must disable framing");
    assert!(output.contains("\u{1b}[33mTry '--help' now"));
}

#[test]
fn first_line_and_deprecation_padding_are_observable() {
    let command = Command::new("demo")
        .help("FIRST\nSECOND")
        .deprecated("move")
        .build();
    let context = ContextBuilder::new().info_name("demo").build();
    let mut base = RichHelpConfig {
        force_terminal: Some(false),
        ..RichHelpConfig::default()
    };
    let baseline = RichHelpRenderer::new(base.clone())
        .render_command_help(&command, &context)
        .unwrap();
    base.padding_helptext_first_line = PaddingDimensions::from((1, 2, 1, 3));
    base.padding_helptext_deprecated = PaddingDimensions::from((1, 1, 1, 4));
    let padded = RichHelpRenderer::new(base)
        .render_command_help(&command, &context)
        .unwrap();
    assert_ne!(baseline, padded);
    assert!(padded.contains("FIRST"));
    assert!(padded.contains("[deprecated: move]"));
}
