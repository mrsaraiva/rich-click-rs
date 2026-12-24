//! @generated from `schema/rich_click_config.json`; do not edit by hand.
//!
//! This is the complete ABI-v1 projected canonical-config surface. Its
//! inventory constants distinguish the 152 implemented leaves from the five
//! deliberate ABI-v1 exclusions.

use std::fmt;

use serde::Serialize;

mod commands_arguments;
mod content;
mod groups;
mod options;
mod schema_meta;

pub use commands_arguments::*;
pub use content::*;
pub use groups::{
    apply_groups_patch, resolve_groups, CommandGroup, GroupsLedger, GroupsPatch, OptionGroup,
    ResolvedGroupsConfig,
};
pub use options::*;
pub use schema_meta::{
    CONFIG_SCHEMA_BYTES, CONFIG_SCHEMA_MAJOR, CONFIG_SCHEMA_MINOR, CONFIG_SCHEMA_SHA256,
    CURRENT_SURFACE_LEAF_COUNT, IMPLEMENTED_FIELD_COUNT, MAX_CONFIG_BYTES, MAX_DIMENSION,
    MAX_TEXT_BYTES, PENDING_PROJECTED_FIELD_COUNT, V1_EXCLUDED_FIELD_COUNT,
    V1_EXCLUDED_FIELD_PATHS,
};

pub fn implemented_field_paths() -> Vec<&'static str> {
    schema_meta::ALL_FIELD_PATHS.to_vec()
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize)]
#[repr(u32)]
#[serde(rename_all = "kebab-case")]
pub enum ColorTheme {
    #[default]
    Default = 0,
    Solarized = 1,
    Nord = 2,
    Magenta2 = 3,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize)]
#[repr(u32)]
#[serde(rename_all = "kebab-case")]
pub enum FormatTheme {
    #[default]
    Box = 0,
    Nu = 1,
    Slim = 2,
    Modern = 3,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize)]
#[repr(u32)]
#[serde(rename_all = "kebab-case")]
pub enum ColorSystemMode {
    #[default]
    Auto = 0,
    Standard = 1,
    EightBit = 2,
    TrueColor = 3,
    None = 4,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize)]
