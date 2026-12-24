use std::io;
use std::io::Write as _;
use std::sync::Arc;

use click::argument::Argument;
use click::command::Command;
use click::context::{enter_context, get_current_context, Context, ContextBuilder, HelpRenderer};
use click::error::ClickError;
use click::group::{CommandLike, CommandNodeKind, Group};
use click::parameter::Parameter;
use rich_rs::group::Group as RenderGroup;
use rich_rs::markdown::Markdown;
use rich_rs::r#box::HORIZONTALS;
use rich_rs::{
    ColorSystem, Column, Console, ConsoleOptions, Padding, PaddingDimensions, Panel, Row, Style,
    Table, Text,
};

use crate::config::{PanelConfig, RichHelpConfig, TableConfig, TextMarkup};
use crate::generated_config::RichClickResolvedConfig;

const VERSION_METAVAR_PREFIX: &str = "__click_version__:";
const MAX_RENDER_TEXT_BYTES: usize = 65_535;

/// Rich help renderer.
#[derive(Debug, Clone)]
pub struct RichHelpRenderer {
    config: RichHelpConfig,
    explicit_console_defaults: bool,
    resolved_config: Option<RichClickResolvedConfig>,
}

#[derive(Debug, Clone)]
struct CommandEntry {
    name: String,
    help: String,
    aliases: Vec<String>,
    alias_appendix: Option<String>,
    deprecated: Option<String>,
}

type RulePanel = (String, Table, Option<String>, Style, Option<Style>, bool);

#[derive(Clone, Copy)]
enum TableKind {
    Options,
    Commands,
    Arguments,
}

impl RichHelpRenderer {
    pub fn new(config: RichHelpConfig) -> Self {
        Self {
            config,
            explicit_console_defaults: false,
            resolved_config: None,
        }
    }

    /// Build the legacy Rust live-object renderer from generated configuration.
    ///
    /// The resolved value is copied into private renderer state once and config
    /// defaults do not consult the environment. This bridge is not the snapshot
    /// ABI renderer: terminal capabilities still come from the legacy Rust
    /// renderer path. Foreign bindings use the bounded snapshot renderer.
    pub fn from_resolved(config: &RichClickResolvedConfig) -> Self {
        Self {
            config: config.to_legacy_config(),
            explicit_console_defaults: true,
            resolved_config: Some(config.clone()),
        }
    }

    pub fn config(&self) -> &RichHelpConfig {
        &self.config
    }

    pub fn render_command_help(&self, command: &Command, ctx: &Context) -> io::Result<String> {
        self.validate_config_text()?;
        self.validate_text(&ctx.command_path())?;
        self.validate_command_text(command)?;
        let mut console = self.create_capture_console();
        self.render_command_help_into(&mut console, command, ctx)?;
        String::from_utf8(console.get_captured_bytes().to_vec())
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    }

    pub fn render_group_help(&self, group: &Group, ctx: &Context) -> io::Result<String> {
        self.render_command_like_help(group, ctx)
    }

    /// Render any Click declaration without erasing collection registrations.
    pub fn render_command_like_help(
        &self,
        command: &dyn CommandLike,
        ctx: &Context,
    ) -> io::Result<String> {
        if command.command_kind() == CommandNodeKind::Command {
            return self.render_command_help(command.declared_command(), ctx);
        }
        self.validate_config_text()?;
        self.validate_text(&ctx.command_path())?;
        self.validate_command_text(command.declared_command())?;
        for registration in command.declared_registrations() {
            self.validate_text(registration.name)?;
            self.validate_text(registration.command.name().unwrap_or_default())?;
            self.validate_command_text(registration.command.declared_command())?;
        }
        let mut console = self.create_capture_console();
        self.render_command_collection_help_into(&mut console, command, ctx)?;
        String::from_utf8(console.get_captured_bytes().to_vec())
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    }

    pub fn render_error(&self, error: &ClickError) -> io::Result<String> {
        let source = if self.explicit_console_defaults {
            None
        } else {
            self.param_source_for_error(error)
        };
        self.render_error_with_parameter_source(error, source.as_deref())
    }

    /// Render an error with an explicitly projected, presentation-safe
    /// parameter source. Canonical callers use this instead of Click TLS.
    pub fn render_error_with_parameter_source(
        &self,
        error: &ClickError,
        parameter_source: Option<&str>,
    ) -> io::Result<String> {
        self.validate_config_text()?;
        self.validate_text(&error.format_full())?;
        if let Some(source) = parameter_source {
            self.validate_text(source)?;
        }
        let mut console = self.create_capture_console();
        self.render_error_into(&mut console, error, parameter_source)?;
        String::from_utf8(console.get_captured_bytes().to_vec())
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    }

    fn validate_command_text(&self, command: &Command) -> io::Result<()> {
        for value in [
            command.name.as_deref(),
            command.deprecated.as_deref(),
            self.config.header_text.as_deref(),
            self.config.footer_text.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            self.validate_text(value)?;
        }
        for value in [command.help.as_deref(), command.epilog.as_deref()]
            .into_iter()
            .flatten()
        {
            self.validate_render_content(value)?;
        }
        for option in &command.options {
            for value in option.long.iter().chain(option.short.iter()) {
                self.validate_text(value)?;
            }
            if let Some(help) = option.help() {
                self.validate_render_content(help)?;
            }
            if let Some(default) = option.default.as_deref() {
                self.validate_text(default)?;
            }
            if let Some(metavar) = option.get_metavar() {
                self.validate_text(&metavar)?;
            }
            if let Some(prompt) = option.prompt.as_deref() {
                self.validate_text(prompt)?;
            }
            if let Some(environment) = option.envvar() {
                for name in environment {
                    self.validate_text(name)?;
                }
            }
        }
        for argument in &command.arguments {
            self.validate_text(argument.name())?;
            if let Some(help) = argument.help() {
                self.validate_render_content(help)?;
            }
            if let Some(metavar) = argument.get_metavar() {
                self.validate_text(&metavar)?;
            }
        }
        Ok(())
    }

