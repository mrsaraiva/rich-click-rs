//! Pure CSB-v1 Rich Click renderer.
//!
//! This module deliberately accepts decoded, owned snapshot DTOs rather than
//! live Click objects.  It has no process, terminal, filesystem, environment,
//! TLS, callback, or Click-FFI dependency.  The exported ABI owns decoding,
//! panic containment, and receipt construction; this module owns semantic
//! rendering and its transactional render budgets.

use std::collections::HashSet;
use std::fmt;

use click::snapshot::{
    CommandKind, DefaultDisplayDisposition, ErrorBundle, HelpBundle, OptionSpelling, ParameterKind,
    RenderContextView, RenderErrorClass, RenderOperationRole, RenderParameter, RenderRegistration,
    SpellingBranch,
};
use rich_click_rs::generated_config::{
    Align as ConfigAlign, CommandColumn, CommandGroup, CommandHelpSection, ConfigError,
    OptionColumn, OptionGroup, OptionHelpSection, Padding as ConfigPadding,
    RichClickResolvedConfig, StyleSpec, TextMarkup,
};
use rich_rs::markdown::Markdown;
use rich_rs::{
    ColorSystem, Column, Console, ConsoleOptions, Padding, Panel, Renderable, Row, Style, Table,
    Text,
};

use super::v1_contract::{BudgetFailure, LimitsFailure, RenderBudget, RenderLimits};

const CAPABILITY_UNICODE: u64 = 1 << 3;
const CAPABILITY_HYPERLINKS: u64 = 1 << 5;
const MAX_WIDTH: u32 = 65_535;
const MAX_HEIGHT: u32 = 65_535;

type RenderBox = Box<dyn Renderable + Send + Sync>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Operation {
    Help,
    Usage,
    Error,
}

