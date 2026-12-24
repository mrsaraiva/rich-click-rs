//! @generated from `schema/rich_click_config.json`; do not edit by hand.
//!
//! Canonical commands and arguments configuration. Preset values are encoded
//! here so resolution never depends on the ambient legacy theme machinery.

use std::collections::HashSet;

use serde::Serialize;

use super::{
    Align, BoxKind, ColorTheme, CommandColumn, CommandHelpSection, CommandWidthRatio, ConfigError,
    ConfigErrorCode, FormatTheme, Ledger, Padding, Patch, StyleSpec, ThemePreset, MAX_DIMENSION,
};

const MAX_LIST_ITEMS: usize = 4_096;
const MAX_ROW_STYLES: usize = 256;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommandsStylesLedger {
    pub name: Ledger<StyleSpec>,
    pub alias: Ledger<StyleSpec>,
    pub help: Ledger<StyleSpec>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommandsPanelLedger {
    pub border_style: Ledger<StyleSpec>,
    #[doc = "Canonical `commands.panel.box` ledger cell."]
    pub box_kind: Ledger<BoxKind>,
    pub help_style: Ledger<StyleSpec>,
    pub title_style: Ledger<StyleSpec>,
    pub padding: Ledger<Padding>,
    pub style: Ledger<StyleSpec>,
    pub align: Ledger<Align>,
    pub expand: Ledger<bool>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommandsTableLedger {
    pub show_lines: Ledger<bool>,
    pub leading: Ledger<u32>,
    pub pad_edge: Ledger<bool>,
    pub padding: Ledger<Padding>,
    pub collapse_padding: Ledger<bool>,
    pub expand: Ledger<bool>,
    #[doc = "Canonical `commands.table.box` ledger cell."]
    pub box_kind: Ledger<BoxKind>,
    pub row_styles: Ledger<Vec<StyleSpec>>,
    pub border_style: Ledger<StyleSpec>,
    pub column_width_ratio: Ledger<CommandWidthRatio>,
    pub columns: Ledger<Vec<CommandColumn>>,
    pub help_sections: Ledger<Vec<CommandHelpSection>>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommandsLedger {
    pub styles: CommandsStylesLedger,
    pub panel: CommandsPanelLedger,
    pub table: CommandsTableLedger,
    pub show: Ledger<bool>,
    pub use_short_help: Ledger<bool>,
    pub show_aliases_in_help_text: Ledger<bool>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ArgumentsPanelLedger {
    #[doc = "Canonical `arguments.panel.box` ledger cell."]
    pub box_kind: Ledger<BoxKind>,
    pub border_style: Ledger<StyleSpec>,
    pub title_style: Ledger<StyleSpec>,
    pub style: Ledger<StyleSpec>,
    pub padding: Ledger<Padding>,
    pub align: Ledger<Align>,
    pub expand: Ledger<bool>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ArgumentsTableLedger {
    pub show_lines: Ledger<bool>,
    pub leading: Ledger<u32>,
    pub pad_edge: Ledger<bool>,
    pub padding: Ledger<Padding>,
    pub collapse_padding: Ledger<bool>,
    pub expand: Ledger<bool>,
    #[doc = "Canonical `arguments.table.box` ledger cell."]
    pub box_kind: Ledger<BoxKind>,
    pub row_styles: Ledger<Vec<StyleSpec>>,
    pub border_style: Ledger<StyleSpec>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ArgumentsLedger {
    pub show: Ledger<bool>,
    pub panel: ArgumentsPanelLedger,
    pub table: ArgumentsTableLedger,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommandsStylesPatch {
    pub name: Patch<StyleSpec>,
    pub alias: Patch<StyleSpec>,
    pub help: Patch<StyleSpec>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommandsPanelPatch {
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
pub struct CommandsTablePatch {
    pub show_lines: Patch<bool>,
    pub leading: Patch<u32>,
    pub pad_edge: Patch<bool>,
    pub padding: Patch<Padding>,
    pub collapse_padding: Patch<bool>,
    pub expand: Patch<bool>,
    pub box_kind: Patch<BoxKind>,
    pub row_styles: Patch<Vec<StyleSpec>>,
    pub border_style: Patch<StyleSpec>,
    pub column_width_ratio: Patch<CommandWidthRatio>,
    pub columns: Patch<Vec<CommandColumn>>,
    pub help_sections: Patch<Vec<CommandHelpSection>>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommandsPatch {
    pub styles: CommandsStylesPatch,
    pub panel: CommandsPanelPatch,
    pub table: CommandsTablePatch,
    pub show: Patch<bool>,
    pub use_short_help: Patch<bool>,
    pub show_aliases_in_help_text: Patch<bool>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ArgumentsPanelPatch {
    pub box_kind: Patch<BoxKind>,
    pub border_style: Patch<StyleSpec>,
    pub title_style: Patch<StyleSpec>,
    pub style: Patch<StyleSpec>,
    pub padding: Patch<Padding>,
    pub align: Patch<Align>,
    pub expand: Patch<bool>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ArgumentsTablePatch {
    pub show_lines: Patch<bool>,
    pub leading: Patch<u32>,
    pub pad_edge: Patch<bool>,
    pub padding: Patch<Padding>,
    pub collapse_padding: Patch<bool>,
    pub expand: Patch<bool>,
    pub box_kind: Patch<BoxKind>,
    pub row_styles: Patch<Vec<StyleSpec>>,
    pub border_style: Patch<StyleSpec>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ArgumentsPatch {
    pub show: Patch<bool>,
    pub panel: ArgumentsPanelPatch,
    pub table: ArgumentsTablePatch,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedCommandsStylesConfig {
    name: StyleSpec,
    alias: StyleSpec,
    help: StyleSpec,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedCommandsPanelConfig {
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

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedCommandsTableConfig {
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
    column_width_ratio: Option<CommandWidthRatio>,
    columns: Vec<CommandColumn>,
    help_sections: Vec<CommandHelpSection>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedCommandsConfig {
    styles: ResolvedCommandsStylesConfig,
    panel: ResolvedCommandsPanelConfig,
    table: ResolvedCommandsTableConfig,
    show: Option<bool>,
    use_short_help: bool,
    show_aliases_in_help_text: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedArgumentsPanelConfig {
    #[serde(rename = "box")]
    box_kind: BoxKind,
    border_style: StyleSpec,
    title_style: StyleSpec,
    style: StyleSpec,
    padding: Padding,
    align: Align,
    expand: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedArgumentsTableConfig {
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
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ResolvedArgumentsConfig {
    show: Option<bool>,
    panel: ResolvedArgumentsPanelConfig,
    table: ResolvedArgumentsTableConfig,
}

macro_rules! copy_getters {
    ($ty:ty, $($name:ident : $ret:ty),+ $(,)?) => {
        impl $ty {
            $(pub fn $name(&self) -> $ret { self.$name })+
        }
    };
}

macro_rules! ref_getters {
    ($ty:ty, $($name:ident : $ret:ty),+ $(,)?) => {
        impl $ty {
            $(pub fn $name(&self) -> &$ret { &self.$name })+
        }
    };
}

macro_rules! slice_getters {
    ($ty:ty, $($name:ident : $ret:ty),+ $(,)?) => {
        impl $ty {
            $(pub fn $name(&self) -> &[$ret] { &self.$name })+
        }
    };
}

ref_getters!(ResolvedCommandsStylesConfig,
    name: StyleSpec, alias: StyleSpec, help: StyleSpec);
copy_getters!(ResolvedCommandsPanelConfig,
    box_kind: BoxKind, padding: Padding, align: Align, expand: bool);
ref_getters!(ResolvedCommandsPanelConfig,
    border_style: StyleSpec, help_style: StyleSpec, title_style: StyleSpec,
    style: StyleSpec);
copy_getters!(ResolvedCommandsTableConfig,
    show_lines: bool, leading: u32, pad_edge: bool, padding: Padding,
    collapse_padding: bool, expand: bool, box_kind: Option<BoxKind>,
    column_width_ratio: Option<CommandWidthRatio>);
ref_getters!(ResolvedCommandsTableConfig, border_style: StyleSpec);
slice_getters!(ResolvedCommandsTableConfig,
    row_styles: StyleSpec, columns: CommandColumn,
    help_sections: CommandHelpSection);
copy_getters!(ResolvedCommandsConfig,
    show: Option<bool>, use_short_help: bool,
    show_aliases_in_help_text: bool);
ref_getters!(ResolvedCommandsConfig,
    styles: ResolvedCommandsStylesConfig, panel: ResolvedCommandsPanelConfig,
    table: ResolvedCommandsTableConfig);
copy_getters!(ResolvedArgumentsPanelConfig,
    box_kind: BoxKind, padding: Padding, align: Align, expand: bool);
ref_getters!(ResolvedArgumentsPanelConfig,
    border_style: StyleSpec, title_style: StyleSpec, style: StyleSpec);
copy_getters!(ResolvedArgumentsTableConfig,
    show_lines: bool, leading: u32, pad_edge: bool, padding: Padding,
    collapse_padding: bool, expand: bool, box_kind: Option<BoxKind>,
);
ref_getters!(ResolvedArgumentsTableConfig, border_style: StyleSpec);
slice_getters!(ResolvedArgumentsTableConfig, row_styles: StyleSpec);
copy_getters!(ResolvedArgumentsConfig, show: Option<bool>);
ref_getters!(ResolvedArgumentsConfig,
    panel: ResolvedArgumentsPanelConfig, table: ResolvedArgumentsTableConfig);

pub(crate) fn resolve_commands_arguments(
    theme: ThemePreset,
    commands: &CommandsLedger,
    arguments: &ArgumentsLedger,
) -> Result<(ResolvedCommandsConfig, ResolvedArgumentsConfig), ConfigError> {
    let defaults = preset_defaults(theme);
    let resolved_commands = ResolvedCommandsConfig {
        styles: ResolvedCommandsStylesConfig {
            name: required(
                "commands.styles.name",
                &commands.styles.name,
                defaults.0.styles.name,
            )?,
            alias: required(
                "commands.styles.alias",
                &commands.styles.alias,
                defaults.0.styles.alias,
            )?,
            help: required(
                "commands.styles.help",
                &commands.styles.help,
                defaults.0.styles.help,
            )?,
        },
        panel: ResolvedCommandsPanelConfig {
            border_style: required(
                "commands.panel.border_style",
                &commands.panel.border_style,
                defaults.0.panel.border_style,
            )?,
            box_kind: required(
                "commands.panel.box",
                &commands.panel.box_kind,
                defaults.0.panel.box_kind,
            )?,
            help_style: required(
                "commands.panel.help_style",
                &commands.panel.help_style,
                defaults.0.panel.help_style,
            )?,
            title_style: required(
                "commands.panel.title_style",
                &commands.panel.title_style,
                defaults.0.panel.title_style,
            )?,
            padding: required(
                "commands.panel.padding",
                &commands.panel.padding,
                defaults.0.panel.padding,
            )?,
            style: required(
                "commands.panel.style",
                &commands.panel.style,
                defaults.0.panel.style,
            )?,
            align: required(
                "commands.panel.align",
                &commands.panel.align,
                defaults.0.panel.align,
            )?,
            expand: required(
                "commands.panel.expand",
                &commands.panel.expand,
                defaults.0.panel.expand,
            )?,
        },
        table: ResolvedCommandsTableConfig {
            show_lines: required(
                "commands.table.show_lines",
                &commands.table.show_lines,
                defaults.0.table.show_lines,
            )?,
            leading: required(
                "commands.table.leading",
                &commands.table.leading,
                defaults.0.table.leading,
            )?,
            pad_edge: required(
                "commands.table.pad_edge",
                &commands.table.pad_edge,
                defaults.0.table.pad_edge,
            )?,
            padding: required(
                "commands.table.padding",
                &commands.table.padding,
                defaults.0.table.padding,
            )?,
            collapse_padding: required(
                "commands.table.collapse_padding",
                &commands.table.collapse_padding,
                defaults.0.table.collapse_padding,
            )?,
            expand: required(
                "commands.table.expand",
                &commands.table.expand,
                defaults.0.table.expand,
            )?,
            box_kind: optional(&commands.table.box_kind, defaults.0.table.box_kind),
            row_styles: required(
                "commands.table.row_styles",
                &commands.table.row_styles,
                defaults.0.table.row_styles,
            )?,
            border_style: required(
                "commands.table.border_style",
                &commands.table.border_style,
                defaults.0.table.border_style,
            )?,
            column_width_ratio: optional(
                &commands.table.column_width_ratio,
                defaults.0.table.column_width_ratio,
            ),
            columns: required(
                "commands.table.columns",
                &commands.table.columns,
                defaults.0.table.columns,
            )?,
            help_sections: required(
                "commands.table.help_sections",
                &commands.table.help_sections,
                defaults.0.table.help_sections,
            )?,
        },
        show: optional(&commands.show, defaults.0.show),
        use_short_help: required(
            "commands.use_short_help",
            &commands.use_short_help,
            defaults.0.use_short_help,
        )?,
        show_aliases_in_help_text: required(
            "commands.show_aliases_in_help_text",
            &commands.show_aliases_in_help_text,
            defaults.0.show_aliases_in_help_text,
        )?,
    };
    let resolved_arguments = ResolvedArgumentsConfig {
        show: optional(&arguments.show, defaults.1.show),
        panel: ResolvedArgumentsPanelConfig {
            box_kind: required(
                "arguments.panel.box",
                &arguments.panel.box_kind,
                defaults.1.panel.box_kind,
            )?,
            border_style: required(
                "arguments.panel.border_style",
                &arguments.panel.border_style,
                defaults.1.panel.border_style,
            )?,
            title_style: required(
                "arguments.panel.title_style",
                &arguments.panel.title_style,
                defaults.1.panel.title_style,
            )?,
            style: required(
                "arguments.panel.style",
                &arguments.panel.style,
                defaults.1.panel.style,
            )?,
            padding: required(
                "arguments.panel.padding",
                &arguments.panel.padding,
                defaults.1.panel.padding,
            )?,
            align: required(
                "arguments.panel.align",
                &arguments.panel.align,
                defaults.1.panel.align,
            )?,
            expand: required(
                "arguments.panel.expand",
                &arguments.panel.expand,
                defaults.1.panel.expand,
            )?,
        },
        table: ResolvedArgumentsTableConfig {
            show_lines: required(
                "arguments.table.show_lines",
                &arguments.table.show_lines,
                defaults.1.table.show_lines,
            )?,
            leading: required(
                "arguments.table.leading",
                &arguments.table.leading,
                defaults.1.table.leading,
            )?,
            pad_edge: required(
                "arguments.table.pad_edge",
                &arguments.table.pad_edge,
                defaults.1.table.pad_edge,
            )?,
            padding: required(
                "arguments.table.padding",
                &arguments.table.padding,
                defaults.1.table.padding,
            )?,
            collapse_padding: required(
                "arguments.table.collapse_padding",
                &arguments.table.collapse_padding,
                defaults.1.table.collapse_padding,
            )?,
            expand: required(
                "arguments.table.expand",
                &arguments.table.expand,
                defaults.1.table.expand,
            )?,
            box_kind: optional(&arguments.table.box_kind, defaults.1.table.box_kind),
            row_styles: required(
                "arguments.table.row_styles",
                &arguments.table.row_styles,
                defaults.1.table.row_styles,
            )?,
            border_style: required(
                "arguments.table.border_style",
                &arguments.table.border_style,
                defaults.1.table.border_style,
            )?,
        },
    };
    validate(&resolved_commands, &resolved_arguments)?;
    Ok((resolved_commands, resolved_arguments))
}

pub(crate) fn apply_commands_arguments_patch(
    commands: &mut CommandsLedger,
    arguments: &mut ArgumentsLedger,
    command_patch: CommandsPatch,
    argument_patch: ArgumentsPatch,
) {
    apply_cell(&mut commands.styles.name, command_patch.styles.name);
    apply_cell(&mut commands.styles.alias, command_patch.styles.alias);
    apply_cell(&mut commands.styles.help, command_patch.styles.help);
    apply_cell(
        &mut commands.panel.border_style,
        command_patch.panel.border_style,
    );
    apply_cell(&mut commands.panel.box_kind, command_patch.panel.box_kind);
    apply_cell(
        &mut commands.panel.help_style,
        command_patch.panel.help_style,
    );
    apply_cell(
        &mut commands.panel.title_style,
        command_patch.panel.title_style,
    );
    apply_cell(&mut commands.panel.padding, command_patch.panel.padding);
    apply_cell(&mut commands.panel.style, command_patch.panel.style);
    apply_cell(&mut commands.panel.align, command_patch.panel.align);
    apply_cell(&mut commands.panel.expand, command_patch.panel.expand);
    apply_cell(
        &mut commands.table.show_lines,
        command_patch.table.show_lines,
    );
    apply_cell(&mut commands.table.leading, command_patch.table.leading);
    apply_cell(&mut commands.table.pad_edge, command_patch.table.pad_edge);
    apply_cell(&mut commands.table.padding, command_patch.table.padding);
    apply_cell(
        &mut commands.table.collapse_padding,
        command_patch.table.collapse_padding,
    );
    apply_cell(&mut commands.table.expand, command_patch.table.expand);
    apply_cell(&mut commands.table.box_kind, command_patch.table.box_kind);
    apply_cell(
        &mut commands.table.row_styles,
        command_patch.table.row_styles,
    );
    apply_cell(
        &mut commands.table.border_style,
        command_patch.table.border_style,
    );
    apply_cell(
        &mut commands.table.column_width_ratio,
        command_patch.table.column_width_ratio,
    );
    apply_cell(&mut commands.table.columns, command_patch.table.columns);
    apply_cell(
        &mut commands.table.help_sections,
        command_patch.table.help_sections,
    );
    apply_cell(&mut commands.show, command_patch.show);
    apply_cell(&mut commands.use_short_help, command_patch.use_short_help);
    apply_cell(
        &mut commands.show_aliases_in_help_text,
        command_patch.show_aliases_in_help_text,
    );
    apply_cell(&mut arguments.show, argument_patch.show);
    apply_cell(&mut arguments.panel.box_kind, argument_patch.panel.box_kind);
    apply_cell(
        &mut arguments.panel.border_style,
        argument_patch.panel.border_style,
    );
    apply_cell(
        &mut arguments.panel.title_style,
        argument_patch.panel.title_style,
    );
    apply_cell(&mut arguments.panel.style, argument_patch.panel.style);
    apply_cell(&mut arguments.panel.padding, argument_patch.panel.padding);
    apply_cell(&mut arguments.panel.align, argument_patch.panel.align);
    apply_cell(&mut arguments.panel.expand, argument_patch.panel.expand);
    apply_cell(
        &mut arguments.table.show_lines,
        argument_patch.table.show_lines,
    );
    apply_cell(&mut arguments.table.leading, argument_patch.table.leading);
    apply_cell(&mut arguments.table.pad_edge, argument_patch.table.pad_edge);
    apply_cell(&mut arguments.table.padding, argument_patch.table.padding);
    apply_cell(
        &mut arguments.table.collapse_padding,
        argument_patch.table.collapse_padding,
    );
    apply_cell(&mut arguments.table.expand, argument_patch.table.expand);
    apply_cell(&mut arguments.table.box_kind, argument_patch.table.box_kind);
    apply_cell(
        &mut arguments.table.row_styles,
        argument_patch.table.row_styles,
    );
    apply_cell(
        &mut arguments.table.border_style,
        argument_patch.table.border_style,
    );
}

impl ResolvedCommandsConfig {
    pub(crate) fn apply_to_legacy(&self, config: &mut crate::RichHelpConfig) {
        config.style_command = self.styles.name.to_rich_style();
        config.style_command_aliases = self.styles.alias.to_rich_style();
        config.style_command_help = self.styles.help.to_rich_style();
        config.style_commands_panel_border = self.panel.border_style.to_rich_style();
        config.style_commands_panel_box = Some(self.panel.box_kind.to_rich_box());
        config.style_commands_panel_help_style = self.panel.help_style.to_rich_style();
        config.style_commands_panel_title_style = self.panel.title_style.to_rich_style();
        config.style_commands_panel_padding = self.panel.padding.to_rich_padding();
        config.style_commands_panel_style = self.panel.style.to_rich_style();
        config.align_commands_panel = self.panel.align.to_rich_align();
        config.panel_commands.box_type = self.panel.box_kind.to_rich_box();
        config.panel_commands.border_style = self.panel.border_style.to_rich_style();
        config.panel_commands.title_style = self.panel.title_style.to_rich_style();
        config.panel_commands.padding = self.panel.padding.to_rich_padding();
        config.panel_commands.panel_style = self.panel.style.to_rich_style();
        config.panel_commands.align = self.panel.align.to_rich_align();
        config.panel_commands.expand = self.panel.expand;
        config.style_commands_table_show_lines = self.table.show_lines;
        config.style_commands_table_leading = self.table.leading as usize;
        config.style_commands_table_pad_edge = self.table.pad_edge;
        config.style_commands_table_padding = self.table.padding.to_rich_padding();
        config.style_commands_table_collapse_padding = self.table.collapse_padding;
        config.style_commands_table_expand = self.table.expand;
        config.style_commands_table_box = self.table.box_kind.map(BoxKind::to_rich_box);
        config.style_commands_table_row_styles = self
            .table
            .row_styles
            .iter()
            .map(StyleSpec::to_rich_style)
            .collect();
        config.style_commands_table_border_style = self.table.border_style.to_rich_style();
        config.style_commands_table_column_width_ratio =
            self.table.column_width_ratio.map(|ratio| {
                let (first, second) = ratio.components();
                (first.map(|v| v as usize), second.map(|v| v as usize))
            });
        config.commands_table_column_types = self
            .table
            .columns
            .iter()
            .map(command_column_name)
            .map(str::to_owned)
            .collect();
        config.commands_table_help_sections = self
            .table
            .help_sections
            .iter()
            .map(command_help_name)
            .map(str::to_owned)
            .collect();
        config.table_commands.show_lines = self.table.show_lines;
        config.table_commands.leading = self.table.leading as usize;
        config.table_commands.pad_edge = self.table.pad_edge;
        let padding = self.table.padding.values();
        config.table_commands.padding = (padding[0] as usize, padding[1] as usize);
        config.table_commands.collapse_padding = self.table.collapse_padding;
        config.table_commands.expand = self.table.expand;
        config.table_commands.box_type = self.table.box_kind.map(BoxKind::to_rich_box);
        config.table_commands.row_styles = self
            .table
            .row_styles
            .iter()
            .map(StyleSpec::to_rich_style)
            .collect();
        config.table_commands.border_style = self.table.border_style.to_rich_style();
        config.show_commands = self.show;
        config.use_click_short_help = self.use_short_help;
        config.helptext_show_aliases = self.show_aliases_in_help_text;
    }
}

impl ResolvedArgumentsConfig {
    pub(crate) fn apply_to_legacy(&self, config: &mut crate::RichHelpConfig) {
        config.show_arguments = self.show;
        config.panel_arguments.box_type = self.panel.box_kind.to_rich_box();
        config.panel_arguments.border_style = self.panel.border_style.to_rich_style();
        config.panel_arguments.title_style = self.panel.title_style.to_rich_style();
        config.panel_arguments.panel_style = self.panel.style.to_rich_style();
        config.panel_arguments.padding = self.panel.padding.to_rich_padding();
        config.panel_arguments.align = self.panel.align.to_rich_align();
        config.panel_arguments.expand = self.panel.expand;
        config.table_arguments.show_lines = self.table.show_lines;
        config.table_arguments.leading = self.table.leading as usize;
        config.table_arguments.pad_edge = self.table.pad_edge;
        let padding = self.table.padding.values();
        config.table_arguments.padding = (padding[0] as usize, padding[1] as usize);
        config.table_arguments.collapse_padding = self.table.collapse_padding;
        config.table_arguments.expand = self.table.expand;
        config.table_arguments.box_type = self.table.box_kind.map(BoxKind::to_rich_box);
        config.table_arguments.row_styles = self
            .table
            .row_styles
            .iter()
            .map(StyleSpec::to_rich_style)
            .collect();
        config.table_arguments.border_style = self.table.border_style.to_rich_style();
    }
}

fn preset_defaults(theme: ThemePreset) -> (ResolvedCommandsConfig, ResolvedArgumentsConfig) {
    let (name, alias, panel_border, panel_title, table_border) = match theme.color {
        ColorTheme::Default => ("bold cyan", "bold green", "dim", "", "dim"),
        ColorTheme::Solarized => (
            "#2aa198",
            "#859900",
            "dim #268bd2",
            "#268bd2 not dim",
            "dim #268bd2",
        ),
        ColorTheme::Nord => (
            "#5e81ac",
            "#a3be8c",
            "dim #5e81ac",
            "#5e81ac not dim",
            "dim #5e81ac",
        ),
        ColorTheme::Magenta2 => ("bold magenta", "magenta", "dim magenta", "", "dim magenta"),
    };
    let (panel_box, panel_padding, table_padding, table_expand, columns) = match theme.format {
        FormatTheme::Box => (
            BoxKind::Rounded,
            [0, 1, 0, 1],
            [0, 1, 0, 1],
            true,
            vec![
                CommandColumn::Name,
                CommandColumn::Aliases,
                CommandColumn::Help,
            ],
        ),
        FormatTheme::Nu => (
            BoxKind::Horizontals,
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            false,
            vec![
                CommandColumn::Name,
                CommandColumn::Aliases,
                CommandColumn::Help,
            ],
        ),
        FormatTheme::Slim => (
            BoxKind::Minimal,
            [0, 0, 0, 1],
            [0, 1, 0, 1],
            false,
            vec![CommandColumn::NameWithAliases, CommandColumn::Help],
        ),
        FormatTheme::Modern => (
            BoxKind::Horizontals,
            [0, 0, 0, 0],
            [0, 2, 0, 1],
            true,
            vec![
                CommandColumn::Name,
                CommandColumn::Aliases,
                CommandColumn::Help,
            ],
        ),
    };
    let commands = ResolvedCommandsConfig {
        styles: ResolvedCommandsStylesConfig {
            name: style(name),
            alias: style(alias),
            help: style(""),
        },
        panel: ResolvedCommandsPanelConfig {
            border_style: style(panel_border),
            box_kind: panel_box,
            help_style: style("dim"),
            title_style: style(panel_title),
            padding: Padding::canonical(panel_padding),
            style: style(""),
            align: Align::Left,
            expand: true,
        },
        table: ResolvedCommandsTableConfig {
            show_lines: false,
            leading: 0,
            pad_edge: false,
            padding: Padding::canonical(table_padding),
            collapse_padding: false,
            expand: table_expand,
            box_kind: None,
            row_styles: Vec::new(),
            border_style: style(table_border),
            column_width_ratio: None,
            columns,
            help_sections: vec![CommandHelpSection::Help, CommandHelpSection::Deprecated],
        },
        show: None,
        use_short_help: false,
        show_aliases_in_help_text: false,
    };
    let arguments = ResolvedArgumentsConfig {
        show: None,
        panel: ResolvedArgumentsPanelConfig {
            box_kind: panel_box,
            border_style: style(panel_border),
            title_style: style(panel_title),
            style: style(""),
            padding: Padding::canonical(panel_padding),
            align: Align::Left,
            expand: true,
        },
        table: ResolvedArgumentsTableConfig {
            show_lines: false,
            leading: 0,
            pad_edge: false,
            padding: Padding::canonical([0, 2, 0, 2]),
            collapse_padding: true,
            expand: false,
            box_kind: None,
            row_styles: Vec::new(),
            border_style: style(table_border),
        },
    };
    (commands, arguments)
}

fn validate(
    commands: &ResolvedCommandsConfig,
    arguments: &ResolvedArgumentsConfig,
) -> Result<(), ConfigError> {
    validate_dimension("commands.table.leading", commands.table.leading)?;
    validate_padding("commands.panel.padding", commands.panel.padding)?;
    validate_padding("commands.table.padding", commands.table.padding)?;
    validate_styles("commands.table.row_styles", &commands.table.row_styles)?;
    validate_unique("commands.table.columns", &commands.table.columns)?;
    if commands.show != Some(false) && commands.table.columns.is_empty() {
        return Err(error(
            ConfigErrorCode::Conflict,
            "commands.table.columns",
            "columns must be nonempty while commands are shown",
        ));
    }
    validate_unique(
        "commands.table.help_sections",
        &commands.table.help_sections,
    )?;
    validate_dimension("arguments.table.leading", arguments.table.leading)?;
    validate_padding("arguments.panel.padding", arguments.panel.padding)?;
    validate_padding("arguments.table.padding", arguments.table.padding)?;
    validate_styles("arguments.table.row_styles", &arguments.table.row_styles)
}

fn validate_dimension(path: &'static str, value: u32) -> Result<(), ConfigError> {
    if value > MAX_DIMENSION {
        Err(error(
            ConfigErrorCode::OutOfRange,
            path,
            "dimension exceeds 65535",
        ))
    } else {
        Ok(())
    }
}

fn validate_padding(path: &'static str, padding: Padding) -> Result<(), ConfigError> {
    if padding.values().iter().any(|value| *value > MAX_DIMENSION) {
        Err(error(
            ConfigErrorCode::OutOfRange,
            path,
            "padding component exceeds 65535",
        ))
    } else {
        Ok(())
    }
}

fn validate_styles(path: &'static str, values: &[StyleSpec]) -> Result<(), ConfigError> {
    if values.len() > MAX_ROW_STYLES {
        Err(error(
            ConfigErrorCode::LimitExceeded,
            path,
            "row style list exceeds 256 entries",
        ))
    } else {
        Ok(())
    }
}

fn validate_unique<T: Copy + Eq + std::hash::Hash>(
    path: &'static str,
    values: &[T],
) -> Result<(), ConfigError> {
    if values.len() > MAX_LIST_ITEMS {
        return Err(error(
            ConfigErrorCode::LimitExceeded,
            path,
            "list exceeds 4096 entries",
        ));
    }
    let mut seen = HashSet::with_capacity(values.len());
    if values.iter().any(|value| !seen.insert(*value)) {
        Err(error(
            ConfigErrorCode::Conflict,
            path,
            "list entries must be unique",
        ))
    } else {
        Ok(())
    }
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

fn apply_cell<T>(cell: &mut Ledger<T>, patch: Patch<T>) {
    match patch {
        Patch::Absent => {}
        Patch::Inherit => *cell = Ledger::Inherit,
        Patch::Null => *cell = Ledger::Null,
        Patch::Value(value) => *cell = Ledger::Value(value),
    }
}

fn style(value: &str) -> StyleSpec {
    StyleSpec::canonical(value)
}

fn error(code: ConfigErrorCode, path: &'static str, detail: &'static str) -> ConfigError {
    ConfigError::new(code, path, detail)
}

fn command_column_name(column: &CommandColumn) -> &'static str {
    match column {
        CommandColumn::Name => "name",
        CommandColumn::Aliases => "aliases",
        CommandColumn::NameWithAliases => "name_with_aliases",
        CommandColumn::Help => "help",
    }
}

fn command_help_name(section: &CommandHelpSection) -> &'static str {
    match section {
        CommandHelpSection::Help => "help",
        CommandHelpSection::Deprecated => "deprecated",
    }
}