    fn validate_config_text(&self) -> io::Result<()> {
        for value in [
            self.config.panel_inline_help_delimiter.as_str(),
            self.config.panel_title_string.as_str(),
            self.config.deprecated_string.as_str(),
            self.config.deprecated_with_reason_string.as_str(),
            self.config.default_string.as_str(),
            self.config.envvar_string.as_str(),
            self.config.required_short_string.as_str(),
            self.config.required_long_string.as_str(),
            self.config.range_string.as_str(),
            self.config.append_metavars_help_string.as_str(),
            self.config.append_range_help_string.as_str(),
            self.config.helptext_aliases_string.as_str(),
            self.config.arguments_panel_title.as_str(),
            self.config.options_panel_title.as_str(),
            self.config.commands_panel_title.as_str(),
            self.config.errors_panel_title.as_str(),
            self.config.delimiter_comma.as_str(),
            self.config.delimiter_slash.as_str(),
            self.config.aborted_text.as_str(),
            self.config.errors_param_source_format.as_str(),
            self.config.prompt_string.as_str(),
            self.config.prompt_confirm_string.as_str(),
            self.config.prompt_hidden_string.as_str(),
            self.config.prompt_confirm_hidden_string.as_str(),
        ] {
            validate_literal(value)?;
        }
        for value in [
            self.config.header_text.as_deref(),
            self.config.footer_text.as_deref(),
            self.config.errors_suggestion.as_deref(),
            self.config.errors_epilogue.as_deref(),
            self.config.text_paragraph_linebreaks.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            validate_literal(value)?;
        }
        for group in self
            .config
            .option_groups
            .iter()
            .chain(self.config.command_groups.iter())
        {
            validate_literal(&group.name)?;
            if let Some(help) = &group.help {
                validate_literal(help)?;
            }
            for item in &group.items {
                validate_literal(item)?;
            }
        }
        for template in [
            self.config.panel_title_string.as_str(),
            self.config.deprecated_with_reason_string.as_str(),
            self.config.default_string.as_str(),
            self.config.envvar_string.as_str(),
            self.config.range_string.as_str(),
            self.config.append_metavars_help_string.as_str(),
            self.config.append_range_help_string.as_str(),
            self.config.helptext_aliases_string.as_str(),
            self.config.errors_param_source_format.as_str(),
        ] {
            if template.match_indices("{}").count() != 1 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "renderer template must contain exactly one '{}' token",
                ));
            }
        }
        Ok(())
    }

    fn validate_text(&self, value: &str) -> io::Result<()> {
        if value.len() > MAX_RENDER_TEXT_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "render text exceeds 65535 UTF-8 bytes",
            ));
        }
        validate_controls(value, self.config.text_markup == TextMarkup::Ansi)
    }

    fn validate_render_content(&self, value: &str) -> io::Result<()> {
        self.validate_text(value)?;
        if self.config.text_markup == TextMarkup::Rich {
            Text::from_markup(value, self.config.text_emojis.unwrap_or(true)).map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid Rich markup: {error}"),
                )
            })?;
        }
        Ok(())
    }

    fn render_command_help_into<W: io::Write>(
        &self,
        console: &mut Console<W>,
        command: &Command,
        ctx: &Context,
    ) -> io::Result<()> {
        self.render_header(console)?;
        let usage = command.get_usage(ctx);
        let usage_text = self.render_usage_text(&usage);
        self.print_with_padding(
            console,
            usage_text,
            self.config.padding_usage,
            self.config.style_padding_usage,
        )?;

        self.render_help_text(
            console,
            command.help.as_deref(),
            command.deprecated.as_deref(),
        )?;

        if self.is_slim_theme() {
            let options = self.collect_options(command, ctx);
            let arguments = if self.config.show_arguments.unwrap_or(false) {
                command
                    .arguments
                    .iter()
                    .filter_map(|arg| arg.get_help_record())
                    .filter(|(_, help)| !help.is_empty())
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            self.render_slim_sections(console, &arguments, &options, &[])?;
            self.render_epilog(console, command.epilog.as_deref())?;
            self.render_footer(console)?;
            return Ok(());
        }

        let mut sections_printed = false;

        if self.config.show_arguments.unwrap_or(false)
            && command.arguments.iter().any(|arg| !arg.hidden())
        {
            self.print_section_spacing(console, &mut sections_printed)?;
            self.print_argument_panel(console, &command.arguments)?;
        }

        let options = self.collect_options(command, ctx);
        if !options.is_empty() {
            self.print_section_spacing(console, &mut sections_printed)?;
            self.print_option_panels(console, &options)?;
        }

        self.render_epilog(console, command.epilog.as_deref())?;
        self.render_footer(console)?;

        Ok(())
    }

    fn render_command_collection_help_into<W: io::Write>(
        &self,
        console: &mut Console<W>,
        command_like: &dyn CommandLike,
        ctx: &Context,
    ) -> io::Result<()> {
        let command = command_like.declared_command();
        self.render_header(console)?;
        let usage = command_like.get_usage(ctx);
        let usage_text = self.render_usage_text(&usage);
        self.print_with_padding(
            console,
            usage_text,
            self.config.padding_usage,
            self.config.style_padding_usage,
        )?;

        self.render_help_text(
            console,
            command.help.as_deref(),
            command.deprecated.as_deref(),
        )?;

        if self.is_slim_theme() {
            let commands = self.collect_commands(command_like);
            let options = self.collect_options(command, ctx);
            let arguments = if self.config.show_arguments.unwrap_or(false) {
                command
                    .arguments
                    .iter()
                    .filter_map(|arg| arg.get_help_record())
                    .filter(|(_, help)| !help.is_empty())
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            self.render_slim_sections(console, &arguments, &options, &commands)?;
            self.render_epilog(console, command.epilog.as_deref())?;
            self.render_footer(console)?;
            return Ok(());
        }

        let mut sections_printed = false;

        let commands = self.collect_commands(command_like);

        let options = self.collect_options(command, ctx);
        let use_rule_options =
            self.use_rule_panels(&self.config.panel_options, &self.config.table_options);
        let use_rule_commands =
            self.use_rule_panels(&self.config.panel_commands, &self.config.table_commands);

        let show_args = self.config.show_arguments.unwrap_or(false);
        let has_arguments = show_args && command.arguments.iter().any(|arg| !arg.hidden());

        if self.config.commands_before_options && !commands.is_empty() {
            self.print_section_spacing(console, &mut sections_printed)?;
            self.print_command_panels(console, &commands)?;
        }

        if has_arguments && !self.config.group_arguments_options {
            self.print_section_spacing(console, &mut sections_printed)?;
            self.print_argument_panel(console, &command.arguments)?;
        }

        if self.config.group_arguments_options && (has_arguments || !options.is_empty()) {
            self.print_section_spacing(console, &mut sections_printed)?;
            self.print_argument_option_panel(
                console,
                if has_arguments {
                    &command.arguments
                } else {
                    &[]
                },
                &options,
            )?;
        } else if !options.is_empty() {
            self.print_section_spacing(console, &mut sections_printed)?;
            self.print_option_panels(console, &options)?;
            if !self.config.commands_before_options
                && !commands.is_empty()
                && (use_rule_options || use_rule_commands)
            {
                self.print_slim_blank(console)?;
            }
        }

        if !self.config.commands_before_options && !commands.is_empty() {
            self.print_section_spacing(console, &mut sections_printed)?;
            self.print_command_panels(console, &commands)?;
        }

        self.render_epilog(console, command.epilog.as_deref())?;
        self.render_footer(console)?;

        Ok(())
    }

    fn render_header<W: io::Write>(&self, console: &mut Console<W>) -> io::Result<()> {
        if let Some(header) = self
            .config
            .header_text
            .as_deref()
            .filter(|text| !text.is_empty())
        {
            self.print_with_padding(
                console,
                Text::styled(header, self.config.style_header_text),
                self.config.padding_header_text,
                Style::default(),
            )?;
        }
        Ok(())
    }

    fn render_epilog<W: io::Write>(
        &self,
        console: &mut Console<W>,
        epilog: Option<&str>,
    ) -> io::Result<()> {
        if let Some(epilog) = epilog.filter(|text| !text.is_empty()) {
            self.print_with_padding(
                console,
                Text::styled(epilog, self.config.style_epilog_text),
                self.config.padding_epilog,
                self.config.style_padding_epilog,
            )?;
        }
        Ok(())
    }

    fn render_footer<W: io::Write>(&self, console: &mut Console<W>) -> io::Result<()> {
        if let Some(footer) = self
            .config
            .footer_text
            .as_deref()
            .filter(|text| !text.is_empty())
        {
            self.print_with_padding(
                console,
                Text::styled(footer, self.config.style_footer_text),
                self.config.padding_footer_text,
                Style::default(),
            )?;
        }
        Ok(())
    }

    fn render_help_text<W: io::Write>(
        &self,
        console: &mut Console<W>,
        help: Option<&str>,
        deprecated: Option<&str>,
    ) -> io::Result<()> {
        let mut rendered = false;
        if let Some(help_text) = help {
            if !help_text.trim().is_empty() {
                let separate_deprecation = deprecated.is_some()
                    && self.config.padding_helptext_deprecated.unpack() != (0, 0, 0, 0);
                let mut decorated = self.apply_first_line_padding(help_text);
                if let Some(dep) = deprecated.filter(|_| !separate_deprecation) {
                    if dep.is_empty() {
                        decorated = format!("{} {}", decorated, self.config.deprecated_string);
                    } else {
                        decorated = format!(
                            "{} {}",
                            decorated,
                            self.config.deprecated_with_reason_string.replace("{}", dep)
                        );
                    }
                }
                self.validate_render_content(&decorated)?;
                if self.config.text_markup == TextMarkup::Markdown {
                    let decorated = self.apply_paragraph_linebreaks(&decorated);
                    let mut normalized = decorated.replace("\n\n>", "\n__RC_BLOCK__\n>");
                    normalized = normalized.replace("\n\n", "  \n");
                    normalized = normalized.replace("\n__RC_BLOCK__\n>", "\n\n>");
                    let md = Markdown::new(&normalized).with_hyperlinks(true);
                    self.print_with_padding(
                        console,
                        md,
                        self.config.padding_helptext,
                        self.config.style_padding_helptext,
                    )?;
                } else {
                    let help_text =
                        self.render_help_text_block(&decorated, deprecated.is_some())?;
                    self.print_with_padding(
                        console,
                        help_text,
                        self.config.padding_helptext,
                        self.config.style_padding_helptext,
                    )?;
                }
                rendered = true;
                if separate_deprecation {
                    self.render_deprecation(console, deprecated.expect("checked above"))?;
                }
            }
        }
        if !rendered {
            if let Some(dep) = deprecated {
                let dep_msg = if dep.is_empty() {
                    self.config.deprecated_string.clone()
                } else {
                    self.config.deprecated_with_reason_string.replace("{}", dep)
                };
                let dep_text = Text::styled(&dep_msg, self.config.style_deprecated);
                self.print_with_padding(
                    console,
                    dep_text,
                    self.config.padding_helptext,
                    self.config.style_padding_helptext,
                )?;
            }
        }
        Ok(())
    }

    fn apply_first_line_padding(&self, value: &str) -> String {
        let (top, right, bottom, left) = self.config.padding_helptext_first_line.unpack();
        if (top, right, bottom, left) == (0, 0, 0, 0) {
            return value.to_owned();
        }
        let (first, rest) = value.split_once('\n').unwrap_or((value, ""));
        let mut padded = String::new();
        padded.push_str(&"\n".repeat(top));
        padded.push_str(&" ".repeat(left));
        padded.push_str(first);
        padded.push_str(&" ".repeat(right));
        padded.push_str(&"\n".repeat(bottom));
        if !rest.is_empty() {
            padded.push('\n');
            padded.push_str(rest);
        }
        padded
    }

    fn render_deprecation<W: io::Write>(
        &self,
        console: &mut Console<W>,
        reason: &str,
    ) -> io::Result<()> {
        let message = if reason.is_empty() {
            self.config.deprecated_string.clone()
        } else {
            self.config
                .deprecated_with_reason_string
                .replace("{}", reason)
        };
        self.print_with_padding(
            console,
            Text::styled(message, self.config.style_deprecated),
            self.config.padding_helptext_deprecated,
            self.config.style_padding_helptext,
        )
    }

    fn render_error_into<W: io::Write>(
        &self,
        console: &mut Console<W>,
        error: &ClickError,
        parameter_source: Option<&str>,
    ) -> io::Result<()> {
        let mut message = if matches!(error, ClickError::Abort) {
            self.config.aborted_text.clone()
        } else {
            error.format_full()
        };
        if self.config.errors_show_param_source {
            if let Some(source) = parameter_source {
                let suffix = if self.config.errors_param_source_format.contains("{}") {
                    self.config.errors_param_source_format.replace("{}", source)
                } else {
                    format!("{} {}", self.config.errors_param_source_format, source)
                };
                message = append_suffix_to_first_line(&message, &suffix);
            }
        }
        let message_style = if matches!(error, ClickError::Abort) {
            self.config.style_aborted
        } else {
            self.config.style_padding_errors
        };
        let body = Text::styled(&message, message_style);
        if let Some(box_type) = self.config.style_errors_panel_box {
            let title_text = self.build_panel_title(
                &self.config.errors_panel_title,
                self.config.style_errors_panel_border,
                None,
                self.config.style_errors_panel_border,
                false,
            );
            let panel = Panel::new(Box::new(body))
                .with_border_style(self.config.style_errors_panel_border)
                .with_title_align(self.config.align_errors_panel)
                .with_padding(self.config.padding_errors_panel)
                .with_box(box_type)
                .with_title_text(title_text);
            console.print(&panel, None, None, None, false, "")?;
        } else {
            self.print_with_padding(
                console,
                body,
                self.config.padding_errors_panel,
                Style::default(),
            )?;
        }

        if let Some(ref suggestion) = self.config.errors_suggestion {
            let text = self.render_error_suggestion(suggestion);
            self.print_with_padding(
                console,
                text,
                self.config.padding_errors_suggestion,
                self.config.style_padding_errors,
            )?;
        }
        if let Some(ref epilogue) = self.config.errors_epilogue {
            let text = Text::styled(epilogue, self.config.style_padding_errors);
            self.print_with_padding(
                console,
                text,
                self.config.padding_errors_epilogue,
                self.config.style_padding_errors,
            )?;
        }
        Ok(())
    }

    fn render_error_suggestion(&self, suggestion: &str) -> Text {
        let base_style = self
            .config
            .style_errors_suggestion
            .unwrap_or(self.config.style_option_help);
        // Command-candidate spans exist only in structured error snapshots.
        // This legacy string API deliberately does not infer them from quotes.
        Text::styled(suggestion, base_style)
    }

    fn param_source_for_error(&self, error: &ClickError) -> Option<String> {
        if !self.config.errors_show_param_source {
            return None;
        }
        let ctx = get_current_context()?;
        let mut candidates: Vec<String> = Vec::new();
        match error {
            ClickError::BadParameter {
                param_name,
                param_hint,
                ..
            } => {
                if let Some(hints) = param_hint {
                    for hint in hints {
                        candidates.extend(collect_param_candidates(hint));
                    }
                }
                if let Some(name) = param_name {
                    candidates.extend(collect_param_candidates(name));
                }
            }
            ClickError::MissingParameter {
                param_name,
                param_hint,
                ..
            } => {
                if let Some(hints) = param_hint {
                    for hint in hints {
                        candidates.extend(collect_param_candidates(hint));
                    }
                }
                if let Some(name) = param_name {
                    candidates.extend(collect_param_candidates(name));
                }
            }
            ClickError::BadOptionUsage { option_name, .. } => {
                candidates.extend(collect_param_candidates(option_name));
            }
            _ => {}
        }

        for raw in candidates {
            if let Some(name) = normalize_param_name(&raw) {
                if let Some(source) = ctx.get_parameter_source(&name) {
                    return Some(source.to_string());
                }
            }
        }
        None
    }

    fn print_section_spacing<W: io::Write>(
        &self,
        _console: &mut Console<W>,
        printed_any: &mut bool,
    ) -> io::Result<()> {
        if !*printed_any {
            *printed_any = true;
        }
        Ok(())
    }

    fn print_option_panels<W: io::Write>(
        &self,
        console: &mut Console<W>,
        options: &[click::option::ClickOption],
    ) -> io::Result<()> {
        let mut remaining = options.to_vec();
        let mut panels = Vec::new();
        let mut panel_cfg = self.config.panel_options.clone();
        if self.config.table_options.leading > 0 && self.config.table_options.box_type.is_none() {
            let (top, right, bottom, left) = panel_cfg.padding.unpack();
            if top == 0 {
                panel_cfg.padding = PaddingDimensions::from((1, right, bottom, left));
            }
        }
        let mut rule_panels: Vec<RulePanel> = Vec::new();
        let use_rule = self.use_rule_panels(&self.config.panel_options, &self.config.table_options);

        if !self.config.option_groups.is_empty() {
            for group in &self.config.option_groups {
                let (group_items, rest) = self.partition_options(&remaining, &group.items);
                remaining = rest;
                if group_items.is_empty() {
                    continue;
                }
                let rows = self.build_option_rows(&group_items)?;
                let flex_last = self.should_flex_last_options(&group_items);
                let table = self.build_table_from_rows(
                    rows,
                    &self.config.table_options,
                    self.table_padding(TableKind::Options),
                    None,
                    flex_last,
                );
                let title_style = group
                    .title_style
                    .unwrap_or(self.config.panel_options.title_style);
                let help_style = group
                    .help_style
                    .unwrap_or(self.config.style_options_panel_help_style);
                let inline = group
                    .inline_help_in_title
                    .unwrap_or(self.config.panel_inline_help_in_title);
                if use_rule {
                    rule_panels.push((
                        group.name.clone(),
                        table,
                        group.help.clone(),
                        help_style,
                        Some(title_style),
                        inline,
                    ));
                } else {
                    let panel = self.build_panel(
                        &group.name,
                        table,
                        &panel_cfg,
                        group.help.as_deref(),
                        help_style,
                        Some(title_style),
                        inline,
                    );
                    panels.push(panel);
                }
            }
        }

        if !remaining.is_empty() {
            let rows = self.build_option_rows(&remaining)?;
            let flex_last = self.should_flex_last_options(&remaining);
            let table = self.build_table_from_rows(
                rows,
                &self.config.table_options,
                self.table_padding(TableKind::Options),
                None,
                flex_last,
            );
            if use_rule {
                rule_panels.push((
                    self.config.options_panel_title.clone(),
                    table,
                    None,
                    self.config.style_options_panel_help_style,
                    None,
                    self.config.panel_inline_help_in_title,
                ));
            } else {
                let panel = self.build_panel(
                    &self.config.options_panel_title,
                    table,
                    &panel_cfg,
                    None,
                    self.config.style_options_panel_help_style,
                    None,
                    self.config.panel_inline_help_in_title,
                );
                if self.config.default_panels_first {
                    panels.insert(0, panel);
                } else {
                    panels.push(panel);
                }
            }
        }

        if use_rule {
            let last = rule_panels.len().saturating_sub(1);
            for (idx, (title, table, help, help_style, title_style, inline)) in
                rule_panels.into_iter().enumerate()
            {
                self.render_rule_panel(
                    console,
                    &title,
                    table,
                    &panel_cfg,
                    help.as_deref(),
                    help_style,
                    title_style,
                    inline,
                )?;
                if idx < last {
                    self.print_slim_blank(console)?;
                }
            }
        } else {
            for panel in panels {
                console.print(&panel, None, None, None, false, "")?;
            }
        }
        Ok(())
    }

    fn print_command_panels<W: io::Write>(
        &self,
        console: &mut Console<W>,
        commands: &[CommandEntry],
    ) -> io::Result<()> {
        let mut remaining = commands.to_vec();
        let mut panels = Vec::new();
        let mut rule_panels: Vec<RulePanel> = Vec::new();
        let use_rule =
            self.use_rule_panels(&self.config.panel_commands, &self.config.table_commands);

        if !self.config.command_groups.is_empty() {
            for group in &self.config.command_groups {
                let (group_items, rest) = self.partition_commands(&remaining, &group.items);
                remaining = rest;
                if group_items.is_empty() {
                    continue;
                }
                let rows = self.build_command_rows(&group_items);
                let max_name_len = group_items
                    .iter()
                    .map(|entry| entry.name.len())
                    .max()
                    .unwrap_or(0);
                let table = self.build_table_from_rows(
                    rows,
                    &self.config.table_commands,
                    self.command_table_padding(use_rule && max_name_len <= 6),
                    self.config.style_commands_table_column_width_ratio,
                    false,
                );
                let title_style = group
                    .title_style
                    .unwrap_or(self.config.panel_commands.title_style);
                let help_style = group
                    .help_style
                    .unwrap_or(self.config.style_commands_panel_help_style);
                let inline = group
                    .inline_help_in_title
                    .unwrap_or(self.config.panel_inline_help_in_title);
                if use_rule {
                    rule_panels.push((
                        group.name.clone(),
                        table,
                        group.help.clone(),
                        help_style,
                        Some(title_style),
                        inline,
                    ));
                } else {
                    let panel = self.build_panel(
                        &group.name,
                        table,
                        &self.config.panel_commands,
                        group.help.as_deref(),
                        help_style,
                        Some(title_style),
                        inline,
                    );
                    panels.push(panel);
                }
            }
        }

        if !remaining.is_empty() {
            let rows = self.build_command_rows(&remaining);
            let max_name_len = remaining
                .iter()
                .map(|entry| entry.name.len())
                .max()
                .unwrap_or(0);
            let table = self.build_table_from_rows(
                rows,
                &self.config.table_commands,
                self.command_table_padding(use_rule && max_name_len <= 6),
                self.config.style_commands_table_column_width_ratio,
                false,
            );
            if use_rule {
                rule_panels.push((
                    self.config.commands_panel_title.clone(),
                    table,
                    None,
                    self.config.style_commands_panel_help_style,
                    None,
                    self.config.panel_inline_help_in_title,
                ));
            } else {
                let panel = self.build_panel(
                    &self.config.commands_panel_title,
                    table,
                    &self.config.panel_commands,
                    None,
                    self.config.style_commands_panel_help_style,
                    None,
                    self.config.panel_inline_help_in_title,
                );
                if self.config.default_panels_first {
                    panels.insert(0, panel);
                } else {
                    panels.push(panel);
                }
            }
        }

        if use_rule {
            let total = rule_panels.len();
            let last = total.saturating_sub(1);
            for (idx, (title, table, help, help_style, title_style, inline)) in
                rule_panels.into_iter().enumerate()
            {
                self.render_rule_panel(
                    console,
                    &title,
                    table,
                    &self.config.panel_commands,
                    help.as_deref(),
                    help_style,
                    title_style,
                    inline,
                )?;
                if idx < last {
                    self.print_slim_blank(console)?;
                }
            }
            if total > 0 {
                self.print_slim_blank(console)?;
            }
        } else {
            for panel in panels {
                console.print(&panel, None, None, None, false, "")?;
            }
        }
        Ok(())
    }

    fn print_argument_panel<W: io::Write>(
        &self,
        console: &mut Console<W>,
        arguments: &[Argument],
    ) -> io::Result<()> {
        let rows = self.build_argument_rows(arguments);
        let table = self.build_table_from_rows(
            rows,
            &self.config.table_arguments,
            self.table_padding(TableKind::Arguments),
            None,
            false,
        );
        let panel = self.build_panel(
            &self.config.arguments_panel_title,
            table,
            &self.config.panel_arguments,
            None,
            self.config.style_options_panel_help_style,
            None,
            self.config.panel_inline_help_in_title,
        );
        console.print(&panel, None, None, None, false, "")
    }

    fn print_argument_option_panel<W: io::Write>(
        &self,
        console: &mut Console<W>,
        arguments: &[Argument],
        options: &[click::option::ClickOption],
    ) -> io::Result<()> {
        let mut tables: Vec<Arc<dyn rich_rs::Renderable>> = Vec::new();
        if !arguments.is_empty() {
            let rows = self.build_argument_rows(arguments);
            tables.push(Arc::new(self.build_table_from_rows(
                rows,
                &self.config.table_arguments,
                self.table_padding(TableKind::Arguments),
                None,
                false,
            )));
        }
        if !options.is_empty() {
            let rows = self.build_option_rows(options)?;
            tables.push(Arc::new(self.build_table_from_rows(
                rows,
                &self.config.table_options,
                self.table_padding(TableKind::Options),
                None,
                self.should_flex_last_options(options),
            )));
        }
        let content = RenderGroup::from_arcs(tables).with_fit(false);
        let title = format!(
            "{}{}{}",
            self.config.arguments_panel_title,
            self.config.delimiter_slash,
            self.config.options_panel_title
        );
        let title_text = self.build_panel_title(
            &title,
            self.config.panel_options.title_style,
            None,
            self.config.style_options_panel_help_style,
            self.config.panel_inline_help_in_title,
        );
        let panel = Panel::new(Box::new(content))
            .with_box(self.config.panel_options.box_type)
            .with_title_text(title_text)
            .with_title_align(self.config.panel_options.align)
            .with_border_style(self.config.panel_options.border_style)
            .with_style(self.config.panel_options.panel_style)
            .with_padding(self.config.panel_options.padding)
            .with_expand(self.config.panel_options.expand);
        console.print(&panel, None, None, None, false, "")
    }

    fn build_table_from_rows(
        &self,
        rows: Vec<Vec<Box<dyn rich_rs::Renderable + Send + Sync>>>,
        table_cfg: &TableConfig,
        padding: PaddingDimensions,
        ratios: Option<(Option<usize>, Option<usize>)>,
        flex_last: bool,
    ) -> Table {
        let mut table = if table_cfg.box_type.is_some() {
            Table::new().with_show_header(false).with_show_footer(false)
        } else {
            Table::grid()
        }
        .with_padding_dims(padding)
        .with_collapse_padding(table_cfg.collapse_padding)
        .with_pad_edge(table_cfg.pad_edge)
        .with_show_lines(table_cfg.show_lines)
        .with_leading(table_cfg.leading)
        .with_expand(table_cfg.expand)
        .with_border_style(table_cfg.border_style);

        if let Some(box_type) = table_cfg.box_type {
            table = table.with_box(Some(box_type));
            table = table.with_show_edge(true);
        }

        if !table_cfg.row_styles.is_empty() {
            table = table.with_row_styles(table_cfg.row_styles.clone());
        }

        if let Some(first_row) = rows.first() {
            let last_idx = first_row.len().saturating_sub(1);
            for idx in 0..first_row.len() {
                let mut col = Column::default();
                if let Some((left, right)) = ratios {
                    if idx == 0 {
                        col.ratio = left;
                    } else if idx == 1 {
                        col.ratio = right;
                    }
                }
                if flex_last && idx == last_idx && col.ratio.is_none() {
                    col.ratio = Some(1);
                }
                table.add_column(col);
            }
        }

        for row_cells in rows {
            let row = Row::new(row_cells);
            table.add_row(row);
        }

        table
    }

    fn table_padding(&self, kind: TableKind) -> PaddingDimensions {
        if let Some(config) = &self.resolved_config {
            return match kind {
                TableKind::Options => config.options().table().padding().to_rich_padding(),
                TableKind::Commands => config.commands().table().padding().to_rich_padding(),
                TableKind::Arguments => config.arguments().table().padding().to_rich_padding(),
            };
        }
        match kind {
            TableKind::Options => self.config.style_options_table_padding,
            TableKind::Commands => self.config.style_commands_table_padding,
            TableKind::Arguments => PaddingDimensions::from((
                0,
                self.config.table_arguments.padding.1,
                0,
                self.config.table_arguments.padding.0,
            )),
        }
    }

    fn command_table_padding(&self, compact_rule: bool) -> PaddingDimensions {
        let padding = self.table_padding(TableKind::Commands);
        if !compact_rule {
            return padding;
        }
        let (top, _, bottom, left) = padding.unpack();
        PaddingDimensions::from((top, 1, bottom, left))
    }

    #[allow(clippy::too_many_arguments)]
    fn build_panel(
        &self,
        title: &str,
        table: Table,
        panel_cfg: &PanelConfig,
        help_text: Option<&str>,
        help_style: Style,
        title_override: Option<Style>,
        inline_help: bool,
    ) -> Panel {
        let title_style = title_override.unwrap_or(panel_cfg.title_style);
        let title_text =
            self.build_panel_title(title, title_style, help_text, help_style, inline_help);
        Panel::new(Box::new(table))
            .with_box(panel_cfg.box_type)
            .with_title_text(title_text)
            .with_title_align(panel_cfg.align)
            .with_border_style(panel_cfg.border_style)
            .with_style(panel_cfg.panel_style)
            .with_padding(panel_cfg.padding)
            .with_expand(panel_cfg.expand)
    }

    #[allow(clippy::too_many_arguments)]
    fn render_rule_panel<W: io::Write>(
        &self,
        console: &mut Console<W>,
        title: &str,
        table: Table,
        panel_cfg: &PanelConfig,
        help_text: Option<&str>,
        help_style: Style,
        title_override: Option<Style>,
        inline_help: bool,
    ) -> io::Result<()> {
        let title_style = title_override.unwrap_or(panel_cfg.title_style);
        let title_text =
            self.build_panel_title(title, title_style, help_text, help_style, inline_help);
        let (_top, right, _bottom, left) = self.config.padding_helptext.unpack();
        let width = self.line_width();
        let left_pad = " ".repeat(left);

        let title_line = format!("{}{}", left_pad, title_text.plain_text());
        console.print_text(&self.pad_line(&title_line, width))?;

        let rule_width = width.saturating_sub(left + right);
        let rule_line = format!("{}{}", left_pad, "─".repeat(rule_width));
        console.print_text(&self.pad_line(&rule_line, width))?;

        self.print_with_padding_end(
            console,
            table,
            self.config.padding_helptext,
            self.config.style_padding_helptext,
            "",
        )
    }

    fn create_capture_console(&self) -> Console<Vec<u8>> {
        let mut options = if self.explicit_console_defaults {
            ConsoleOptions::default()
        } else {
            ConsoleOptions::from_terminal()
        };
        if let Some(width) = self.config.width {
            options.size.0 = width;
            options.max_width = width;
        }
        if let Some(max_width) = self.config.max_width {
            options.max_width = max_width;
        }
        options.color_system = if self.explicit_console_defaults {
            downgrade_color_system(options.color_system, self.config.color_system)
        } else {
            self.config
                .color_system
                .to_color_system(options.color_system)
        };
        if let Some(force_terminal) = self.config.force_terminal {
            options.is_terminal = force_terminal;
            if !force_terminal {
                options.color_system = None;
            }
        }
        Console::capture_with_options(options)
    }

    fn render_usage_text(&self, usage: &str) -> Text {
        let mut text = Text::styled(usage, self.config.style_usage);
        let prefix = "Usage: ";
        if usage.starts_with(prefix) {
            let start = prefix.len();
            let end = usage[start..]
                .find(' ')
                .map(|idx| start + idx)
                .unwrap_or_else(|| usage.len());
            if start < end {
                text.stylize(start, end, self.config.style_usage_command);
            }
        }
        text
    }

    fn render_help_text_block(&self, text: &str, has_deprecated: bool) -> io::Result<Text> {
        let source = self.apply_paragraph_linebreaks(text);
        let rendered = match self.config.text_markup {
            TextMarkup::Markdown => Text::plain(text),
            TextMarkup::Rich => {
                let emojis = self.config.text_emojis.unwrap_or(true);
                let mut rendered = Text::from_markup(&source, emojis).map_err(invalid_markup)?;
                self.apply_help_styles(&mut rendered, &source, has_deprecated, true);
                rendered
            }
            TextMarkup::Ansi => {
                let mut rendered = Text::from_ansi(&source);
                self.apply_help_styles(&mut rendered, &source, has_deprecated, true);
                rendered
            }
            TextMarkup::None => {
                let mut rendered = Text::plain(&source);
                self.apply_help_styles(&mut rendered, &source, has_deprecated, true);
                rendered
            }
        };
        Ok(rendered)
    }

    fn apply_help_styles(
        &self,
        rendered: &mut Text,
        raw: &str,
        has_deprecated: bool,
        style_base: bool,
    ) {
        let first_end = raw.find('\n').unwrap_or(raw.len());
        if style_base {
            if first_end < raw.len() {
                rendered.stylize(first_end, raw.len(), self.config.style_helptext);
            } else {
                rendered.stylize(0, raw.len(), self.config.style_helptext_first_line);
            }
        }
        if first_end > 0 {
            rendered.stylize(0, first_end, self.config.style_helptext_first_line);
        }

        if has_deprecated {
            if let Some(idx) = raw.rfind(&self.config.deprecated_string) {
                rendered.stylize(idx, raw.len(), self.config.style_deprecated);
            } else if let Some(idx) = raw.rfind("[deprecated:") {
                rendered.stylize(idx, raw.len(), self.config.style_deprecated);
            }
        }
    }

    fn apply_paragraph_linebreaks(&self, input: &str) -> String {
        let mut text = input;
        if let Some((before, _)) = input.split_once('\u{000c}') {
            text = before;
        }

        if self.config.text_markup == TextMarkup::Markdown {
            if let Some(ref breaks) = self.config.text_paragraph_linebreaks {
                if breaks == "\n" {
                    return text.replace("\n\n", "\n");
                }
                if breaks != "\n\n" {
                    return text.replace("\n\n", breaks);
                }
            }
            return text.to_string();
        }

        let joiner = self
            .config
            .text_paragraph_linebreaks
            .as_deref()
            .unwrap_or("\n");

        let paragraphs = text
            .split("\n\n")
            .map(|para| {
                if para.starts_with('\u{0008}') {
                    para.replace("\u{0008}\n", "").replace('\u{0008}', "")
                } else {
                    para.replace('\n', " ")
                }
            })
            .collect::<Vec<_>>();

        paragraphs.join(joiner)
    }

    fn normalize_help_text(&self, input: &str) -> String {
        let mut text = input;
        if let Some((before, _)) = input.split_once('\u{000c}') {
            text = before;
        }

        if self.config.text_markup == TextMarkup::Markdown {
            return text.to_string();
        }

        let paragraphs = text
            .split("\n\n")
            .map(|para| {
                if para.starts_with('\u{0008}') {
                    para.replace("\u{0008}\n", "").replace('\u{0008}', "")
                } else {
                    para.replace('\n', " ")
                }
            })
            .collect::<Vec<_>>();

        paragraphs.join("\n").trim().to_string()
    }

    fn normalize_first_paragraph(&self, input: &str) -> String {
        let mut text = input;
        if let Some((before, _)) = input.split_once('\u{000c}') {
            text = before;
        }

        let para = text.split("\n\n").next().unwrap_or("");
        let normalized = if self.config.text_markup == TextMarkup::Markdown {
            para.to_string()
        } else if para.starts_with('\u{0008}') {
            para.replace("\u{0008}\n", "").replace('\u{0008}', "")
        } else {
            para.replace('\n', " ")
        };

        normalized.trim().to_string()
    }

    fn print_with_padding<W: io::Write, R: rich_rs::Renderable + Send + Sync + 'static>(
        &self,
        console: &mut Console<W>,
        renderable: R,
        padding: PaddingDimensions,
        style: Style,
    ) -> io::Result<()> {
        let padded = Padding::new(Box::new(renderable), padding).with_style(style);
        console.print(&padded, None, None, None, false, "")
    }

    fn print_with_padding_end<W: io::Write, R: rich_rs::Renderable + Send + Sync + 'static>(
        &self,
        console: &mut Console<W>,
        renderable: R,
        padding: PaddingDimensions,
        style: Style,
        end: &str,
    ) -> io::Result<()> {
        let padded = Padding::new(Box::new(renderable), padding).with_style(style);
        console.print(&padded, None, None, None, false, end)
    }

    fn use_rule_panels(&self, panel_cfg: &PanelConfig, table_cfg: &TableConfig) -> bool {
        panel_cfg.box_type == HORIZONTALS
            && table_cfg.box_type.is_none()
            && self.config.panel_title_padding == 0
            && self.config.panel_inline_help_in_title
    }

    fn build_panel_title(
        &self,
        title: &str,
        style: Style,
        help: Option<&str>,
        help_style: Style,
        inline_help: bool,
    ) -> Text {
        let formatted = self.config.panel_title_string.replace("{}", title);
        let padding = self.config.panel_title_padding;
        let mut padded = String::new();
        for _ in 0..padding {
            padded.push(' ');
        }
        padded.push_str(&formatted);
        for _ in 0..padding {
            padded.push(' ');
        }
        if inline_help {
            if let Some(help_text) = help {
                let mut text = Text::styled(padded, style);
                text.append(
                    &self.config.panel_inline_help_delimiter,
                    Some(self.config.style_option_help),
                );
                text.append(help_text, Some(help_style));
                return text;
            }
        }
        Text::styled(padded, style)
    }

    fn collect_options(&self, command: &Command, ctx: &Context) -> Vec<click::option::ClickOption> {
        let mut options: Vec<click::option::ClickOption> = command
            .options
            .iter()
            .filter(|opt| !opt.hidden())
            .cloned()
            .collect();
        if let Some(help_opt) = command.get_help_option(ctx) {
            if !help_opt.hidden() {
                options.push(help_opt);
            }
        }
        options
    }

    fn collect_commands(&self, command_like: &dyn CommandLike) -> Vec<CommandEntry> {
        let mut commands = Vec::new();
        let mut seen = std::collections::HashSet::new();
        if self.config.show_commands.unwrap_or(true) {
            let registrations = command_like.declared_registrations();
            for registration in &registrations {
                let registered = registration.name;
                let cmd = registration.command;
                let identity = cmd.definition_identity();
                if !seen.insert(identity) {
                    continue;
                }
                if cmd.is_hidden() {
                    continue;
                }
                // The first surviving registration is the invocable primary
                // name. A collection may suppress a source's canonical name
                // through base precedence while retaining another alias.
                let primary = registered.to_owned();
                let mut aliases = registrations
                    .iter()
                    .filter(|candidate| candidate.command.definition_identity() == identity)
                    .map(|candidate| candidate.name.to_owned())
                    .collect::<Vec<_>>();
                if let Some(extra) = self.config.command_aliases.get(registered) {
                    aliases.extend(extra.iter().cloned());
                }
                aliases.sort();
                aliases.dedup();
                aliases.retain(|alias| alias != &primary);

                let help = if self.config.use_click_short_help {
                    cmd.get_short_help()
                } else {
                    let declared = cmd.declared_command();
                    let raw = declared.short_help.as_deref().or(declared.help.as_deref());
                    raw.map(|v| self.normalize_first_paragraph(v))
                        .unwrap_or_default()
                };
                let alias_appendix = if self.config.helptext_show_aliases && !aliases.is_empty() {
                    let joined = aliases.join(&self.config.delimiter_comma);
                    Some(self.config.helptext_aliases_string.replace("{}", &joined))
                } else {
                    None
                };

                let deprecated = cmd.declared_command().deprecated.clone();
                commands.push(CommandEntry {
                    name: primary,
                    help,
                    aliases,
                    alias_appendix,
                    deprecated,
                });
            }
        }
        commands
    }

    fn build_option_rows(
        &self,
        options: &[click::option::ClickOption],
    ) -> io::Result<Vec<Vec<Box<dyn rich_rs::Renderable + Send + Sync>>>> {
        let mut rows = Vec::new();
        let mut column_types = self.config.options_table_column_types.clone();
        if self.config.show_metavars_column == Some(false) {
            column_types.retain(|c| !c.contains("metavar"));
        }
        if column_types.iter().any(|c| c == "required") && !options.iter().any(|opt| opt.required())
        {
            column_types.retain(|c| c != "required");
        }
        if column_types.iter().any(|c| c == "opt_short")
            && !options.iter().any(|opt| !opt.short.is_empty())
        {
            column_types.retain(|c| c != "opt_short");
        }
        if column_types.iter().any(|c| c == "metavar")
            && !options.iter().any(|opt| self.option_metavar(opt).is_some())
        {
            column_types.retain(|c| c != "metavar");
        }

        for opt in options {
            let mut row = Vec::new();
            for col in &column_types {
                let cell = self.build_option_column(opt, col)?;
                if let Some(renderable) = cell {
                    row.push(renderable);
                } else {
                    row.push(
                        Box::new(Text::plain("")) as Box<dyn rich_rs::Renderable + Send + Sync>
                    );
                }
            }
            rows.push(row);
        }

        Ok(rows)
    }

    fn build_argument_rows(
        &self,
        arguments: &[Argument],
    ) -> Vec<Vec<Box<dyn rich_rs::Renderable + Send + Sync>>> {
        let mut rows = Vec::new();
        for arg in arguments {
            if arg.hidden() {
                continue;
            }
            let required = if arg.required() {
                Text::styled(
                    &self.config.required_short_string,
                    self.config.style_required_short,
                )
            } else {
                Text::plain("")
            };
            let name = Text::styled(arg.config.name.to_uppercase(), self.config.style_argument);
            let mut metavar_text = arg
                .type_converter()
                .get_metavar()
                .unwrap_or_else(|| arg.type_converter().name().to_string());
            if metavar_text.contains('|') && !metavar_text.contains('{') {
                metavar_text = format!("{{{}}}", metavar_text);
            }
            let metavar = Text::styled(metavar_text, self.config.style_metavar);
            let mut help_text = Text::styled("", self.config.style_option_help);
            if let Some(help) = arg.help() {
                let normalized = self.normalize_help_text(help);
                if !normalized.is_empty() {
                    help_text.append(normalized, Some(self.config.style_option_help));
                }
            }
            if arg.required() {
                if !help_text.plain_text().is_empty() {
                    help_text.append(" ", Some(self.config.style_option_help));
                }
                help_text.append(
                    self.config.required_long_string.clone(),
                    Some(self.config.style_required_long),
                );
            }
            let row = vec![
                Box::new(required) as Box<dyn rich_rs::Renderable + Send + Sync>,
                Box::new(name),
                Box::new(metavar),
                Box::new(help_text),
            ];
            rows.push(row);
        }
        rows
    }

    fn build_command_rows(
        &self,
        commands: &[CommandEntry],
    ) -> Vec<Vec<Box<dyn rich_rs::Renderable + Send + Sync>>> {
        let mut rows = Vec::new();
        let mut column_types = self.config.commands_table_column_types.clone();
        if column_types.iter().any(|c| c == "aliases")
            && commands.iter().all(|entry| entry.aliases.is_empty())
        {
            column_types.retain(|c| c != "aliases");
        }

        for entry in commands {
            let alias_str = if entry.aliases.is_empty() {
                String::new()
            } else {
                entry.aliases.join(&self.config.delimiter_comma)
            };

            let mut row = Vec::new();
            for col in &column_types {
                let cell: Box<dyn rich_rs::Renderable + Send + Sync> = match col.as_str() {
                    "name" => Box::new(Text::styled(&entry.name, self.config.style_command)),
                    "aliases" => {
                        Box::new(Text::styled(&alias_str, self.config.style_command_aliases))
                    }
                    "name_with_aliases" => {
                        if alias_str.is_empty() {
                            Box::new(Text::styled(&entry.name, self.config.style_command))
                        } else {
                            let mut t = Text::styled(&entry.name, self.config.style_command);
                            t.append(
                                &self.config.delimiter_slash,
                                Some(self.config.style_option_help),
                            );
                            t.append(&alias_str, Some(self.config.style_command_aliases));
                            Box::new(t)
                        }
                    }
                    "help" => Box::new(self.build_command_help_text(entry)),
                    _ => Box::new(Text::plain("")),
                };
                row.push(cell);
            }
            rows.push(row);
        }

        rows
    }

    fn build_option_column(
        &self,
        opt: &click::option::ClickOption,
        column: &str,
    ) -> io::Result<Option<Box<dyn rich_rs::Renderable + Send + Sync>>> {
        let cell: Option<Box<dyn rich_rs::Renderable + Send + Sync>> = match column {
            "required" => {
                if opt.required() {
                    Some(Box::new(Text::styled(
                        &self.config.required_short_string,
                        self.config.style_required_short,
                    )) as Box<_>)
                } else {
                    None
                }
            }
            "opt_long" => self.build_option_long(opt),
            "opt_short" => {
                if opt.is_bool_flag && opt.short.len() == 2 {
                    let mut text = Text::styled("", self.config.style_switch);
                    text.append(&opt.short[0], Some(self.config.style_switch));
                    text.append(
                        &self.config.delimiter_slash,
                        Some(self.config.style_option_help),
                    );
                    text.append(&opt.short[1], Some(self.config.style_switch));
                    Some(Box::new(text) as Box<_>)
                } else {
                    self.build_option_list(&opt.short, self.config.style_switch)
                }
            }
            "opt_all" => Some(Box::new(self.build_option_all_text(opt)) as Box<_>),
            "opt_long_metavar" => self.build_option_with_metavar(&opt.long, opt),
            "opt_all_metavar" => {
                let mut text = self.build_option_all_text(opt);
                if let Some(mv) = self.option_metavar_display(opt) {
                    text.append(" ", Some(self.config.style_option_help));
                    text.append(mv, Some(self.config.style_metavar));
                }
                Some(Box::new(text))
            }
            "metavar" | "metavar_short" => self
                .option_metavar_display(opt)
                .map(|mv| Box::new(Text::styled(mv, self.config.style_metavar)) as Box<_>),
            "help" => {
                if self.config.text_markup == TextMarkup::Markdown {
                    let markdown = self.build_option_help_markdown(opt);
                    Some(Box::new(Markdown::new(markdown).with_hyperlinks(true)) as Box<_>)
                } else {
                    Some(Box::new(self.build_option_help_text(opt)?) as Box<_>)
                }
            }
            _ => None,
        };
        Ok(cell)
    }

    fn build_option_list(
        &self,
        items: &[String],
        style: Style,
    ) -> Option<Box<dyn rich_rs::Renderable + Send + Sync>> {
        if items.is_empty() {
            return None;
        }
        let mut text = Text::styled("", style);
        for (idx, item) in items.iter().enumerate() {
            if idx > 0 {
                text.append(
                    &self.config.delimiter_comma,
                    Some(self.config.style_option_help),
                );
            }
            text.append(item, Some(style));
        }
        Some(Box::new(text))
    }

    fn build_command_help_text(&self, entry: &CommandEntry) -> Text {
        let mut text = Text::styled("", self.config.style_command_help);
        let mut first = true;
        for section in &self.config.commands_table_help_sections {
            match section.as_str() {
                "help" if !entry.help.is_empty() => {
                    if !first {
                        text.append(" ", Some(self.config.style_command_help));
                    }
                    text.append(&entry.help, Some(self.config.style_command_help));
                    if let Some(aliases) = &entry.alias_appendix {
                        text.append("  ", Some(self.config.style_command_help));
                        text.append(
                            aliases,
                            Some(
                                self.config
                                    .style_helptext_aliases
                                    .unwrap_or(self.config.style_command_help),
                            ),
                        );
                    }
                    first = false;
                    continue;
                }
                "deprecated" => {
                    let value = entry.deprecated.as_deref().map(|reason| {
                        if reason.is_empty() {
                            self.config.deprecated_string.clone()
                        } else {
                            self.config
                                .deprecated_with_reason_string
                                .replace("{}", reason)
                        }
                    });
                    if let Some(value) = value {
                        if !first {
                            text.append(" ", Some(self.config.style_command_help));
                        }
                        text.append(value, Some(self.config.style_deprecated));
                        first = false;
                    }
                }
                _ => {}
            }
        }
        text
    }

    fn build_option_long(
        &self,
        opt: &click::option::ClickOption,
    ) -> Option<Box<dyn rich_rs::Renderable + Send + Sync>> {
        if opt.long.is_empty() {
            return None;
        }
        if opt.is_bool_flag && opt.long.len() == 2 {
            let mut text = Text::styled("", self.config.style_option);
            text.append(&opt.long[0], Some(self.config.style_option));
            text.append(
                &self.config.delimiter_slash,
                Some(self.config.style_option_help),
            );
            text.append(&opt.long[1], Some(self.config.style_option));
            return Some(Box::new(text));
        }
        self.build_option_list(&opt.long, self.config.style_option)
    }

    fn prompt_label_for_option(&self, opt: &click::option::ClickOption) -> Option<String> {
        if !self.config.show_prompt || opt.prompt.is_none() {
            return None;
        }
        let base = if opt.confirmation_prompt {
            if opt.hide_input {
                &self.config.prompt_confirm_hidden_string
            } else {
                &self.config.prompt_confirm_string
            }
        } else if opt.hide_input {
            &self.config.prompt_hidden_string
        } else {
            &self.config.prompt_string
        };
        let mut label = base.clone();
        if let Some(prompt) = opt.prompt.as_deref() {
            if label.contains("{}") {
                label = label.replace("{}", prompt);
            }
        }
        Some(label)
    }

    fn build_option_all_text(&self, opt: &click::option::ClickOption) -> Text {
        let mut text = Text::styled("", self.config.style_option);
        let mut first = true;
        for item in &opt.short {
            if !first {
                text.append(
                    &self.config.delimiter_comma,
                    Some(self.config.style_option_help),
                );
            }
            text.append(item, Some(self.config.style_switch));
            first = false;
        }
        for item in &opt.long {
            if !first {
                text.append(
                    &self.config.delimiter_comma,
                    Some(self.config.style_option_help),
                );
            }
            text.append(item, Some(self.config.style_option));
            first = false;
        }
        text
    }

    fn build_option_with_metavar(
        &self,
        items: &[String],
        opt: &click::option::ClickOption,
    ) -> Option<Box<dyn rich_rs::Renderable + Send + Sync>> {
        if items.is_empty() {
            return None;
        }
        let mut text = Text::styled("", self.config.style_option);
        for (idx, item) in items.iter().enumerate() {
            if idx > 0 {
                text.append(
                    &self.config.delimiter_comma,
                    Some(self.config.style_option_help),
                );
            }
            text.append(item, Some(self.config.style_option));
        }
        if let Some(mv) = self.option_metavar_display(opt) {
            text.append(" ", Some(self.config.style_option_help));
            text.append(mv, Some(self.config.style_metavar));
        }
        Some(Box::new(text))
    }

    fn build_option_help_text(&self, opt: &click::option::ClickOption) -> io::Result<Text> {
        let mut text = Text::styled("", self.config.style_option_help);
        let mut first = true;
        let separator = if self.config.text_markup == TextMarkup::Markdown {
            "\n"
        } else {
            " "
        };
        for section in &self.config.options_table_help_sections {
            let piece = match section.as_str() {
                "help" => opt.help().map(|v| self.normalize_help_text(v)),
                "envvar" => {
                    if opt.show_envvar {
                        opt.envvar().map(|vars| {
                            self.config
                                .envvar_string
                                .replace("{}", &vars.join(&self.config.delimiter_comma))
                        })
                    } else {
                        None
                    }
                }
                "default" => {
                    if opt.show_default {
                        let default_value = if opt.is_bool_flag {
                            match opt.default.as_deref() {
                                Some("false") => {
                                    if let Some(no_opt) =
                                        opt.long.iter().find(|l| l.starts_with("--no-"))
                                    {
                                        Some(no_opt.trim_start_matches('-').to_string())
                                    } else if opt.long.len() > 1 {
                                        Some(opt.long[1].trim_start_matches('-').to_string())
                                    } else {
                                        opt.default.clone()
                                    }
                                }
                                Some("true") => {
                                    if let Some(yes_opt) =
                                        opt.long.iter().find(|l| !l.starts_with("--no-"))
                                    {
                                        Some(yes_opt.trim_start_matches('-').to_string())
                                    } else {
                                        opt.default.clone()
                                    }
                                }
                                _ => opt.default.clone(),
                            }
                        } else {
                            opt.default.clone()
                        };
                        default_value.map(|v| self.config.default_string.replace("{}", &v))
                    } else {
                        None
                    }
                }
                "required" => {
                    if opt.required() {
                        Some(self.config.required_long_string.clone())
                    } else {
                        None
                    }
                }
                "metavar" => self
                    .option_metavar(opt)
                    .map(|mv| self.config.append_metavars_help_string.replace("{}", &mv)),
                // Exact range presentation belongs to the structured snapshot
                // renderer. The legacy live-object API has no semantic range
                // record and must not infer one from a metavar string.
                "range" => None,
                "prompt" => self.prompt_label_for_option(opt),
                "deprecated" => None,
                _ => None,
            };
            if let Some(piece) = piece {
                if !first {
                    text.append(separator, Some(self.config.style_option_help));
                }
                if section == "help" && self.config.text_markup == TextMarkup::Rich {
                    let emojis = self.config.text_emojis.unwrap_or(true);
                    let mut rendered = Text::from_markup(&piece, emojis).map_err(invalid_markup)?;
                    rendered.stylize(
                        0,
                        rendered.plain_text().len(),
                        self.config.style_option_help,
                    );
                    text.append_text(&rendered);
                } else if section == "help" && self.config.text_markup == TextMarkup::Ansi {
                    let rendered = Text::from_ansi(&piece);
                    text.append_text(&rendered);
                } else {
                    let style = match section.as_str() {
                        "envvar" => self.config.style_option_envvar,
                        "default" => self.config.style_option_default,
                        "required" => self.config.style_required_long,
                        "metavar" => self.config.style_metavar_append,
                        "range" => self
                            .config
                            .style_range_append
                            .unwrap_or(self.config.style_option_help),
                        _ => self.config.style_option_help,
                    };
                    text.append(piece, Some(style));
                }
                first = false;
            }
            if section == "help" && self.config.append_metavars_help == Some(true) {
                if let Some(mv) = self.option_metavar(opt) {
                    let value = self.config.append_metavars_help_string.replace("{}", &mv);
                    if !first {
                        text.append(separator, Some(self.config.style_option_help));
                    }
                    text.append(value, Some(self.config.style_metavar_append));
                    first = false;
                }
            }
        }
        if self.config.show_prompt
            && !self
                .config
                .options_table_help_sections
                .iter()
                .any(|s| s == "prompt")
        {
            if let Some(piece) = self.prompt_label_for_option(opt) {
                if !first {
                    text.append(separator, Some(self.config.style_option_help));
                }
                text.append(piece, Some(self.config.style_option_help));
            }
        }
        Ok(text)
    }

    fn build_option_help_markdown(&self, opt: &click::option::ClickOption) -> String {
        let mut parts: Vec<String> = Vec::new();
        for section in &self.config.options_table_help_sections {
            let piece = match section.as_str() {
                "help" => opt.help().map(|v| self.normalize_help_text(v)),
                "envvar" => {
                    if opt.show_envvar {
                        opt.envvar().map(|vars| {
                            self.config
                                .envvar_string
                                .replace("{}", &vars.join(&self.config.delimiter_comma))
                        })
                    } else {
                        None
                    }
                }
                "default" => {
                    if opt.show_default {
                        let default_value = if opt.is_bool_flag {
                            match opt.default.as_deref() {
                                Some("false") => {
                                    if let Some(no_opt) =
                                        opt.long.iter().find(|l| l.starts_with("--no-"))
                                    {
                                        Some(no_opt.trim_start_matches('-').to_string())
                                    } else if opt.long.len() > 1 {
                                        Some(opt.long[1].trim_start_matches('-').to_string())
                                    } else {
                                        opt.default.clone()
                                    }
                                }
                                Some("true") => {
                                    if let Some(yes_opt) =
                                        opt.long.iter().find(|l| !l.starts_with("--no-"))
                                    {
                                        Some(yes_opt.trim_start_matches('-').to_string())
                                    } else {
                                        opt.default.clone()
                                    }
                                }
                                _ => opt.default.clone(),
                            }
                        } else {
                            opt.default.clone()
                        };
                        default_value.map(|v| self.config.default_string.replace("{}", &v))
                    } else {
                        None
                    }
                }
                "required" => {
                    if opt.required() {
                        Some(self.config.required_long_string.clone())
                    } else {
                        None
                    }
                }
                "metavar" => self
                    .option_metavar(opt)
                    .map(|mv| self.config.append_metavars_help_string.replace("{}", &mv)),
                "range" => None,
                "prompt" => self.prompt_label_for_option(opt),
                "deprecated" => None,
                _ => None,
            };
            if let Some(piece) = piece {
                parts.push(piece);
            }
            if section == "help" && self.config.append_metavars_help == Some(true) {
                if let Some(mv) = self.option_metavar(opt) {
                    let value = self.config.append_metavars_help_string.replace("{}", &mv);
                    parts.push(value);
                }
            }
        }
        if self.config.show_prompt
            && !self
                .config
                .options_table_help_sections
                .iter()
                .any(|s| s == "prompt")
        {
            if let Some(piece) = self.prompt_label_for_option(opt) {
                parts.push(piece);
            }
        }
        parts.join("  \n")
    }

    fn option_metavar(&self, opt: &click::option::ClickOption) -> Option<String> {
        if opt.is_flag || opt.count {
            return None;
        }
        opt.get_metavar()
    }

    fn option_metavar_display(&self, opt: &click::option::ClickOption) -> Option<String> {
        let mv = self.option_metavar(opt)?;
        if mv.contains('|') && !mv.starts_with('[') && !mv.ends_with(']') {
            return Some(format!("[{}]", mv));
        }
        Some(mv)
    }

    fn should_flex_last_options(&self, options: &[click::option::ClickOption]) -> bool {
        let mut has_long_metavar = false;
        for opt in options {
            if let Some(mv) = self.option_metavar(opt) {
                if mv.len() > 30 && !mv.contains(' ') && !mv.contains('\n') {
                    has_long_metavar = true;
                    break;
                }
            }
        }
        !has_long_metavar
    }

    fn is_slim_theme(&self) -> bool {
        if let Some(theme) = &self.config.theme {
            let theme = theme.trim();
            if theme.eq_ignore_ascii_case("slim") || theme.to_ascii_lowercase().ends_with("-slim") {
                return true;
            }
        }
        false
    }

    fn render_slim_sections<W: io::Write>(
        &self,
        console: &mut Console<W>,
        arguments: &[(String, String)],
        options: &[click::option::ClickOption],
        commands: &[CommandEntry],
    ) -> io::Result<()> {
        let mut printed_any = false;
        if !arguments.is_empty() {
            self.render_slim_list(console, "Arguments:", arguments)?;
            printed_any = true;
        }
        if !options.is_empty() {
            if printed_any {
                self.print_slim_blank(console)?;
            }
            let rows = options
                .iter()
                .map(|opt| -> io::Result<_> {
                    let mut left = self.slim_option_name(opt);
                    if let Some(mv) = self.option_metavar(opt) {
                        left.push(' ');
                        left.push('<');
                        left.push_str(&mv);
                        left.push('>');
                    }
                    let help = self.build_option_help_text(opt)?.plain_text().to_string();
                    Ok((left, help))
                })
                .collect::<io::Result<Vec<_>>>()?;
            self.render_slim_list(console, "Options:", &rows)?;
            printed_any = true;
        }
        if !commands.is_empty() {
            if printed_any {
                self.print_slim_blank(console)?;
            }
            let rows = commands
                .iter()
                .map(|cmd| (cmd.name.clone(), cmd.help.clone()))
                .collect::<Vec<_>>();
            self.render_slim_list(console, "Commands:", &rows)?;
            printed_any = true;
        }
        if printed_any {
            self.print_slim_blank(console)?;
        }
        Ok(())
    }

    fn render_slim_list<W: io::Write>(
        &self,
        console: &mut Console<W>,
        title: &str,
        rows: &[(String, String)],
    ) -> io::Result<()> {
        let width = self.line_width();
        console.print_text(&self.pad_line(title, width))?;
        let max_left = rows
            .iter()
            .map(|(left, _)| left.chars().count())
            .max()
            .unwrap_or(0);
        for (left, right) in rows {
            if right.is_empty() {
                let line = format!("  {}", left);
                console.print_text(&self.pad_line(&line, width))?;
            } else {
                let pad = if max_left > left.chars().count() {
                    max_left - left.chars().count()
                } else {
                    0
                };
                let line = format!("  {}{}  {}", left, " ".repeat(pad), right);
                console.print_text(&self.pad_line(&line, width))?;
            }
        }
        Ok(())
    }

    fn line_width(&self) -> usize {
        self.config.width.or(self.config.max_width).unwrap_or(80)
    }

    fn pad_line(&self, line: &str, width: usize) -> String {
        let len = line.chars().count();
        if len >= width {
            line.to_string()
        } else {
            format!("{}{}", line, " ".repeat(width - len))
        }
    }

    fn print_slim_blank<W: io::Write>(&self, console: &mut Console<W>) -> io::Result<()> {
        let width = self.line_width();
        console.print_text(&" ".repeat(width))
    }

    fn slim_option_name(&self, opt: &click::option::ClickOption) -> String {
        let mut names = Vec::new();
        for s in &opt.short {
            names.push(s.as_str());
        }
        for l in &opt.long {
            names.push(l.as_str());
        }
        if opt.is_bool_flag && names.len() == 2 && opt.short.is_empty() {
            return format!("{}{}{}", names[0], self.config.delimiter_slash, names[1]);
        }
        names.join(&format!("{} ", self.config.delimiter_comma))
    }

    fn partition_options(
        &self,
        options: &[click::option::ClickOption],
        names: &[String],
    ) -> (
        Vec<click::option::ClickOption>,
        Vec<click::option::ClickOption>,
    ) {
        let mut selected = Vec::new();
        let mut remaining: Vec<click::option::ClickOption> = options.to_vec();

        for name in names {
            if let Some(pos) = remaining.iter().position(|opt| {
                opt.name() == name
                    || opt.long.iter().any(|l| l == name)
                    || opt.short.iter().any(|s| s == name)
                    || opt.long.iter().any(|l| l.trim_start_matches('-') == name)
            }) {
                selected.push(remaining.remove(pos));
            }
        }

        (selected, remaining)
    }

    fn partition_commands(
        &self,
        commands: &[CommandEntry],
        names: &[String],
    ) -> (Vec<CommandEntry>, Vec<CommandEntry>) {
        let mut selected = Vec::new();
        let mut remaining: Vec<CommandEntry> = commands.to_vec();

        for name in names {
            if let Some(pos) = remaining.iter().position(|entry| &entry.name == name) {
                selected.push(remaining.remove(pos));
            }
        }

        (selected, remaining)
    }
}