#[derive(Debug)]
pub(crate) enum EngineError {
    InvalidLimits(&'static str),
    InvalidSnapshot(&'static str),
    UnsupportedFeature(&'static str),
    InvalidConfig(ConfigError),
    InvalidMarkup(&'static str),
    DisallowedControl(&'static str),
    WorkLimit,
    IntermediateBytesLimit,
    OwnedAllocationLimit,
    OutputLimit,
    RichRender,
}

impl fmt::Display for EngineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLimits(field) => write!(formatter, "invalid render limit: {field}"),
            Self::InvalidSnapshot(detail) => write!(formatter, "invalid snapshot: {detail}"),
            Self::UnsupportedFeature(detail) => {
                write!(formatter, "unsupported snapshot feature: {detail}")
            }
            Self::InvalidConfig(error) => error.fmt(formatter),
            Self::InvalidMarkup(field) => write!(formatter, "invalid markup in {field}"),
            Self::DisallowedControl(field) => {
                write!(formatter, "disallowed terminal control in {field}")
            }
            Self::WorkLimit => formatter.write_str("render work budget exhausted"),
            Self::IntermediateBytesLimit => {
                formatter.write_str("render intermediate-byte budget exhausted")
            }
            Self::OwnedAllocationLimit => {
                formatter.write_str("renderer-owned allocation budget exhausted")
            }
            Self::OutputLimit => formatter.write_str("render output budget exhausted"),
            Self::RichRender => formatter.write_str("rich-rs rendering failed"),
        }
    }
}

impl std::error::Error for EngineError {}

impl From<ConfigError> for EngineError {
    fn from(value: ConfigError) -> Self {
        Self::InvalidConfig(value)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Rendered {
    pub(crate) bytes: Vec<u8>,
    pub(crate) render_request_id: u64,
    pub(crate) operation_role: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ConsoleProfile {
    width: usize,
    height: usize,
    color: Option<ColorSystem>,
    hyperlinks: bool,
}

#[derive(Debug)]
struct Budget {
    inner: RenderBudget,
}

impl Budget {
    fn new(limits: RenderLimits) -> Result<Self, EngineError> {
        let inner = RenderBudget::new(limits).map_err(|failure| {
            EngineError::InvalidLimits(match failure {
                LimitsFailure::StructSize => "struct_size",
                LimitsFailure::ReservedNonzero => "reserved",
                LimitsFailure::OutOfRange => "budget",
            })
        })?;
        Ok(Self { inner })
    }

    fn work(&mut self, count: u64) -> Result<(), EngineError> {
        self.inner.charge_work(count).map_err(map_budget_failure)
    }

    fn intermediate(&mut self, bytes: usize) -> Result<(), EngineError> {
        let bytes = u64::try_from(bytes).map_err(|_| EngineError::IntermediateBytesLimit)?;
        self.inner
            .charge_intermediate(bytes)
            .map_err(map_budget_failure)
    }

    fn own(&mut self, bytes: usize) -> Result<(), EngineError> {
        let bytes = u64::try_from(bytes).map_err(|_| EngineError::OwnedAllocationLimit)?;
        self.inner
            .charge_owned_allocation(bytes)
            .map_err(map_budget_failure)
    }

    fn output(&self, current: usize, additional: usize) -> Result<(), EngineError> {
        let next = current
            .checked_add(additional)
            .ok_or(EngineError::OutputLimit)?;
        let next = u64::try_from(next).map_err(|_| EngineError::OutputLimit)?;
        self.inner.check_output(next).map_err(map_budget_failure)
    }
}

fn map_budget_failure(failure: BudgetFailure) -> EngineError {
    match failure {
        BudgetFailure::Output => EngineError::OutputLimit,
        BudgetFailure::Work => EngineError::WorkLimit,
        BudgetFailure::IntermediateBytes => EngineError::IntermediateBytesLimit,
        BudgetFailure::OwnedAllocationBytes => EngineError::OwnedAllocationLimit,
    }
}

pub(crate) fn render_help(
    bundle: &HelpBundle,
    config: &RichClickResolvedConfig,
    limits: RenderLimits,
) -> Result<Rendered, EngineError> {
    validate_help_bundle(bundle, Operation::Help)?;
    config
        .groups()
        .validate_binding(&bundle.graph_fingerprint, &bundle.graph_index)?;
    let profile = console_profile(&bundle.context, config)?;
    let mut budget = Budget::new(limits)?;
    charge_help_bundle(bundle, &mut budget)?;
    validate_help_content(bundle, config, profile.hyperlinks, &mut budget)?;
    let sections = build_help_sections(bundle, config, profile.hyperlinks, &mut budget)?;
    let bytes = render_sections(sections, profile, &mut budget)?;
    Ok(Rendered {
        bytes,
        render_request_id: bundle.render_request_id,
        operation_role: bundle.operation_role as u32,
    })
}

pub(crate) fn render_usage(
    bundle: &HelpBundle,
    config: &RichClickResolvedConfig,
    limits: RenderLimits,
) -> Result<Rendered, EngineError> {
    validate_help_bundle(bundle, Operation::Usage)?;
    // Group selectors are part of the finished immutable config and remain
    // invalid even when this operation does not display a group panel.
    config
        .groups()
        .validate_binding(&bundle.graph_fingerprint, &bundle.graph_index)?;
    let profile = console_profile(&bundle.context, config)?;
    let mut budget = Budget::new(limits)?;
    charge_help_bundle(bundle, &mut budget)?;
    validate_text(
        &bundle.command.usage,
        config.text().markup(),
        profile.hyperlinks,
        "command.usage",
        &mut budget,
    )?;
    let usage = padded(
        usage_text(&bundle.command.usage, config),
        config.usage().padding(),
        style(config.usage().padding_style()),
    );
    let bytes = render_sections(vec![Box::new(usage)], profile, &mut budget)?;
    Ok(Rendered {
        bytes,
        render_request_id: bundle.render_request_id,
        operation_role: 5,
    })
}

pub(crate) fn render_error(
    bundle: &ErrorBundle,
    config: &RichClickResolvedConfig,
    limits: RenderLimits,
) -> Result<Rendered, EngineError> {
    validate_error_bundle(bundle)?;
    let profile = console_profile(&bundle.context, config)?;
    let mut budget = Budget::new(limits)?;
    charge_error_bundle(bundle, &mut budget)?;
    validate_error_content(bundle, config, profile.hyperlinks, &mut budget)?;
    let sections = build_error_sections(bundle, config, &mut budget)?;
    let bytes = render_sections(sections, profile, &mut budget)?;
    Ok(Rendered {
        bytes,
        render_request_id: bundle.render_request_id,
        operation_role: RenderOperationRole::StructuredError as u32,
    })
}

fn validate_help_bundle(bundle: &HelpBundle, operation: Operation) -> Result<(), EngineError> {
    if bundle.render_request_id == 0 {
        return Err(EngineError::InvalidSnapshot("zero render request id"));
    }
    if bundle.target_node_id != bundle.command.target_node_id
        || bundle.target_registration_id != bundle.command.target_registration_id
        || bundle.command.command_path != bundle.context.command_path
    {
        return Err(EngineError::InvalidSnapshot("inconsistent help target"));
    }
    let expected = match bundle.command.kind {
        CommandKind::Command => RenderOperationRole::CommandHelp,
        CommandKind::Group => RenderOperationRole::GroupHelp,
        CommandKind::Collection => RenderOperationRole::CollectionHelp,
    };
    if bundle.operation_role != expected {
        return Err(EngineError::InvalidSnapshot("help operation role mismatch"));
    }
    if operation == Operation::Error {
        return Err(EngineError::InvalidSnapshot(
            "error operation requires error bundle",
        ));
    }
    if bundle.command.graph_feature_bits != bundle.graph_index.graph_feature_bits {
        return Err(EngineError::InvalidSnapshot("graph feature mismatch"));
    }
    Ok(())
}

fn validate_error_bundle(bundle: &ErrorBundle) -> Result<(), EngineError> {
    if bundle.render_request_id == 0 {
        return Err(EngineError::InvalidSnapshot("zero render request id"));
    }
    if bundle.operation_role != RenderOperationRole::StructuredError {
        return Err(EngineError::InvalidSnapshot(
            "error operation role mismatch",
        ));
    }
    if let Some(command) = &bundle.command {
        if Some(command.target_node_id) != bundle.target_node_id
            || command.target_registration_id != bundle.target_registration_id
            || command.command_path != bundle.context.command_path
        {
            return Err(EngineError::InvalidSnapshot("inconsistent error target"));
        }
    }
    Ok(())
}

fn console_profile(
    context: &RenderContextView,
    config: &RichClickResolvedConfig,
) -> Result<ConsoleProfile, EngineError> {
    if context.terminal_width == 0 || context.terminal_width > MAX_WIDTH {
        return Err(EngineError::InvalidSnapshot("invalid context width"));
    }
    if context.terminal_height == 0 || context.terminal_height > MAX_HEIGHT {
        return Err(EngineError::InvalidSnapshot("invalid context height"));
    }
    if context.terminal_capability_bits & CAPABILITY_UNICODE == 0 {
        return Err(EngineError::UnsupportedFeature(
            "unicode capability is required",
        ));
    }
    let mut width = config.console().width().unwrap_or(context.terminal_width);
    if let Some(maximum) = config.console().max_width() {
        width = width.min(maximum);
    }
    if let Some(maximum) = context.maximum_content_width {
        if maximum == 0 || maximum > MAX_WIDTH {
            return Err(EngineError::InvalidSnapshot(
                "invalid maximum content width",
            ));
        }
        width = width.min(maximum);
    }
    if width == 0 {
        return Err(EngineError::InvalidSnapshot("resolved width is zero"));
    }

    let ceiling = match context.color_policy {
        1 => None,
        2 => Some(ColorSystem::Standard),
        3 => Some(ColorSystem::EightBit),
        4 => Some(ColorSystem::TrueColor),
        _ => return Err(EngineError::InvalidSnapshot("unknown context color policy")),
    };
    let color = if config.console().terminal_output() == Some(false) {
        None
    } else {
        negotiate_color(ceiling, config.console().color_system())
    };
    Ok(ConsoleProfile {
        width: usize::try_from(width)
            .map_err(|_| EngineError::InvalidSnapshot("width overflow"))?,
        height: usize::try_from(context.terminal_height)
            .map_err(|_| EngineError::InvalidSnapshot("height overflow"))?,
        color,
        hyperlinks: color.is_some()
            && context.terminal_capability_bits & CAPABILITY_HYPERLINKS != 0,
    })
}

fn negotiate_color(
    ceiling: Option<ColorSystem>,
    request: rich_click_rs::generated_config::ColorSystemMode,
) -> Option<ColorSystem> {
    use rich_click_rs::generated_config::ColorSystemMode;
    let requested = match request {
        ColorSystemMode::Auto => return ceiling,
        ColorSystemMode::None => return None,
        ColorSystemMode::Standard => ColorSystem::Standard,
        ColorSystemMode::EightBit => ColorSystem::EightBit,
        ColorSystemMode::TrueColor => ColorSystem::TrueColor,
    };
    match (ceiling, requested) {
        (None, _) => None,
        (Some(ColorSystem::Standard), _) => Some(ColorSystem::Standard),
        (Some(ColorSystem::EightBit), ColorSystem::TrueColor) => Some(ColorSystem::EightBit),
        (Some(ColorSystem::EightBit), other) => Some(other),
        (Some(ColorSystem::TrueColor), other) => Some(other),
        // The explicit renderer contract excludes the legacy Windows profile.
        (Some(ColorSystem::Windows), _) => None,
    }
}

fn charge_help_bundle(bundle: &HelpBundle, budget: &mut Budget) -> Result<(), EngineError> {
    budget.work(5)?;
    budget.intermediate(bundle.command.command_path.len())?;
    budget.intermediate(bundle.command.usage.len())?;
    budget.intermediate(bundle.command.help.as_deref().map_or(0, str::len))?;
    budget.intermediate(bundle.command.epilog.as_deref().map_or(0, str::len))?;
    budget.intermediate(
        bundle
            .command
            .deprecated_reason
            .as_deref()
            .map_or(0, str::len),
    )?;
    for parameter in &bundle.command.effective_parameters {
        budget.work(1)?;
        budget.intermediate(parameter.name.len())?;
        budget.intermediate(parameter.display_label.len())?;
        budget.intermediate(parameter.display_help.len())?;
        for spelling in parameter
            .long_spellings
            .iter()
            .chain(&parameter.short_spellings)
        {
            budget.work(1)?;
            budget.intermediate(spelling.spelling.len())?;
        }
    }
    for registration in &bundle.command.effective_registrations {
        budget.work(1)?;
        budget.intermediate(registration.registered_name.len())?;
        budget.intermediate(registration.short_help.len())?;
        budget.intermediate(
            registration
                .deprecated_reason
                .as_deref()
                .map_or(0, str::len),
        )?;
    }
    Ok(())
}

fn charge_error_bundle(bundle: &ErrorBundle, budget: &mut Budget) -> Result<(), EngineError> {
    budget.work(4)?;
    budget.intermediate(bundle.error.display_text.len())?;
    budget.intermediate(bundle.error.semantic_message.as_deref().map_or(0, str::len))?;
    for suggestion in &bundle.error.suggestions {
        budget.work(1)?;
        budget.intermediate(suggestion.len())?;
    }
    budget.work(
        u64::try_from(bundle.error.suggestion_command_spans.len())
            .map_err(|_| EngineError::WorkLimit)?,
    )?;
    for secondary in &bundle.error.secondary {
        budget.work(1)?;
        budget.intermediate(secondary.display_text.len())?;
    }
    Ok(())
}

fn validate_help_content(
    bundle: &HelpBundle,
    config: &RichClickResolvedConfig,
    hyperlinks: bool,
    budget: &mut Budget,
) -> Result<(), EngineError> {
    validate_plain(&bundle.command.command_path, "command.command_path", budget)?;
    validate_text(
        &bundle.command.usage,
        config.text().markup(),
        hyperlinks,
        "command.usage",
        budget,
    )?;
    if let Some(help) = &bundle.command.help {
        validate_text(
            help,
            config.text().markup(),
            hyperlinks,
            "command.help",
            budget,
        )?;
    }
    if let Some(epilog) = &bundle.command.epilog {
        validate_text(
            epilog,
            config.text().markup(),
            hyperlinks,
            "command.epilog",
            budget,
        )?;
    }
    if let Some(reason) = &bundle.command.deprecated_reason {
        validate_text(
            reason,
            config.text().markup(),
            hyperlinks,
            "command.deprecated_reason",
            budget,
        )?;
    }
    for parameter in &bundle.command.effective_parameters {
        validate_parameter(parameter, config, hyperlinks, budget)?;
    }
    for registration in &bundle.command.effective_registrations {
        validate_plain(
            &registration.registered_name,
            "registration.registered_name",
            budget,
        )?;
        validate_text(
            &registration.short_help,
            config.text().markup(),
            hyperlinks,
            "registration.short_help",
            budget,
        )?;
        if let Some(reason) = &registration.deprecated_reason {
            validate_text(
                reason,
                config.text().markup(),
                hyperlinks,
                "registration.deprecated_reason",
                budget,
            )?;
        }
    }
    Ok(())
}

fn validate_parameter(
    parameter: &RenderParameter,
    config: &RichClickResolvedConfig,
    hyperlinks: bool,
    budget: &mut Budget,
) -> Result<(), EngineError> {
    validate_plain(&parameter.name, "parameter.name", budget)?;
    validate_plain(&parameter.display_label, "parameter.display_label", budget)?;
    if let Some(metavar) = &parameter.display_metavar {
        validate_plain(metavar, "parameter.display_metavar", budget)?;
    }
    validate_text(
        &parameter.display_help,
        config.text().markup(),
        hyperlinks,
        "parameter.display_help",
        budget,
    )?;
    for spelling in parameter
        .long_spellings
        .iter()
        .chain(&parameter.short_spellings)
    {
        validate_plain(&spelling.spelling, "parameter.spelling", budget)?;
    }
    if let Some(range) = &parameter.range_display {
        validate_plain(
            &range.canonical_fragment,
            "parameter.range_display.canonical_fragment",
            budget,
        )?;
    }
    Ok(())
}

fn validate_error_content(
    bundle: &ErrorBundle,
    config: &RichClickResolvedConfig,
    hyperlinks: bool,
    budget: &mut Budget,
) -> Result<(), EngineError> {
    validate_text(
        &bundle.error.display_text,
        config.text().markup(),
        hyperlinks,
        "error.display_text",
        budget,
    )?;
    if let Some(message) = &bundle.error.semantic_message {
        validate_text(
            message,
            config.text().markup(),
            hyperlinks,
            "error.semantic_message",
            budget,
        )?;
    }
    for suggestion in &bundle.error.suggestions {
        validate_text(
            suggestion,
            config.text().markup(),
            hyperlinks,
            "error.suggestions",
            budget,
        )?;
    }
    validate_suggestion_spans(bundle)?;
    Ok(())
}

fn validate_suggestion_spans(bundle: &ErrorBundle) -> Result<(), EngineError> {
    let mut previous: Option<(u32, u32)> = None;
    for span in &bundle.error.suggestion_command_spans {
        let suggestion_index = usize::try_from(span.suggestion_index)
            .map_err(|_| EngineError::InvalidSnapshot("suggestion span index overflow"))?;
        let suggestion =
            bundle
                .error
                .suggestions
                .get(suggestion_index)
                .ok_or(EngineError::InvalidSnapshot(
                    "suggestion span references missing suggestion",
                ))?;
        let start = usize::try_from(span.byte_start)
            .map_err(|_| EngineError::InvalidSnapshot("suggestion span start overflow"))?;
        let end = usize::try_from(span.byte_end)
            .map_err(|_| EngineError::InvalidSnapshot("suggestion span end overflow"))?;
        if start >= end
            || end > suggestion.len()
            || !suggestion.is_char_boundary(start)
            || !suggestion.is_char_boundary(end)
        {
            return Err(EngineError::InvalidSnapshot(
                "suggestion span is not a valid UTF-8 byte range",
            ));
        }
        if previous.is_some_and(|(previous_index, previous_end)| {
            span.suggestion_index < previous_index
                || (span.suggestion_index == previous_index && span.byte_start < previous_end)
        }) {
            return Err(EngineError::InvalidSnapshot(
                "suggestion spans are unordered or overlap",
            ));
        }
        previous = Some((span.suggestion_index, span.byte_end));
    }
    Ok(())
}

fn validate_plain(
    value: &str,
    field: &'static str,
    budget: &mut Budget,
) -> Result<(), EngineError> {
    budget.work(u64::try_from(value.chars().count()).map_err(|_| EngineError::WorkLimit)?)?;
    if value.chars().any(|character| {
        character == '\u{1b}'
            || character == '\u{7f}'
            || ('\u{80}'..='\u{9f}').contains(&character)
            || (character.is_control()
                && !matches!(character, '\0' | '\n' | '\t' | '\u{c}' | '\u{8}'))
    }) {
        return Err(EngineError::DisallowedControl(field));
    }
    Ok(())
}

fn validate_text(
    value: &str,
    mode: TextMarkup,
    hyperlinks: bool,
    field: &'static str,
    budget: &mut Budget,
) -> Result<(), EngineError> {
    match mode {
        TextMarkup::Ansi => validate_ansi(value, hyperlinks, field, budget),
        TextMarkup::Rich | TextMarkup::Markdown | TextMarkup::None => {
            validate_plain(value, field, budget)
        }
    }
}

fn validate_ansi(
    value: &str,
    _hyperlinks: bool,
    field: &'static str,
    budget: &mut Budget,
) -> Result<(), EngineError> {
    let bytes = value.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        budget.work(1)?;
        match bytes[index] {
            0x1b => {
                index += 1;
                let Some(next) = bytes.get(index).copied() else {
                    return Err(EngineError::InvalidMarkup(field));
                };
                match next {
                    b'[' => {
                        index += 1;
                        while let Some(byte) = bytes.get(index).copied() {
                            if byte == b'm' {
                                index += 1;
                                break;
                            }
                            if !(byte.is_ascii_digit() || matches!(byte, b';' | b':' | b'?')) {
                                return Err(EngineError::DisallowedControl(field));
                            }
                            index += 1;
                        }
                        if index > bytes.len() || bytes.get(index.saturating_sub(1)) != Some(&b'm')
                        {
                            return Err(EngineError::InvalidMarkup(field));
                        }
                    }
                    b']' => {
                        // The only accepted OSC grammar is OSC 8.  Capability
                        // controls emission, not parsing of otherwise valid input.
                        if !bytes[index + 1..].starts_with(b"8;") {
                            return Err(EngineError::DisallowedControl(field));
                        }
                        index += 3;
                        let mut terminated = false;
                        while index < bytes.len() {
                            match bytes[index] {
                                0x07 => {
                                    index += 1;
                                    terminated = true;
                                    break;
                                }
                                0x1b if bytes.get(index + 1) == Some(&b'\\') => {
                                    index += 2;
                                    terminated = true;
                                    break;
                                }
                                byte if byte < 0x20 && byte != b'\t' => {
                                    return Err(EngineError::InvalidMarkup(field));
                                }
                                _ => index += 1,
                            }
                        }
                        if !terminated {
                            return Err(EngineError::InvalidMarkup(field));
                        }
                    }
                    _ => return Err(EngineError::DisallowedControl(field)),
                }
            }
            0x7f..=0x9f => return Err(EngineError::DisallowedControl(field)),
            byte if byte < 0x20 && !matches!(byte, b'\0' | b'\n' | b'\t' | 0x0c | 0x08) => {
                return Err(EngineError::DisallowedControl(field));
            }
            _ => index += 1,
        }
    }
    Ok(())
}

fn build_help_sections(
    bundle: &HelpBundle,
    config: &RichClickResolvedConfig,
    hyperlinks: bool,
    budget: &mut Budget,
) -> Result<Vec<RenderBox>, EngineError> {
    let mut sections = Vec::<RenderBox>::new();
    if let Some(header) = config
        .text()
        .header()
        .content()
        .filter(|value| !value.is_empty())
    {
        sections.push(Box::new(padded(
            text_from_mode(
                header,
                config.text().markup(),
                config.text().emojis(),
                style(config.text().header().style()),
            )?,
            config.text().header().padding(),
            Style::default(),
        )));
    }
    sections.push(Box::new(padded(
        usage_text(&bundle.command.usage, config),
        config.usage().padding(),
        style(config.usage().padding_style()),
    )));
    let separate_deprecation = bundle.command.deprecated_reason.is_some()
        && config.help_text().deprecated_padding().values() != [0; 4];
    let has_help = bundle
        .command
        .help
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty());
    if let Some(help) = bundle
        .command
        .help
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        let mut help = help.to_owned();
        if let Some(reason) = bundle
            .command
            .deprecated_reason
            .as_deref()
            .filter(|_| !separate_deprecation)
        {
            help.push(' ');
            help.push_str(&deprecated_text(config, reason));
        }
        let mut help = normalize_help(&help, config.text().paragraph_linebreaks());
        let first_line_len = help
            .split_once('\n')
            .map_or(help.as_str(), |(first, _)| first)
            .chars()
            .count();
        let [top, _, _, left] = config.help_text().first_line_padding().values();
        apply_first_line_padding(&mut help, config.help_text().first_line_padding());
        budget.own(help.len())?;
        if config.text().markup() == TextMarkup::Markdown {
            sections.push(Box::new(padded(
                Markdown::new(&help)
                    .with_style(style(config.help_text().style()))
                    .with_hyperlinks(hyperlinks),
                config.help_text().padding(),
                style(config.help_text().padding_style()),
            )));
        } else {
            let mut rendered = text_from_mode(
                &help,
                config.text().markup(),
                config.text().emojis(),
                style(config.help_text().style()),
            )?;
            let first_start = top as usize + left as usize;
            rendered.stylize(
                first_start,
                first_start + first_line_len,
                style(config.help_text().first_line_style()),
            );
            sections.push(Box::new(padded(
                rendered,
                config.help_text().padding(),
                style(config.help_text().padding_style()),
            )));
        }
    }
    if let Some(reason) = bundle
        .command
        .deprecated_reason
        .as_deref()
        .filter(|_| separate_deprecation || !has_help)
    {
        sections.push(Box::new(padded(
            Text::styled(
                deprecated_text(config, reason),
                style(config.help_text().deprecated_style()),
            ),
            config.help_text().deprecated_padding(),
            style(config.help_text().padding_style()),
        )));
    }

    let parameters = &bundle.command.effective_parameters;
    let arguments = parameters
        .iter()
        .filter(|parameter| parameter.kind == ParameterKind::Argument)
        .collect::<Vec<_>>();
    let options = parameters
        .iter()
        .filter(|parameter| parameter.kind == ParameterKind::Option)
        .collect::<Vec<_>>();
    let commands = bundle
        .command
        .effective_registrations
        .iter()
        .collect::<Vec<_>>();

    let option_sections = build_option_sections(bundle, config, &options, budget)?;
    let argument_sections = build_argument_sections(config, &arguments, budget)?;
    let command_sections = build_command_sections(bundle, config, &commands, budget)?;

    if config.layout().commands_before_options() {
        sections.extend(command_sections);
        if config.layout().group_arguments_options() && !arguments.is_empty() {
            let combined = build_combined_parameter_panel(config, &arguments, &options, budget)?;
            sections.push(combined);
        } else {
            sections.extend(argument_sections);
            sections.extend(option_sections);
        }
    } else {
        if config.layout().group_arguments_options() && !arguments.is_empty() {
            let combined = build_combined_parameter_panel(config, &arguments, &options, budget)?;
            sections.push(combined);
        } else {
            sections.extend(argument_sections);
            sections.extend(option_sections);
        }
        sections.extend(command_sections);
    }

    if let Some(epilog) = bundle
        .command
        .epilog
        .as_deref()
        .filter(|value| !value.is_empty())
    {
        sections.push(Box::new(padded(
            text_from_mode(
                epilog,
                config.text().markup(),
                config.text().emojis(),
                style(config.text().epilog().style()),
            )?,
            config.text().epilog().padding(),
            style(config.text().epilog().padding_style()),
        )));
    }
    if let Some(footer) = config
        .text()
        .footer()
        .content()
        .filter(|value| !value.is_empty())
    {
        sections.push(Box::new(padded(
            text_from_mode(
                footer,
                config.text().markup(),
                config.text().emojis(),
                style(config.text().footer().style()),
            )?,
            config.text().footer().padding(),
            Style::default(),
        )));
    }
    Ok(sections)
}

fn build_option_sections(
    bundle: &HelpBundle,
    config: &RichClickResolvedConfig,
    options: &[&RenderParameter],
    budget: &mut Budget,
) -> Result<Vec<RenderBox>, EngineError> {
    let groups = config
        .groups()
        .options_for_target(bundle.target_node_id)
        .collect::<Vec<_>>();
    let grouped = groups
        .iter()
        .flat_map(|group| group.item_ids().iter().copied())
        .collect::<HashSet<_>>();
    let defaults = options
        .iter()
        .copied()
        .filter(|parameter| !grouped.contains(&parameter.id))
        .collect::<Vec<_>>();
    let mut explicit = Vec::new();
    for group in groups {
        let members = group
            .item_ids()
            .iter()
            .filter_map(|id| {
                options
                    .iter()
                    .copied()
                    .find(|parameter| parameter.id == *id)
            })
            .collect::<Vec<_>>();
        explicit.push(option_panel(
            config,
            group.name(),
            group.help(),
            Some(group),
            &members,
            budget,
        )?);
    }
    let default = (!defaults.is_empty())
        .then(|| {
            option_panel(
                config,
                config.strings().options_panel_title(),
                None,
                None,
                &defaults,
                budget,
            )
        })
        .transpose()?;
    Ok(order_default_and_groups(
        default,
        explicit,
        config.layout().default_panels_first(),
    ))
}

fn build_argument_sections(
    config: &RichClickResolvedConfig,
    arguments: &[&RenderParameter],
    budget: &mut Budget,
) -> Result<Vec<RenderBox>, EngineError> {
    if arguments.is_empty() || config.arguments().show() == Some(false) {
        return Ok(Vec::new());
    }
    let table = argument_table(config, arguments, budget)?;
    Ok(vec![Box::new(panel(
        config.strings().arguments_panel_title(),
        None,
        config.layout().inline_panel_help(),
        None,
        table,
        config.arguments().panel().box_kind(),
        config.arguments().panel().border_style(),
        config.arguments().panel().title_style(),
        config.options().panel().help_style(),
        config.arguments().panel().style(),
        config.arguments().panel().padding(),
        config.arguments().panel().align(),
        config.arguments().panel().expand(),
        config,
    ))])
}

fn build_command_sections(
    bundle: &HelpBundle,
    config: &RichClickResolvedConfig,
    commands: &[&RenderRegistration],
    budget: &mut Budget,
) -> Result<Vec<RenderBox>, EngineError> {
    if config.commands().show() == Some(false) {
        return Ok(Vec::new());
    }
    let groups = config
        .groups()
        .commands_for_target(bundle.target_node_id)
        .collect::<Vec<_>>();
    let grouped = groups
        .iter()
        .flat_map(|group| group.item_ids().iter().copied())
        .collect::<HashSet<_>>();
    let defaults = commands
        .iter()
        .copied()
        .filter(|registration| !grouped.contains(&registration.id))
        .collect::<Vec<_>>();
    let mut explicit = Vec::new();
    for group in groups {
        let members = group
            .item_ids()
            .iter()
            .filter_map(|id| {
                commands
                    .iter()
                    .copied()
                    .find(|registration| registration.id == *id)
            })
            .collect::<Vec<_>>();
        explicit.push(command_panel(
            config,
            group.name(),
            group.help(),
            Some(group),
            &members,
            budget,
        )?);
    }
    let default = (!defaults.is_empty())
        .then(|| {
            command_panel(
                config,
                config.strings().commands_panel_title(),
                None,
                None,
                &defaults,
                budget,
            )
        })
        .transpose()?;
    Ok(order_default_and_groups(
        default,
        explicit,
        config.layout().default_panels_first(),
    ))
}

fn order_default_and_groups(
    default: Option<RenderBox>,
    mut groups: Vec<RenderBox>,
    default_first: bool,
) -> Vec<RenderBox> {
    if default_first {
        default.into_iter().chain(groups).collect()
    } else {
        groups.extend(default);
        groups
    }
}

fn option_panel(
    config: &RichClickResolvedConfig,
    title: &str,
    help: Option<&str>,
    group: Option<&OptionGroup>,
    parameters: &[&RenderParameter],
    budget: &mut Budget,
) -> Result<RenderBox, EngineError> {
    let table = option_table(config, parameters, budget)?;
    let inline = group
        .and_then(OptionGroup::inline_help_in_title)
        .unwrap_or(config.layout().inline_panel_help());
    Ok(Box::new(panel(
        title,
        help,
        inline,
        group.map(|value| (value.title_style(), value.help_style())),
        table,
        config.options().panel().box_kind(),
        config.options().panel().border_style(),
        config.options().panel().title_style(),
        config.options().panel().help_style(),
        config.options().panel().style(),
        config.options().panel().padding(),
        config.options().panel().align(),
        config.options().panel().expand(),
        config,
    )))
}

fn command_panel(
    config: &RichClickResolvedConfig,
    title: &str,
    help: Option<&str>,
    group: Option<&CommandGroup>,
    registrations: &[&RenderRegistration],
    budget: &mut Budget,
) -> Result<RenderBox, EngineError> {
    let table = command_table(config, registrations, budget)?;
    let inline = group
        .and_then(CommandGroup::inline_help_in_title)
        .unwrap_or(config.layout().inline_panel_help());
    Ok(Box::new(panel(
        title,
        help,
        inline,
        group.map(|value| (value.title_style(), value.help_style())),
        table,
        config.commands().panel().box_kind(),
        config.commands().panel().border_style(),
        config.commands().panel().title_style(),
        config.commands().panel().help_style(),
        config.commands().panel().style(),
        config.commands().panel().padding(),
        config.commands().panel().align(),
        config.commands().panel().expand(),
        config,
    )))
}

#[allow(clippy::too_many_arguments)]
fn panel(
    title: &str,
    help: Option<&str>,
    inline_help: bool,
    group_styles: Option<(Option<&StyleSpec>, Option<&StyleSpec>)>,
    body: Table,
    box_kind: rich_click_rs::generated_config::BoxKind,
    border_style: &StyleSpec,
    title_style: &StyleSpec,
    base_help_style: &StyleSpec,
    panel_style: &StyleSpec,
    padding: ConfigPadding,
    align: ConfigAlign,
    expand: bool,
    config: &RichClickResolvedConfig,
) -> Panel {
    let title_style = group_styles
        .and_then(|styles| styles.0)
        .unwrap_or(title_style);
    let help_style = group_styles
        .and_then(|styles| styles.1)
        .unwrap_or(base_help_style);
    let mut title_text = Text::styled(
        substitute(config.strings().panel_title_template().as_str(), title),
        style(title_style),
    );
    if inline_help {
        if let Some(help) = help {
            title_text.append(
                config.layout().inline_panel_help_delimiter(),
                Some(style(config.options().styles().help())),
            );
            title_text.append(help, Some(style(help_style)));
        }
    }
    Panel::new(Box::new(body))
        .with_title_text(pad_title(title_text, config.layout().panel_title_padding()))
        .with_box(rich_box(box_kind))
        .with_border_style(style(border_style))
        .with_style(style(panel_style))
        .with_padding(padding_tuple(padding))
        .with_title_align(rich_align(align))
        .with_expand(expand)
}

fn option_table(
    config: &RichClickResolvedConfig,
    parameters: &[&RenderParameter],
    budget: &mut Budget,
) -> Result<Table, EngineError> {
    let table_config = config.options().table();
    let mut table = base_table(
        table_config.box_kind(),
        table_config.padding(),
        table_config.collapse_padding(),
        table_config.pad_edge(),
        table_config.expand(),
        table_config.show_lines(),
        table_config.leading(),
        table_config.row_styles(),
        table_config.border_style(),
    );
    let columns = effective_option_columns(config, parameters);
    for _ in &columns {
        table.add_column(Column::with_header_str("").ratio(1));
    }
    for parameter in parameters {
        budget.work(1)?;
        let mut row = Vec::new();
        for column in &columns {
            budget.work(1)?;
            row.push(option_cell(config, parameter, *column)?);
        }
        table.add_row(Row::new(row));
    }
    Ok(table)
}

fn effective_option_columns(
    config: &RichClickResolvedConfig,
    parameters: &[&RenderParameter],
) -> Vec<OptionColumn> {
    config
        .options()
        .table()
        .columns()
        .iter()
        .copied()
        .filter(|column| match column {
            OptionColumn::Required => parameters.iter().any(|parameter| parameter.required),
            OptionColumn::OptLong | OptionColumn::OptLongMetavar => parameters
                .iter()
                .any(|parameter| !parameter.long_spellings.is_empty()),
            OptionColumn::OptShort => parameters
                .iter()
                .any(|parameter| !parameter.short_spellings.is_empty()),
            OptionColumn::Metavar | OptionColumn::MetavarShort => {
                config.options().show_metavars_column() != Some(false)
                    && parameters
                        .iter()
                        .any(|parameter| parameter.display_metavar.is_some())
            }
            OptionColumn::OptAll | OptionColumn::OptAllMetavar | OptionColumn::Help => true,
        })
        .collect()
}

fn option_cell(
    config: &RichClickResolvedConfig,
    parameter: &RenderParameter,
    column: OptionColumn,
) -> Result<RenderBox, EngineError> {
    let text = match column {
        OptionColumn::Required => Text::styled(
            if parameter.required {
                config.strings().required_marker()
            } else {
                ""
            },
            style(config.options().styles().required_marker()),
        ),
        OptionColumn::OptLong => spelling_text(config, &parameter.long_spellings, true, false),
        OptionColumn::OptShort => spelling_text(config, &parameter.short_spellings, false, false),
        OptionColumn::OptAll => {
            let mut text = spelling_text(config, &parameter.short_spellings, false, false);
            append_spelling_vector(&mut text, config, &parameter.long_spellings, true);
            text
        }
        OptionColumn::OptLongMetavar => {
            let mut text = spelling_text(config, &parameter.long_spellings, true, false);
            append_metavar(&mut text, config, parameter);
            text
        }
        OptionColumn::OptAllMetavar => {
            let mut text = spelling_text(config, &parameter.short_spellings, false, false);
            append_spelling_vector(&mut text, config, &parameter.long_spellings, true);
            append_metavar(&mut text, config, parameter);
            text
        }
        OptionColumn::Metavar | OptionColumn::MetavarShort => Text::styled(
            parameter.display_metavar.as_deref().unwrap_or(""),
            style(config.options().styles().metavar()),
        ),
        OptionColumn::Help => option_help(config, parameter)?,
    };
    Ok(Box::new(text))
}

fn spelling_text(
    config: &RichClickResolvedConfig,
    spellings: &[OptionSpelling],
    long: bool,
    _leading_delimiter: bool,
) -> Text {
    let mut text = Text::new();
    append_spelling_vector(&mut text, config, spellings, long);
    text
}

fn append_spelling_vector(
    text: &mut Text,
    config: &RichClickResolvedConfig,
    spellings: &[OptionSpelling],
    long: bool,
) {
    for spelling in spellings {
        if !text.is_empty() {
            text.append(
                config.strings().option_delimiter(),
                Some(style(config.options().styles().help())),
            );
        }
        text.append(
            &spelling.spelling,
            Some(spelling_style(config, spelling, long)),
        );
    }
}

fn spelling_style(
    config: &RichClickResolvedConfig,
    spelling: &OptionSpelling,
    long: bool,
) -> Style {
    let styles = config.options().styles();
    match (long, spelling.branch) {
        (true, SpellingBranch::Secondary) => styles
            .negative_long_name()
            .as_ref()
            .map_or_else(|| style(styles.long_name()), style),
        (false, SpellingBranch::Secondary) => styles
            .negative_short_name()
            .as_ref()
            .map_or_else(|| style(styles.short_name()), style),
        (true, SpellingBranch::Primary) => style(styles.long_name()),
        (false, SpellingBranch::Primary) => style(styles.short_name()),
    }
}

fn append_metavar(text: &mut Text, config: &RichClickResolvedConfig, parameter: &RenderParameter) {
    if let Some(metavar) = &parameter.display_metavar {
        text.append(" ", Some(style(config.options().styles().help())));
        text.append(metavar, Some(style(config.options().styles().metavar())));
    }
}

fn option_help(
    config: &RichClickResolvedConfig,
    parameter: &RenderParameter,
) -> Result<Text, EngineError> {
    let mut text = Text::new();
    let mut first = true;
    for section in config.options().table().help_sections() {
        let part = match section {
            OptionHelpSection::Help if !parameter.display_help.is_empty() => Some((
                parameter.display_help.clone(),
                style(config.options().styles().help()),
            )),
            OptionHelpSection::Deprecated => parameter.deprecated_reason.as_ref().map(|reason| {
                let value = if reason.is_empty() {
                    config.strings().deprecated().clone()
                } else {
                    substitute(
                        config.strings().deprecated_reason_template().as_str(),
                        reason,
                    )
                };
                (value, style(config.help_text().deprecated_style()))
            }),
            OptionHelpSection::Envvar
                if parameter.effective_show_environment
                    && !parameter.environment_names.is_empty() =>
            {
                Some((
                    substitute(
                        config.strings().environment_template().as_str(),
                        &parameter
                            .environment_names
                            .join(config.strings().list_delimiter()),
                    ),
                    style(config.options().styles().envvar()),
                ))
            }
            OptionHelpSection::Default
                if parameter.default_disposition == DefaultDisplayDisposition::Visible =>
            {
                parameter.default_display_text.as_ref().map(|value| {
                    (
                        substitute(config.strings().default_template().as_str(), value),
                        style(config.options().styles().default()),
                    )
                })
            }
            OptionHelpSection::Required if parameter.required => Some((
                config.strings().required_text().clone(),
                style(config.options().styles().required_text()),
            )),
            OptionHelpSection::Metavar => parameter.display_metavar.as_ref().map(|value| {
                (
                    substitute(config.strings().appended_metavar_template().as_str(), value),
                    style(config.options().styles().appended_metavar()),
                )
            }),
            OptionHelpSection::Range => parameter.range_display.as_ref().map(|range| {
                let dedicated = substitute(
                    config.strings().range_template().as_str(),
                    &range.canonical_fragment,
                );
                let appended = substitute(
                    config.strings().appended_range_template().as_str(),
                    &dedicated,
                );
                let style = config
                    .options()
                    .styles()
                    .appended_range()
                    .as_ref()
                    .map_or_else(|| style(config.options().styles().help()), style);
                (appended, style)
            }),
            OptionHelpSection::Prompt if config.options().prompt().show() => {
                parameter.prompt_text.as_ref().map(|_| {
                    let value = match (
                        parameter.confirmation_prompt.unwrap_or(false),
                        parameter.hide_input.unwrap_or(false),
                    ) {
                        (true, true) => config.options().prompt().confirm_hidden(),
                        (true, false) => config.options().prompt().confirm(),
                        (false, true) => config.options().prompt().hidden(),
                        (false, false) => config.options().prompt().normal(),
                    };
                    (value.to_owned(), style(config.options().styles().help()))
                })
            }
            _ => None,
        };
        if let Some((part, part_style)) = part {
            if !first {
                text.append(" ", Some(style(config.options().styles().help())));
            }
            text.append(part, Some(part_style));
            first = false;
        }
    }
    Ok(text)
}

fn argument_table(
    config: &RichClickResolvedConfig,
    parameters: &[&RenderParameter],
    budget: &mut Budget,
) -> Result<Table, EngineError> {
    let table_config = config.arguments().table();
    let mut table = base_table(
        table_config.box_kind(),
        table_config.padding(),
        table_config.collapse_padding(),
        table_config.pad_edge(),
        table_config.expand(),
        table_config.show_lines(),
        table_config.leading(),
        table_config.row_styles(),
        table_config.border_style(),
    );
    for _ in 0..4 {
        table.add_column(Column::with_header_str("").ratio(1));
    }
    for parameter in parameters {
        budget.work(4)?;
        table.add_row(Row::new(vec![
            Box::new(Text::styled(
                if parameter.required {
                    config.strings().required_marker()
                } else {
                    ""
                },
                style(config.options().styles().required_marker()),
            )),
            Box::new(Text::styled(
                parameter.name.to_uppercase(),
                style(config.options().styles().argument_name()),
            )),
            Box::new(Text::styled(
                parameter.display_metavar.as_deref().unwrap_or(""),
                style(config.options().styles().metavar()),
            )),
            Box::new(option_help(config, parameter)?),
        ]));
    }
    Ok(table)
}

fn command_table(
    config: &RichClickResolvedConfig,
    registrations: &[&RenderRegistration],
    budget: &mut Budget,
) -> Result<Table, EngineError> {
    let table_config = config.commands().table();
    let mut table = base_table(
        table_config.box_kind(),
        table_config.padding(),
        table_config.collapse_padding(),
        table_config.pad_edge(),
        table_config.expand(),
        table_config.show_lines(),
        table_config.leading(),
        table_config.row_styles(),
        table_config.border_style(),
    );
    for _ in table_config.columns() {
        table.add_column(Column::with_header_str("").ratio(1));
    }
    for registration in registrations {
        let aliases = registration.aliases.join(config.strings().list_delimiter());
        let mut row = Vec::new();
        for column in table_config.columns() {
            budget.work(1)?;
            let text = match column {
                CommandColumn::Name => Text::styled(
                    &registration.registered_name,
                    style(config.commands().styles().name()),
                ),
                CommandColumn::Aliases => {
                    Text::styled(&aliases, style(config.commands().styles().alias()))
                }
                CommandColumn::NameWithAliases => {
                    let mut text = Text::styled(
                        &registration.registered_name,
                        style(config.commands().styles().name()),
                    );
                    if !aliases.is_empty() {
                        text.append(
                            config.strings().option_delimiter(),
                            Some(style(config.commands().styles().help())),
                        );
                        text.append(&aliases, Some(style(config.commands().styles().alias())));
                    }
                    text
                }
                CommandColumn::Help => command_help(config, registration),
            };
            row.push(Box::new(text) as RenderBox);
        }
        table.add_row(Row::new(row));
    }
    Ok(table)
}

fn command_help(config: &RichClickResolvedConfig, registration: &RenderRegistration) -> Text {
    let mut text = Text::new();
    let mut first = true;
    for section in config.commands().table().help_sections() {
        match section {
            CommandHelpSection::Help if !registration.short_help.is_empty() => {
                text.append(
                    &registration.short_help,
                    Some(style(config.commands().styles().help())),
                );
                if config.commands().show_aliases_in_help_text() && !registration.aliases.is_empty()
                {
                    text.append("  ", Some(style(config.commands().styles().help())));
                    let aliases = substitute(
                        config.strings().aliases_template().as_str(),
                        &registration.aliases.join(config.strings().list_delimiter()),
                    );
                    let alias_style = config
                        .help_text()
                        .alias_style()
                        .map_or_else(|| style(config.commands().styles().help()), style);
                    text.append(aliases, Some(alias_style));
                }
                first = false;
            }
            CommandHelpSection::Deprecated => {
                if let Some(reason) = &registration.deprecated_reason {
                    if !first {
                        text.append(" ", Some(style(config.commands().styles().help())));
                    }
                    let value = if reason.is_empty() {
                        config.strings().deprecated().clone()
                    } else {
                        substitute(
                            config.strings().deprecated_reason_template().as_str(),
                            reason,
                        )
                    };
                    text.append(value, Some(style(config.help_text().deprecated_style())));
                    first = false;
                }
            }
            CommandHelpSection::Help => {}
        }
    }
    text
}

fn build_combined_parameter_panel(
    config: &RichClickResolvedConfig,
    arguments: &[&RenderParameter],
    options: &[&RenderParameter],
    budget: &mut Budget,
) -> Result<RenderBox, EngineError> {
    let mut table = Table::grid().with_expand(true);
    table.add_column(Column::with_header_str("").ratio(1));
    for argument in arguments {
        budget.work(1)?;
        let mut row = Text::styled(
            argument.name.to_uppercase(),
            style(config.options().styles().argument_name()),
        );
        row.append("  ", Some(style(config.options().styles().help())));
        row.append_text(&option_help(config, argument)?);
        table.add_row(Row::new(vec![Box::new(row)]));
    }
    for option in options {
        budget.work(1)?;
        let mut row = spelling_text(config, &option.short_spellings, false, false);
        append_spelling_vector(&mut row, config, &option.long_spellings, true);
        row.append("  ", Some(style(config.options().styles().help())));
        row.append_text(&option_help(config, option)?);
        table.add_row(Row::new(vec![Box::new(row)]));
    }
    Ok(Box::new(panel(
        config.strings().options_panel_title(),
        None,
        config.layout().inline_panel_help(),
        None,
        table,
        config.options().panel().box_kind(),
        config.options().panel().border_style(),
        config.options().panel().title_style(),
        config.options().panel().help_style(),
        config.options().panel().style(),
        config.options().panel().padding(),
        config.options().panel().align(),
        config.options().panel().expand(),
        config,
    )))
}

#[allow(clippy::too_many_arguments)]
fn base_table(
    box_kind: Option<rich_click_rs::generated_config::BoxKind>,
    padding: ConfigPadding,
    collapse_padding: bool,
    pad_edge: bool,
    expand: bool,
    show_lines: bool,
    leading: u32,
    row_styles: &[StyleSpec],
    border_style: &StyleSpec,
) -> Table {
    Table::new()
        .with_show_header(false)
        .with_box(box_kind.map(rich_box))
        .with_padding_dims(padding_tuple(padding))
        .with_collapse_padding(collapse_padding)
        .with_pad_edge(pad_edge)
        .with_expand(expand)
        .with_show_lines(show_lines)
        .with_leading(leading as usize)
        .with_row_styles(row_styles.iter().map(style).collect())
        .with_border_style(style(border_style))
}

fn build_error_sections(
    bundle: &ErrorBundle,
    config: &RichClickResolvedConfig,
    budget: &mut Budget,
) -> Result<Vec<RenderBox>, EngineError> {
    let mut sections = Vec::new();
    if let Some(command) = &bundle.command {
        if matches!(
            bundle.render_class,
            RenderErrorClass::Usage | RenderErrorClass::Validation
        ) && !command.usage.is_empty()
        {
            sections.push(Box::new(padded(
                usage_text(&command.usage, config),
                config.usage().padding(),
                style(config.usage().padding_style()),
            )) as RenderBox);
        }
    }
    let mut message = if bundle.render_class == RenderErrorClass::Abort {
        config.errors().aborted_text().to_owned()
    } else {
        bundle.error.display_text.clone()
    };
    if config.errors().show_parameter_source() {
        if let Some(source) = structured_parameter_source(bundle) {
            let suffix = substitute(config.errors().parameter_source_template().as_str(), source);
            message = append_to_first_line(&message, &suffix);
        }
    }
    budget.own(message.len())?;
    let message_style = if bundle.render_class == RenderErrorClass::Abort {
        style(config.errors().aborted_style())
    } else {
        style(config.errors().message_style())
    };
    let body = text_from_mode(
        &message,
        config.text().markup(),
        config.text().emojis(),
        message_style,
    )?;
    if let Some(box_kind) = config.errors().panel().box_kind() {
        let title = Text::styled(
            substitute(
                config.strings().panel_title_template().as_str(),
                config.strings().errors_panel_title(),
            ),
            style(config.errors().panel().border_style()),
        );
        sections.push(Box::new(
            Panel::new(Box::new(body))
                .with_title_text(title)
                .with_box(rich_box(box_kind))
                .with_border_style(style(config.errors().panel().border_style()))
                .with_padding(padding_tuple(config.errors().panel().padding()))
                .with_title_align(rich_align(config.errors().panel().align())),
        ));
    } else {
        sections.push(Box::new(padded(
            body,
            config.errors().panel().padding(),
            Style::default(),
        )));
    }

    let base_suggestion_style = config
        .errors()
        .suggestion_style()
        .map_or_else(|| style(config.options().styles().help()), style);
    if let Some(suggestion) = config.errors().suggestion() {
        sections.push(Box::new(padded(
            Text::styled(suggestion, base_suggestion_style),
            config.errors().suggestion_padding(),
            style(config.errors().message_style()),
        )));
    }
    for (suggestion_index, suggestion) in bundle.error.suggestions.iter().enumerate() {
        let suggestion_index = u32::try_from(suggestion_index)
            .map_err(|_| EngineError::InvalidSnapshot("suggestion index overflow"))?;
        let spans = structured_suggestion_spans(bundle, suggestion_index, suggestion)?;
        sections.push(Box::new(padded(
            suggestion_text(
                &spans,
                base_suggestion_style,
                config.errors().suggestion_command_style().map(style),
            ),
            config.errors().suggestion_padding(),
            style(config.errors().message_style()),
        )));
    }
    if let Some(epilogue) = config.errors().epilogue() {
        sections.push(Box::new(padded(
            Text::styled(epilogue, style(config.errors().message_style())),
            config.errors().epilogue_padding(),
            style(config.errors().message_style()),
        )));
    }
    Ok(sections)
}

fn structured_suggestion_spans<'a>(
    bundle: &'a ErrorBundle,
    suggestion_index: u32,
    suggestion: &'a str,
) -> Result<Vec<SuggestionSpan<'a>>, EngineError> {
    let mut output = Vec::new();
    let mut cursor = 0usize;
    for span in bundle
        .error
        .suggestion_command_spans
        .iter()
        .filter(|span| span.suggestion_index == suggestion_index)
    {
        let start = usize::try_from(span.byte_start)
            .map_err(|_| EngineError::InvalidSnapshot("suggestion span start overflow"))?;
        let end = usize::try_from(span.byte_end)
            .map_err(|_| EngineError::InvalidSnapshot("suggestion span end overflow"))?;
        if cursor < start {
            output.push(SuggestionSpan::Text(&suggestion[cursor..start]));
        }
        output.push(SuggestionSpan::CommandCandidate(&suggestion[start..end]));
        cursor = end;
    }
    if cursor < suggestion.len() {
        output.push(SuggestionSpan::Text(&suggestion[cursor..]));
    }
    if output.is_empty() {
        output.push(SuggestionSpan::Text(suggestion));
    }
    Ok(output)
}