#[repr(u32)]
#[serde(rename_all = "kebab-case")]
pub enum TextMarkup {
    #[default]
    Ansi = 0,
    Rich = 1,
    Markdown = 2,
    None = 3,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
#[repr(u32)]
#[serde(rename_all = "kebab-case")]
pub enum BoxKind {
    Ascii = 0,
    Ascii2 = 1,
    AsciiDoubleHead = 2,
    Square = 3,
    SquareDoubleHead = 4,
    Minimal = 5,
    MinimalHeavyHead = 6,
    MinimalDoubleHead = 7,
    Simple = 8,
    SimpleHead = 9,
    SimpleHeavy = 10,
    Horizontals = 11,
    Rounded = 12,
    Heavy = 13,
    HeavyEdge = 14,
    HeavyHead = 15,
    Double = 16,
    DoubleEdge = 17,
    Markdown = 18,
}

impl BoxKind {
    #[allow(dead_code)]
    pub(crate) fn to_rich_box(self) -> rich_rs::r#box::Box {
        use rich_rs::r#box::*;
        match self {
            Self::Ascii => ASCII,
            Self::Ascii2 => ASCII2,
            Self::AsciiDoubleHead => ASCII_DOUBLE_HEAD,
            Self::Square => SQUARE,
            Self::SquareDoubleHead => SQUARE_DOUBLE_HEAD,
            Self::Minimal => MINIMAL,
            Self::MinimalHeavyHead => MINIMAL_HEAVY_HEAD,
            Self::MinimalDoubleHead => MINIMAL_DOUBLE_HEAD,
            Self::Simple => SIMPLE,
            Self::SimpleHead => SIMPLE_HEAD,
            Self::SimpleHeavy => SIMPLE_HEAVY,
            Self::Horizontals => HORIZONTALS,
            Self::Rounded => ROUNDED,
            Self::Heavy => HEAVY,
            Self::HeavyEdge => HEAVY_EDGE,
            Self::HeavyHead => HEAVY_HEAD,
            Self::Double => DOUBLE,
            Self::DoubleEdge => DOUBLE_EDGE,
            Self::Markdown => MARKDOWN,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize)]
#[repr(u32)]
#[serde(rename_all = "kebab-case")]
pub enum Align {
    #[default]
    Left = 0,
    Center = 1,
    Right = 2,
}

impl Align {
    #[allow(dead_code)]
    pub(crate) fn to_rich_align(self) -> rich_rs::AlignMethod {
        match self {
            Self::Left => rich_rs::AlignMethod::Left,
            Self::Center => rich_rs::AlignMethod::Center,
            Self::Right => rich_rs::AlignMethod::Right,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
#[repr(u32)]
#[serde(rename_all = "kebab-case")]
pub enum OptionColumn {
    Required = 0,
    OptLong = 1,
    OptShort = 2,
    OptAll = 3,
    OptLongMetavar = 4,
    OptAllMetavar = 5,
    Metavar = 6,
    MetavarShort = 7,
    Help = 8,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
#[repr(u32)]
#[serde(rename_all = "kebab-case")]
pub enum OptionHelpSection {
    Help = 0,
    Deprecated = 1,
    Envvar = 2,
    Default = 3,
    Required = 4,
    Metavar = 5,
    Range = 6,
    Prompt = 7,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
#[repr(u32)]
#[serde(rename_all = "kebab-case")]
pub enum CommandColumn {
    Name = 0,
    Aliases = 1,
    NameWithAliases = 2,
    Help = 3,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
#[repr(u32)]
#[serde(rename_all = "kebab-case")]
pub enum CommandHelpSection {
    Help = 0,
    Deprecated = 1,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Padding([u32; 4]);

impl Padding {
    pub const ZERO: Self = Self([0; 4]);

    pub fn new(values: [u32; 4]) -> Result<Self, ConfigError> {
        if values.iter().any(|value| *value > MAX_DIMENSION) {
            return Err(ConfigError::new(
                ConfigErrorCode::OutOfRange,
                "padding",
                "padding component exceeds 65535",
            ));
        }
        Ok(Self(values))
    }

    pub fn uniform(value: u32) -> Result<Self, ConfigError> {
        Self::new([value; 4])
    }

    pub fn axes(top: u32, right: u32, bottom: u32, left: u32) -> Result<Self, ConfigError> {
        Self::new([top, right, bottom, left])
    }

    pub const fn values(self) -> [u32; 4] {
        self.0
    }

    #[allow(dead_code)]
    pub(crate) const fn canonical(values: [u32; 4]) -> Self {
        Self(values)
    }

    #[allow(dead_code)]
    pub(crate) fn to_rich_padding(self) -> rich_rs::PaddingDimensions {
        let [top, right, bottom, left] = self.0;
        rich_rs::PaddingDimensions::from((
            top as usize,
            right as usize,
            bottom as usize,
            left as usize,
        ))
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct StyleSpec(String);

impl StyleSpec {
    pub fn parse(value: impl Into<String>) -> Result<Self, ConfigError> {
        let value = value.into();
        if value.len() > 4_096 {
            return Err(ConfigError::new(
                ConfigErrorCode::LimitExceeded,
                "style",
                "style exceeds 4096 UTF-8 bytes",
            ));
        }
        validate_style_tokens(&value)?;
        rich_rs::Style::parse(&value).ok_or_else(|| {
            ConfigError::new(
                ConfigErrorCode::InvalidStyle,
                "style",
                "style grammar rejected the value",
            )
        })?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    #[allow(dead_code)]
    pub(crate) fn canonical(value: &str) -> Self {
        Self(value.to_owned())
    }

    #[allow(dead_code)]
    pub(crate) fn to_rich_style(&self) -> rich_rs::Style {
        rich_rs::Style::parse(&self.0).expect("validated canonical style")
    }
}

fn validate_style_tokens(value: &str) -> Result<(), ConfigError> {
    fn is_attribute(token: &str) -> bool {
        matches!(
            token,
            "bold"
                | "b"
                | "dim"
                | "d"
                | "italic"
                | "i"
                | "underline"
                | "u"
                | "blink"
                | "blink2"
                | "reverse"
                | "r"
                | "conceal"
                | "c"
                | "strike"
                | "s"
                | "underline2"
                | "uu"
                | "frame"
                | "encircle"
                | "overline"
                | "o"
        )
    }

    let named = rich_rs::default_styles();
    let mut tokens = value.split_whitespace();
    while let Some(token) = tokens.next() {
        let token = token.to_ascii_lowercase();
        let valid = match token.as_str() {
            "on" => tokens
                .next()
                .is_some_and(|color| rich_rs::Color::parse(color).is_ok()),
            "not" => tokens
                .next()
                .is_some_and(|attribute| is_attribute(&attribute.to_ascii_lowercase())),
            token => {
                is_attribute(token)
                    || rich_rs::Color::parse(token).is_ok()
                    || named.contains_key(token)
            }
        };
        if !valid {
            return Err(ConfigError::new(
                ConfigErrorCode::InvalidStyle,
                "style",
                "style grammar rejected the value",
            ));
        }
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct TemplateSpec(String);

impl TemplateSpec {
    pub fn parse(value: impl Into<String>) -> Result<Self, ConfigError> {
        let value = value.into();
        if value.len() > MAX_TEXT_BYTES {
            return Err(ConfigError::new(
                ConfigErrorCode::LimitExceeded,
                "template",
                "template exceeds 65535 UTF-8 bytes",
            ));
        }
        let without_token = value.replacen("{}", "", 1);
        if value.matches("{}").count() != 1
            || without_token.contains('{')
            || without_token.contains('}')
        {
            return Err(ConfigError::new(
                ConfigErrorCode::InvalidTemplate,
                "template",
                "template requires exactly one unadorned {} token",
            ));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommandWidthRatio {
    first: Option<u32>,
    second: Option<u32>,
}

impl Serialize for CommandWidthRatio {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeTuple;
        let mut tuple = serializer.serialize_tuple(2)?;
        tuple.serialize_element(&self.first)?;
        tuple.serialize_element(&self.second)?;
        tuple.end()
    }
}

impl CommandWidthRatio {
    pub fn new(first: Option<u32>, second: Option<u32>) -> Result<Self, ConfigError> {
        if first.is_none() && second.is_none() {
            return Err(ConfigError::new(
                ConfigErrorCode::Conflict,
                "commands.table.column_width_ratio",
                "at least one ratio component must be present",
            ));
        }
        for value in [first, second].into_iter().flatten() {
            if value == 0 || value > MAX_DIMENSION {
                return Err(ConfigError::new(
                    ConfigErrorCode::OutOfRange,
                    "commands.table.column_width_ratio",
                    "ratio components must be in 1..=65535",
                ));
            }
        }
        Ok(Self { first, second })
    }

    pub fn components(self) -> (Option<u32>, Option<u32>) {
        (self.first, self.second)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize)]
pub struct ThemePreset {
    pub color: ColorTheme,
    pub format: FormatTheme,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Ledger<T> {
    #[default]
    Inherit,
    Null,
    Value(T),
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Patch<T> {
    #[default]
    Absent,
    Inherit,
    Null,
    Value(T),
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConsoleLedger {
    pub color_system: Ledger<ColorSystemMode>,
    pub max_width: Ledger<u32>,
    pub terminal_output: Ledger<bool>,
    pub width: Ledger<u32>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LayoutLedger {
    pub commands_before_options: Ledger<bool>,
    pub default_panels_first: Ledger<bool>,
    pub group_arguments_options: Ledger<bool>,
    pub inline_panel_help: Ledger<bool>,
    pub inline_panel_help_delimiter: Ledger<String>,
    pub panel_title_padding: Ledger<u32>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RichClickConfigLedger {
    pub console: ConsoleLedger,
    pub layout: LayoutLedger,
    pub text: TextLedger,
    pub groups: GroupsLedger,
    pub options: OptionsLedger,
    pub commands: CommandsLedger,
    pub arguments: ArgumentsLedger,
    pub usage: UsageLedger,
    pub help_text: HelpTextLedger,
    pub errors: ErrorsLedger,
    pub strings: StringsLedger,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConsolePatch {
    pub color_system: Patch<ColorSystemMode>,
    pub max_width: Patch<u32>,
    pub terminal_output: Patch<bool>,
    pub width: Patch<u32>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LayoutPatch {
    pub commands_before_options: Patch<bool>,
    pub default_panels_first: Patch<bool>,
    pub group_arguments_options: Patch<bool>,
    pub inline_panel_help: Patch<bool>,
    pub inline_panel_help_delimiter: Patch<String>,
    pub panel_title_padding: Patch<u32>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RichClickConfigPatch {
    pub theme: Patch<ThemePreset>,
    pub console: ConsolePatch,
    pub layout: LayoutPatch,
    pub text: TextPatch,
    pub groups: GroupsPatch,
    pub options: OptionsPatch,
    pub commands: CommandsPatch,
    pub arguments: ArgumentsPatch,
    pub usage: UsagePatch,
    pub help_text: HelpTextPatch,
    pub errors: ErrorsPatch,
    pub strings: StringsPatch,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RichClickConfigInput {
    pub theme: ThemePreset,
    pub ledger: RichClickConfigLedger,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedConsoleConfig {
    color_system: ColorSystemMode,
    max_width: Option<u32>,
    terminal_output: Option<bool>,
    width: Option<u32>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedLayoutConfig {
    commands_before_options: bool,
    default_panels_first: bool,
    group_arguments_options: bool,
    inline_panel_help: bool,
    inline_panel_help_delimiter: String,
    panel_title_padding: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct RichClickResolvedConfig {
    theme: ThemePreset,
    console: ResolvedConsoleConfig,
    layout: ResolvedLayoutConfig,
    #[serde(flatten)]
    content: ResolvedContentConfig,
    groups: ResolvedGroupsConfig,
    options: ResolvedOptionsConfig,
    commands: ResolvedCommandsConfig,
    arguments: ResolvedArgumentsConfig,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ConfigErrorCode {
    SchemaVersion = 1,
    UnknownField = 2,
    DuplicateKey = 3,
    TypeMismatch = 4,
    NullNotAllowed = 5,
    InvalidEnum = 6,
    InvalidStyle = 7,
    InvalidTemplate = 8,
    OutOfRange = 9,
    LimitExceeded = 10,
    DuplicateId = 11,
    GraphMismatch = 12,
    UnknownReference = 13,
    Conflict = 14,
    ReservedNonzero = 15,
    MalformedUtf8 = 16,
    InvalidDescriptor = 17,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfigError {
    pub code: ConfigErrorCode,
    pub path: String,
    pub detail: String,
}

impl ConfigError {
    fn new(code: ConfigErrorCode, path: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            code,
            path: path.into(),
            detail: detail.into(),
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.detail)
    }
}

impl std::error::Error for ConfigError {}

impl ResolvedConsoleConfig {
    pub fn color_system(&self) -> ColorSystemMode {
        self.color_system
    }

    pub fn max_width(&self) -> Option<u32> {
        self.max_width
    }

    pub fn terminal_output(&self) -> Option<bool> {
        self.terminal_output
    }

    pub fn width(&self) -> Option<u32> {
        self.width
    }
}

impl ResolvedLayoutConfig {
    pub fn commands_before_options(&self) -> bool {
        self.commands_before_options
    }

    pub fn default_panels_first(&self) -> bool {
        self.default_panels_first
    }

    pub fn group_arguments_options(&self) -> bool {
        self.group_arguments_options
    }

    pub fn inline_panel_help(&self) -> bool {
        self.inline_panel_help
    }

    pub fn inline_panel_help_delimiter(&self) -> &str {
        &self.inline_panel_help_delimiter
    }

    pub fn panel_title_padding(&self) -> u32 {
        self.panel_title_padding
    }
}

impl RichClickResolvedConfig {
    pub fn theme(&self) -> ThemePreset {
        self.theme
    }

    pub fn console(&self) -> &ResolvedConsoleConfig {
        &self.console
    }

    pub fn layout(&self) -> &ResolvedLayoutConfig {
        &self.layout
    }

    pub fn usage(&self) -> &ResolvedUsageConfig {
        self.content.usage()
    }

    pub fn text(&self) -> &ResolvedTextConfig {
        self.content.text()
    }

    pub fn help_text(&self) -> &ResolvedHelpTextConfig {
        self.content.help_text()
    }

    pub fn errors(&self) -> &ResolvedErrorsConfig {
        self.content.errors()
    }

    pub fn strings(&self) -> &ResolvedStringsConfig {
        self.content.strings()
    }

    pub fn groups(&self) -> &ResolvedGroupsConfig {
        &self.groups
    }

    pub fn options(&self) -> &ResolvedOptionsConfig {
        &self.options
    }

    pub fn commands(&self) -> &ResolvedCommandsConfig {
        &self.commands
    }

    pub fn arguments(&self) -> &ResolvedArgumentsConfig {
        &self.arguments
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let value = serde_json::to_value(self).expect("resolved config is serializable");
        serde_json::to_vec(&value).expect("resolved config JSON serialization cannot fail")
    }

    pub fn fingerprint(&self) -> [u8; 32] {
        use sha2::Digest;
        sha2::Sha256::digest(self.canonical_bytes()).into()
    }

    /// Projects this validated immutable value into the renderer's current
    /// internal configuration. This is the only bridge from generated config.
    pub(crate) fn to_legacy_config(&self) -> crate::RichHelpConfig {
        let mut config = crate::RichHelpConfig {
            enable_theme_env_var: false,
            width: self.console.width.map(|value| value as usize),
            max_width: self.console.max_width.map(|value| value as usize),
            force_terminal: self.console.terminal_output,
            color_system: match self.console.color_system {
                ColorSystemMode::Auto => crate::ColorSystemMode::Auto,
                ColorSystemMode::Standard => crate::ColorSystemMode::Standard,
                ColorSystemMode::EightBit => crate::ColorSystemMode::EightBit,
                ColorSystemMode::TrueColor => crate::ColorSystemMode::TrueColor,
                ColorSystemMode::None => crate::ColorSystemMode::None,
            },
            commands_before_options: self.layout.commands_before_options,
            default_panels_first: self.layout.default_panels_first,
            group_arguments_options: self.layout.group_arguments_options,
            panel_inline_help_in_title: self.layout.inline_panel_help,
            panel_inline_help_delimiter: self.layout.inline_panel_help_delimiter.clone(),
            panel_title_padding: self.layout.panel_title_padding as usize,
            text_markup: match self.text().markup() {
                TextMarkup::Ansi => crate::TextMarkup::Ansi,
                TextMarkup::Rich => crate::TextMarkup::Rich,
                TextMarkup::Markdown => crate::TextMarkup::Markdown,
                TextMarkup::None => crate::TextMarkup::None,
            },
            ..crate::RichHelpConfig::default()
        };
        self.options.apply_to_legacy(&mut config);
        self.commands.apply_to_legacy(&mut config);
        self.arguments.apply_to_legacy(&mut config);
        self.content.apply_to_legacy(&mut config);
        config
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RichClickConfigBuilder {
    input: RichClickConfigInput,
    resolved: RichClickResolvedConfig,
}

impl Default for RichClickConfigBuilder {
    fn default() -> Self {
        Self::new(RichClickConfigInput::default()).expect("canonical defaults are valid")
    }
}

impl RichClickConfigBuilder {
    pub fn new(input: RichClickConfigInput) -> Result<Self, ConfigError> {
        let resolved = resolve(&input)?;
        Ok(Self { input, resolved })
    }

    pub fn input(&self) -> &RichClickConfigInput {
        &self.input
    }

    pub fn resolved(&self) -> &RichClickResolvedConfig {
        &self.resolved
    }

    pub fn build(&self) -> RichClickResolvedConfig {
        self.resolved.clone()
    }

    pub fn apply_patch(&mut self, patch: RichClickConfigPatch) -> Result<(), ConfigError> {
        let mut candidate = self.input.clone();
        apply_patch(&mut candidate, patch)?;
        let resolved = resolve(&candidate)?;
        self.input = candidate;
        self.resolved = resolved;
        Ok(())
    }

    pub fn set_preset(&mut self, preset: ThemePreset) -> Result<(), ConfigError> {
        self.apply_patch(RichClickConfigPatch {
            theme: Patch::Value(preset),
            ..RichClickConfigPatch::default()
        })
    }
}

pub fn resolve(input: &RichClickConfigInput) -> Result<RichClickResolvedConfig, ConfigError> {
    preflight(input)?;
    let (preset_console, preset_layout) = foundation_defaults(input.theme);
    let console = ResolvedConsoleConfig {
        color_system: resolve_required(
            "console.color_system",
            &input.ledger.console.color_system,
            preset_console.color_system,
        )?,
        max_width: resolve_optional(&input.ledger.console.max_width, preset_console.max_width),
        terminal_output: resolve_optional(
            &input.ledger.console.terminal_output,
            preset_console.terminal_output,
        ),
        width: resolve_optional(&input.ledger.console.width, preset_console.width),
    };
    let layout = ResolvedLayoutConfig {
        commands_before_options: resolve_required(
            "layout.commands_before_options",
            &input.ledger.layout.commands_before_options,
            preset_layout.commands_before_options,
        )?,
        default_panels_first: resolve_required(
            "layout.default_panels_first",
            &input.ledger.layout.default_panels_first,
            preset_layout.default_panels_first,
        )?,
        group_arguments_options: resolve_required(
            "layout.group_arguments_options",
            &input.ledger.layout.group_arguments_options,
            preset_layout.group_arguments_options,
        )?,
        inline_panel_help: resolve_required(
            "layout.inline_panel_help",
            &input.ledger.layout.inline_panel_help,
            preset_layout.inline_panel_help,
        )?,
        inline_panel_help_delimiter: resolve_required(
            "layout.inline_panel_help_delimiter",
            &input.ledger.layout.inline_panel_help_delimiter,
            preset_layout.inline_panel_help_delimiter,
        )?,
        panel_title_padding: resolve_required(
            "layout.panel_title_padding",
            &input.ledger.layout.panel_title_padding,
            preset_layout.panel_title_padding,
        )?,
    };
    let content = resolve_content(
        input.theme,
        &input.ledger.usage,
        &input.ledger.text,
        &input.ledger.help_text,
        &input.ledger.errors,
        &input.ledger.strings,
    )?;
    let groups = resolve_groups(&input.ledger.groups)?;
    let options = resolve_options(input.theme, &input.ledger.options)?;
    let (commands, arguments) =
        resolve_commands_arguments(input.theme, &input.ledger.commands, &input.ledger.arguments)?;
    let resolved = RichClickResolvedConfig {
        theme: input.theme,
        console,
        layout,
        content,
        groups,
        options,
        commands,
        arguments,
    };
    validate_aggregate_size(&resolved)?;
    Ok(resolved)
}

fn validate_aggregate_size(config: &RichClickResolvedConfig) -> Result<(), ConfigError> {
    struct BoundedCounter {
        bytes: usize,
    }

    impl std::io::Write for BoundedCounter {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.bytes = self.bytes.saturating_add(bytes.len());
            if self.bytes > MAX_CONFIG_BYTES {
                return Err(std::io::ErrorKind::Other.into());
            }
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    serde_json::to_writer(BoundedCounter { bytes: 0 }, config).map_err(|_| {
        ConfigError::new(
            ConfigErrorCode::LimitExceeded,
            "$",
            "canonical resolved config exceeds 1048576 UTF-8 bytes",
        )
    })
}

fn foundation_defaults(theme: ThemePreset) -> (ResolvedConsoleConfig, ResolvedLayoutConfig) {
    (
        ResolvedConsoleConfig {
            color_system: ColorSystemMode::Auto,
            max_width: None,
            terminal_output: None,
            width: None,
        },
        ResolvedLayoutConfig {
            commands_before_options: false,
            default_panels_first: false,
            group_arguments_options: false,
            inline_panel_help: theme.format == FormatTheme::Modern,
            inline_panel_help_delimiter: " - ".to_owned(),
            panel_title_padding: 0,
        },
    )
}

fn resolve_required<T: Clone>(
    path: &'static str,
    cell: &Ledger<T>,
    inherited: T,
) -> Result<T, ConfigError> {
    match cell {
        Ledger::Inherit => Ok(inherited),
        Ledger::Null => Err(ConfigError::new(
            ConfigErrorCode::NullNotAllowed,
            path,
            "null is not allowed",
        )),
        Ledger::Value(value) => Ok(value.clone()),
    }
}

fn resolve_optional<T: Clone>(cell: &Ledger<T>, inherited: Option<T>) -> Option<T> {
    match cell {
        Ledger::Inherit => inherited,
        Ledger::Null => None,
        Ledger::Value(value) => Some(value.clone()),
    }
}

fn preflight(input: &RichClickConfigInput) -> Result<(), ConfigError> {
    validate_required_cell("console.color_system", &input.ledger.console.color_system)?;
    validate_optional_dimension("console.max_width", &input.ledger.console.max_width, true)?;
    validate_optional_dimension("console.width", &input.ledger.console.width, true)?;
    let max_width = resolve_optional(&input.ledger.console.max_width, None);
    let width = resolve_optional(&input.ledger.console.width, None);
    if let (Some(width), Some(max_width)) = (width, max_width) {
        if width > max_width {
            return Err(ConfigError::new(
                ConfigErrorCode::Conflict,
                "console.width",
                "width must not exceed console.max_width",
            ));
        }
    }
    validate_required_cell(
        "layout.commands_before_options",
        &input.ledger.layout.commands_before_options,
    )?;
    validate_required_cell(
        "layout.default_panels_first",
        &input.ledger.layout.default_panels_first,
    )?;
    validate_required_cell(
        "layout.group_arguments_options",
        &input.ledger.layout.group_arguments_options,
    )?;
    validate_required_cell(
        "layout.inline_panel_help",
        &input.ledger.layout.inline_panel_help,
    )?;
    validate_required_cell(
        "layout.inline_panel_help_delimiter",
        &input.ledger.layout.inline_panel_help_delimiter,
    )?;
    if let Ledger::Value(value) = &input.ledger.layout.inline_panel_help_delimiter {
        if value.len() > MAX_TEXT_BYTES {
            return Err(ConfigError::new(
                ConfigErrorCode::LimitExceeded,
                "layout.inline_panel_help_delimiter",
                "text exceeds 65535 UTF-8 bytes",
            ));
        }
    }
    validate_required_cell(
        "layout.panel_title_padding",
        &input.ledger.layout.panel_title_padding,
    )?;
    validate_required_dimension(
        "layout.panel_title_padding",
        &input.ledger.layout.panel_title_padding,
        false,
    )?;
    Ok(())
}

fn validate_optional_dimension(
    path: &'static str,
    cell: &Ledger<u32>,
    nonzero: bool,
) -> Result<(), ConfigError> {
    if let Ledger::Value(value) = cell {
        validate_dimension_value(path, *value, nonzero)?;
    }
    Ok(())
}

fn validate_required_dimension(
    path: &'static str,
    cell: &Ledger<u32>,
    nonzero: bool,
) -> Result<(), ConfigError> {
    if let Ledger::Value(value) = cell {
        validate_dimension_value(path, *value, nonzero)?;
    }
    Ok(())
}

fn validate_dimension_value(
    path: &'static str,
    value: u32,
    nonzero: bool,
) -> Result<(), ConfigError> {
    if value > MAX_DIMENSION || (nonzero && value == 0) {
        return Err(ConfigError::new(
            ConfigErrorCode::OutOfRange,
            path,
            "dimension is outside the canonical range",
        ));
    }
    Ok(())
}

fn validate_required_cell<T>(path: &'static str, cell: &Ledger<T>) -> Result<(), ConfigError> {
    if matches!(cell, Ledger::Null) {
        return Err(ConfigError::new(
            ConfigErrorCode::NullNotAllowed,
            path,
            "null is not allowed",
        ));
    }
    Ok(())
}

fn apply_patch(
    input: &mut RichClickConfigInput,
    patch: RichClickConfigPatch,
) -> Result<(), ConfigError> {
    let theme_patch = patch.theme;
    apply_cell(
        &mut input.ledger.console.color_system,
        patch.console.color_system,
    );
    apply_cell(&mut input.ledger.console.max_width, patch.console.max_width);
    apply_cell(
        &mut input.ledger.console.terminal_output,
        patch.console.terminal_output,
    );
    apply_cell(&mut input.ledger.console.width, patch.console.width);
    apply_cell(
        &mut input.ledger.layout.commands_before_options,
        patch.layout.commands_before_options,
    );
    apply_cell(
        &mut input.ledger.layout.default_panels_first,
        patch.layout.default_panels_first,
    );
    apply_cell(
        &mut input.ledger.layout.group_arguments_options,
        patch.layout.group_arguments_options,
    );
    apply_cell(
        &mut input.ledger.layout.inline_panel_help,
        patch.layout.inline_panel_help,
    );
    apply_cell(
        &mut input.ledger.layout.inline_panel_help_delimiter,
        patch.layout.inline_panel_help_delimiter,
    );
    apply_cell(
        &mut input.ledger.layout.panel_title_padding,
        patch.layout.panel_title_padding,
    );
    apply_content_patch(
        &mut input.ledger.usage,
        &mut input.ledger.text,
        &mut input.ledger.help_text,
        &mut input.ledger.errors,
        &mut input.ledger.strings,
        patch.usage,
        patch.text,
        patch.help_text,
        patch.errors,
        patch.strings,
    );
    apply_cell(&mut input.ledger.groups.options, patch.groups.options);
    apply_cell(&mut input.ledger.groups.commands, patch.groups.commands);
    apply_options_patch(&mut input.ledger.options, patch.options);
    apply_commands_arguments_patch(
        &mut input.ledger.commands,
        &mut input.ledger.arguments,
        patch.commands,
        patch.arguments,
    );
    preflight(input)?;
    match theme_patch {
        Patch::Absent => {}
        Patch::Inherit => input.theme = ThemePreset::default(),
        Patch::Null => {
            return Err(ConfigError::new(
                ConfigErrorCode::NullNotAllowed,
                "theme",
                "null is not allowed",
            ))
        }
        Patch::Value(theme) => input.theme = theme,
    }
    Ok(())
}

fn apply_cell<T>(cell: &mut Ledger<T>, patch: Patch<T>) {
    match patch {
        Patch::Absent => {}
        Patch::Inherit => *cell = Ledger::Inherit,
        Patch::Null => *cell = Ledger::Null,
        Patch::Value(value) => *cell = Ledger::Value(value),
    }
}