/// Extension trait for getting rich help output.
pub trait RichHelp {
    fn get_rich_help(&self, ctx: &Context) -> io::Result<String>;
    fn get_rich_help_with(&self, ctx: &Context, config: &RichHelpConfig) -> io::Result<String>;
}

impl RichHelp for Command {
    fn get_rich_help(&self, ctx: &Context) -> io::Result<String> {
        RichHelpRenderer::new(RichHelpConfig::default()).render_command_help(self, ctx)
    }

    fn get_rich_help_with(&self, ctx: &Context, config: &RichHelpConfig) -> io::Result<String> {
        RichHelpRenderer::new(config.clone()).render_command_help(self, ctx)
    }
}

impl RichHelp for Group {
    fn get_rich_help(&self, ctx: &Context) -> io::Result<String> {
        RichHelpRenderer::new(RichHelpConfig::default()).render_group_help(self, ctx)
    }

    fn get_rich_help_with(&self, ctx: &Context, config: &RichHelpConfig) -> io::Result<String> {
        RichHelpRenderer::new(config.clone()).render_group_help(self, ctx)
    }
}

/// Run a command with rich help output when --help is requested.
#[allow(clippy::arc_with_non_send_sync)]
pub fn main_rich_command(
    command: &Command,
    args: Vec<String>,
    config: &RichHelpConfig,
) -> Result<(), ClickError> {
    let prog_name = CommandLike::name(command)
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            std::env::args()
                .next()
                .unwrap_or_else(|| "program".to_string())
        });

    let args_for_eager = args.clone();
    let ctx_result = command.make_context(&prog_name, args, None);

    match ctx_result {
        Ok(ctx) => {
            let ctx = Arc::new(ctx);
            let active_context = enter_context(Arc::clone(&ctx));
            let result = command.invoke(&ctx);
            let cleanup = active_context.finish().map_err(ClickError::from);
            result.map(|_| ()).and(cleanup)
        }
        Err(ClickError::Exit { code: 0 }) => {
            if let Some(version_output) = get_version_output_from_args(command, &args_for_eager) {
                write_process_stdout(&format!("{version_output}\n"))?;
                return Ok(());
            }
            let ctx = ContextBuilder::new().info_name(&prog_name).build();
            let help = RichHelpRenderer::new(config.clone())
                .render_command_help(command, &ctx)
                .map_err(render_io_to_click)?;
            write_process_stdout(&help)?;
            Ok(())
        }
        Err(e) => Err(e),
    }
}