fn structured_parameter_source(bundle: &ErrorBundle) -> Option<&str> {
    let name = bundle.error.parameter_name.as_deref()?;
    let source = bundle
        .context
        .parameter_sources
        .iter()
        .find(|source| source.parameter_name == name)?;
    Some(match source.source {
        1 => "command line",
        2 => "environment",
        3 => "default map",
        4 => "prompt",
        5 => "default",
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SuggestionSpan<'a> {
    Text(&'a str),
    CommandCandidate(&'a str),
}

fn suggestion_text(
    spans: &[SuggestionSpan<'_>],
    base_style: Style,
    command_style: Option<Style>,
) -> Text {
    let mut text = Text::new();
    for span in spans {
        match span {
            SuggestionSpan::Text(value) => text.append(*value, Some(base_style)),
            SuggestionSpan::CommandCandidate(value) => {
                text.append(*value, Some(command_style.unwrap_or(base_style)))
            }
        }
    }
    text
}

fn usage_text(usage: &str, config: &RichClickResolvedConfig) -> Text {
    let mut text = Text::styled(usage, style(config.usage().style()));
    if let Some(command) = usage.strip_prefix("Usage: ") {
        let command_chars = command.find(' ').unwrap_or(command.len());
        let start = "Usage: ".chars().count();
        let end = start + command[..command_chars].chars().count();
        text.stylize(start, end, style(config.usage().command_style()));
    }
    text
}

fn text_from_mode(
    value: &str,
    mode: TextMarkup,
    emojis: Option<bool>,
    base_style: Style,
) -> Result<Text, EngineError> {
    let normalized = normalize_controls(value);
    let mut text = match mode {
        TextMarkup::Ansi => Text::from_ansi(&normalized),
        TextMarkup::Rich => Text::from_markup(&normalized, emojis.unwrap_or(true))
            .map_err(|_| EngineError::InvalidMarkup("render text"))?,
        // Block Markdown uses the dedicated pure renderable in the help path;
        // scalar header/footer/error fields remain literal by contract.
        TextMarkup::Markdown | TextMarkup::None => Text::plain(normalized),
    };
    if !text.is_empty() {
        text.stylize(0, text.len(), base_style);
    }
    Ok(text)
}

fn normalize_controls(value: &str) -> String {
    let before_form_feed = value.split('\u{c}').next().unwrap_or(value);
    let mut output = String::with_capacity(before_form_feed.len());
    for paragraph in before_form_feed.split("\n\n") {
        if !output.is_empty() {
            output.push('\n');
        }
        if paragraph.starts_with('\u{8}') {
            output.push_str(&paragraph.replace("\u{8}\n", "").replace('\u{8}', ""));
        } else {
            output.push_str(&paragraph.replace('\n', " "));
        }
    }
    output
}

fn normalize_help(value: &str, paragraph_linebreaks: Option<&str>) -> String {
    let normalized = normalize_controls(value);
    paragraph_linebreaks.map_or(normalized.clone(), |separator| {
        normalized.replace('\n', separator)
    })
}

fn apply_first_line_padding(value: &mut String, padding: ConfigPadding) {
    let [top, right, bottom, left] = padding.values();
    if [top, right, bottom, left] == [0; 4] {
        return;
    }
    let (first, rest) = value.split_once('\n').unwrap_or((value.as_str(), ""));
    let mut output = String::new();
    output.push_str(&"\n".repeat(top as usize));
    output.push_str(&" ".repeat(left as usize));
    output.push_str(first);
    output.push_str(&" ".repeat(right as usize));
    output.push_str(&"\n".repeat(bottom as usize));
    if !rest.is_empty() {
        output.push('\n');
        output.push_str(rest);
    }
    *value = output;
}

fn append_to_first_line(value: &str, suffix: &str) -> String {
    match value.split_once('\n') {
        Some((first, rest)) => format!("{first}{suffix}\n{rest}"),
        None => format!("{value}{suffix}"),
    }
}

fn substitute(template: &str, value: &str) -> String {
    template.replacen("{}", value, 1)
}

fn deprecated_text(config: &RichClickResolvedConfig, reason: &str) -> String {
    if reason.is_empty() {
        config.strings().deprecated().clone()
    } else {
        substitute(
            config.strings().deprecated_reason_template().as_str(),
            reason,
        )
    }
}

fn style(spec: &StyleSpec) -> Style {
    Style::parse(spec.as_str()).expect("resolved config contains a validated style")
}

fn rich_box(kind: rich_click_rs::generated_config::BoxKind) -> rich_rs::r#box::Box {
    use rich_click_rs::generated_config::BoxKind;
    use rich_rs::r#box::*;
    match kind {
        BoxKind::Ascii => ASCII,
        BoxKind::Ascii2 => ASCII2,
        BoxKind::AsciiDoubleHead => ASCII_DOUBLE_HEAD,
        BoxKind::Square => SQUARE,
        BoxKind::SquareDoubleHead => SQUARE_DOUBLE_HEAD,
        BoxKind::Minimal => MINIMAL,
        BoxKind::MinimalHeavyHead => MINIMAL_HEAVY_HEAD,
        BoxKind::MinimalDoubleHead => MINIMAL_DOUBLE_HEAD,
        BoxKind::Simple => SIMPLE,
        BoxKind::SimpleHead => SIMPLE_HEAD,
        BoxKind::SimpleHeavy => SIMPLE_HEAVY,
        BoxKind::Horizontals => HORIZONTALS,
        BoxKind::Rounded => ROUNDED,
        BoxKind::Heavy => HEAVY,
        BoxKind::HeavyEdge => HEAVY_EDGE,
        BoxKind::HeavyHead => HEAVY_HEAD,
        BoxKind::Double => DOUBLE,
        BoxKind::DoubleEdge => DOUBLE_EDGE,
        BoxKind::Markdown => MARKDOWN,
    }
}

fn rich_align(align: ConfigAlign) -> rich_rs::AlignMethod {
    match align {
        ConfigAlign::Left => rich_rs::AlignMethod::Left,
        ConfigAlign::Center => rich_rs::AlignMethod::Center,
        ConfigAlign::Right => rich_rs::AlignMethod::Right,
    }
}

fn padding_tuple(padding: ConfigPadding) -> (usize, usize, usize, usize) {
    let [top, right, bottom, left] = padding.values();
    (top as usize, right as usize, bottom as usize, left as usize)
}

fn padded(renderable: impl Renderable + 'static, padding: ConfigPadding, style: Style) -> Padding {
    Padding::new(Box::new(renderable), padding_tuple(padding)).with_style(style)
}

fn pad_title(mut title: Text, count: u32) -> Text {
    if count == 0 {
        return title;
    }
    let spaces = " ".repeat(count as usize);
    let mut padded = Text::plain(&spaces);
    padded.append_text(&title);
    padded.append(spaces, None);
    title = padded;
    title
}

fn render_sections(
    sections: Vec<RenderBox>,
    profile: ConsoleProfile,
    budget: &mut Budget,
) -> Result<Vec<u8>, EngineError> {
    let console = Console::capture_with_options(ConsoleOptions {
        size: (profile.width, profile.height),
        min_width: profile.width,
        max_width: profile.width,
        max_height: profile.height,
        height: Some(profile.height),
        is_terminal: false,
        encoding: "utf-8".to_owned(),
        legacy_windows: false,
        markup: Some(false),
        markup_enabled: false,
        emoji_enabled: false,
        highlight: Some(false),
        highlight_enabled: false,
        disable_line_wrap: false,
        color_system: profile.color,
        ..ConsoleOptions::default()
    });
    let mut output = Vec::new();
    for (section_index, section) in sections.iter().enumerate() {
        budget.work(1)?;
        if section_index != 0 {
            extend_output(&mut output, b"\n", budget)?;
        }
        let lines = console.render_lines(
            section.as_ref(),
            Some(console.options()),
            None,
            false,
            false,
        );
        for line in lines {
            budget.work(1)?;
            for segment in line {
                budget.work(1)?;
                if segment.control.is_some() {
                    return Err(EngineError::RichRender);
                }
                let rendered =
                    if let (Some(segment_style), Some(color)) = (segment.style, profile.color) {
                        segment_style.render(&segment.text, color)
                    } else {
                        segment.text.into_owned()
                    };
                if profile.hyperlinks {
                    if let Some(metadata) = segment.meta.as_ref() {
                        if let Some(link) = metadata.link.as_deref() {
                            if link.chars().any(char::is_control) {
                                return Err(EngineError::DisallowedControl(
                                    "rendered hyperlink target",
                                ));
                            }
                            let id = metadata.link_id.as_deref().unwrap_or("");
                            if id.chars().any(char::is_control) {
                                return Err(EngineError::DisallowedControl(
                                    "rendered hyperlink id",
                                ));
                            }
                            let parameters = if id.is_empty() {
                                String::new()
                            } else {
                                format!("id={id}")
                            };
                            let opening = format!("\u{1b}]8;{parameters};{link}\u{1b}\\");
                            let charged = opening
                                .len()
                                .checked_add(rendered.len())
                                .and_then(|value| value.checked_add(7))
                                .ok_or(EngineError::IntermediateBytesLimit)?;
                            budget.intermediate(charged)?;
                            budget.own(charged)?;
                            extend_output(&mut output, opening.as_bytes(), budget)?;
                            extend_output(&mut output, rendered.as_bytes(), budget)?;
                            extend_output(&mut output, b"\x1b]8;;\x1b\\", budget)?;
                            continue;
                        }
                    }
                }
                budget.intermediate(rendered.len())?;
                budget.own(rendered.len())?;
                extend_output(&mut output, rendered.as_bytes(), budget)?;
            }
            extend_output(&mut output, b"\n", budget)?;
        }
    }
    if std::str::from_utf8(&output).is_err() {
        return Err(EngineError::RichRender);
    }
    Ok(output)
}

fn extend_output(output: &mut Vec<u8>, bytes: &[u8], budget: &Budget) -> Result<(), EngineError> {
    budget.output(output.len(), bytes.len())?;
    output.extend_from_slice(bytes);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use click::snapshot::{
        RenderGraphIndex, RenderNodeIdentity, RenderParameterIdentity, RenderRegistrationIdentity,
    };
    use rich_click_rs::generated_config::{
        CommandGroup, ConfigErrorCode, ErrorsPatch, GroupsPatch, OptionGroup, OptionsPatch, Patch,
        RichClickConfigBuilder, RichClickConfigPatch, StringsPatch, StyleSpec,
    };

    fn base_bundle() -> HelpBundle {
        let fingerprint = [7; 32];
        HelpBundle {
            command: click::snapshot::RenderCommandView {
                target_node_id: 1,
                kind: CommandKind::Group,
                target_registration_id: None,
                canonical_name: Some("demo".to_owned()),
                command_path: "demo".to_owned(),
                usage: "Usage: demo [OPTIONS]".to_owned(),
                help: Some("Demo help".to_owned()),
                epilog: Some("Demo epilog".to_owned()),
                short_help: Some("Demo".to_owned()),
                deprecated_reason: None,
                effective_parameters: vec![RenderParameter {
                    id: 10,
                    kind: ParameterKind::Option,
                    display_index: 0,
                    name: "force".to_owned(),
                    long_spellings: vec![
                        OptionSpelling {
                            spelling: "--no-trick".to_owned(),
                            branch: SpellingBranch::Primary,
                        },
                        OptionSpelling {
                            spelling: "--without".to_owned(),
                            branch: SpellingBranch::Secondary,
                        },
                    ],
                    short_spellings: vec![
                        OptionSpelling {
                            spelling: "-f".to_owned(),
                            branch: SpellingBranch::Primary,
                        },
                        OptionSpelling {
                            spelling: "-x".to_owned(),
                            branch: SpellingBranch::Secondary,
                        },
                    ],
                    display_label: "--no-trick/--without".to_owned(),
                    display_metavar: Some("INTEGER".to_owned()),
                    display_help: "Force deployment".to_owned(),
                    required: false,
                    deprecated_reason: None,
                    default_disposition: DefaultDisplayDisposition::None,
                    default_display_text: None,
                    environment_names: Vec::new(),
                    is_flag: Some(true),
                    is_bool_flag: Some(true),
                    count_mode: Some(false),
                    prompt_text: None,
                    confirmation_prompt: Some(false),
                    hide_input: Some(false),
                    synthetic_help_option: false,
                    effective_show_environment: false,
                    has_exact_secondary_branch_value: Some(true),
                    range_display: Some(click::snapshot::RangeDisplay {
                        numeric_kind: 1,
                        minimum_bound_kind: 2,
                        minimum_text: Some("1".to_owned()),
                        maximum_bound_kind: 2,
                        maximum_text: Some("9".to_owned()),
                        canonical_fragment: "1<=x<=9".to_owned(),
                    }),
                }],
                effective_registrations: vec![RenderRegistration {
                    id: 20,
                    target_node_id: 2,
                    registered_name: "deploy".to_owned(),
                    canonical_name: "deploy".to_owned(),
                    aliases: vec!["ship".to_owned()],
                    short_help: "Deploy application".to_owned(),
                    deprecated_reason: None,
                    display_index: 0,
                }],
                graph_feature_bits: 0,
            },
            context: RenderContextView {
                active_context_id: 1,
                command_path: "demo".to_owned(),
                terminal_width: 100,
                terminal_height: 30,
                maximum_content_width: None,
                terminal_capability_bits: CAPABILITY_UNICODE,
                color_policy: 3,
                show_default_policy: 1,
                help_option_names: vec!["--help".to_owned()],
                parameter_sources: Vec::new(),
            },
            graph_fingerprint: fingerprint,
            target_node_id: 1,
            target_registration_id: None,
            render_request_id: 77,
            graph_index: RenderGraphIndex {
                nodes: vec![
                    RenderNodeIdentity {
                        id: 1,
                        kind: CommandKind::Group,
                    },
                    RenderNodeIdentity {
                        id: 2,
                        kind: CommandKind::Command,
                    },
                ],
                parameters: vec![RenderParameterIdentity {
                    id: 10,
                    owner_node_id: 1,
                    kind: ParameterKind::Option,
                }],
                registrations: vec![RenderRegistrationIdentity {
                    id: 20,
                    parent_node_id: 1,
                    target_node_id: 2,
                }],
                maximum_node_id: 2,
                maximum_parameter_id: 10,
                maximum_registration_id: 20,
                graph_feature_bits: 0,
            },
            operation_role: RenderOperationRole::GroupHelp,
        }
    }

    fn resolved(patch: RichClickConfigPatch) -> RichClickResolvedConfig {
        let mut builder = RichClickConfigBuilder::default();
        builder.apply_patch(patch).unwrap();
        builder.build()
    }

    fn error_bundle() -> ErrorBundle {
        let mut error = click::snapshot::ErrorSnapshot::new(1001, 1, 2, "Invalid command");
        error.suggestions = vec!["Try deploy or status".to_owned()];
        error.suggestion_command_spans = vec![
            click::snapshot::SuggestionCommandSpan {
                suggestion_index: 0,
                byte_start: 4,
                byte_end: 10,
            },
            click::snapshot::SuggestionCommandSpan {
                suggestion_index: 0,
                byte_start: 14,
                byte_end: 20,
            },
        ];
        ErrorBundle {
            error,
            command: None,
            context: base_bundle().context,
            graph_fingerprint: [7; 32],
            target_node_id: None,
            target_registration_id: None,
            render_class: RenderErrorClass::Validation,
            render_request_id: 78,
            operation_role: RenderOperationRole::StructuredError,
        }
    }

    fn render_with(config: &RichClickResolvedConfig, ansi: bool) -> String {
        let mut bundle = base_bundle();
        bundle.context.color_policy = if ansi { 3 } else { 1 };
        String::from_utf8(
            render_help(&bundle, config, RenderLimits::default())
                .unwrap()
                .bytes,
        )
        .unwrap()
    }

    #[test]
    fn semantic_secondary_styles_change_only_ansi_bytes() {
        let baseline = resolved(RichClickConfigPatch::default());
        let configured = resolved(RichClickConfigPatch {
            options: OptionsPatch {
                styles: rich_click_rs::generated_config::OptionsStylesPatch {
                    negative_long_name: Patch::Value(StyleSpec::parse("bold red").unwrap()),
                    negative_short_name: Patch::Value(StyleSpec::parse("bold magenta").unwrap()),
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        });
        assert_eq!(
            render_with(&baseline, false),
            render_with(&configured, false)
        );
        let ansi = render_with(&configured, true);
        assert!(ansi.contains("--no-trick"));
        assert!(ansi.contains("--without"));
        assert!(ansi.contains("-x"));
        assert_ne!(render_with(&baseline, true), ansi);
    }

    #[test]
    fn canonical_range_token_drives_both_templates_and_one_style_span() {
        let configured = resolved(RichClickConfigPatch {
            options: OptionsPatch {
                styles: rich_click_rs::generated_config::OptionsStylesPatch {
                    appended_range: Patch::Value(StyleSpec::parse("bold red").unwrap()),
                    ..Default::default()
                },
                table: rich_click_rs::generated_config::OptionsTablePatch {
                    help_sections: Patch::Value(vec![OptionHelpSection::Range]),
                    ..Default::default()
                },
                ..Default::default()
            },
            strings: StringsPatch {
                range_template: Patch::Value(
                    rich_click_rs::generated_config::TemplateSpec::parse("range<{}>").unwrap(),
                ),
                appended_range_template: Patch::Value(
                    rich_click_rs::generated_config::TemplateSpec::parse("append<{}>").unwrap(),
                ),
                ..Default::default()
            },
            ..Default::default()
        });
        let plain = render_with(&configured, false);
        assert!(plain.contains("append<range<1<=x<=9>>"));
        let ansi = render_with(&configured, true);
        assert!(ansi.contains("append<range<1<=x<=9>>"));
        assert!(ansi.contains("\u{1b}["));
    }

    #[test]
    fn stable_id_option_and_command_groups_change_plain_and_ansi_layout() {
        let bundle = base_bundle();
        let grouped = resolved(RichClickConfigPatch {
            groups: GroupsPatch {
                options: Patch::Value(vec![OptionGroup {
                    command_graph_fingerprint: bundle.graph_fingerprint,
                    target_command_id: 1,
                    name: "Deployment flags".to_owned(),
                    item_ids: vec![10],
                    help: Some("Choose carefully".to_owned()),
                    inline_help_in_title: Some(true),
                    title_style: None,
                    help_style: None,
                }]),
                commands: Patch::Value(vec![CommandGroup {
                    command_graph_fingerprint: bundle.graph_fingerprint,
                    target_command_id: 1,
                    name: "Actions".to_owned(),
                    item_ids: vec![20],
                    help: None,
                    inline_help_in_title: None,
                    title_style: None,
                    help_style: None,
                }]),
            },
            ..Default::default()
        });
        let baseline = resolved(RichClickConfigPatch::default());
        let plain = render_with(&grouped, false);
        assert!(plain.contains("Deployment flags"));
        assert!(plain.contains("Actions"));
        assert_ne!(render_with(&baseline, false), plain);
        assert_ne!(render_with(&baseline, true), render_with(&grouped, true));
    }

    #[test]
    fn command_candidate_style_uses_only_structured_spans() {
        let baseline = resolved(RichClickConfigPatch::default());
        let configured = resolved(RichClickConfigPatch {
            errors: ErrorsPatch {
                suggestion_command_style: Patch::Value(StyleSpec::parse("bold red").unwrap()),
                ..Default::default()
            },
            ..Default::default()
        });
        let mut plain_bundle = error_bundle();
        plain_bundle.context.color_policy = 1;
        let baseline_plain = render_error(&plain_bundle, &baseline, RenderLimits::default())
            .unwrap()
            .bytes;
        let configured_plain = render_error(&plain_bundle, &configured, RenderLimits::default())
            .unwrap()
            .bytes;
        assert_eq!(baseline_plain, configured_plain);

        let mut ansi_bundle = error_bundle();
        ansi_bundle.context.color_policy = 3;
        let baseline_ansi = render_error(&ansi_bundle, &baseline, RenderLimits::default())
            .unwrap()
            .bytes;
        let ansi = String::from_utf8(
            render_error(&ansi_bundle, &configured, RenderLimits::default())
                .unwrap()
                .bytes,
        )
        .unwrap();
        assert_ne!(baseline_ansi, ansi.as_bytes());
        assert!(ansi.contains("deploy"));
        assert!(ansi.contains("status"));
        assert!(ansi.contains("\u{1b}["));

        let mut invalid = error_bundle();
        invalid.error.suggestion_command_spans[1].byte_start = 9;
        assert!(matches!(
            render_error(&invalid, &configured, RenderLimits::default()),
            Err(EngineError::InvalidSnapshot(
                "suggestion spans are unordered or overlap"
            ))
        ));
    }

    #[test]
    fn inactive_group_binding_failure_precedes_target_filter() {
        let mut bundle = base_bundle();
        bundle.graph_index.nodes.push(RenderNodeIdentity {
            id: 3,
            kind: CommandKind::Group,
        });
        let config = resolved(RichClickConfigPatch {
            groups: GroupsPatch {
                options: Patch::Value(vec![OptionGroup {
                    command_graph_fingerprint: bundle.graph_fingerprint,
                    target_command_id: 3,
                    name: "Inactive".to_owned(),
                    item_ids: vec![999],
                    help: None,
                    inline_help_in_title: None,
                    title_style: None,
                    help_style: None,
                }]),
                ..Default::default()
            },
            ..Default::default()
        });
        let error = render_help(&bundle, &config, RenderLimits::default()).unwrap_err();
        match error {
            EngineError::InvalidConfig(error) => {
                assert_eq!(error.code, ConfigErrorCode::UnknownReference)
            }
            other => panic!("unexpected error: {other}"),
        }
    }

    #[test]
    fn plain_context_is_absolute_color_ceiling_and_controls_reject() {
        let config = resolved(RichClickConfigPatch::default());
        let plain = render_with(&config, false);
        assert!(!plain.contains('\u{1b}'));
        let mut bundle = base_bundle();
        bundle.command.help = Some("bad\u{1b}[2J".to_owned());
        assert!(matches!(
            render_help(&bundle, &config, RenderLimits::default()),
            Err(EngineError::DisallowedControl(_))
        ));
    }
}
