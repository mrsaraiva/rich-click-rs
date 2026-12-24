use std::error::Error;
use std::fmt;

use rich_rs::{ColorSystem, Column, Console, ConsoleOptions, Panel, Row, Style, Table, Text};

use crate::{
    DecodeError, ErrorSnapshot, HelpSnapshot, ParameterKind, ParameterPresentation, Snapshot,
    SnapshotLimits,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnsiColor {
    Standard,
    EightBit,
    TrueColor,
}

impl AnsiColor {
    fn rich(self) -> ColorSystem {
        match self {
            Self::Standard => ColorSystem::Standard,
            Self::EightBit => ColorSystem::EightBit,
            Self::TrueColor => ColorSystem::TrueColor,
        }
    }
}

/// Explicit console configuration. No value is inferred from the process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderOptions {
    pub width: usize,
    pub height: usize,
    pub ansi_color: AnsiColor,
    pub max_output_bytes: usize,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            width: 80,
            height: 24,
            ansi_color: AnsiColor::EightBit,
            max_output_bytes: 16 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderKind {
    Help,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedSnapshot {
    pub kind: RenderKind,
    pub plain: Vec<u8>,
    pub ansi: Vec<u8>,
}

/// Fields the current bounded renderer can consume semantically.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RendererCapabilities {
    pub authoritative_help_text: bool,
    pub command_graph: bool,
    pub semantic_parameter_tables: bool,
}

pub const fn capabilities() -> RendererCapabilities {
    RendererCapabilities {
        authoritative_help_text: true,
        command_graph: true,
        semantic_parameter_tables: true,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderFailureCode {
    Decode,
    UnsupportedArtifact,
    InvalidContent,
    InvalidOptions,
    LimitExceeded,
}

#[derive(Debug)]
pub enum RenderError {
    Decode(DecodeError),
    UnsupportedArtifact(&'static str),
    InvalidContent(&'static str),
    InvalidOptions(&'static str),
    LimitExceeded(&'static str),
}

impl RenderError {
    pub const fn code(&self) -> RenderFailureCode {
        match self {
            Self::Decode(_) => RenderFailureCode::Decode,
            Self::UnsupportedArtifact(_) => RenderFailureCode::UnsupportedArtifact,
            Self::InvalidContent(_) => RenderFailureCode::InvalidContent,
            Self::InvalidOptions(_) => RenderFailureCode::InvalidOptions,
            Self::LimitExceeded(_) => RenderFailureCode::LimitExceeded,
        }
    }
}

impl fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(error) => error.fmt(formatter),
            Self::UnsupportedArtifact(detail) => {
                write!(formatter, "unsupported render artifact: {detail}")
            }
            Self::InvalidContent(detail) => write!(formatter, "invalid render content: {detail}"),
            Self::InvalidOptions(detail) => write!(formatter, "invalid render options: {detail}"),
            Self::LimitExceeded(detail) => write!(formatter, "render limit exceeded: {detail}"),
        }
    }
}

impl Error for RenderError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Decode(error) => Some(error),
            Self::UnsupportedArtifact(_)
            | Self::InvalidContent(_)
            | Self::InvalidOptions(_)
            | Self::LimitExceeded(_) => None,
        }
    }
}

impl From<DecodeError> for RenderError {
    fn from(value: DecodeError) -> Self {
        Self::Decode(value)
    }
}

/// Decode and render one Help or Error snapshot to owned plain and ANSI bytes.
pub fn render_snapshot(
    bytes: &[u8],
    limits: SnapshotLimits,
    options: RenderOptions,
) -> Result<RenderedSnapshot, RenderError> {
    validate_options(options)?;
    let snapshot = Snapshot::decode(bytes, limits)?;
    validate_render_content(&snapshot)?;
    preflight_output(&snapshot, options)?;
    let kind = match &snapshot {
        Snapshot::Command(_) => {
            return Err(RenderError::UnsupportedArtifact(
                "Command snapshots have no render outcome",
            ));
        }
        Snapshot::Help(_) => RenderKind::Help,
        Snapshot::Error(_) => RenderKind::Error,
    };
    let plain = render_one(&snapshot, options, None)?;
    let ansi = render_one(&snapshot, options, Some(options.ansi_color.rich()))?;
    Ok(RenderedSnapshot { kind, plain, ansi })
}

fn validate_render_content(snapshot: &Snapshot) -> Result<(), RenderError> {
    match snapshot {
        Snapshot::Command(_) => Ok(()),
        Snapshot::Help(help) => {
            reject_controls(&help.help, true, "help text contains a terminal control")?;
            let target = help
                .target_command()
                .ok_or(RenderError::InvalidContent("help target command is absent"))?;
            reject_controls(
                &target.name,
                false,
                "command name contains a terminal control",
            )?;
            for parameter in help
                .target_parameters()
                .filter(|parameter| !parameter.hidden)
            {
                validate_parameter_content(parameter)?;
            }
            Ok(())
        }
        Snapshot::Error(error) => {
            reject_controls(
                &error.display_text,
                true,
                "error text contains a terminal control",
            )?;
            if let Some(command_path) = &error.command_path {
                reject_controls(
                    command_path,
                    false,
                    "command path contains a terminal control",
                )?;
            }
            Ok(())
        }
    }
}

fn validate_parameter_content(parameter: &ParameterPresentation) -> Result<(), RenderError> {
    reject_controls(
        &parameter.name,
        false,
        "parameter name contains a terminal control",
    )?;
    for spelling in &parameter.spellings {
        reject_controls(
            spelling,
            false,
            "parameter spelling contains a terminal control",
        )?;
    }
    if let Some(help) = &parameter.help {
        reject_controls(help, true, "parameter help contains a terminal control")?;
    }
    reject_controls(
        &parameter.metavar,
        false,
        "parameter metavar contains a terminal control",
    )?;
    reject_controls(
        &parameter.type_label,
        false,
        "parameter type label contains a terminal control",
    )
}

fn reject_controls(
    value: &str,
    allow_body_whitespace: bool,
    detail: &'static str,
) -> Result<(), RenderError> {
    let invalid = value.chars().any(|character| {
        character.is_control() && !(allow_body_whitespace && matches!(character, '\n' | '\t'))
    });
    if invalid {
        Err(RenderError::InvalidContent(detail))
    } else {
        Ok(())
    }
}

fn validate_options(options: RenderOptions) -> Result<(), RenderError> {
    if !(20..=4096).contains(&options.width) {
        return Err(RenderError::InvalidOptions("width must be in 20..=4096"));
    }
    if !(1..=4096).contains(&options.height) {
        return Err(RenderError::InvalidOptions("height must be in 1..=4096"));
    }
    if !(1..=64 * 1024 * 1024).contains(&options.max_output_bytes) {
        return Err(RenderError::InvalidOptions(
            "max_output_bytes must be in 1..=67108864",
        ));
    }
    Ok(())
}

fn preflight_output(snapshot: &Snapshot, options: RenderOptions) -> Result<(), RenderError> {
    let (parameter_cells, parameter_bytes) = match snapshot {
        Snapshot::Help(help) => help
            .target_parameters()
            .filter(|parameter| !parameter.hidden)
            .try_fold((0usize, 0usize), |(cells, bytes), parameter| {
                let mut values = parameter.spellings.iter().map(String::as_str).chain([
                    parameter.name.as_str(),
                    parameter.help.as_deref().unwrap_or(""),
                    parameter.metavar.as_str(),
                    parameter.type_label.as_str(),
                ]);
                values.try_fold(
                    (cells, bytes),
                    |(cells, bytes), value| -> Result<_, RenderError> {
                        Ok((
                            cells.checked_add(expanded_cell_upper_bound(value)?).ok_or(
                                RenderError::LimitExceeded("parameter cell estimate overflow"),
                            )?,
                            bytes.checked_add(expanded_byte_upper_bound(value)?).ok_or(
                                RenderError::LimitExceeded("parameter byte estimate overflow"),
                            )?,
                        ))
                    },
                )
            })?,
        Snapshot::Command(_) | Snapshot::Error(_) => (0, 0),
    };
    let (source, metadata, metadata_lines) = match snapshot {
        Snapshot::Command(_) => {
            return Err(RenderError::UnsupportedArtifact(
                "Command snapshots have no render outcome",
            ));
        }
        Snapshot::Help(help) => {
            let target = help
                .target_command()
                .ok_or(RenderError::InvalidContent("help target command is absent"))?;
            (help.help.as_str(), target.name.as_str(), 0usize)
        }
        Snapshot::Error(error) => (
            error.display_text.as_str(),
            error.command_path.as_deref().unwrap_or(""),
            usize::from(error.command_path.is_some()),
        ),
    };
    let metadata_cells = expanded_cell_upper_bound(metadata)?;
    let mut visual_lines = 2usize
        .saturating_add(metadata_lines)
        .checked_add(metadata_cells)
        .and_then(|lines| lines.checked_add(parameter_cells))
        .ok_or(RenderError::LimitExceeded(
            "metadata line estimate overflow",
        ))?;
    for line in source.split('\n') {
        let expanded_cells = expanded_cell_upper_bound(line)?;
        visual_lines = visual_lines
            .checked_add(expanded_cells.max(1))
            .ok_or(RenderError::LimitExceeded("output line estimate overflow"))?;
    }
    let frame_bytes = visual_lines
        .checked_mul(
            options
                .width
                .checked_mul(4)
                .and_then(|width| width.checked_add(1))
                .ok_or(RenderError::LimitExceeded("output width estimate overflow"))?,
        )
        .ok_or(RenderError::LimitExceeded("output byte estimate overflow"))?;
    let upper_bound = source
        .len()
        .checked_add(expanded_byte_upper_bound(metadata)?)
        .and_then(|bytes| bytes.checked_add(parameter_bytes))
        .ok_or(RenderError::LimitExceeded(
            "output metadata estimate overflow",
        ))?
        .checked_add(frame_bytes)
        .ok_or(RenderError::LimitExceeded("output byte estimate overflow"))?;
    if upper_bound > options.max_output_bytes {
        return Err(RenderError::LimitExceeded(
            "estimated rendered bytes exceed max_output_bytes",
        ));
    }
    Ok(())
}

fn expanded_cell_upper_bound(line: &str) -> Result<usize, RenderError> {
    let mut cells = 0usize;
    for character in line.chars() {
        let width = if character == '\t' {
            let remainder = cells % 8;
            if remainder == 0 { 8 } else { 8 - remainder }
        } else {
            let mut encoded = [0u8; 4];
            rich_rs::cell_len(character.encode_utf8(&mut encoded))
        };
        cells = cells
            .checked_add(width)
            .ok_or(RenderError::LimitExceeded("expanded text width overflow"))?;
    }
    Ok(cells)
}

fn expanded_byte_upper_bound(text: &str) -> Result<usize, RenderError> {
    text.chars().try_fold(0usize, |bytes, character| {
        bytes
            .checked_add(if character == '\t' {
                8
            } else {
                character.len_utf8()
            })
            .ok_or(RenderError::LimitExceeded(
                "expanded text byte count overflow",
            ))
    })
}

fn render_one(
    snapshot: &Snapshot,
    options: RenderOptions,
    color_system: Option<ColorSystem>,
) -> Result<Vec<u8>, RenderError> {
    let console = Console::capture_with_options(ConsoleOptions {
        size: (options.width, options.height),
        min_width: options.width,
        max_width: options.width,
        max_height: options.height,
        height: Some(options.height),
        is_terminal: false,
        encoding: "utf-8".to_owned(),
        legacy_windows: false,
        markup: Some(false),
        markup_enabled: false,
        emoji_enabled: false,
        highlight: Some(false),
        highlight_enabled: false,
        disable_line_wrap: false,
        color_system,
        ..ConsoleOptions::default()
    });
    let panel = match snapshot {
        Snapshot::Command(_) => {
            return Err(RenderError::UnsupportedArtifact(
                "Command snapshots have no render outcome",
            ));
        }
        Snapshot::Help(help) => help_panel(help)?,
        Snapshot::Error(error) => error_panel(error),
    };
    serialize_panel(&console, &panel, color_system, options.max_output_bytes)
}

fn help_panel(snapshot: &HelpSnapshot) -> Result<Panel, RenderError> {
    let target = snapshot
        .target_command()
        .ok_or(RenderError::InvalidContent("help target command is absent"))?;
    let mut content = Table::grid().with_expand(true);
    content.add_column(Column::with_header_str("").ratio(1));
    let parameters = snapshot
        .target_parameters()
        .filter(|parameter| !parameter.hidden)
        .collect::<Vec<_>>();
    let preamble = help_without_semantic_parameter_rows(&snapshot.help, &parameters);
    if !preamble.is_empty() {
        content.add_row(Row::new(vec![Box::new(styled_help(&preamble))]));
    }
    let options = parameters
        .iter()
        .copied()
        .filter(|parameter| parameter.kind == ParameterKind::Option)
        .collect::<Vec<_>>();
    if !options.is_empty() {
        content.add_row(Row::new(vec![Box::new(parameter_table(
            "Options", &options,
        ))]));
    }
    let arguments = parameters
        .iter()
        .copied()
        .filter(|parameter| parameter.kind == ParameterKind::Argument)
        .collect::<Vec<_>>();
    if !arguments.is_empty() {
        content.add_row(Row::new(vec![Box::new(parameter_table(
            "Arguments",
            &arguments,
        ))]));
    }
    Ok(Panel::new(Box::new(content))
        .with_title(target.name.clone())
        .with_border_style(Style::parse("cyan").unwrap_or_default())
        .with_padding((0, 1, 0, 1)))
}

fn help_without_semantic_parameter_rows(
    help: &str,
    parameters: &[&ParameterPresentation],
) -> String {
    let mut saw_options = false;
    let mut saw_arguments = false;
    help.split("\n\n")
        .filter_map(|block| {
            let mut lines = block.split('\n');
            let heading = lines.next().unwrap_or("");
            let kind = match heading {
                "Options:" => ParameterKind::Option,
                "Arguments:" => ParameterKind::Argument,
                _ => return Some(block.to_owned()),
            };
            let already_reconciled = match kind {
                ParameterKind::Option => std::mem::replace(&mut saw_options, true),
                ParameterKind::Argument => std::mem::replace(&mut saw_arguments, true),
            };
            if already_reconciled {
                return Some(block.to_owned());
            }
            let unmatched = lines
                .filter(|line| !is_semantic_parameter_row(line, kind, parameters))
                .collect::<Vec<_>>();
            if unmatched.is_empty() {
                None
            } else {
                Some(
                    std::iter::once(heading)
                        .chain(unmatched)
                        .collect::<Vec<_>>()
                        .join("\n"),
                )
            }
        })
        .collect::<Vec<_>>()
        .join("\n\n")
        .trim_end_matches('\n')
        .to_owned()
}

fn is_semantic_parameter_row(
    line: &str,
    kind: ParameterKind,
    parameters: &[&ParameterPresentation],
) -> bool {
    let row = line.trim();
    parameters
        .iter()
        .filter(|parameter| {
            parameter.kind == kind
                && (kind != ParameterKind::Argument
                    || parameter
                        .help
                        .as_deref()
                        .is_some_and(|help| !help.is_empty()))
        })
        .map(|parameter| parameter_help_label(parameter))
        .any(|label| {
            row == label
                || row
                    .strip_prefix(&label)
                    .is_some_and(|rest| rest.starts_with("  "))
        })
}

fn parameter_help_label(parameter: &ParameterPresentation) -> String {
    match parameter.kind {
        ParameterKind::Option => {
            let mut label = parameter.spellings.join(", ");
            if !parameter.metavar.is_empty()
                && !matches!(
                    parameter.type_label.as_str(),
                    "boolean" | "integer" | "flag"
                )
            {
                label.push(' ');
                label.push_str(&parameter.metavar);
            }
            label
        }
        ParameterKind::Argument => {
            if parameter.metavar.is_empty() {
                parameter.name.clone()
            } else {
                parameter.metavar.clone()
            }
        }
    }
}

fn parameter_table(title: &str, parameters: &[&ParameterPresentation]) -> Table {
    let mut table = Table::new()
        .with_title(title)
        .with_expand(true)
        .with_border_style(Style::parse("cyan").unwrap_or_default());
    table.add_column(
        Column::with_header_str("Name")
            .style(Style::parse("cyan").unwrap_or_default())
            .no_wrap(true),
    );
    table.add_column(Column::with_header_str("Value").no_wrap(true));
    table.add_column(Column::with_header_str("Required").no_wrap(true));
    table.add_column(Column::with_header_str("Help").ratio(1));
    for parameter in parameters {
        let name = match parameter.kind {
            ParameterKind::Option => parameter.spellings.join(", "),
            ParameterKind::Argument => parameter.name.clone(),
        };
        let value = if parameter.metavar == parameter.type_label || parameter.metavar.is_empty() {
            parameter.type_label.clone()
        } else if parameter.type_label.is_empty() {
            parameter.metavar.clone()
        } else {
            format!("{} · {}", parameter.metavar, parameter.type_label)
        };
        let required = if parameter.required { "yes" } else { "no" };
        table.add_row(Row::new(vec![
            Box::new(Text::plain(name)),
            Box::new(Text::plain(value)),
            Box::new(Text::plain(required)),
            Box::new(Text::plain(parameter.help.as_deref().unwrap_or(""))),
        ]));
    }
    table
}

fn styled_help(help: &str) -> Text {
    let mut body = Text::plain(help);
    let heading = Style::parse("bold cyan").unwrap_or_default();
    let usage = Style::parse("bold magenta").unwrap_or_default();
    let mut offset = 0usize;
    for line in help.split_inclusive('\n') {
        let content = line.strip_suffix('\n').unwrap_or(line);
        if content.starts_with("Usage:") {
            body.stylize(offset, offset + "Usage:".chars().count(), usage);
        } else if !content.starts_with(char::is_whitespace) && content.ends_with(':') {
            body.stylize(offset, offset + content.chars().count(), heading);
        }
        offset += line.chars().count();
    }
    body
}

fn error_panel(snapshot: &ErrorSnapshot) -> Panel {
    let mut body = Text::plain("");
    if let Some(command_path) = &snapshot.command_path {
        body.append(
            format!("Command: {command_path}\n"),
            Some(Style::parse("dim").unwrap_or_default()),
        );
    }
    body.append(
        &snapshot.display_text,
        Some(Style::parse("bold red").unwrap_or_default()),
    );
    Panel::new(Box::new(body))
        .with_title(format!("Error · exit {}", snapshot.exit_code))
        .with_border_style(Style::parse("red").unwrap_or_default())
        .with_padding((0, 1, 0, 1))
}

fn serialize_panel(
    console: &Console<Vec<u8>>,
    panel: &Panel,
    color_system: Option<ColorSystem>,
    max_output_bytes: usize,
) -> Result<Vec<u8>, RenderError> {
    let lines = console.render_lines(panel, Some(console.options()), None, false, false);
    let mut output = Vec::new();
    for line in lines {
        for segment in line {
            if segment.control.is_some() || segment.meta.is_some() {
                return Err(RenderError::UnsupportedArtifact(
                    "renderer produced a control or metadata segment",
                ));
            }
            if let (Some(style), Some(color_system)) = (segment.style, color_system) {
                let styled = style.render(&segment.text, color_system);
                extend_bounded(&mut output, styled.as_bytes(), max_output_bytes)?;
            } else {
                extend_bounded(&mut output, segment.text.as_bytes(), max_output_bytes)?;
            }
        }
        extend_bounded(&mut output, b"\n", max_output_bytes)?;
    }
    Ok(output)
}

fn extend_bounded(
    output: &mut Vec<u8>,
    bytes: &[u8],
    max_output_bytes: usize,
) -> Result<(), RenderError> {
    let next_len = output
        .len()
        .checked_add(bytes.len())
        .ok_or(RenderError::LimitExceeded("rendered byte count overflow"))?;
    if next_len > max_output_bytes {
        return Err(RenderError::LimitExceeded(
            "rendered bytes exceed max_output_bytes",
        ));
    }
    output.extend_from_slice(bytes);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_styling_uses_character_indices_around_unicode() {
        let snapshot_help = "Préface\nÜnicode:\nUsage: cli\n";
        let text = styled_help(snapshot_help);

        let spans = text.spans();
        assert_eq!((spans[0].start, spans[0].end), (8, 16));
        assert_eq!((spans[1].start, spans[1].end), (17, 23));
    }
}