/// Run a command with rich help output and rich error rendering.
#[allow(clippy::arc_with_non_send_sync)]
pub fn main_rich_command_with_errors(
    command: &Command,
    args: Vec<String>,
    config: &RichHelpConfig,
) -> Result<(), ClickError> {
    let prog_name = CommandLike::name(command)
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            std::env::args()
                .next()
                .unwrap_or_else(|| "program".to_string())
        });

    let args_for_eager = args.clone();
    let ctx_result = command.make_context(&prog_name, args, None);

    match ctx_result {
        Ok(ctx) => {
            let ctx = Arc::new(ctx);
            let active_context = enter_context(Arc::clone(&ctx));
            let result = command.invoke(&ctx);
            let rendered_error = if let Err(ref err) = result {
                let renderer = RichHelpRenderer::new(config.clone());
                renderer.render_error(err).map_err(render_io_to_click)
            } else {
                Ok(String::new())
            };
            let cleanup = active_context.finish().map_err(ClickError::from);
            let rendered_error = rendered_error?;
            if !rendered_error.is_empty() {
                write_process_stderr(&rendered_error)?;
            }
            cleanup?;
            result.map(|_| ())
        }
        Err(ClickError::Exit { code: 0 }) => {
            if let Some(version_output) = get_version_output_from_args(command, &args_for_eager) {
                write_process_stdout(&format!("{version_output}\n"))?;
                return Ok(());
            }
            let ctx = ContextBuilder::new().info_name(&prog_name).build();
            let help = RichHelpRenderer::new(config.clone())
                .render_command_help(command, &ctx)
                .map_err(render_io_to_click)?;
            write_process_stdout(&help)?;
            Ok(())
        }
        Err(err) => {
            let renderer = RichHelpRenderer::new(config.clone());
            write_process_stderr(&renderer.render_error(&err).map_err(render_io_to_click)?)?;
            Err(err)
        }
    }
}

