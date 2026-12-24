//! @generated from `schema/rich_click_config.json`; do not edit by hand.

use std::collections::HashSet;
use std::hash::Hash;

use super::{
    Align, BoxKind, ColorTheme, ConfigError, ConfigErrorCode, FormatTheme, Ledger, OptionColumn,
    OptionHelpSection, Padding, Patch, StyleSpec, ThemePreset, MAX_DIMENSION, MAX_TEXT_BYTES,
};

const MAX_LIST_ITEMS: usize = 4_096;
const MAX_ROW_STYLES: usize = 256;
const MAX_STYLE_BYTES: usize = 4_096;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OptionsStylesLedger {
    pub long_name: Ledger<StyleSpec>,
    pub negative_long_name: Ledger<StyleSpec>,
    pub short_name: Ledger<StyleSpec>,
    pub negative_short_name: Ledger<StyleSpec>,
    pub argument_name: Ledger<StyleSpec>,
    pub metavar: Ledger<StyleSpec>,
    pub appended_metavar: Ledger<StyleSpec>,
    pub appended_range: Ledger<StyleSpec>,
    pub help: Ledger<StyleSpec>,
    pub default: Ledger<StyleSpec>,
    pub envvar: Ledger<StyleSpec>,
    pub required_marker: Ledger<StyleSpec>,
    pub required_text: Ledger<StyleSpec>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OptionsPanelLedger {
    pub border_style: Ledger<StyleSpec>,
    pub box_kind: Ledger<BoxKind>,
    pub help_style: Ledger<StyleSpec>,
    pub title_style: Ledger<StyleSpec>,
    pub padding: Ledger<Padding>,
    pub style: Ledger<StyleSpec>,
    pub align: Ledger<Align>,
    pub expand: Ledger<bool>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OptionsTableLedger {
    pub show_lines: Ledger<bool>,
    pub leading: Ledger<u32>,
    pub pad_edge: Ledger<bool>,
    pub padding: Ledger<Padding>,
    pub collapse_padding: Ledger<bool>,
    pub expand: Ledger<bool>,
    pub box_kind: Ledger<BoxKind>,
    pub row_styles: Ledger<Vec<StyleSpec>>,
    pub border_style: Ledger<StyleSpec>,
    pub columns: Ledger<Vec<OptionColumn>>,
    pub help_sections: Ledger<Vec<OptionHelpSection>>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OptionsPromptLedger {
    pub show: Ledger<bool>,
    pub normal: Ledger<String>,
    pub confirm: Ledger<String>,
    pub hidden: Ledger<String>,
    pub confirm_hidden: Ledger<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OptionsLedger {
    pub styles: OptionsStylesLedger,
    pub panel: OptionsPanelLedger,
    pub table: OptionsTableLedger,
    pub prompt: OptionsPromptLedger,
    pub show_metavars_column: Ledger<bool>,
    pub append_metavars_to_help: Ledger<bool>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OptionsStylesPatch {
    pub long_name: Patch<StyleSpec>,
    pub negative_long_name: Patch<StyleSpec>,
    pub short_name: Patch<StyleSpec>,
    pub negative_short_name: Patch<StyleSpec>,
    pub argument_name: Patch<StyleSpec>,
    pub metavar: Patch<StyleSpec>,
    pub appended_metavar: Patch<StyleSpec>,
    pub appended_range: Patch<StyleSpec>,
    pub help: Patch<StyleSpec>,
    pub default: Patch<StyleSpec>,
    pub envvar: Patch<StyleSpec>,
    pub required_marker: Patch<StyleSpec>,
    pub required_text: Patch<StyleSpec>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OptionsPanelPatch {
    pub border_style: Patch<StyleSpec>,
    pub box_kind: Patch<BoxKind>,
    pub help_style: Patch<StyleSpec>,
    pub title_style: Patch<StyleSpec>,
    pub padding: Patch<Padding>,
    pub style: Patch<StyleSpec>,
    pub align: Patch<Align>,
    pub expand: Patch<bool>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OptionsTablePatch {
    pub show_lines: Patch<bool>,
    pub leading: Patch<u32>,
    pub pad_edge: Patch<bool>,
    pub padding: Patch<Padding>,
    pub collapse_padding: Patch<bool>,
    pub expand: Patch<bool>,
    pub box_kind: Patch<BoxKind>,
    pub row_styles: Patch<Vec<StyleSpec>>,
    pub border_style: Patch<StyleSpec>,
    pub columns: Patch<Vec<OptionColumn>>,
    pub help_sections: Patch<Vec<OptionHelpSection>>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OptionsPromptPatch {
    pub show: Patch<bool>,
    pub normal: Patch<String>,
    pub confirm: Patch<String>,
    pub hidden: Patch<String>,
    pub confirm_hidden: Patch<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OptionsPatch {
    pub styles: OptionsStylesPatch,
    pub panel: OptionsPanelPatch,
    pub table: OptionsTablePatch,
    pub prompt: OptionsPromptPatch,
    pub show_metavars_column: Patch<bool>,
    pub append_metavars_to_help: Patch<bool>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct ResolvedOptionsStylesConfig {
    long_name: StyleSpec,
    negative_long_name: Option<StyleSpec>,
    short_name: StyleSpec,
    negative_short_name: Option<StyleSpec>,
    argument_name: StyleSpec,
    metavar: StyleSpec,
    appended_metavar: StyleSpec,
    appended_range: Option<StyleSpec>,
    help: StyleSpec,
    default: StyleSpec,
    envvar: StyleSpec,
    required_marker: StyleSpec,
    required_text: StyleSpec,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct ResolvedOptionsPanelConfig {
    border_style: StyleSpec,
    #[serde(rename = "box")]
    box_kind: BoxKind,
    help_style: StyleSpec,
    title_style: StyleSpec,
    padding: Padding,
    style: StyleSpec,
    align: Align,
    expand: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct ResolvedOptionsTableConfig {
    show_lines: bool,
    leading: u32,
    pad_edge: bool,
    padding: Padding,
    collapse_padding: bool,
    expand: bool,
    #[serde(rename = "box")]
    box_kind: Option<BoxKind>,
    row_styles: Vec<StyleSpec>,
    border_style: StyleSpec,
    columns: Vec<OptionColumn>,
    help_sections: Vec<OptionHelpSection>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct ResolvedOptionsPromptConfig {
    show: bool,
    normal: String,
    confirm: String,
    hidden: String,
    confirm_hidden: String,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct ResolvedOptionsConfig {
    styles: ResolvedOptionsStylesConfig,
    panel: ResolvedOptionsPanelConfig,
    table: ResolvedOptionsTableConfig,
    prompt: ResolvedOptionsPromptConfig,
    show_metavars_column: Option<bool>,
    append_metavars_to_help: Option<bool>,
}

macro_rules! getters {
    ($($name:ident: $ty:ty),* $(,)?) => {$(
        pub fn $name(&self) -> &$ty { &self.$name }
    )*};
}

impl ResolvedOptionsStylesConfig {
    getters! {
        long_name: StyleSpec,
        negative_long_name: Option<StyleSpec>,
        short_name: StyleSpec,
        negative_short_name: Option<StyleSpec>,
        argument_name: StyleSpec,
        metavar: StyleSpec,
        appended_metavar: StyleSpec,
        appended_range: Option<StyleSpec>,
        help: StyleSpec,
        default: StyleSpec,
        envvar: StyleSpec,
        required_marker: StyleSpec,
        required_text: StyleSpec,
    }
}

impl ResolvedOptionsPanelConfig {
    pub fn border_style(&self) -> &StyleSpec {
        &self.border_style
    }
    pub fn box_kind(&self) -> BoxKind {
        self.box_kind
    }
    pub fn help_style(&self) -> &StyleSpec {
        &self.help_style
    }
    pub fn title_style(&self) -> &StyleSpec {
        &self.title_style
    }
    pub fn padding(&self) -> Padding {
        self.padding
    }
    pub fn style(&self) -> &StyleSpec {
        &self.style
    }
    pub fn align(&self) -> Align {
        self.align
    }
    pub fn expand(&self) -> bool {
        self.expand
    }
}

impl ResolvedOptionsTableConfig {
    pub fn show_lines(&self) -> bool {
        self.show_lines
    }
    pub fn leading(&self) -> u32 {
        self.leading
    }
    pub fn pad_edge(&self) -> bool {
        self.pad_edge
    }
    pub fn padding(&self) -> Padding {
        self.padding
    }
    pub fn collapse_padding(&self) -> bool {
        self.collapse_padding
    }
    pub fn expand(&self) -> bool {
        self.expand
    }
    pub fn box_kind(&self) -> Option<BoxKind> {
        self.box_kind
    }
    pub fn row_styles(&self) -> &[StyleSpec] {
        &self.row_styles
    }
    pub fn border_style(&self) -> &StyleSpec {
        &self.border_style
    }
    pub fn columns(&self) -> &[OptionColumn] {
        &self.columns
    }
    pub fn help_sections(&self) -> &[OptionHelpSection] {
        &self.help_sections
    }
}

impl ResolvedOptionsPromptConfig {
    pub fn show(&self) -> bool {
        self.show
    }
    pub fn normal(&self) -> &str {
        &self.normal
    }
    pub fn confirm(&self) -> &str {
        &self.confirm
    }
    pub fn hidden(&self) -> &str {
        &self.hidden
    }
    pub fn confirm_hidden(&self) -> &str {
        &self.confirm_hidden
    }
}

impl ResolvedOptionsConfig {
    pub fn styles(&self) -> &ResolvedOptionsStylesConfig {
        &self.styles
    }
    pub fn panel(&self) -> &ResolvedOptionsPanelConfig {
        &self.panel
    }
    pub fn table(&self) -> &ResolvedOptionsTableConfig {
        &self.table
    }
    pub fn prompt(&self) -> &ResolvedOptionsPromptConfig {
        &self.prompt
    }
    pub fn show_metavars_column(&self) -> Option<bool> {
        self.show_metavars_column
    }
    pub fn append_metavars_to_help(&self) -> Option<bool> {
        self.append_metavars_to_help
    }

    pub(crate) fn apply_to_legacy(&self, config: &mut crate::RichHelpConfig) {
        config.style_option = self.styles.long_name.to_rich_style();
        config.style_option_negative = self
            .styles
            .negative_long_name
            .as_ref()
            .map(StyleSpec::to_rich_style);
        config.style_switch = self.styles.short_name.to_rich_style();
        config.style_switch_negative = self
            .styles
            .negative_short_name
            .as_ref()
            .map(StyleSpec::to_rich_style);
        config.style_argument = self.styles.argument_name.to_rich_style();
        config.style_metavar = self.styles.metavar.to_rich_style();
        config.style_metavar_append = self.styles.appended_metavar.to_rich_style();
        config.style_range_append = self
            .styles
            .appended_range
            .as_ref()
            .map(StyleSpec::to_rich_style);
        config.style_option_help = self.styles.help.to_rich_style();
        config.style_option_default = self.styles.default.to_rich_style();
        config.style_option_envvar = self.styles.envvar.to_rich_style();
        config.style_required_short = self.styles.required_marker.to_rich_style();
        config.style_required_long = self.styles.required_text.to_rich_style();

        config.style_options_panel_border = self.panel.border_style.to_rich_style();
        config.style_options_panel_box = Some(self.panel.box_kind.to_rich_box());
        config.style_options_panel_help_style = self.panel.help_style.to_rich_style();
        config.style_options_panel_title_style = self.panel.title_style.to_rich_style();
        config.style_options_panel_padding = self.panel.padding.to_rich_padding();
        config.style_options_panel_style = self.panel.style.to_rich_style();
        config.align_options_panel = self.panel.align.to_rich_align();

        config.style_options_table_show_lines = self.table.show_lines;
        config.style_options_table_leading = self.table.leading as usize;
        config.style_options_table_pad_edge = self.table.pad_edge;
        config.style_options_table_padding = self.table.padding.to_rich_padding();
        config.style_options_table_collapse_padding = self.table.collapse_padding;
        config.style_options_table_expand = self.table.expand;
        config.style_options_table_box = self.table.box_kind.map(BoxKind::to_rich_box);
        config.style_options_table_row_styles = self
            .table
            .row_styles
            .iter()
            .map(StyleSpec::to_rich_style)
            .collect();
        config.style_options_table_border_style = self.table.border_style.to_rich_style();
        config.options_table_column_types = self
            .table
            .columns
            .iter()
            .map(option_column_name)
            .map(str::to_owned)
            .collect();
        config.options_table_help_sections = self
            .table
            .help_sections
            .iter()
            .map(option_help_section_name)
            .map(str::to_owned)
            .collect();
        config.show_metavars_column = self.show_metavars_column;
        config.append_metavars_help = self.append_metavars_to_help;
        config.show_prompt = self.prompt.show;
        config.prompt_string.clone_from(&self.prompt.normal);
        config
            .prompt_confirm_string
            .clone_from(&self.prompt.confirm);
        config.prompt_hidden_string.clone_from(&self.prompt.hidden);
        config
            .prompt_confirm_hidden_string
            .clone_from(&self.prompt.confirm_hidden);

        config.panel_options.box_type = self.panel.box_kind.to_rich_box();
        config.panel_options.border_style = self.panel.border_style.to_rich_style();
        config.panel_options.title_style = self.panel.title_style.to_rich_style();
        config.panel_options.panel_style = self.panel.style.to_rich_style();
        config.panel_options.padding = self.panel.padding.to_rich_padding();
        config.panel_options.align = self.panel.align.to_rich_align();
        config.panel_options.expand = self.panel.expand;
        config.table_options.show_lines = self.table.show_lines;
        config.table_options.leading = self.table.leading as usize;
        config.table_options.pad_edge = self.table.pad_edge;
        let [top, right, _, _] = self.table.padding.values();
        config.table_options.padding = (top as usize, right as usize);
        config.table_options.collapse_padding = self.table.collapse_padding;
        config.table_options.expand = self.table.expand;
        config.table_options.box_type = self.table.box_kind.map(BoxKind::to_rich_box);
        config.table_options.row_styles = self
            .table
            .row_styles
            .iter()
            .map(StyleSpec::to_rich_style)
            .collect();
        config.table_options.border_style = self.table.border_style.to_rich_style();
    }
}

pub(crate) fn resolve_options(
    theme: ThemePreset,
    ledger: &OptionsLedger,
) -> Result<ResolvedOptionsConfig, ConfigError> {
    validate_ledger(ledger)?;
    let defaults = preset_defaults(theme);
    Ok(ResolvedOptionsConfig {
        styles: ResolvedOptionsStylesConfig {
            long_name: required(
                "options.styles.long_name",
                &ledger.styles.long_name,
                defaults.styles.long_name,
            )?,
            negative_long_name: optional(
                &ledger.styles.negative_long_name,
                defaults.styles.negative_long_name,
            ),
            short_name: required(
                "options.styles.short_name",
                &ledger.styles.short_name,
                defaults.styles.short_name,
            )?,
            negative_short_name: optional(
                &ledger.styles.negative_short_name,
                defaults.styles.negative_short_name,
            ),
            argument_name: required(
                "options.styles.argument_name",
                &ledger.styles.argument_name,
                defaults.styles.argument_name,
            )?,
            metavar: required(
                "options.styles.metavar",
                &ledger.styles.metavar,
                defaults.styles.metavar,
            )?,
            appended_metavar: required(
                "options.styles.appended_metavar",
                &ledger.styles.appended_metavar,
                defaults.styles.appended_metavar,
            )?,
            appended_range: optional(
                &ledger.styles.appended_range,
                defaults.styles.appended_range,
            ),
            help: required(
                "options.styles.help",
                &ledger.styles.help,
                defaults.styles.help,
            )?,
            default: required(
                "options.styles.default",
                &ledger.styles.default,
                defaults.styles.default,
            )?,
            envvar: required(
                "options.styles.envvar",
                &ledger.styles.envvar,
                defaults.styles.envvar,
            )?,
            required_marker: required(
                "options.styles.required_marker",
                &ledger.styles.required_marker,
                defaults.styles.required_marker,
            )?,
            required_text: required(
                "options.styles.required_text",
                &ledger.styles.required_text,
                defaults.styles.required_text,
            )?,
        },
        panel: ResolvedOptionsPanelConfig {
            border_style: required(
                "options.panel.border_style",
                &ledger.panel.border_style,
                defaults.panel.border_style,
            )?,
            box_kind: required(
                "options.panel.box",
                &ledger.panel.box_kind,
                defaults.panel.box_kind,
            )?,
            help_style: required(
                "options.panel.help_style",
                &ledger.panel.help_style,
                defaults.panel.help_style,
            )?,
            title_style: required(
                "options.panel.title_style",
                &ledger.panel.title_style,
                defaults.panel.title_style,
            )?,
            padding: required(
                "options.panel.padding",
                &ledger.panel.padding,
                defaults.panel.padding,
            )?,
            style: required(
                "options.panel.style",
                &ledger.panel.style,
                defaults.panel.style,
            )?,
            align: required(
                "options.panel.align",
                &ledger.panel.align,
                defaults.panel.align,
            )?,
            expand: required(
                "options.panel.expand",
                &ledger.panel.expand,
                defaults.panel.expand,
            )?,
        },
        table: ResolvedOptionsTableConfig {
            show_lines: required(
                "options.table.show_lines",
                &ledger.table.show_lines,
                defaults.table.show_lines,
            )?,
            leading: required(
                "options.table.leading",
                &ledger.table.leading,
                defaults.table.leading,
            )?,
            pad_edge: required(
                "options.table.pad_edge",
                &ledger.table.pad_edge,
                defaults.table.pad_edge,
            )?,
            padding: required(
                "options.table.padding",
                &ledger.table.padding,
                defaults.table.padding,
            )?,
            collapse_padding: required(
                "options.table.collapse_padding",
                &ledger.table.collapse_padding,
                defaults.table.collapse_padding,
            )?,
            expand: required(
                "options.table.expand",
                &ledger.table.expand,
                defaults.table.expand,
            )?,
            box_kind: optional(&ledger.table.box_kind, defaults.table.box_kind),
            row_styles: required(
                "options.table.row_styles",
                &ledger.table.row_styles,
                defaults.table.row_styles,
            )?,
            border_style: required(
                "options.table.border_style",
                &ledger.table.border_style,
                defaults.table.border_style,
            )?,
            columns: required(
                "options.table.columns",
                &ledger.table.columns,
                defaults.table.columns,
            )?,
            help_sections: required(
                "options.table.help_sections",
                &ledger.table.help_sections,
                defaults.table.help_sections,
            )?,
        },
        prompt: ResolvedOptionsPromptConfig {
            show: required(
                "options.prompt.show",
                &ledger.prompt.show,
                defaults.prompt.show,
            )?,
            normal: required(
                "options.prompt.normal",
                &ledger.prompt.normal,
                defaults.prompt.normal,
            )?,
            confirm: required(
                "options.prompt.confirm",
                &ledger.prompt.confirm,
                defaults.prompt.confirm,
            )?,
            hidden: required(
                "options.prompt.hidden",
                &ledger.prompt.hidden,
                defaults.prompt.hidden,
            )?,
            confirm_hidden: required(
                "options.prompt.confirm_hidden",
                &ledger.prompt.confirm_hidden,
                defaults.prompt.confirm_hidden,
            )?,
        },
        show_metavars_column: optional(&ledger.show_metavars_column, defaults.show_metavars_column),
        append_metavars_to_help: optional(
            &ledger.append_metavars_to_help,
            defaults.append_metavars_to_help,
        ),
    })
}

pub(crate) fn apply_options_patch(ledger: &mut OptionsLedger, patch: OptionsPatch) {
    macro_rules! apply {
        ($target:expr, $patch:expr) => {
            match $patch {
                Patch::Absent => {}
                Patch::Inherit => $target = Ledger::Inherit,
                Patch::Null => $target = Ledger::Null,
                Patch::Value(value) => $target = Ledger::Value(value),
            }
        };
    }
    apply!(ledger.styles.long_name, patch.styles.long_name);
    apply!(
        ledger.styles.negative_long_name,
        patch.styles.negative_long_name
    );
    apply!(ledger.styles.short_name, patch.styles.short_name);
    apply!(
        ledger.styles.negative_short_name,
        patch.styles.negative_short_name
    );
    apply!(ledger.styles.argument_name, patch.styles.argument_name);
    apply!(ledger.styles.metavar, patch.styles.metavar);
    apply!(
        ledger.styles.appended_metavar,
        patch.styles.appended_metavar
    );
    apply!(ledger.styles.appended_range, patch.styles.appended_range);
    apply!(ledger.styles.help, patch.styles.help);
    apply!(ledger.styles.default, patch.styles.default);
    apply!(ledger.styles.envvar, patch.styles.envvar);
    apply!(ledger.styles.required_marker, patch.styles.required_marker);
    apply!(ledger.styles.required_text, patch.styles.required_text);
    apply!(ledger.panel.border_style, patch.panel.border_style);
    apply!(ledger.panel.box_kind, patch.panel.box_kind);
    apply!(ledger.panel.help_style, patch.panel.help_style);
    apply!(ledger.panel.title_style, patch.panel.title_style);
    apply!(ledger.panel.padding, patch.panel.padding);
    apply!(ledger.panel.style, patch.panel.style);
    apply!(ledger.panel.align, patch.panel.align);
    apply!(ledger.panel.expand, patch.panel.expand);
    apply!(ledger.table.show_lines, patch.table.show_lines);
    apply!(ledger.table.leading, patch.table.leading);
    apply!(ledger.table.pad_edge, patch.table.pad_edge);
    apply!(ledger.table.padding, patch.table.padding);
    apply!(ledger.table.collapse_padding, patch.table.collapse_padding);
    apply!(ledger.table.expand, patch.table.expand);
    apply!(ledger.table.box_kind, patch.table.box_kind);
    apply!(ledger.table.row_styles, patch.table.row_styles);
    apply!(ledger.table.border_style, patch.table.border_style);
    apply!(ledger.table.columns, patch.table.columns);
    apply!(ledger.table.help_sections, patch.table.help_sections);
    apply!(ledger.prompt.show, patch.prompt.show);
    apply!(ledger.prompt.normal, patch.prompt.normal);
    apply!(ledger.prompt.confirm, patch.prompt.confirm);
    apply!(ledger.prompt.hidden, patch.prompt.hidden);
    apply!(ledger.prompt.confirm_hidden, patch.prompt.confirm_hidden);
    apply!(ledger.show_metavars_column, patch.show_metavars_column);
    apply!(
        ledger.append_metavars_to_help,
        patch.append_metavars_to_help
    );
}

fn preset_defaults(theme: ThemePreset) -> ResolvedOptionsConfig {
    let mut value = baseline();
    apply_color_preset(theme.color, &mut value);
    apply_format_preset(theme.format, &mut value);
    value
}

fn baseline() -> ResolvedOptionsConfig {
    ResolvedOptionsConfig {
        styles: ResolvedOptionsStylesConfig {
            long_name: style("bold cyan"),
            negative_long_name: None,
            short_name: style("bold green"),
            negative_short_name: None,
            argument_name: style("bold cyan"),
            metavar: style("bold yellow"),
            appended_metavar: style("dim yellow"),
            appended_range: None,
            help: style(""),
            default: style("dim"),
            envvar: style("dim yellow"),
            required_marker: style("red"),
            required_text: style("dim red"),
        },
        panel: ResolvedOptionsPanelConfig {
            border_style: style("dim"),
            box_kind: BoxKind::Rounded,
            help_style: style("dim"),
            title_style: style(""),
            padding: padding([0, 1, 0, 1]),
            style: style(""),
            align: Align::Left,
            expand: true,
        },
        table: ResolvedOptionsTableConfig {
            show_lines: false,
            leading: 0,
            pad_edge: false,
            padding: padding([0, 1, 0, 1]),
            collapse_padding: false,
            expand: true,
            box_kind: None,
            row_styles: Vec::new(),
            border_style: style("dim"),
            columns: vec![
                OptionColumn::Required,
                OptionColumn::OptLong,
                OptionColumn::OptShort,
                OptionColumn::Metavar,
                OptionColumn::Help,
            ],
            help_sections: vec![
                OptionHelpSection::Help,
                OptionHelpSection::Deprecated,
                OptionHelpSection::Envvar,
                OptionHelpSection::Default,
                OptionHelpSection::Required,
            ],
        },
        prompt: ResolvedOptionsPromptConfig {
            show: false,
            normal: "[prompt]".to_owned(),
            confirm: "[prompt (confirm)]".to_owned(),
            hidden: "[prompt (hidden)]".to_owned(),
            confirm_hidden: "[prompt (confirm, hidden)]".to_owned(),
        },
        show_metavars_column: None,
        append_metavars_to_help: None,
    }
}

fn apply_color_preset(color: ColorTheme, value: &mut ResolvedOptionsConfig) {
    let (
        long,
        short,
        argument,
        metavar,
        appended_metavar,
        default,
        envvar,
        required,
        border,
        title,
    ) = match color {
        ColorTheme::Default => (
            "bold cyan",
            "bold green",
            "bold cyan",
            "bold yellow",
            "dim yellow",
            "dim",
            "dim yellow",
            "red",
            "dim",
            "",
        ),
        ColorTheme::Solarized => (
            "#2aa198",
            "#859900",
            "#d33682",
            "#b58900",
            "#b58900",
            "#d33682",
            "#d33682",
            "#dc322f",
            "dim #268bd2",
            "#268bd2 not dim",
        ),
        ColorTheme::Nord => (
            "#5e81ac",
            "#a3be8c",
            "#b48ead",
            "#ebcb8b",
            "#ebcb8b",
            "#b48ead",
            "#b48ead",
            "#bf616a",
            "dim #5e81ac",
            "#5e81ac not dim",
        ),
        ColorTheme::Magenta2 => (
            "bold magenta",
            "bold magenta",
            "magenta",
            "magenta",
            "dim magenta",
            "dim",
            "dim magenta",
            "red",
            "dim magenta",
            "",
        ),
    };
    value.styles.long_name = style(long);
    value.styles.negative_long_name = None;
    value.styles.short_name = style(short);
    value.styles.negative_short_name = None;
    value.styles.argument_name = style(argument);
    value.styles.metavar = style(metavar);
    value.styles.appended_metavar = style(appended_metavar);
    value.styles.appended_range = None;
    value.styles.help = style("");
    value.styles.default = style(default);
    value.styles.envvar = style(envvar);
    value.styles.required_marker = style(required);
    value.styles.required_text = style(
        if color == ColorTheme::Default || color == ColorTheme::Magenta2 {
            "dim red"
        } else {
            required
        },
    );
    value.panel.border_style = style(border);
    value.panel.help_style = style("dim");
    value.panel.title_style = style(title);
    value.panel.style = style("");
    value.table.border_style = style(border);
}

fn apply_format_preset(format: FormatTheme, value: &mut ResolvedOptionsConfig) {
    match format {
        FormatTheme::Box => {
            value.panel.box_kind = BoxKind::Rounded;
            value.panel.padding = padding([0, 1, 0, 1]);
            value.table.padding = padding([0, 1, 0, 1]);
            value.table.collapse_padding = false;
            value.table.expand = true;
            value.table.box_kind = None;
            value.table.columns = vec![
                OptionColumn::Required,
                OptionColumn::OptLong,
                OptionColumn::OptShort,
                OptionColumn::Metavar,
                OptionColumn::Help,
            ];
            value.table.help_sections = vec![
                OptionHelpSection::Help,
                OptionHelpSection::Deprecated,
                OptionHelpSection::Envvar,
                OptionHelpSection::Default,
                OptionHelpSection::Required,
            ];
        }
        FormatTheme::Nu => {
            value.panel.box_kind = BoxKind::Horizontals;
            value.panel.padding = Padding::ZERO;
            value.table.padding = Padding::ZERO;
            value.table.collapse_padding = false;
            value.table.expand = false;
            value.table.box_kind = None;
            value.table.columns = vec![
                OptionColumn::Required,
                OptionColumn::OptLong,
                OptionColumn::OptShort,
                OptionColumn::Help,
            ];
            value.table.help_sections = vec![
                OptionHelpSection::Help,
                OptionHelpSection::Metavar,
                OptionHelpSection::Required,
                OptionHelpSection::Default,
                OptionHelpSection::Envvar,
                OptionHelpSection::Deprecated,
            ];
        }
        FormatTheme::Slim => {
            value.panel.box_kind = BoxKind::Minimal;
            value.panel.padding = padding([0, 0, 0, 1]);
            value.table.padding = padding([0, 1, 0, 1]);
            value.table.collapse_padding = false;
            value.table.expand = false;
            value.table.box_kind = None;
            value.table.columns = vec![
                OptionColumn::OptShort,
                OptionColumn::OptLongMetavar,
                OptionColumn::Help,
            ];
            value.table.help_sections = vec![
                OptionHelpSection::Help,
                OptionHelpSection::Default,
                OptionHelpSection::Envvar,
            ];
        }
        FormatTheme::Modern => {
            value.panel.box_kind = BoxKind::Horizontals;
            value.panel.padding = Padding::ZERO;
            value.table.padding = padding([0, 2, 0, 1]);
            value.table.collapse_padding = false;
            value.table.expand = false;
            value.table.box_kind = None;
            value.table.columns = vec![
                OptionColumn::OptShort,
                OptionColumn::OptLong,
                OptionColumn::Metavar,
                OptionColumn::Help,
            ];
            value.table.help_sections = vec![
                OptionHelpSection::Required,
                OptionHelpSection::Help,
                OptionHelpSection::Envvar,
                OptionHelpSection::Default,
                OptionHelpSection::Deprecated,
            ];
        }
    }
}

fn validate_ledger(ledger: &OptionsLedger) -> Result<(), ConfigError> {
    validate_styles(ledger)?;
    validate_required_style("options.panel.border_style", &ledger.panel.border_style)?;
    required_cell("options.panel.box", &ledger.panel.box_kind)?;
    validate_required_style("options.panel.help_style", &ledger.panel.help_style)?;
    validate_required_style("options.panel.title_style", &ledger.panel.title_style)?;
    required_cell("options.panel.padding", &ledger.panel.padding)?;
    validate_required_style("options.panel.style", &ledger.panel.style)?;
    required_cell("options.panel.align", &ledger.panel.align)?;
    required_cell("options.panel.expand", &ledger.panel.expand)?;
    required_cell("options.table.show_lines", &ledger.table.show_lines)?;
    required_cell("options.table.leading", &ledger.table.leading)?;
    if let Ledger::Value(value) = ledger.table.leading {
        if value > MAX_DIMENSION {
            return Err(error(
                ConfigErrorCode::OutOfRange,
                "options.table.leading",
                "leading exceeds 65535",
            ));
        }
    }
    required_cell("options.table.pad_edge", &ledger.table.pad_edge)?;
    required_cell("options.table.padding", &ledger.table.padding)?;
    required_cell(
        "options.table.collapse_padding",
        &ledger.table.collapse_padding,
    )?;
    required_cell("options.table.expand", &ledger.table.expand)?;
    required_cell("options.table.row_styles", &ledger.table.row_styles)?;
    if let Ledger::Value(styles) = &ledger.table.row_styles {
        validate_list_bound("options.table.row_styles", styles.len(), MAX_ROW_STYLES)?;
        for style in styles {
            validate_style("options.table.row_styles", style)?;
        }
    }
    validate_required_style("options.table.border_style", &ledger.table.border_style)?;
    required_cell("options.table.columns", &ledger.table.columns)?;
    if let Ledger::Value(columns) = &ledger.table.columns {
        validate_list_bound("options.table.columns", columns.len(), MAX_LIST_ITEMS)?;
        if columns.is_empty() {
            return Err(error(
                ConfigErrorCode::Conflict,
                "options.table.columns",
                "columns must not be empty",
            ));
        }
        validate_unique("options.table.columns", columns)?;
    }
    required_cell("options.table.help_sections", &ledger.table.help_sections)?;
    if let Ledger::Value(sections) = &ledger.table.help_sections {
        validate_list_bound(
            "options.table.help_sections",
            sections.len(),
            MAX_LIST_ITEMS,
        )?;
        validate_unique("options.table.help_sections", sections)?;
    }
    required_cell("options.prompt.show", &ledger.prompt.show)?;
    validate_required_text("options.prompt.normal", &ledger.prompt.normal)?;
    validate_required_text("options.prompt.confirm", &ledger.prompt.confirm)?;
    validate_required_text("options.prompt.hidden", &ledger.prompt.hidden)?;
    validate_required_text(
        "options.prompt.confirm_hidden",
        &ledger.prompt.confirm_hidden,
    )?;
    Ok(())
}

fn validate_styles(ledger: &OptionsLedger) -> Result<(), ConfigError> {
    validate_required_style("options.styles.long_name", &ledger.styles.long_name)?;
    validate_optional_style(
        "options.styles.negative_long_name",
        &ledger.styles.negative_long_name,
    )?;
    validate_required_style("options.styles.short_name", &ledger.styles.short_name)?;
    validate_optional_style(
        "options.styles.negative_short_name",
        &ledger.styles.negative_short_name,
    )?;
    validate_required_style("options.styles.argument_name", &ledger.styles.argument_name)?;
    validate_required_style("options.styles.metavar", &ledger.styles.metavar)?;
    validate_required_style(
        "options.styles.appended_metavar",
        &ledger.styles.appended_metavar,
    )?;
    validate_optional_style(
        "options.styles.appended_range",
        &ledger.styles.appended_range,
    )?;
    validate_required_style("options.styles.help", &ledger.styles.help)?;
    validate_required_style("options.styles.default", &ledger.styles.default)?;
    validate_required_style("options.styles.envvar", &ledger.styles.envvar)?;
    validate_required_style(
        "options.styles.required_marker",
        &ledger.styles.required_marker,
    )?;
    validate_required_style("options.styles.required_text", &ledger.styles.required_text)?;
    Ok(())
}

fn validate_required_style(
    path: &'static str,
    cell: &Ledger<StyleSpec>,
) -> Result<(), ConfigError> {
    required_cell(path, cell)?;
    validate_optional_style(path, cell)
}

fn validate_optional_style(
    path: &'static str,
    cell: &Ledger<StyleSpec>,
) -> Result<(), ConfigError> {
    if let Ledger::Value(value) = cell {
        validate_style(path, value)?;
    }
    Ok(())
}

fn validate_required_text(path: &'static str, cell: &Ledger<String>) -> Result<(), ConfigError> {
    required_cell(path, cell)?;
    if let Ledger::Value(value) = cell {
        validate_text(path, value)?;
    }
    Ok(())
}

fn required<T: Clone>(
    path: &'static str,
    cell: &Ledger<T>,
    inherited: T,
) -> Result<T, ConfigError> {
    match cell {
        Ledger::Inherit => Ok(inherited),
        Ledger::Null => Err(error(
            ConfigErrorCode::NullNotAllowed,
            path,
            "null is not allowed",
        )),
        Ledger::Value(value) => Ok(value.clone()),
    }
}

fn optional<T: Clone>(cell: &Ledger<T>, inherited: Option<T>) -> Option<T> {
    match cell {
        Ledger::Inherit => inherited,
        Ledger::Null => None,
        Ledger::Value(value) => Some(value.clone()),
    }
}

fn required_cell<T>(path: &'static str, cell: &Ledger<T>) -> Result<(), ConfigError> {
    if matches!(cell, Ledger::Null) {
        return Err(error(
            ConfigErrorCode::NullNotAllowed,
            path,
            "null is not allowed",
        ));
    }
    Ok(())
}

fn validate_style(path: &'static str, value: &StyleSpec) -> Result<(), ConfigError> {
    if value.as_str().len() > MAX_STYLE_BYTES {
        return Err(error(
            ConfigErrorCode::LimitExceeded,
            path,
            "style exceeds 4096 UTF-8 bytes",
        ));
    }
    Ok(())
}

fn validate_text(path: &'static str, value: &str) -> Result<(), ConfigError> {
    if value.len() > MAX_TEXT_BYTES {
        return Err(error(
            ConfigErrorCode::LimitExceeded,
            path,
            "text exceeds 65535 UTF-8 bytes",
        ));
    }
    Ok(())
}

fn validate_list_bound(path: &'static str, len: usize, max: usize) -> Result<(), ConfigError> {
    if len > max {
        return Err(error(
            ConfigErrorCode::LimitExceeded,
            path,
            "list exceeds its canonical bound",
        ));
    }
    Ok(())
}

fn validate_unique<T: Copy + Eq + Hash>(
    path: &'static str,
    values: &[T],
) -> Result<(), ConfigError> {
    let mut seen = HashSet::with_capacity(values.len());
    if values.iter().any(|value| !seen.insert(*value)) {
        return Err(error(
            ConfigErrorCode::Conflict,
            path,
            "list entries must be unique",
        ));
    }
    Ok(())
}

fn error(code: ConfigErrorCode, path: &'static str, detail: &'static str) -> ConfigError {
    ConfigError {
        code,
        path: path.to_owned(),
        detail: detail.to_owned(),
    }
}

fn style(value: &str) -> StyleSpec {
    StyleSpec::canonical(value)
}
fn padding(values: [u32; 4]) -> Padding {
    Padding::canonical(values)
}

fn option_column_name(column: &OptionColumn) -> &'static str {
    match column {
        OptionColumn::Required => "required",
        OptionColumn::OptLong => "opt_long",
        OptionColumn::OptShort => "opt_short",
        OptionColumn::OptAll => "opt_all",
        OptionColumn::OptLongMetavar => "opt_long_metavar",
        OptionColumn::OptAllMetavar => "opt_all_metavar",
        OptionColumn::Metavar => "metavar",
        OptionColumn::MetavarShort => "metavar_short",
        OptionColumn::Help => "help",
    }
}

fn option_help_section_name(section: &OptionHelpSection) -> &'static str {
    match section {
        OptionHelpSection::Help => "help",
        OptionHelpSection::Deprecated => "deprecated",
        OptionHelpSection::Envvar => "envvar",
        OptionHelpSection::Default => "default",
        OptionHelpSection::Required => "required",
        OptionHelpSection::Metavar => "metavar",
        OptionHelpSection::Range => "range",
        OptionHelpSection::Prompt => "prompt",
    }
}