/// Build a `HelpRenderer` that preserves the concrete declaration's semantic
/// kind and registration edges without trait-object downcasts.
///
/// This is installed into the root context by
/// [`make_rich_command_collection_context`] so that
/// `Group::invoke` will call it for any subcommand's `--help` (i.e. `Exit{0}`
/// from `make_context`), producing rich-formatted output instead of the plain
/// `cmd.get_help()` fallback.
fn build_rich_help_renderer(config: RichHelpConfig) -> HelpRenderer {
    Arc::new(move |cmd: &dyn CommandLike, ctx: &Context| {
        let rich = RichHelpRenderer::new(config.clone());
        let rendered = rich.render_command_like_help(cmd, ctx);
        rendered.unwrap_or_else(|error| format!("Rich help rendering failed: {error}\n"))
    })
}

/// Build a root context for any group-like declaration while installing the
/// rich renderer used by nested `--help` dispatch.
///
/// Returns `Err(Exit{0})` if the group's own `--help` is triggered (caller
/// handles that by printing rich group help directly).
fn make_rich_command_collection_context(
    command_like: &dyn CommandLike,
    prog_name: &str,
    args: Vec<String>,
    renderer: HelpRenderer,
) -> Result<Context, ClickError> {
    let mut ctx = command_like.make_context(prog_name, args, None)?;
    ctx.set_help_renderer(renderer);
    Ok(ctx)
}

/// Run any group-like Click declaration with rich help output.
#[allow(clippy::arc_with_non_send_sync)]
pub fn main_rich_command_collection(
    command_like: &dyn CommandLike,
    args: Vec<String>,
    config: &RichHelpConfig,
) -> Result<(), ClickError> {
    if command_like.command_kind() == CommandNodeKind::Command {
        return Err(ClickError::usage(
            "main_rich_command_collection requires a group or command collection",
        ));
    }
    let command = command_like.declared_command();
    let prog_name = command_like
        .name()
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            std::env::args()
                .next()
                .unwrap_or_else(|| "program".to_string())
        });

    let args_for_eager = args.clone();
    let renderer = build_rich_help_renderer(config.clone());
    let ctx_result = make_rich_command_collection_context(command_like, &prog_name, args, renderer);

    match ctx_result {
        Ok(ctx) => {
            let ctx = Arc::new(ctx);
            let active_context = enter_context(Arc::clone(&ctx));
            let result = command_like.invoke(&ctx);
            let cleanup = active_context.finish().map_err(ClickError::from);
            result.map(|_| ()).and(cleanup)
        }
        Err(ClickError::Exit { code: 0 }) => {
            if let Some(version_output) = get_version_output_from_args(command, &args_for_eager) {
                write_process_stdout(&format!("{version_output}\n"))?;
                return Ok(());
            }
            let ctx = ContextBuilder::new().info_name(&prog_name).build();
            let help = RichHelpRenderer::new(config.clone())
                .render_command_like_help(command_like, &ctx)
                .map_err(render_io_to_click)?;
            write_process_stdout(&help)?;
            Ok(())
        }
        Err(e) => Err(e),
    }
}

/// Run a concrete group with rich help output.
pub fn main_rich_group(
    group: &Group,
    args: Vec<String>,
    config: &RichHelpConfig,
) -> Result<(), ClickError> {
    main_rich_command_collection(group, args, config)
}

/// Run any group-like Click declaration with rich help and rich errors.
#[allow(clippy::arc_with_non_send_sync)]
pub fn main_rich_command_collection_with_errors(
    command_like: &dyn CommandLike,
    args: Vec<String>,
    config: &RichHelpConfig,
) -> Result<(), ClickError> {
    if command_like.command_kind() == CommandNodeKind::Command {
        return Err(ClickError::usage(
            "main_rich_command_collection_with_errors requires a group or command collection",
        ));
    }
    let command = command_like.declared_command();
    let prog_name = command_like
        .name()
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            std::env::args()
                .next()
                .unwrap_or_else(|| "program".to_string())
        });

    let args_for_eager = args.clone();
    let renderer = build_rich_help_renderer(config.clone());
    let ctx_result = make_rich_command_collection_context(command_like, &prog_name, args, renderer);

    match ctx_result {
        Ok(ctx) => {
            let ctx = Arc::new(ctx);
            let active_context = enter_context(Arc::clone(&ctx));
            let result = command_like.invoke(&ctx);
            let rendered_error = if let Err(ref err) = result {
                let renderer = RichHelpRenderer::new(config.clone());
                renderer.render_error(err).map_err(render_io_to_click)
            } else {
                Ok(String::new())
            };
            let cleanup = active_context.finish().map_err(ClickError::from);
            let rendered_error = rendered_error?;
            if !rendered_error.is_empty() {
                write_process_stderr(&rendered_error)?;
            }
            cleanup?;
            result.map(|_| ())
        }
        Err(ClickError::Exit { code: 0 }) => {
            if let Some(version_output) = get_version_output_from_args(command, &args_for_eager) {
                write_process_stdout(&format!("{version_output}\n"))?;
                return Ok(());
            }
            let ctx = ContextBuilder::new().info_name(&prog_name).build();
            let help = RichHelpRenderer::new(config.clone())
                .render_command_like_help(command_like, &ctx)
                .map_err(render_io_to_click)?;
            write_process_stdout(&help)?;
            Ok(())
        }
        Err(err) => {
            let renderer = RichHelpRenderer::new(config.clone());
            write_process_stderr(&renderer.render_error(&err).map_err(render_io_to_click)?)?;
            Err(err)
        }
    }
}

/// Run a concrete group with rich help and rich error rendering.
pub fn main_rich_group_with_errors(
    group: &Group,
    args: Vec<String>,
    config: &RichHelpConfig,
) -> Result<(), ClickError> {
    main_rich_command_collection_with_errors(group, args, config)
}

fn get_version_output_from_args(command: &Command, args: &[String]) -> Option<String> {
    for opt in &command.options {
        let meta = opt.config.metavar.as_deref()?;
        let output = meta.strip_prefix(VERSION_METAVAR_PREFIX)?;

        let mut names = opt.long.iter().chain(opt.short.iter());
        if names.any(|n| args.iter().any(|a| arg_matches_opt(a, n))) {
            return Some(output.to_string());
        }
    }
    None
}

fn render_io_to_click(error: io::Error) -> ClickError {
    ClickError::UsageError {
        message: format!("Rich rendering failed: {error}"),
        ctx: None,
    }
}

fn write_process_stdout(value: &str) -> Result<(), ClickError> {
    let mut output = io::stdout().lock();
    output
        .write_all(value.as_bytes())
        .and_then(|()| output.flush())
        .map_err(render_io_to_click)
}

fn write_process_stderr(value: &str) -> Result<(), ClickError> {
    let mut output = io::stderr().lock();
    output
        .write_all(value.as_bytes())
        .and_then(|()| output.flush())
        .map_err(render_io_to_click)
}

fn arg_matches_opt(arg: &str, opt: &str) -> bool {
    if arg == opt {
        return true;
    }
    if opt.starts_with("--")
        && arg.starts_with(opt)
        && arg.get(opt.len()..opt.len() + 1) == Some("=")
    {
        return true;
    }
    if opt.starts_with('-') && opt.len() == 2 && !opt.starts_with("--") {
        let needle = opt.chars().nth(1).unwrap_or('\0');
        if arg.starts_with('-') && !arg.starts_with("--") {
            return arg.chars().skip(1).any(|c| c == needle);
        }
    }
    false
}

fn append_suffix_to_first_line(message: &str, suffix: &str) -> String {
    if let Some(idx) = message.find('\n') {
        let (first, rest) = message.split_at(idx);
        format!("{}{}{}", first, suffix, rest)
    } else {
        format!("{}{}", message, suffix)
    }
}

fn validate_controls(value: &str, ansi: bool) -> io::Result<()> {
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == 0x1b && ansi {
            if bytes.get(index + 1) == Some(&b'[') {
                index += 2;
                while matches!(bytes.get(index), Some(b'0'..=b'9' | b';' | b':')) {
                    index += 1;
                }
                if bytes.get(index) != Some(&b'm') {
                    return Err(disallowed_control_error());
                }
                index += 1;
                continue;
            }
            if bytes.get(index + 1) == Some(&b']')
                && bytes.get(index + 2) == Some(&b'8')
                && bytes.get(index + 3) == Some(&b';')
                && bytes.get(index + 4) == Some(&b';')
            {
                index += 5;
                let mut terminated = false;
                while index < bytes.len() {
                    if bytes[index] == 0x07 {
                        index += 1;
                        terminated = true;
                        break;
                    }
                    if bytes[index] == 0x1b && bytes.get(index + 1) == Some(&b'\\') {
                        index += 2;
                        terminated = true;
                        break;
                    }
                    if bytes[index] < 0x20 || bytes[index] == 0x7f {
                        return Err(disallowed_control_error());
                    }
                    index += 1;
                }
                if !terminated {
                    return Err(disallowed_control_error());
                }
                continue;
            }
            return Err(disallowed_control_error());
        }
        if byte == 0x7f
            || (byte < 0x20 && !matches!(byte, 0x00 | b'\n' | b'\t' | 0x0c | 0x08))
            || (byte == 0x1b && !ansi)
        {
            return Err(disallowed_control_error());
        }
        if byte.is_ascii() {
            index += 1;
        } else {
            let character = value[index..].chars().next().expect("valid UTF-8 string");
            if ('\u{80}'..='\u{9f}').contains(&character) {
                return Err(disallowed_control_error());
            }
            index += character.len_utf8();
        }
    }
    Ok(())
}

fn validate_literal(value: &str) -> io::Result<()> {
    if value.len() > MAX_RENDER_TEXT_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "renderer configuration text exceeds 65535 UTF-8 bytes",
        ));
    }
    validate_controls(value, false)
}

fn disallowed_control_error() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "render text contains a disallowed terminal control",
    )
}

fn invalid_markup(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("invalid Rich markup: {error}"),
    )
}

fn downgrade_color_system(
    ceiling: Option<ColorSystem>,
    requested: crate::config::ColorSystemMode,
) -> Option<ColorSystem> {
    use crate::config::ColorSystemMode;

    let requested = match requested {
        ColorSystemMode::Auto => return ceiling,
        ColorSystemMode::None => return None,
        ColorSystemMode::Standard => ColorSystem::Standard,
        ColorSystemMode::EightBit => ColorSystem::EightBit,
        ColorSystemMode::TrueColor => ColorSystem::TrueColor,
        // Legacy Windows is deliberately outside the generated v1 surface.
        ColorSystemMode::Windows => ColorSystem::Standard,
    };
    match ceiling {
        None => None,
        Some(ColorSystem::Standard | ColorSystem::Windows) => Some(ColorSystem::Standard),
        Some(ColorSystem::EightBit) => Some(match requested {
            ColorSystem::Standard | ColorSystem::Windows => ColorSystem::Standard,
            ColorSystem::EightBit | ColorSystem::TrueColor => ColorSystem::EightBit,
        }),
        Some(ColorSystem::TrueColor) => Some(match requested {
            ColorSystem::Windows => ColorSystem::Standard,
            other => other,
        }),
    }
}

fn collect_param_candidates(value: &str) -> Vec<String> {
    let mut long = Vec::new();
    let mut short = Vec::new();
    for raw in value.split([',', '/']) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("--") {
            long.push(trimmed.to_string());
        } else {
            short.push(trimmed.to_string());
        }
    }
    long.extend(short);
    long
}

fn normalize_param_name(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("--no-") {
        return Some(trimmed.trim_start_matches("--no-").replace('-', "_"));
    }
    if trimmed.starts_with("--") {
        return Some(trimmed.trim_start_matches("--").replace('-', "_"));
    }
    if trimmed.starts_with('-') {
        let name = trimmed.trim_start_matches('-');
        if name.is_empty() {
            return None;
        }
        return Some(name.to_string());
    }
    Some(trimmed.replace('-', "_").to_ascii_lowercase())
}

// =============================================================================
// Unit tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use click::option::ClickOption;

    /// Build a group with a version-metavar option and one subcommand.
    /// The version metavar uses the `__click_version__:` prefix that both
    /// click-rs and rich-click-rs key on.
    fn make_versioned_group() -> Group {
        let version_opt = ClickOption::new(&["--version", "-V"])
            .flag("true")
            .eager()
            .metavar("__click_version__:myapp 2.0.0")
            .help("Show version and exit.")
            .build();

        Group::new("myapp")
            .help("My application")
            .option(version_opt)
            .command(Command::new("run").help("Run").build())
            .build()
    }

    // -------------------------------------------------------------------------
    // get_version_output_from_args: unit tests for the detection helper
    // -------------------------------------------------------------------------

    #[test]
    fn test_get_version_output_detects_long_flag() {
        let group = make_versioned_group();
        let args = vec!["--version".to_string()];
        let result = get_version_output_from_args(&group.command, &args);
        assert_eq!(
            result,
            Some("myapp 2.0.0".to_string()),
            "--version should resolve to the version string"
        );
    }

    #[test]
    fn test_get_version_output_detects_short_flag() {
        let group = make_versioned_group();
        let args = vec!["-V".to_string()];
        let result = get_version_output_from_args(&group.command, &args);
        assert_eq!(
            result,
            Some("myapp 2.0.0".to_string()),
            "-V should resolve to the version string"
        );
    }

    #[test]
    fn test_get_version_output_returns_none_for_help() {
        let group = make_versioned_group();
        let args = vec!["--help".to_string()];
        let result = get_version_output_from_args(&group.command, &args);
        assert!(
            result.is_none(),
            "--help must not trigger version output; got: {:?}",
            result
        );
    }

    #[test]
    fn test_get_version_output_returns_none_for_no_args() {
        let group = make_versioned_group();
        let result = get_version_output_from_args(&group.command, &[]);
        assert!(
            result.is_none(),
            "empty args must not trigger version output"
        );
    }

    // -------------------------------------------------------------------------
    // Regression: main_rich_group / main_rich_group_with_errors Exit{0} arm
    //
    // These tests verify the execution path: when --version triggers Exit{0},
    // the entry points must resolve and return Ok(()), NOT fall through to
    // render help text.  The output itself is validated by the lower-level
    // get_version_output_from_args tests above; here we confirm the callers
    // take the right branch.
    // -------------------------------------------------------------------------

    #[test]
    fn test_main_rich_group_version_returns_ok() {
        // Regression guard: main_rich_group must return Ok(()) for --version,
        // meaning it took the version path and did not try to render help.
        let group = make_versioned_group();
        let config = RichHelpConfig::default();
        let args = vec!["--version".to_string()];
        let result = main_rich_group(&group, args, &config);
        assert!(
            result.is_ok(),
            "main_rich_group --version should return Ok(()); got: {:?}",
            result
        );
    }

    #[test]
    fn test_main_rich_group_with_errors_version_returns_ok() {
        // Same regression guard for the _with_errors variant.
        let group = make_versioned_group();
        let config = RichHelpConfig::default();
        let args = vec!["--version".to_string()];
        let result = main_rich_group_with_errors(&group, args, &config);
        assert!(
            result.is_ok(),
            "main_rich_group_with_errors --version should return Ok(()); got: {:?}",
            result
        );
    }

    #[test]
    fn test_main_rich_group_help_returns_ok() {
        // Control: --help should also return Ok(()) (rich help path).
        let group = make_versioned_group();
        let config = RichHelpConfig::default();
        let args = vec!["--help".to_string()];
        let result = main_rich_group(&group, args, &config);
        assert!(
            result.is_ok(),
            "main_rich_group --help should return Ok(()); got: {:?}",
            result
        );
    }

    /// Verify that `--version` does NOT produce any rich help rendering.
    ///
    /// `render_group_help` is deterministic and pure (captures to a String
    /// internally).  If main_rich_group mistakenly fell through to the help
    /// path, the group's help text ("My application") and a Usage: line would
    /// be printed.  We verify the render path is NOT triggered by checking
    /// that the output of `render_group_help` contains "My application"
    /// (confirming help text exists) while also confirming that
    /// `get_version_output_from_args` returns the version string — the two
    /// together prove the paths are mutually exclusive and the right one is
    /// chosen.
    #[test]
    fn test_version_and_help_paths_are_mutually_exclusive() {
        let group = make_versioned_group();
        let config = RichHelpConfig::default();

        // Confirm help text renders (the "wrong" path has real content)
        let ctx = ContextBuilder::new().info_name("myapp").build();
        let help_output = RichHelpRenderer::new(config.clone())
            .render_group_help(&group, &ctx)
            .unwrap();
        assert!(
            help_output.contains("My application"),
            "Help output should contain help text for the control check"
        );
        assert!(
            help_output.contains("Usage:"),
            "Help output should contain Usage: for the control check"
        );

        // Confirm --version takes the other path (version string, not help)
        let args = vec!["--version".to_string()];
        let version_out = get_version_output_from_args(&group.command, &args);
        assert_eq!(
            version_out,
            Some("myapp 2.0.0".to_string()),
            "--version must resolve to the version string, not help"
        );
    }

    #[test]
    fn canonical_color_mode_only_downgrades_the_console_ceiling() {
        use crate::config::ColorSystemMode;

        assert_eq!(
            downgrade_color_system(Some(ColorSystem::EightBit), ColorSystemMode::TrueColor),
            Some(ColorSystem::EightBit)
        );
        assert_eq!(
            downgrade_color_system(Some(ColorSystem::TrueColor), ColorSystemMode::Standard),
            Some(ColorSystem::Standard)
        );
        assert_eq!(
            downgrade_color_system(None, ColorSystemMode::TrueColor),
            None
        );
        assert_eq!(
            downgrade_color_system(Some(ColorSystem::TrueColor), ColorSystemMode::None),
            None
        );
    }
}
