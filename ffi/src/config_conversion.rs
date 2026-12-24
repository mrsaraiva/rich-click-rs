//! Safe, bounded copies between the generated C config descriptors and the
//! canonical generated Rust configuration model.

use std::mem::size_of;

use rich_click_rs::generated_config::{
    Align, BoxKind, ColorSystemMode, ColorTheme, CommandColumn, CommandGroup, CommandHelpSection,
    CommandWidthRatio, ConfigError, ConfigErrorCode, FormatTheme, Ledger, OptionColumn,
    OptionGroup, OptionHelpSection, Padding, Patch, RichClickConfigInput, RichClickConfigPatch,
    RichClickResolvedConfig, StyleSpec, TemplateSpec, TextMarkup, ThemePreset,
};

use crate::RichClickBytes;
use crate::config_descriptor::{
    DescriptorCopyBudget, DescriptorError, DescriptorErrorCode, copy_slice, copy_utf8,
};
use crate::config_descriptor_generated::*;

const MAX_TEXT_BYTES: u64 = 65_535;
const MAX_STYLE_BYTES: u64 = 4_096;
const MAX_LIST_ITEMS: u64 = 4_096;
const MAX_ROW_STYLES: u64 = 256;
const MAX_GROUPS: u64 = 1_024;
const MAX_ITEMS_PER_GROUP: u64 = 4_096;
const MAX_TOTAL_GROUP_ITEMS: u64 = 65_536;
const MAX_DIMENSION: u32 = 65_535;

trait Cell<T: Copy> {
    fn state(self) -> u32;
    fn reserved_u32(self) -> u32;
    fn value(self) -> T;
    fn reserved(self) -> [u64; 2];
}

macro_rules! impl_cells {
    ($value:ty, $input:ty, $patch:ty) => {
        impl Cell<$value> for $input {
            fn state(self) -> u32 {
                self.state
            }
            fn reserved_u32(self) -> u32 {
                self.reserved_u32
            }
            fn value(self) -> $value {
                self.value
            }
            fn reserved(self) -> [u64; 2] {
                self.reserved
            }
        }
        impl Cell<$value> for $patch {
            fn state(self) -> u32 {
                self.state
            }
            fn reserved_u32(self) -> u32 {
                self.reserved_u32
            }
            fn value(self) -> $value {
                self.value
            }
            fn reserved(self) -> [u64; 2] {
                self.reserved
            }
        }
    };
}

impl_cells!(
    u8,
    RichClickConfigBoolInputCellDescriptor,
    RichClickConfigBoolPatchCellDescriptor
);
impl_cells!(
    u32,
    RichClickConfigU32InputCellDescriptor,
    RichClickConfigU32PatchCellDescriptor
);
impl_cells!(
    RichClickConfigUtf8ViewDescriptor,
    RichClickConfigTextInputCellDescriptor,
    RichClickConfigTextPatchCellDescriptor
);
impl_cells!(
    RichClickConfigUtf8ViewDescriptor,
    RichClickConfigStyleInputCellDescriptor,
    RichClickConfigStylePatchCellDescriptor
);
impl_cells!(
    RichClickConfigUtf8ViewDescriptor,
    RichClickConfigTemplateInputCellDescriptor,
    RichClickConfigTemplatePatchCellDescriptor
);
impl_cells!(
    RichClickConfigPaddingDescriptor,
    RichClickConfigPaddingInputCellDescriptor,
    RichClickConfigPaddingPatchCellDescriptor
);
impl_cells!(
    u32,
    RichClickConfigBoxKindInputCellDescriptor,
    RichClickConfigBoxKindPatchCellDescriptor
);
impl_cells!(
    u32,
    RichClickConfigAlignInputCellDescriptor,
    RichClickConfigAlignPatchCellDescriptor
);
impl_cells!(
    u32,
    RichClickConfigColorSystemModeInputCellDescriptor,
    RichClickConfigColorSystemModePatchCellDescriptor
);
impl_cells!(
    u32,
    RichClickConfigTextMarkupInputCellDescriptor,
    RichClickConfigTextMarkupPatchCellDescriptor
);
impl_cells!(
    RichClickConfigOptionColumnSliceDescriptor,
    RichClickConfigOptionColumnListInputCellDescriptor,
    RichClickConfigOptionColumnListPatchCellDescriptor
);
impl_cells!(
    RichClickConfigOptionHelpSectionSliceDescriptor,
    RichClickConfigOptionHelpSectionListInputCellDescriptor,
    RichClickConfigOptionHelpSectionListPatchCellDescriptor
);
impl_cells!(
    RichClickConfigCommandColumnSliceDescriptor,
    RichClickConfigCommandColumnListInputCellDescriptor,
    RichClickConfigCommandColumnListPatchCellDescriptor
);
impl_cells!(
    RichClickConfigCommandHelpSectionSliceDescriptor,
    RichClickConfigCommandHelpSectionListInputCellDescriptor,
    RichClickConfigCommandHelpSectionListPatchCellDescriptor
);
impl_cells!(
    RichClickConfigStyleSliceDescriptor,
    RichClickConfigStyleListInputCellDescriptor,
    RichClickConfigStyleListPatchCellDescriptor
);
impl_cells!(
    RichClickConfigColumnWidthRatioDescriptor,
    RichClickConfigColumnWidthRatioInputCellDescriptor,
    RichClickConfigColumnWidthRatioPatchCellDescriptor
);
impl_cells!(
    RichClickConfigOptionGroupSliceDescriptor,
    RichClickConfigOptionGroupListInputCellDescriptor,
    RichClickConfigOptionGroupListPatchCellDescriptor
);
impl_cells!(
    RichClickConfigCommandGroupSliceDescriptor,
    RichClickConfigCommandGroupListInputCellDescriptor,
    RichClickConfigCommandGroupListPatchCellDescriptor
);
impl Cell<RichClickConfigThemePresetDescriptor> for RichClickConfigThemePresetPatchDescriptor {
    fn state(self) -> u32 {
        self.state
    }
    fn reserved_u32(self) -> u32 {
        self.reserved_u32
    }
    fn value(self) -> RichClickConfigThemePresetDescriptor {
        self.value
    }
    fn reserved(self) -> [u64; 2] {
        self.reserved
    }
}

fn error(code: ConfigErrorCode, path: &'static str, detail: impl Into<String>) -> ConfigError {
    ConfigError {
        code,
        path: path.to_owned(),
        detail: detail.into(),
    }
}

fn map_descriptor_error(value: DescriptorError) -> ConfigError {
    let code = match value.code {
        DescriptorErrorCode::LimitExceeded => ConfigErrorCode::LimitExceeded,
        DescriptorErrorCode::ReservedNonzero => ConfigErrorCode::ReservedNonzero,
        DescriptorErrorCode::MalformedUtf8 => ConfigErrorCode::MalformedUtf8,
        DescriptorErrorCode::InvalidDescriptor => ConfigErrorCode::InvalidDescriptor,
    };
    error(code, value.path, "foreign descriptor could not be copied")
}

fn remap(mut value: ConfigError, path: &'static str) -> ConfigError {
    value.path = path.to_owned();
    value
}

fn validate_cell<C, T>(cell: C, path: &'static str) -> Result<C, ConfigError>
where
    C: Cell<T> + Copy,
    T: Copy,
{
    if cell.reserved_u32() != 0 || cell.reserved() != [0; 2] {
        return Err(error(
            ConfigErrorCode::ReservedNonzero,
            path,
            "cell reserved fields must be zero",
        ));
    }
    Ok(cell)
}

fn input_cell<C, T, U>(
    cell: C,
    path: &'static str,
    nullable: bool,
    budget: &mut DescriptorCopyBudget,
    decode: fn(T, &'static str, &mut DescriptorCopyBudget) -> Result<U, ConfigError>,
) -> Result<Ledger<U>, ConfigError>
where
    C: Cell<T> + Copy,
    T: Copy,
{
    let cell = validate_cell(cell, path)?;
    match cell.state() {
        RICH_CLICK_CONFIG_STATE_INHERIT => Ok(Ledger::Inherit),
        RICH_CLICK_CONFIG_STATE_NULL if nullable => Ok(Ledger::Null),
        RICH_CLICK_CONFIG_STATE_NULL => Err(error(
            ConfigErrorCode::NullNotAllowed,
            path,
            "null is not allowed",
        )),
        RICH_CLICK_CONFIG_STATE_VALUE => Ok(Ledger::Value(decode(cell.value(), path, budget)?)),
        RICH_CLICK_CONFIG_STATE_ABSENT => Err(error(
            ConfigErrorCode::InvalidDescriptor,
            path,
            "absent is invalid in constructor input",
        )),
        _ => Err(error(
            ConfigErrorCode::InvalidDescriptor,
            path,
            "unknown constructor cell state",
        )),
    }
}

fn patch_cell<C, T, U>(
    cell: C,
    path: &'static str,
    nullable: bool,
    budget: &mut DescriptorCopyBudget,
    decode: fn(T, &'static str, &mut DescriptorCopyBudget) -> Result<U, ConfigError>,
) -> Result<Patch<U>, ConfigError>
where
    C: Cell<T> + Copy,
    T: Copy,
{
    let cell = validate_cell(cell, path)?;
    match cell.state() {
        RICH_CLICK_CONFIG_STATE_ABSENT => Ok(Patch::Absent),
        RICH_CLICK_CONFIG_STATE_INHERIT => Ok(Patch::Inherit),
        RICH_CLICK_CONFIG_STATE_NULL if nullable => Ok(Patch::Null),
        RICH_CLICK_CONFIG_STATE_NULL => Err(error(
            ConfigErrorCode::NullNotAllowed,
            path,
            "null is not allowed",
        )),
        RICH_CLICK_CONFIG_STATE_VALUE => Ok(Patch::Value(decode(cell.value(), path, budget)?)),
        _ => Err(error(
            ConfigErrorCode::InvalidDescriptor,
            path,
            "unknown patch cell state",
        )),
    }
}

fn decode_bool(
    value: u8,
    path: &'static str,
    _: &mut DescriptorCopyBudget,
) -> Result<bool, ConfigError> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(error(
            ConfigErrorCode::TypeMismatch,
            path,
            "boolean payload must be 0 or 1",
        )),
    }
}

fn decode_u32(
    value: u32,
    path: &'static str,
    _: &mut DescriptorCopyBudget,
) -> Result<u32, ConfigError> {
    if value > MAX_DIMENSION {
        Err(error(
            ConfigErrorCode::OutOfRange,
            path,
            "value exceeds 65535",
        ))
    } else {
        Ok(value)
    }
}

fn view_bytes(value: RichClickConfigUtf8ViewDescriptor) -> RichClickBytes {
    RichClickBytes {
        data: value.data,
        len: value.len,
    }
}

fn decode_text(
    value: RichClickConfigUtf8ViewDescriptor,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<String, ConfigError> {
    copy_utf8(view_bytes(value), MAX_TEXT_BYTES, path, budget).map_err(map_descriptor_error)
}

fn decode_style(
    value: RichClickConfigUtf8ViewDescriptor,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<StyleSpec, ConfigError> {
    let value = copy_utf8(view_bytes(value), MAX_STYLE_BYTES, path, budget)
        .map_err(map_descriptor_error)?;
    StyleSpec::parse(value).map_err(|value| remap(value, path))
}

fn decode_template(
    value: RichClickConfigUtf8ViewDescriptor,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<TemplateSpec, ConfigError> {
    let value =
        copy_utf8(view_bytes(value), MAX_TEXT_BYTES, path, budget).map_err(map_descriptor_error)?;
    TemplateSpec::parse(value).map_err(|value| remap(value, path))
}

fn decode_padding(
    value: RichClickConfigPaddingDescriptor,
    path: &'static str,
    _: &mut DescriptorCopyBudget,
) -> Result<Padding, ConfigError> {
    Padding::new(value.axes).map_err(|value| remap(value, path))
}

macro_rules! enum_decoder {
    ($name:ident, $ty:ty, {$($wire:literal => $variant:path),+ $(,)?}) => {
        fn $name(value: u32, path: &'static str, _: &mut DescriptorCopyBudget) -> Result<$ty, ConfigError> {
            match value {
                $($wire => Ok($variant),)+
                _ => Err(error(ConfigErrorCode::InvalidEnum, path, "unknown enum value")),
            }
        }
    };
}

enum_decoder!(decode_color_system, ColorSystemMode, {0 => ColorSystemMode::Auto, 1 => ColorSystemMode::Standard, 2 => ColorSystemMode::EightBit, 3 => ColorSystemMode::TrueColor, 4 => ColorSystemMode::None});
enum_decoder!(decode_text_markup, TextMarkup, {0 => TextMarkup::Ansi, 1 => TextMarkup::Rich, 2 => TextMarkup::Markdown, 3 => TextMarkup::None});
enum_decoder!(decode_align, Align, {0 => Align::Left, 1 => Align::Center, 2 => Align::Right});
enum_decoder!(decode_box_kind, BoxKind, {0 => BoxKind::Ascii, 1 => BoxKind::Ascii2, 2 => BoxKind::AsciiDoubleHead, 3 => BoxKind::Square, 4 => BoxKind::SquareDoubleHead, 5 => BoxKind::Minimal, 6 => BoxKind::MinimalHeavyHead, 7 => BoxKind::MinimalDoubleHead, 8 => BoxKind::Simple, 9 => BoxKind::SimpleHead, 10 => BoxKind::SimpleHeavy, 11 => BoxKind::Horizontals, 12 => BoxKind::Rounded, 13 => BoxKind::Heavy, 14 => BoxKind::HeavyEdge, 15 => BoxKind::HeavyHead, 16 => BoxKind::Double, 17 => BoxKind::DoubleEdge, 18 => BoxKind::Markdown});
enum_decoder!(decode_color_theme, ColorTheme, {0 => ColorTheme::Default, 1 => ColorTheme::Solarized, 2 => ColorTheme::Nord, 3 => ColorTheme::Magenta2});
enum_decoder!(decode_format_theme, FormatTheme, {0 => FormatTheme::Box, 1 => FormatTheme::Nu, 2 => FormatTheme::Slim, 3 => FormatTheme::Modern});
enum_decoder!(decode_option_column, OptionColumn, {0 => OptionColumn::Required, 1 => OptionColumn::OptLong, 2 => OptionColumn::OptShort, 3 => OptionColumn::OptAll, 4 => OptionColumn::OptLongMetavar, 5 => OptionColumn::OptAllMetavar, 6 => OptionColumn::Metavar, 7 => OptionColumn::MetavarShort, 8 => OptionColumn::Help});
enum_decoder!(decode_option_help_section, OptionHelpSection, {0 => OptionHelpSection::Help, 1 => OptionHelpSection::Deprecated, 2 => OptionHelpSection::Envvar, 3 => OptionHelpSection::Default, 4 => OptionHelpSection::Required, 5 => OptionHelpSection::Metavar, 6 => OptionHelpSection::Range, 7 => OptionHelpSection::Prompt});
enum_decoder!(decode_command_column, CommandColumn, {0 => CommandColumn::Name, 1 => CommandColumn::Aliases, 2 => CommandColumn::NameWithAliases, 3 => CommandColumn::Help});
enum_decoder!(decode_command_help_section, CommandHelpSection, {0 => CommandHelpSection::Help, 1 => CommandHelpSection::Deprecated});

fn copy_u32_list<T>(
    data: *const u32,
    len: u64,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
    decode: fn(u32, &'static str, &mut DescriptorCopyBudget) -> Result<T, ConfigError>,
) -> Result<Vec<T>, ConfigError> {
    copy_slice(data, len, MAX_LIST_ITEMS, path, budget)
        .map_err(map_descriptor_error)?
        .into_iter()
        .map(|value| decode(value, path, budget))
        .collect()
}

fn decode_option_columns(
    value: RichClickConfigOptionColumnSliceDescriptor,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<Vec<OptionColumn>, ConfigError> {
    copy_u32_list(value.data, value.len, path, budget, decode_option_column)
}
fn decode_option_help_sections(
    value: RichClickConfigOptionHelpSectionSliceDescriptor,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<Vec<OptionHelpSection>, ConfigError> {
    copy_u32_list(
        value.data,
        value.len,
        path,
        budget,
        decode_option_help_section,
    )
}
fn decode_command_columns(
    value: RichClickConfigCommandColumnSliceDescriptor,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<Vec<CommandColumn>, ConfigError> {
    copy_u32_list(value.data, value.len, path, budget, decode_command_column)
}
fn decode_command_help_sections(
    value: RichClickConfigCommandHelpSectionSliceDescriptor,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<Vec<CommandHelpSection>, ConfigError> {
    copy_u32_list(
        value.data,
        value.len,
        path,
        budget,
        decode_command_help_section,
    )
}

fn decode_style_list(
    value: RichClickConfigStyleSliceDescriptor,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<Vec<StyleSpec>, ConfigError> {
    copy_slice(value.data, value.len, MAX_ROW_STYLES, path, budget)
        .map_err(map_descriptor_error)?
        .into_iter()
        .map(|value| decode_style(value, path, budget))
        .collect()
}

fn decode_optional_u32(
    value: RichClickConfigOptionalU32Descriptor,
    path: &'static str,
) -> Result<Option<u32>, ConfigError> {
    if value.reserved_u8 != [0; 3] {
        return Err(error(
            ConfigErrorCode::ReservedNonzero,
            path,
            "optional ratio reserved fields must be zero",
        ));
    }
    match value.present {
        0 => Ok(None),
        1 => decode_u32(value.value, path, &mut DescriptorCopyBudget::default()).map(Some),
        _ => Err(error(
            ConfigErrorCode::TypeMismatch,
            path,
            "presence flag must be 0 or 1",
        )),
    }
}

fn decode_ratio(
    value: RichClickConfigColumnWidthRatioDescriptor,
    path: &'static str,
    _: &mut DescriptorCopyBudget,
) -> Result<CommandWidthRatio, ConfigError> {
    CommandWidthRatio::new(
        decode_optional_u32(value.first, path)?,
        decode_optional_u32(value.second, path)?,
    )
    .map_err(|value| remap(value, path))
}

fn check_optional_reserved(
    present: u8,
    reserved_u8: &[u8],
    reserved: &[u64],
    path: &'static str,
) -> Result<bool, ConfigError> {
    if reserved_u8.iter().any(|value| *value != 0) || reserved.iter().any(|value| *value != 0) {
        return Err(error(
            ConfigErrorCode::ReservedNonzero,
            path,
            "optional descriptor reserved fields must be zero",
        ));
    }
    match present {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(error(
            ConfigErrorCode::TypeMismatch,
            path,
            "presence flag must be 0 or 1",
        )),
    }
}

fn copy_optional_text(
    value: RichClickConfigOptionalUtf8ViewDescriptor,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<Option<String>, ConfigError> {
    check_optional_reserved(value.present, &value.reserved_u8, &value.reserved, path)?
        .then(|| decode_text(value.value, path, budget))
        .transpose()
}

fn copy_optional_style(
    value: RichClickConfigOptionalUtf8ViewDescriptor,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<Option<StyleSpec>, ConfigError> {
    check_optional_reserved(value.present, &value.reserved_u8, &value.reserved, path)?
        .then(|| decode_style(value.value, path, budget))
        .transpose()
}

fn copy_optional_bool(
    value: RichClickConfigOptionalBoolDescriptor,
    path: &'static str,
) -> Result<Option<bool>, ConfigError> {
    check_optional_reserved(value.present, &value.reserved_u8, &value.reserved, path)?
        .then(|| decode_bool(value.value, path, &mut DescriptorCopyBudget::default()))
        .transpose()
}

fn validate_group_outer(
    abi_size: u32,
    reserved_u32: u32,
    reserved: [u64; 4],
    expected: usize,
    path: &'static str,
) -> Result<(), ConfigError> {
    if abi_size != expected as u32 {
        return Err(error(
            ConfigErrorCode::InvalidDescriptor,
            path,
            "group descriptor abi_size mismatch",
        ));
    }
    if reserved_u32 != 0 || reserved != [0; 4] {
        return Err(error(
            ConfigErrorCode::ReservedNonzero,
            path,
            "group descriptor reserved fields must be zero",
        ));
    }
    Ok(())
}

fn decode_option_groups(
    value: RichClickConfigOptionGroupSliceDescriptor,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<Vec<OptionGroup>, ConfigError> {
    let descriptors = copy_slice(value.data, value.len, MAX_GROUPS, path, budget)
        .map_err(map_descriptor_error)?;
    let mut total_items = 0_u64;
    descriptors
        .into_iter()
        .map(|value| {
            validate_group_outer(
                value.abi_size,
                value.reserved_u32,
                value.reserved,
                size_of::<RichClickConfigOptionGroupDescriptor>(),
                path,
            )?;
            total_items = total_items.checked_add(value.item_ids.len).ok_or_else(|| {
                error(
                    ConfigErrorCode::LimitExceeded,
                    path,
                    "group item total overflow",
                )
            })?;
            if total_items > MAX_TOTAL_GROUP_ITEMS {
                return Err(error(
                    ConfigErrorCode::LimitExceeded,
                    path,
                    "total group item references exceed 65536",
                ));
            }
            Ok(OptionGroup {
                command_graph_fingerprint: value.command_graph_fingerprint,
                target_command_id: value.target_command_id,
                name: decode_text(value.name, path, budget)?,
                item_ids: copy_slice(
                    value.item_ids.data,
                    value.item_ids.len,
                    MAX_ITEMS_PER_GROUP,
                    path,
                    budget,
                )
                .map_err(map_descriptor_error)?,
                help: copy_optional_text(value.help, path, budget)?,
                inline_help_in_title: copy_optional_bool(value.inline_help_in_title, path)?,
                title_style: copy_optional_style(value.title_style, path, budget)?,
                help_style: copy_optional_style(value.help_style, path, budget)?,
            })
        })
        .collect()
}

fn decode_command_groups(
    value: RichClickConfigCommandGroupSliceDescriptor,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<Vec<CommandGroup>, ConfigError> {
    let descriptors = copy_slice(value.data, value.len, MAX_GROUPS, path, budget)
        .map_err(map_descriptor_error)?;
    let mut total_items = 0_u64;
    descriptors
        .into_iter()
        .map(|value| {
            validate_group_outer(
                value.abi_size,
                value.reserved_u32,
                value.reserved,
                size_of::<RichClickConfigCommandGroupDescriptor>(),
                path,
            )?;
            total_items = total_items.checked_add(value.item_ids.len).ok_or_else(|| {
                error(
                    ConfigErrorCode::LimitExceeded,
                    path,
                    "group item total overflow",
                )
            })?;
            if total_items > MAX_TOTAL_GROUP_ITEMS {
                return Err(error(
                    ConfigErrorCode::LimitExceeded,
                    path,
                    "total group item references exceed 65536",
                ));
            }
            Ok(CommandGroup {
                command_graph_fingerprint: value.command_graph_fingerprint,
                target_command_id: value.target_command_id,
                name: decode_text(value.name, path, budget)?,
                item_ids: copy_slice(
                    value.item_ids.data,
                    value.item_ids.len,
                    MAX_ITEMS_PER_GROUP,
                    path,
                    budget,
                )
                .map_err(map_descriptor_error)?,
                help: copy_optional_text(value.help, path, budget)?,
                inline_help_in_title: copy_optional_bool(value.inline_help_in_title, path)?,
                title_style: copy_optional_style(value.title_style, path, budget)?,
                help_style: copy_optional_style(value.help_style, path, budget)?,
            })
        })
        .collect()
}

fn decode_theme(
    value: RichClickConfigThemePresetDescriptor,
    _: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<ThemePreset, ConfigError> {
    Ok(ThemePreset {
        color: decode_color_theme(value.color, "theme.color", budget)?,
        format: decode_format_theme(value.format, "theme.format", budget)?,
    })
}

fn validate_outer_copy(abi_size: u32, expected: usize) -> Result<(), ConfigError> {
    if abi_size != expected as u32 {
        return Err(error(
            ConfigErrorCode::InvalidDescriptor,
            "$",
            "config descriptor abi_size mismatch",
        ));
    }
    Ok(())
}

fn validate_outer_semantic(
    abi_size: u32,
    major: u16,
    minor: u16,
    reserved: [u64; 4],
    expected: usize,
) -> Result<(), ConfigError> {
    debug_assert_eq!(abi_size, expected as u32);
    if major != GENERATED_CONFIG_SCHEMA_MAJOR || minor != GENERATED_CONFIG_SCHEMA_MINOR {
        return Err(error(
            ConfigErrorCode::SchemaVersion,
            "$",
            "config schema version mismatch",
        ));
    }
    if reserved != [0; 4] {
        return Err(error(
            ConfigErrorCode::ReservedNonzero,
            "$",
            "config descriptor reserved fields must be zero",
        ));
    }
    Ok(())
}

macro_rules! convert_fields {
    ($target:ident, $source:ident, $convert:ident, $budget:ident) => {
        $target.console.color_system = $convert(
            $source.console.color_system,
            "console.color_system",
            false,
            $budget,
            decode_color_system,
        )?;
        $target.console.max_width = $convert(
            $source.console.max_width,
            "console.max_width",
            true,
            $budget,
            decode_u32,
        )?;
        $target.console.terminal_output = $convert(
            $source.console.terminal_output,
            "console.terminal_output",
            true,
            $budget,
            decode_bool,
        )?;
        $target.console.width = $convert(
            $source.console.width,
            "console.width",
            true,
            $budget,
            decode_u32,
        )?;
        $target.layout.commands_before_options = $convert(
            $source.layout.commands_before_options,
            "layout.commands_before_options",
            false,
            $budget,
            decode_bool,
        )?;
        $target.layout.default_panels_first = $convert(
            $source.layout.default_panels_first,
            "layout.default_panels_first",
            false,
            $budget,
            decode_bool,
        )?;
        $target.layout.group_arguments_options = $convert(
            $source.layout.group_arguments_options,
            "layout.group_arguments_options",
            false,
            $budget,
            decode_bool,
        )?;
        $target.layout.inline_panel_help = $convert(
            $source.layout.inline_panel_help,
            "layout.inline_panel_help",
            false,
            $budget,
            decode_bool,
        )?;
        $target.layout.inline_panel_help_delimiter = $convert(
            $source.layout.inline_panel_help_delimiter,
            "layout.inline_panel_help_delimiter",
            false,
            $budget,
            decode_text,
        )?;
        $target.layout.panel_title_padding = $convert(
            $source.layout.panel_title_padding,
            "layout.panel_title_padding",
            false,
            $budget,
            decode_u32,
        )?;
        $target.usage.style = $convert(
            $source.usage.style,
            "usage.style",
            false,
            $budget,
            decode_style,
        )?;
        $target.usage.command_style = $convert(
            $source.usage.command_style,
            "usage.command_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.usage.padding = $convert(
            $source.usage.padding,
            "usage.padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.usage.padding_style = $convert(
            $source.usage.padding_style,
            "usage.padding_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.text.header.content = $convert(
            $source.text.header.content,
            "text.header.content",
            true,
            $budget,
            decode_text,
        )?;
        $target.text.header.style = $convert(
            $source.text.header.style,
            "text.header.style",
            false,
            $budget,
            decode_style,
        )?;
        $target.text.header.padding = $convert(
            $source.text.header.padding,
            "text.header.padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.help_text.first_line_style = $convert(
            $source.help_text.first_line_style,
            "help_text.first_line_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.help_text.style = $convert(
            $source.help_text.style,
            "help_text.style",
            false,
            $budget,
            decode_style,
        )?;
        $target.help_text.alias_style = $convert(
            $source.help_text.alias_style,
            "help_text.alias_style",
            true,
            $budget,
            decode_style,
        )?;
        $target.help_text.padding = $convert(
            $source.help_text.padding,
            "help_text.padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.help_text.padding_style = $convert(
            $source.help_text.padding_style,
            "help_text.padding_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.help_text.deprecated_padding = $convert(
            $source.help_text.deprecated_padding,
            "help_text.deprecated_padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.help_text.first_line_padding = $convert(
            $source.help_text.first_line_padding,
            "help_text.first_line_padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.help_text.deprecated_style = $convert(
            $source.help_text.deprecated_style,
            "help_text.deprecated_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.text.epilog.style = $convert(
            $source.text.epilog.style,
            "text.epilog.style",
            false,
            $budget,
            decode_style,
        )?;
        $target.text.epilog.padding = $convert(
            $source.text.epilog.padding,
            "text.epilog.padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.text.epilog.padding_style = $convert(
            $source.text.epilog.padding_style,
            "text.epilog.padding_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.text.footer.content = $convert(
            $source.text.footer.content,
            "text.footer.content",
            true,
            $budget,
            decode_text,
        )?;
        $target.text.footer.style = $convert(
            $source.text.footer.style,
            "text.footer.style",
            false,
            $budget,
            decode_style,
        )?;
        $target.text.footer.padding = $convert(
            $source.text.footer.padding,
            "text.footer.padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.text.markup = $convert(
            $source.text.markup,
            "text.markup",
            false,
            $budget,
            decode_text_markup,
        )?;
        $target.text.emojis = $convert(
            $source.text.emojis,
            "text.emojis",
            true,
            $budget,
            decode_bool,
        )?;
        $target.text.paragraph_linebreaks = $convert(
            $source.text.paragraph_linebreaks,
            "text.paragraph_linebreaks",
            true,
            $budget,
            decode_text,
        )?;
        $target.errors.panel.border_style = $convert(
            $source.errors.panel.border_style,
            "errors.panel.border_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.errors.panel.box_kind = $convert(
            $source.errors.panel.box_kind,
            "errors.panel.box",
            true,
            $budget,
            decode_box_kind,
        )?;
        $target.errors.panel.align = $convert(
            $source.errors.panel.align,
            "errors.panel.align",
            false,
            $budget,
            decode_align,
        )?;
        $target.errors.suggestion_style = $convert(
            $source.errors.suggestion_style,
            "errors.suggestion_style",
            true,
            $budget,
            decode_style,
        )?;
        $target.errors.suggestion_command_style = $convert(
            $source.errors.suggestion_command_style,
            "errors.suggestion_command_style",
            true,
            $budget,
            decode_style,
        )?;
        $target.errors.message_style = $convert(
            $source.errors.message_style,
            "errors.message_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.errors.aborted_style = $convert(
            $source.errors.aborted_style,
            "errors.aborted_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.errors.panel.padding = $convert(
            $source.errors.panel.padding,
            "errors.panel.padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.errors.suggestion_padding = $convert(
            $source.errors.suggestion_padding,
            "errors.suggestion_padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.errors.epilogue_padding = $convert(
            $source.errors.epilogue_padding,
            "errors.epilogue_padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.errors.suggestion = $convert(
            $source.errors.suggestion,
            "errors.suggestion",
            true,
            $budget,
            decode_text,
        )?;
        $target.errors.epilogue = $convert(
            $source.errors.epilogue,
            "errors.epilogue",
            true,
            $budget,
            decode_text,
        )?;
        $target.errors.show_parameter_source = $convert(
            $source.errors.show_parameter_source,
            "errors.show_parameter_source",
            false,
            $budget,
            decode_bool,
        )?;
        $target.errors.parameter_source_template = $convert(
            $source.errors.parameter_source_template,
            "errors.parameter_source_template",
            false,
            $budget,
            decode_template,
        )?;
        $target.errors.aborted_text = $convert(
            $source.errors.aborted_text,
            "errors.aborted_text",
            false,
            $budget,
            decode_text,
        )?;
        $target.strings.panel_title_template = $convert(
            $source.strings.panel_title_template,
            "strings.panel_title_template",
            false,
            $budget,
            decode_template,
        )?;
        $target.strings.deprecated = $convert(
            $source.strings.deprecated,
            "strings.deprecated",
            false,
            $budget,
            decode_text,
        )?;
        $target.strings.deprecated_reason_template = $convert(
            $source.strings.deprecated_reason_template,
            "strings.deprecated_reason_template",
            false,
            $budget,
            decode_template,
        )?;
        $target.strings.default_template = $convert(
            $source.strings.default_template,
            "strings.default_template",
            false,
            $budget,
            decode_template,
        )?;
        $target.strings.environment_template = $convert(
            $source.strings.environment_template,
            "strings.environment_template",
            false,
            $budget,
            decode_template,
        )?;
        $target.strings.required_marker = $convert(
            $source.strings.required_marker,
            "strings.required_marker",
            false,
            $budget,
            decode_text,
        )?;
        $target.strings.required_text = $convert(
            $source.strings.required_text,
            "strings.required_text",
            false,
            $budget,
            decode_text,
        )?;
        $target.strings.range_template = $convert(
            $source.strings.range_template,
            "strings.range_template",
            false,
            $budget,
            decode_template,
        )?;
        $target.strings.appended_metavar_template = $convert(
            $source.strings.appended_metavar_template,
            "strings.appended_metavar_template",
            false,
            $budget,
            decode_template,
        )?;
        $target.strings.appended_range_template = $convert(
            $source.strings.appended_range_template,
            "strings.appended_range_template",
            false,
            $budget,
            decode_template,
        )?;
        $target.strings.aliases_template = $convert(
            $source.strings.aliases_template,
            "strings.aliases_template",
            false,
            $budget,
            decode_template,
        )?;
        $target.strings.arguments_panel_title = $convert(
            $source.strings.arguments_panel_title,
            "strings.arguments_panel_title",
            false,
            $budget,
            decode_text,
        )?;
        $target.strings.options_panel_title = $convert(
            $source.strings.options_panel_title,
            "strings.options_panel_title",
            false,
            $budget,
            decode_text,
        )?;
        $target.strings.commands_panel_title = $convert(
            $source.strings.commands_panel_title,
            "strings.commands_panel_title",
            false,
            $budget,
            decode_text,
        )?;
        $target.strings.errors_panel_title = $convert(
            $source.strings.errors_panel_title,
            "strings.errors_panel_title",
            false,
            $budget,
            decode_text,
        )?;
        $target.strings.list_delimiter = $convert(
            $source.strings.list_delimiter,
            "strings.list_delimiter",
            false,
            $budget,
            decode_text,
        )?;
        $target.strings.option_delimiter = $convert(
            $source.strings.option_delimiter,
            "strings.option_delimiter",
            false,
            $budget,
            decode_text,
        )?;
        $target.groups.options = $convert(
            $source.groups.options,
            "groups.options",
            false,
            $budget,
            decode_option_groups,
        )?;
        $target.groups.commands = $convert(
            $source.groups.commands,
            "groups.commands",
            false,
            $budget,
            decode_command_groups,
        )?;
        $target.options.styles.long_name = $convert(
            $source.options.styles.long_name,
            "options.styles.long_name",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.styles.negative_long_name = $convert(
            $source.options.styles.negative_long_name,
            "options.styles.negative_long_name",
            true,
            $budget,
            decode_style,
        )?;
        $target.options.styles.short_name = $convert(
            $source.options.styles.short_name,
            "options.styles.short_name",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.styles.negative_short_name = $convert(
            $source.options.styles.negative_short_name,
            "options.styles.negative_short_name",
            true,
            $budget,
            decode_style,
        )?;
        $target.options.styles.argument_name = $convert(
            $source.options.styles.argument_name,
            "options.styles.argument_name",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.styles.metavar = $convert(
            $source.options.styles.metavar,
            "options.styles.metavar",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.styles.appended_metavar = $convert(
            $source.options.styles.appended_metavar,
            "options.styles.appended_metavar",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.styles.appended_range = $convert(
            $source.options.styles.appended_range,
            "options.styles.appended_range",
            true,
            $budget,
            decode_style,
        )?;
        $target.options.styles.help = $convert(
            $source.options.styles.help,
            "options.styles.help",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.styles.default = $convert(
            $source.options.styles.default_value,
            "options.styles.default",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.styles.envvar = $convert(
            $source.options.styles.envvar,
            "options.styles.envvar",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.styles.required_marker = $convert(
            $source.options.styles.required_marker,
            "options.styles.required_marker",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.styles.required_text = $convert(
            $source.options.styles.required_text,
            "options.styles.required_text",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.panel.border_style = $convert(
            $source.options.panel.border_style,
            "options.panel.border_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.panel.box_kind = $convert(
            $source.options.panel.box_kind,
            "options.panel.box",
            false,
            $budget,
            decode_box_kind,
        )?;
        $target.options.panel.help_style = $convert(
            $source.options.panel.help_style,
            "options.panel.help_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.panel.title_style = $convert(
            $source.options.panel.title_style,
            "options.panel.title_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.panel.padding = $convert(
            $source.options.panel.padding,
            "options.panel.padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.options.panel.style = $convert(
            $source.options.panel.style,
            "options.panel.style",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.panel.align = $convert(
            $source.options.panel.align,
            "options.panel.align",
            false,
            $budget,
            decode_align,
        )?;
        $target.options.panel.expand = $convert(
            $source.options.panel.expand,
            "options.panel.expand",
            false,
            $budget,
            decode_bool,
        )?;
        $target.options.table.show_lines = $convert(
            $source.options.table.show_lines,
            "options.table.show_lines",
            false,
            $budget,
            decode_bool,
        )?;
        $target.options.table.leading = $convert(
            $source.options.table.leading,
            "options.table.leading",
            false,
            $budget,
            decode_u32,
        )?;
        $target.options.table.pad_edge = $convert(
            $source.options.table.pad_edge,
            "options.table.pad_edge",
            false,
            $budget,
            decode_bool,
        )?;
        $target.options.table.padding = $convert(
            $source.options.table.padding,
            "options.table.padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.options.table.collapse_padding = $convert(
            $source.options.table.collapse_padding,
            "options.table.collapse_padding",
            false,
            $budget,
            decode_bool,
        )?;
        $target.options.table.expand = $convert(
            $source.options.table.expand,
            "options.table.expand",
            false,
            $budget,
            decode_bool,
        )?;
        $target.options.table.box_kind = $convert(
            $source.options.table.box_kind,
            "options.table.box",
            true,
            $budget,
            decode_box_kind,
        )?;
        $target.options.table.row_styles = $convert(
            $source.options.table.row_styles,
            "options.table.row_styles",
            false,
            $budget,
            decode_style_list,
        )?;
        $target.options.table.border_style = $convert(
            $source.options.table.border_style,
            "options.table.border_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.options.table.columns = $convert(
            $source.options.table.columns,
            "options.table.columns",
            false,
            $budget,
            decode_option_columns,
        )?;
        $target.options.table.help_sections = $convert(
            $source.options.table.help_sections,
            "options.table.help_sections",
            false,
            $budget,
            decode_option_help_sections,
        )?;
        $target.options.prompt.show = $convert(
            $source.options.prompt.show,
            "options.prompt.show",
            false,
            $budget,
            decode_bool,
        )?;
        $target.options.prompt.normal = $convert(
            $source.options.prompt.normal,
            "options.prompt.normal",
            false,
            $budget,
            decode_text,
        )?;
        $target.options.prompt.confirm = $convert(
            $source.options.prompt.confirm,
            "options.prompt.confirm",
            false,
            $budget,
            decode_text,
        )?;
        $target.options.prompt.hidden = $convert(
            $source.options.prompt.hidden,
            "options.prompt.hidden",
            false,
            $budget,
            decode_text,
        )?;
        $target.options.prompt.confirm_hidden = $convert(
            $source.options.prompt.confirm_hidden,
            "options.prompt.confirm_hidden",
            false,
            $budget,
            decode_text,
        )?;
        $target.options.show_metavars_column = $convert(
            $source.options.show_metavars_column,
            "options.show_metavars_column",
            true,
            $budget,
            decode_bool,
        )?;
        $target.options.append_metavars_to_help = $convert(
            $source.options.append_metavars_to_help,
            "options.append_metavars_to_help",
            true,
            $budget,
            decode_bool,
        )?;
        $target.commands.styles.name = $convert(
            $source.commands.styles.name,
            "commands.styles.name",
            false,
            $budget,
            decode_style,
        )?;
        $target.commands.styles.alias = $convert(
            $source.commands.styles.alias,
            "commands.styles.alias",
            false,
            $budget,
            decode_style,
        )?;
        $target.commands.styles.help = $convert(
            $source.commands.styles.help,
            "commands.styles.help",
            false,
            $budget,
            decode_style,
        )?;
        $target.commands.panel.border_style = $convert(
            $source.commands.panel.border_style,
            "commands.panel.border_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.commands.panel.box_kind = $convert(
            $source.commands.panel.box_kind,
            "commands.panel.box",
            false,
            $budget,
            decode_box_kind,
        )?;
        $target.commands.panel.help_style = $convert(
            $source.commands.panel.help_style,
            "commands.panel.help_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.commands.panel.title_style = $convert(
            $source.commands.panel.title_style,
            "commands.panel.title_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.commands.panel.padding = $convert(
            $source.commands.panel.padding,
            "commands.panel.padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.commands.panel.style = $convert(
            $source.commands.panel.style,
            "commands.panel.style",
            false,
            $budget,
            decode_style,
        )?;
        $target.commands.panel.align = $convert(
            $source.commands.panel.align,
            "commands.panel.align",
            false,
            $budget,
            decode_align,
        )?;
        $target.commands.panel.expand = $convert(
            $source.commands.panel.expand,
            "commands.panel.expand",
            false,
            $budget,
            decode_bool,
        )?;
        $target.commands.table.show_lines = $convert(
            $source.commands.table.show_lines,
            "commands.table.show_lines",
            false,
            $budget,
            decode_bool,
        )?;
        $target.commands.table.leading = $convert(
            $source.commands.table.leading,
            "commands.table.leading",
            false,
            $budget,
            decode_u32,
        )?;
        $target.commands.table.pad_edge = $convert(
            $source.commands.table.pad_edge,
            "commands.table.pad_edge",
            false,
            $budget,
            decode_bool,
        )?;
        $target.commands.table.padding = $convert(
            $source.commands.table.padding,
            "commands.table.padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.commands.table.collapse_padding = $convert(
            $source.commands.table.collapse_padding,
            "commands.table.collapse_padding",
            false,
            $budget,
            decode_bool,
        )?;
        $target.commands.table.expand = $convert(
            $source.commands.table.expand,
            "commands.table.expand",
            false,
            $budget,
            decode_bool,
        )?;
        $target.commands.table.box_kind = $convert(
            $source.commands.table.box_kind,
            "commands.table.box",
            true,
            $budget,
            decode_box_kind,
        )?;
        $target.commands.table.row_styles = $convert(
            $source.commands.table.row_styles,
            "commands.table.row_styles",
            false,
            $budget,
            decode_style_list,
        )?;
        $target.commands.table.border_style = $convert(
            $source.commands.table.border_style,
            "commands.table.border_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.commands.table.column_width_ratio = $convert(
            $source.commands.table.column_width_ratio,
            "commands.table.column_width_ratio",
            true,
            $budget,
            decode_ratio,
        )?;
        $target.commands.table.columns = $convert(
            $source.commands.table.columns,
            "commands.table.columns",
            false,
            $budget,
            decode_command_columns,
        )?;
        $target.commands.table.help_sections = $convert(
            $source.commands.table.help_sections,
            "commands.table.help_sections",
            false,
            $budget,
            decode_command_help_sections,
        )?;
        $target.commands.show = $convert(
            $source.commands.show,
            "commands.show",
            true,
            $budget,
            decode_bool,
        )?;
        $target.commands.use_short_help = $convert(
            $source.commands.use_short_help,
            "commands.use_short_help",
            false,
            $budget,
            decode_bool,
        )?;
        $target.commands.show_aliases_in_help_text = $convert(
            $source.commands.show_aliases_in_help_text,
            "commands.show_aliases_in_help_text",
            false,
            $budget,
            decode_bool,
        )?;
        $target.arguments.show = $convert(
            $source.arguments.show,
            "arguments.show",
            true,
            $budget,
            decode_bool,
        )?;
        $target.arguments.panel.box_kind = $convert(
            $source.arguments.panel.box_kind,
            "arguments.panel.box",
            false,
            $budget,
            decode_box_kind,
        )?;
        $target.arguments.panel.border_style = $convert(
            $source.arguments.panel.border_style,
            "arguments.panel.border_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.arguments.panel.title_style = $convert(
            $source.arguments.panel.title_style,
            "arguments.panel.title_style",
            false,
            $budget,
            decode_style,
        )?;
        $target.arguments.panel.style = $convert(
            $source.arguments.panel.style,
            "arguments.panel.style",
            false,
            $budget,
            decode_style,
        )?;
        $target.arguments.panel.padding = $convert(
            $source.arguments.panel.padding,
            "arguments.panel.padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.arguments.panel.align = $convert(
            $source.arguments.panel.align,
            "arguments.panel.align",
            false,
            $budget,
            decode_align,
        )?;
        $target.arguments.panel.expand = $convert(
            $source.arguments.panel.expand,
            "arguments.panel.expand",
            false,
            $budget,
            decode_bool,
        )?;
        $target.arguments.table.show_lines = $convert(
            $source.arguments.table.show_lines,
            "arguments.table.show_lines",
            false,
            $budget,
            decode_bool,
        )?;
        $target.arguments.table.leading = $convert(
            $source.arguments.table.leading,
            "arguments.table.leading",
            false,
            $budget,
            decode_u32,
        )?;
        $target.arguments.table.pad_edge = $convert(
            $source.arguments.table.pad_edge,
            "arguments.table.pad_edge",
            false,
            $budget,
            decode_bool,
        )?;
        $target.arguments.table.padding = $convert(
            $source.arguments.table.padding,
            "arguments.table.padding",
            false,
            $budget,
            decode_padding,
        )?;
        $target.arguments.table.collapse_padding = $convert(
            $source.arguments.table.collapse_padding,
            "arguments.table.collapse_padding",
            false,
            $budget,
            decode_bool,
        )?;
        $target.arguments.table.expand = $convert(
            $source.arguments.table.expand,
            "arguments.table.expand",
            false,
            $budget,
            decode_bool,
        )?;
        $target.arguments.table.box_kind = $convert(
            $source.arguments.table.box_kind,
            "arguments.table.box",
            true,
            $budget,
            decode_box_kind,
        )?;
        $target.arguments.table.row_styles = $convert(
            $source.arguments.table.row_styles,
            "arguments.table.row_styles",
            false,
            $budget,
            decode_style_list,
        )?;
        $target.arguments.table.border_style = $convert(
            $source.arguments.table.border_style,
            "arguments.table.border_style",
            false,
            $budget,
            decode_style,
        )?;
    };
}

#[derive(Default)]
struct BorrowedConfigSnapshot {
    bytes: Vec<Box<[u8]>>,
    u32_lists: Vec<Box<[u32]>>,
    u64_lists: Vec<Box<[u64]>>,
    style_views: Vec<Box<[RichClickConfigUtf8ViewDescriptor]>>,
    option_groups: Vec<Box<[RichClickConfigOptionGroupDescriptor]>>,
    command_groups: Vec<Box<[RichClickConfigCommandGroupDescriptor]>>,
    total_group_items: u64,
}

impl BorrowedConfigSnapshot {
    fn view(
        &mut self,
        value: RichClickConfigUtf8ViewDescriptor,
        maximum: u64,
        path: &'static str,
        budget: &mut DescriptorCopyBudget,
    ) -> Result<RichClickConfigUtf8ViewDescriptor, ConfigError> {
        let value = copy_slice(value.data, value.len, maximum, path, budget)
            .map_err(map_descriptor_error)?
            .into_boxed_slice();
        if value.is_empty() {
            return Ok(RichClickConfigUtf8ViewDescriptor::default());
        }
        let result = RichClickConfigUtf8ViewDescriptor {
            data: value.as_ptr(),
            len: value.len() as u64,
        };
        self.bytes.push(value);
        Ok(result)
    }

    fn u32_slice(
        &mut self,
        data: *const u32,
        len: u64,
        path: &'static str,
        budget: &mut DescriptorCopyBudget,
    ) -> Result<(*const u32, u64), ConfigError> {
        let value = copy_slice(data, len, MAX_LIST_ITEMS, path, budget)
            .map_err(map_descriptor_error)?
            .into_boxed_slice();
        if value.is_empty() {
            return Ok((std::ptr::null(), 0));
        }
        let result = (value.as_ptr(), value.len() as u64);
        self.u32_lists.push(value);
        Ok(result)
    }

    fn u64_slice(
        &mut self,
        value: RichClickConfigU64SliceDescriptor,
        path: &'static str,
        budget: &mut DescriptorCopyBudget,
    ) -> Result<RichClickConfigU64SliceDescriptor, ConfigError> {
        let value = copy_slice(value.data, value.len, MAX_ITEMS_PER_GROUP, path, budget)
            .map_err(map_descriptor_error)?
            .into_boxed_slice();
        if value.is_empty() {
            return Ok(RichClickConfigU64SliceDescriptor::default());
        }
        let result = RichClickConfigU64SliceDescriptor {
            data: value.as_ptr(),
            len: value.len() as u64,
        };
        self.u64_lists.push(value);
        Ok(result)
    }

    fn styles(
        &mut self,
        value: RichClickConfigStyleSliceDescriptor,
        path: &'static str,
        budget: &mut DescriptorCopyBudget,
    ) -> Result<RichClickConfigStyleSliceDescriptor, ConfigError> {
        let mut values = copy_slice(value.data, value.len, MAX_ROW_STYLES, path, budget)
            .map_err(map_descriptor_error)?;
        for value in &mut values {
            *value = self.view(*value, MAX_STYLE_BYTES, path, budget)?;
        }
        let values = values.into_boxed_slice();
        if values.is_empty() {
            return Ok(RichClickConfigStyleSliceDescriptor::default());
        }
        let result = RichClickConfigStyleSliceDescriptor {
            data: values.as_ptr(),
            len: values.len() as u64,
        };
        self.style_views.push(values);
        Ok(result)
    }

    fn optional_view(
        &mut self,
        mut value: RichClickConfigOptionalUtf8ViewDescriptor,
        maximum: u64,
        path: &'static str,
        budget: &mut DescriptorCopyBudget,
    ) -> Result<RichClickConfigOptionalUtf8ViewDescriptor, ConfigError> {
        if value.present == 1 {
            value.value = self.view(value.value, maximum, path, budget)?;
        }
        Ok(value)
    }

    fn option_group_slice(
        &mut self,
        value: RichClickConfigOptionGroupSliceDescriptor,
        path: &'static str,
        budget: &mut DescriptorCopyBudget,
    ) -> Result<RichClickConfigOptionGroupSliceDescriptor, ConfigError> {
        let mut values = copy_slice(value.data, value.len, MAX_GROUPS, path, budget)
            .map_err(map_descriptor_error)?;
        for value in &mut values {
            self.total_group_items = self
                .total_group_items
                .checked_add(value.item_ids.len)
                .ok_or_else(|| {
                    error(
                        ConfigErrorCode::LimitExceeded,
                        path,
                        "group item total overflow",
                    )
                })?;
            if self.total_group_items > MAX_TOTAL_GROUP_ITEMS {
                return Err(error(
                    ConfigErrorCode::LimitExceeded,
                    path,
                    "total group item references exceed 65536",
                ));
            }
            value.name = self.view(value.name, MAX_TEXT_BYTES, path, budget)?;
            value.item_ids = self.u64_slice(value.item_ids, path, budget)?;
            value.help = self.optional_view(value.help, MAX_TEXT_BYTES, path, budget)?;
            value.title_style =
                self.optional_view(value.title_style, MAX_STYLE_BYTES, path, budget)?;
            value.help_style =
                self.optional_view(value.help_style, MAX_STYLE_BYTES, path, budget)?;
        }
        let values = values.into_boxed_slice();
        if values.is_empty() {
            return Ok(RichClickConfigOptionGroupSliceDescriptor::default());
        }
        let result = RichClickConfigOptionGroupSliceDescriptor {
            data: values.as_ptr(),
            len: values.len() as u64,
        };
        self.option_groups.push(values);
        Ok(result)
    }

    fn command_group_slice(
        &mut self,
        value: RichClickConfigCommandGroupSliceDescriptor,
        path: &'static str,
        budget: &mut DescriptorCopyBudget,
    ) -> Result<RichClickConfigCommandGroupSliceDescriptor, ConfigError> {
        let mut values = copy_slice(value.data, value.len, MAX_GROUPS, path, budget)
            .map_err(map_descriptor_error)?;
        for value in &mut values {
            self.total_group_items = self
                .total_group_items
                .checked_add(value.item_ids.len)
                .ok_or_else(|| {
                    error(
                        ConfigErrorCode::LimitExceeded,
                        path,
                        "group item total overflow",
                    )
                })?;
            if self.total_group_items > MAX_TOTAL_GROUP_ITEMS {
                return Err(error(
                    ConfigErrorCode::LimitExceeded,
                    path,
                    "total group item references exceed 65536",
                ));
            }
            value.name = self.view(value.name, MAX_TEXT_BYTES, path, budget)?;
            value.item_ids = self.u64_slice(value.item_ids, path, budget)?;
            value.help = self.optional_view(value.help, MAX_TEXT_BYTES, path, budget)?;
            value.title_style =
                self.optional_view(value.title_style, MAX_STYLE_BYTES, path, budget)?;
            value.help_style =
                self.optional_view(value.help_style, MAX_STYLE_BYTES, path, budget)?;
        }
        let values = values.into_boxed_slice();
        if values.is_empty() {
            return Ok(RichClickConfigCommandGroupSliceDescriptor::default());
        }
        let result = RichClickConfigCommandGroupSliceDescriptor {
            data: values.as_ptr(),
            len: values.len() as u64,
        };
        self.command_groups.push(values);
        Ok(result)
    }
}

macro_rules! snapshot_view_cell {
    ($snapshot:ident, $cell:expr, $maximum:expr, $path:literal, $budget:ident) => {
        if $cell.state == RICH_CLICK_CONFIG_STATE_VALUE {
            $cell.value = $snapshot.view($cell.value, $maximum, $path, $budget)?;
        }
    };
}

macro_rules! snapshot_dynamic_fields {
    ($source:ident, $snapshot:ident, $budget:ident) => {
        snapshot_view_cell!(
            $snapshot,
            $source.layout.inline_panel_help_delimiter,
            MAX_TEXT_BYTES,
            "layout.inline_panel_help_delimiter",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.usage.style,
            MAX_STYLE_BYTES,
            "usage.style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.usage.command_style,
            MAX_STYLE_BYTES,
            "usage.command_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.usage.padding_style,
            MAX_STYLE_BYTES,
            "usage.padding_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.text.header.content,
            MAX_TEXT_BYTES,
            "text.header.content",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.text.header.style,
            MAX_STYLE_BYTES,
            "text.header.style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.help_text.first_line_style,
            MAX_STYLE_BYTES,
            "help_text.first_line_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.help_text.style,
            MAX_STYLE_BYTES,
            "help_text.style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.help_text.alias_style,
            MAX_STYLE_BYTES,
            "help_text.alias_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.help_text.padding_style,
            MAX_STYLE_BYTES,
            "help_text.padding_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.help_text.deprecated_style,
            MAX_STYLE_BYTES,
            "help_text.deprecated_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.text.epilog.style,
            MAX_STYLE_BYTES,
            "text.epilog.style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.text.epilog.padding_style,
            MAX_STYLE_BYTES,
            "text.epilog.padding_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.text.footer.content,
            MAX_TEXT_BYTES,
            "text.footer.content",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.text.footer.style,
            MAX_STYLE_BYTES,
            "text.footer.style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.text.paragraph_linebreaks,
            MAX_TEXT_BYTES,
            "text.paragraph_linebreaks",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.errors.panel.border_style,
            MAX_STYLE_BYTES,
            "errors.panel.border_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.errors.suggestion_style,
            MAX_STYLE_BYTES,
            "errors.suggestion_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.errors.suggestion_command_style,
            MAX_STYLE_BYTES,
            "errors.suggestion_command_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.errors.message_style,
            MAX_STYLE_BYTES,
            "errors.message_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.errors.aborted_style,
            MAX_STYLE_BYTES,
            "errors.aborted_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.errors.suggestion,
            MAX_TEXT_BYTES,
            "errors.suggestion",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.errors.epilogue,
            MAX_TEXT_BYTES,
            "errors.epilogue",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.errors.parameter_source_template,
            MAX_TEXT_BYTES,
            "errors.parameter_source_template",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.errors.aborted_text,
            MAX_TEXT_BYTES,
            "errors.aborted_text",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.panel_title_template,
            MAX_TEXT_BYTES,
            "strings.panel_title_template",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.deprecated,
            MAX_TEXT_BYTES,
            "strings.deprecated",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.deprecated_reason_template,
            MAX_TEXT_BYTES,
            "strings.deprecated_reason_template",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.default_template,
            MAX_TEXT_BYTES,
            "strings.default_template",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.environment_template,
            MAX_TEXT_BYTES,
            "strings.environment_template",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.required_marker,
            MAX_TEXT_BYTES,
            "strings.required_marker",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.required_text,
            MAX_TEXT_BYTES,
            "strings.required_text",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.range_template,
            MAX_TEXT_BYTES,
            "strings.range_template",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.appended_metavar_template,
            MAX_TEXT_BYTES,
            "strings.appended_metavar_template",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.appended_range_template,
            MAX_TEXT_BYTES,
            "strings.appended_range_template",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.aliases_template,
            MAX_TEXT_BYTES,
            "strings.aliases_template",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.arguments_panel_title,
            MAX_TEXT_BYTES,
            "strings.arguments_panel_title",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.options_panel_title,
            MAX_TEXT_BYTES,
            "strings.options_panel_title",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.commands_panel_title,
            MAX_TEXT_BYTES,
            "strings.commands_panel_title",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.errors_panel_title,
            MAX_TEXT_BYTES,
            "strings.errors_panel_title",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.list_delimiter,
            MAX_TEXT_BYTES,
            "strings.list_delimiter",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.strings.option_delimiter,
            MAX_TEXT_BYTES,
            "strings.option_delimiter",
            $budget
        );
        if $source.groups.options.state == RICH_CLICK_CONFIG_STATE_VALUE {
            $source.groups.options.value = $snapshot.option_group_slice(
                $source.groups.options.value,
                "groups.options",
                $budget,
            )?;
        }
        if $source.groups.commands.state == RICH_CLICK_CONFIG_STATE_VALUE {
            $source.groups.commands.value = $snapshot.command_group_slice(
                $source.groups.commands.value,
                "groups.commands",
                $budget,
            )?;
        }
        snapshot_view_cell!(
            $snapshot,
            $source.options.styles.long_name,
            MAX_STYLE_BYTES,
            "options.styles.long_name",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.styles.negative_long_name,
            MAX_STYLE_BYTES,
            "options.styles.negative_long_name",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.styles.short_name,
            MAX_STYLE_BYTES,
            "options.styles.short_name",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.styles.negative_short_name,
            MAX_STYLE_BYTES,
            "options.styles.negative_short_name",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.styles.argument_name,
            MAX_STYLE_BYTES,
            "options.styles.argument_name",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.styles.metavar,
            MAX_STYLE_BYTES,
            "options.styles.metavar",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.styles.appended_metavar,
            MAX_STYLE_BYTES,
            "options.styles.appended_metavar",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.styles.appended_range,
            MAX_STYLE_BYTES,
            "options.styles.appended_range",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.styles.help,
            MAX_STYLE_BYTES,
            "options.styles.help",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.styles.default_value,
            MAX_STYLE_BYTES,
            "options.styles.default",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.styles.envvar,
            MAX_STYLE_BYTES,
            "options.styles.envvar",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.styles.required_marker,
            MAX_STYLE_BYTES,
            "options.styles.required_marker",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.styles.required_text,
            MAX_STYLE_BYTES,
            "options.styles.required_text",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.panel.border_style,
            MAX_STYLE_BYTES,
            "options.panel.border_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.panel.help_style,
            MAX_STYLE_BYTES,
            "options.panel.help_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.panel.title_style,
            MAX_STYLE_BYTES,
            "options.panel.title_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.panel.style,
            MAX_STYLE_BYTES,
            "options.panel.style",
            $budget
        );
        if $source.options.table.row_styles.state == RICH_CLICK_CONFIG_STATE_VALUE {
            $source.options.table.row_styles.value = $snapshot.styles(
                $source.options.table.row_styles.value,
                "options.table.row_styles",
                $budget,
            )?;
        }
        snapshot_view_cell!(
            $snapshot,
            $source.options.table.border_style,
            MAX_STYLE_BYTES,
            "options.table.border_style",
            $budget
        );
        if $source.options.table.columns.state == RICH_CLICK_CONFIG_STATE_VALUE {
            let (data, len) = $snapshot.u32_slice(
                $source.options.table.columns.value.data,
                $source.options.table.columns.value.len,
                "options.table.columns",
                $budget,
            )?;
            $source.options.table.columns.value =
                RichClickConfigOptionColumnSliceDescriptor { data, len };
        }
        if $source.options.table.help_sections.state == RICH_CLICK_CONFIG_STATE_VALUE {
            let (data, len) = $snapshot.u32_slice(
                $source.options.table.help_sections.value.data,
                $source.options.table.help_sections.value.len,
                "options.table.help_sections",
                $budget,
            )?;
            $source.options.table.help_sections.value =
                RichClickConfigOptionHelpSectionSliceDescriptor { data, len };
        }
        snapshot_view_cell!(
            $snapshot,
            $source.options.prompt.normal,
            MAX_TEXT_BYTES,
            "options.prompt.normal",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.prompt.confirm,
            MAX_TEXT_BYTES,
            "options.prompt.confirm",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.prompt.hidden,
            MAX_TEXT_BYTES,
            "options.prompt.hidden",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.options.prompt.confirm_hidden,
            MAX_TEXT_BYTES,
            "options.prompt.confirm_hidden",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.commands.styles.name,
            MAX_STYLE_BYTES,
            "commands.styles.name",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.commands.styles.alias,
            MAX_STYLE_BYTES,
            "commands.styles.alias",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.commands.styles.help,
            MAX_STYLE_BYTES,
            "commands.styles.help",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.commands.panel.border_style,
            MAX_STYLE_BYTES,
            "commands.panel.border_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.commands.panel.help_style,
            MAX_STYLE_BYTES,
            "commands.panel.help_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.commands.panel.title_style,
            MAX_STYLE_BYTES,
            "commands.panel.title_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.commands.panel.style,
            MAX_STYLE_BYTES,
            "commands.panel.style",
            $budget
        );
        if $source.commands.table.row_styles.state == RICH_CLICK_CONFIG_STATE_VALUE {
            $source.commands.table.row_styles.value = $snapshot.styles(
                $source.commands.table.row_styles.value,
                "commands.table.row_styles",
                $budget,
            )?;
        }
        snapshot_view_cell!(
            $snapshot,
            $source.commands.table.border_style,
            MAX_STYLE_BYTES,
            "commands.table.border_style",
            $budget
        );
        if $source.commands.table.columns.state == RICH_CLICK_CONFIG_STATE_VALUE {
            let (data, len) = $snapshot.u32_slice(
                $source.commands.table.columns.value.data,
                $source.commands.table.columns.value.len,
                "commands.table.columns",
                $budget,
            )?;
            $source.commands.table.columns.value =
                RichClickConfigCommandColumnSliceDescriptor { data, len };
        }
        if $source.commands.table.help_sections.state == RICH_CLICK_CONFIG_STATE_VALUE {
            let (data, len) = $snapshot.u32_slice(
                $source.commands.table.help_sections.value.data,
                $source.commands.table.help_sections.value.len,
                "commands.table.help_sections",
                $budget,
            )?;
            $source.commands.table.help_sections.value =
                RichClickConfigCommandHelpSectionSliceDescriptor { data, len };
        }
        snapshot_view_cell!(
            $snapshot,
            $source.arguments.panel.border_style,
            MAX_STYLE_BYTES,
            "arguments.panel.border_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.arguments.panel.title_style,
            MAX_STYLE_BYTES,
            "arguments.panel.title_style",
            $budget
        );
        snapshot_view_cell!(
            $snapshot,
            $source.arguments.panel.style,
            MAX_STYLE_BYTES,
            "arguments.panel.style",
            $budget
        );
        if $source.arguments.table.row_styles.state == RICH_CLICK_CONFIG_STATE_VALUE {
            $source.arguments.table.row_styles.value = $snapshot.styles(
                $source.arguments.table.row_styles.value,
                "arguments.table.row_styles",
                $budget,
            )?;
        }
        snapshot_view_cell!(
            $snapshot,
            $source.arguments.table.border_style,
            MAX_STYLE_BYTES,
            "arguments.table.border_style",
            $budget
        );
    };
}

fn snapshot_input(
    mut descriptor: RichClickConfigInputDescriptor,
) -> Result<(RichClickConfigInputDescriptor, BorrowedConfigSnapshot), ConfigError> {
    let mut snapshot = BorrowedConfigSnapshot::default();
    let budget = &mut DescriptorCopyBudget::default();
    let source = &mut descriptor.ledger;
    snapshot_dynamic_fields!(source, snapshot, budget);
    Ok((descriptor, snapshot))
}

fn snapshot_patch(
    mut descriptor: RichClickConfigPatchDescriptor,
) -> Result<(RichClickConfigPatchDescriptor, BorrowedConfigSnapshot), ConfigError> {
    let mut snapshot = BorrowedConfigSnapshot::default();
    let budget = &mut DescriptorCopyBudget::default();
    let source = &mut descriptor.patch;
    snapshot_dynamic_fields!(source, snapshot, budget);
    Ok((descriptor, snapshot))
}

pub(crate) fn copy_config_input(
    descriptor: RichClickConfigInputDescriptor,
) -> Result<RichClickConfigInput, ConfigError> {
    validate_outer_copy(
        descriptor.abi_size,
        size_of::<RichClickConfigInputDescriptor>(),
    )?;
    let (descriptor, _snapshot) = snapshot_input(descriptor)?;
    validate_outer_semantic(
        descriptor.abi_size,
        descriptor.schema_major,
        descriptor.schema_minor,
        descriptor.reserved,
        size_of::<RichClickConfigInputDescriptor>(),
    )?;
    decode_config_input(descriptor)
}

fn decode_config_input(
    descriptor: RichClickConfigInputDescriptor,
) -> Result<RichClickConfigInput, ConfigError> {
    let mut output = RichClickConfigInput::default();
    let source = descriptor.ledger;
    let target = &mut output.ledger;
    let budget = &mut DescriptorCopyBudget::default();
    convert_fields!(target, source, input_cell, budget);
    output.theme.color = decode_color_theme(descriptor.theme_preset.color, "theme.color", budget)?;
    output.theme.format =
        decode_format_theme(descriptor.theme_preset.format, "theme.format", budget)?;
    Ok(output)
}

pub(crate) fn copy_config_patch(
    descriptor: RichClickConfigPatchDescriptor,
) -> Result<RichClickConfigPatch, ConfigError> {
    validate_outer_copy(
        descriptor.abi_size,
        size_of::<RichClickConfigPatchDescriptor>(),
    )?;
    let (descriptor, _snapshot) = snapshot_patch(descriptor)?;
    validate_outer_semantic(
        descriptor.abi_size,
        descriptor.schema_major,
        descriptor.schema_minor,
        descriptor.reserved,
        size_of::<RichClickConfigPatchDescriptor>(),
    )?;
    decode_config_patch(descriptor)
}

fn decode_config_patch(
    descriptor: RichClickConfigPatchDescriptor,
) -> Result<RichClickConfigPatch, ConfigError> {
    let mut output = RichClickConfigPatch::default();
    let source = descriptor.patch;
    let target = &mut output;
    let budget = &mut DescriptorCopyBudget::default();
    convert_fields!(target, source, patch_cell, budget);
    output.theme = patch_cell(
        descriptor.theme_preset,
        "theme",
        false,
        budget,
        decode_theme,
    )?;
    Ok(output)
}

#[derive(Default)]
struct ResolvedBacking {
    bytes: Vec<Box<[u8]>>,
    u32_lists: Vec<Box<[u32]>>,
    u64_lists: Vec<Box<[u64]>>,
    style_view_lists: Vec<Box<[RichClickConfigUtf8ViewDescriptor]>>,
    option_groups: Box<[RichClickConfigOptionGroupDescriptor]>,
    command_groups: Box<[RichClickConfigCommandGroupDescriptor]>,
}

impl ResolvedBacking {
    fn text(&mut self, value: &str) -> RichClickConfigUtf8ViewDescriptor {
        if value.is_empty() {
            return RichClickConfigUtf8ViewDescriptor::default();
        }
        let value = value.as_bytes().to_vec().into_boxed_slice();
        let view = RichClickConfigUtf8ViewDescriptor {
            data: value.as_ptr(),
            len: value.len() as u64,
        };
        self.bytes.push(value);
        view
    }

    fn optional_text(
        &mut self,
        value: Option<&str>,
    ) -> RichClickConfigOptionalTextResolvedDescriptor {
        RichClickConfigOptionalTextResolvedDescriptor {
            present: u8::from(value.is_some()),
            value: value.map_or_else(RichClickConfigUtf8ViewDescriptor::default, |value| {
                self.text(value)
            }),
            ..RichClickConfigOptionalTextResolvedDescriptor::default()
        }
    }

    fn optional_style(
        &mut self,
        value: Option<&StyleSpec>,
    ) -> RichClickConfigOptionalStyleResolvedDescriptor {
        RichClickConfigOptionalStyleResolvedDescriptor {
            present: u8::from(value.is_some()),
            value: value.map_or_else(RichClickConfigUtf8ViewDescriptor::default, |value| {
                self.text(value.as_str())
            }),
            ..RichClickConfigOptionalStyleResolvedDescriptor::default()
        }
    }

    fn u32_list(&mut self, value: Vec<u32>) -> (*const u32, u64) {
        if value.is_empty() {
            return (std::ptr::null(), 0);
        }
        let value = value.into_boxed_slice();
        let result = (value.as_ptr(), value.len() as u64);
        self.u32_lists.push(value);
        result
    }

    fn u64_list(&mut self, value: &[u64]) -> RichClickConfigU64SliceDescriptor {
        if value.is_empty() {
            return RichClickConfigU64SliceDescriptor::default();
        }
        let value = value.to_vec().into_boxed_slice();
        let result = RichClickConfigU64SliceDescriptor {
            data: value.as_ptr(),
            len: value.len() as u64,
        };
        self.u64_lists.push(value);
        result
    }

    fn style_list(&mut self, values: &[StyleSpec]) -> RichClickConfigStyleSliceDescriptor {
        if values.is_empty() {
            return RichClickConfigStyleSliceDescriptor::default();
        }
        let values = values
            .iter()
            .map(|value| self.text(value.as_str()))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let result = RichClickConfigStyleSliceDescriptor {
            data: values.as_ptr(),
            len: values.len() as u64,
        };
        self.style_view_lists.push(values);
        result
    }

    fn option_columns(
        &mut self,
        values: &[OptionColumn],
    ) -> RichClickConfigOptionColumnSliceDescriptor {
        let (data, len) = self.u32_list(values.iter().map(|value| *value as u32).collect());
        RichClickConfigOptionColumnSliceDescriptor { data, len }
    }

    fn option_help_sections(
        &mut self,
        values: &[OptionHelpSection],
    ) -> RichClickConfigOptionHelpSectionSliceDescriptor {
        let (data, len) = self.u32_list(values.iter().map(|value| *value as u32).collect());
        RichClickConfigOptionHelpSectionSliceDescriptor { data, len }
    }

    fn command_columns(
        &mut self,
        values: &[CommandColumn],
    ) -> RichClickConfigCommandColumnSliceDescriptor {
        let (data, len) = self.u32_list(values.iter().map(|value| *value as u32).collect());
        RichClickConfigCommandColumnSliceDescriptor { data, len }
    }

    fn command_help_sections(
        &mut self,
        values: &[CommandHelpSection],
    ) -> RichClickConfigCommandHelpSectionSliceDescriptor {
        let (data, len) = self.u32_list(values.iter().map(|value| *value as u32).collect());
        RichClickConfigCommandHelpSectionSliceDescriptor { data, len }
    }
}

fn resolved_optional_bool(value: Option<bool>) -> RichClickConfigOptionalBoolResolvedDescriptor {
    RichClickConfigOptionalBoolResolvedDescriptor {
        present: u8::from(value.is_some()),
        value: u8::from(value.unwrap_or(false)),
        ..RichClickConfigOptionalBoolResolvedDescriptor::default()
    }
}

fn resolved_optional_u32(value: Option<u32>) -> RichClickConfigOptionalU32ResolvedDescriptor {
    RichClickConfigOptionalU32ResolvedDescriptor {
        present: u8::from(value.is_some()),
        value: value.unwrap_or(0),
        ..RichClickConfigOptionalU32ResolvedDescriptor::default()
    }
}

fn resolved_optional_box(
    value: Option<BoxKind>,
) -> RichClickConfigOptionalBoxKindResolvedDescriptor {
    RichClickConfigOptionalBoxKindResolvedDescriptor {
        present: u8::from(value.is_some()),
        value: value.map_or(0, |value| value as u32),
        ..RichClickConfigOptionalBoxKindResolvedDescriptor::default()
    }
}

fn resolved_ratio(
    value: Option<CommandWidthRatio>,
) -> RichClickConfigOptionalColumnWidthRatioResolvedDescriptor {
    let (first, second) = value
        .map(CommandWidthRatio::components)
        .unwrap_or((None, None));
    RichClickConfigOptionalColumnWidthRatioResolvedDescriptor {
        present: u8::from(value.is_some()),
        value: RichClickConfigColumnWidthRatioDescriptor {
            first: RichClickConfigOptionalU32Descriptor {
                present: u8::from(first.is_some()),
                value: first.unwrap_or(0),
                ..RichClickConfigOptionalU32Descriptor::default()
            },
            second: RichClickConfigOptionalU32Descriptor {
                present: u8::from(second.is_some()),
                value: second.unwrap_or(0),
                ..RichClickConfigOptionalU32Descriptor::default()
            },
        },
        ..RichClickConfigOptionalColumnWidthRatioResolvedDescriptor::default()
    }
}

fn resolved_padding(value: Padding) -> RichClickConfigPaddingDescriptor {
    RichClickConfigPaddingDescriptor {
        axes: value.values(),
    }
}

/// Owns all allocations referenced by its read-only descriptor. Moving this
/// value does not invalidate views because each pointee is separately boxed.
pub(crate) struct OwnedResolvedConfigProjection {
    descriptor: RichClickResolvedConfigDescriptor,
    _backing: ResolvedBacking,
}

impl OwnedResolvedConfigProjection {
    pub(crate) fn descriptor(&self) -> &RichClickResolvedConfigDescriptor {
        &self.descriptor
    }
}

fn resolved_optional_borrowed_text(
    backing: &mut ResolvedBacking,
    value: Option<&str>,
) -> RichClickConfigOptionalUtf8ViewDescriptor {
    RichClickConfigOptionalUtf8ViewDescriptor {
        present: u8::from(value.is_some()),
        value: value.map_or_else(RichClickConfigUtf8ViewDescriptor::default, |value| {
            backing.text(value)
        }),
        ..RichClickConfigOptionalUtf8ViewDescriptor::default()
    }
}

fn project_option_groups(
    backing: &mut ResolvedBacking,
    groups: &[OptionGroup],
) -> RichClickConfigOptionGroupSliceDescriptor {
    let groups = groups
        .iter()
        .map(|group| RichClickConfigOptionGroupDescriptor {
            abi_size: size_of::<RichClickConfigOptionGroupDescriptor>() as u32,
            reserved_u32: 0,
            command_graph_fingerprint: *group.command_graph_fingerprint(),
            target_command_id: group.target_command_id(),
            name: backing.text(group.name()),
            item_ids: backing.u64_list(group.item_ids()),
            help: resolved_optional_borrowed_text(backing, group.help()),
            inline_help_in_title: RichClickConfigOptionalBoolDescriptor {
                present: u8::from(group.inline_help_in_title().is_some()),
                value: u8::from(group.inline_help_in_title().unwrap_or(false)),
                ..RichClickConfigOptionalBoolDescriptor::default()
            },
            title_style: resolved_optional_borrowed_text(
                backing,
                group.title_style().map(StyleSpec::as_str),
            ),
            help_style: resolved_optional_borrowed_text(
                backing,
                group.help_style().map(StyleSpec::as_str),
            ),
            reserved: [0; 4],
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let result = RichClickConfigOptionGroupSliceDescriptor {
        data: if groups.is_empty() {
            std::ptr::null()
        } else {
            groups.as_ptr()
        },
        len: groups.len() as u64,
    };
    backing.option_groups = groups;
    result
}

fn project_command_groups(
    backing: &mut ResolvedBacking,
    groups: &[CommandGroup],
) -> RichClickConfigCommandGroupSliceDescriptor {
    let groups = groups
        .iter()
        .map(|group| RichClickConfigCommandGroupDescriptor {
            abi_size: size_of::<RichClickConfigCommandGroupDescriptor>() as u32,
            reserved_u32: 0,
            command_graph_fingerprint: *group.command_graph_fingerprint(),
            target_command_id: group.target_command_id(),
            name: backing.text(group.name()),
            item_ids: backing.u64_list(group.item_ids()),
            help: resolved_optional_borrowed_text(backing, group.help()),
            inline_help_in_title: RichClickConfigOptionalBoolDescriptor {
                present: u8::from(group.inline_help_in_title().is_some()),
                value: u8::from(group.inline_help_in_title().unwrap_or(false)),
                ..RichClickConfigOptionalBoolDescriptor::default()
            },
            title_style: resolved_optional_borrowed_text(
                backing,
                group.title_style().map(StyleSpec::as_str),
            ),
            help_style: resolved_optional_borrowed_text(
                backing,
                group.help_style().map(StyleSpec::as_str),
            ),
            reserved: [0; 4],
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let result = RichClickConfigCommandGroupSliceDescriptor {
        data: if groups.is_empty() {
            std::ptr::null()
        } else {
            groups.as_ptr()
        },
        len: groups.len() as u64,
    };
    backing.command_groups = groups;
    result
}

fn project_strings(
    backing: &mut ResolvedBacking,
    config: &RichClickResolvedConfig,
) -> RichClickStringsResolvedConfigDescriptor {
    let value = config.strings();
    RichClickStringsResolvedConfigDescriptor {
        panel_title_template: backing.text(value.panel_title_template().as_str()),
        deprecated: backing.text(value.deprecated()),
        deprecated_reason_template: backing.text(value.deprecated_reason_template().as_str()),
        default_template: backing.text(value.default_template().as_str()),
        environment_template: backing.text(value.environment_template().as_str()),
        required_marker: backing.text(value.required_marker()),
        required_text: backing.text(value.required_text()),
        range_template: backing.text(value.range_template().as_str()),
        appended_metavar_template: backing.text(value.appended_metavar_template().as_str()),
        appended_range_template: backing.text(value.appended_range_template().as_str()),
        aliases_template: backing.text(value.aliases_template().as_str()),
        arguments_panel_title: backing.text(value.arguments_panel_title()),
        options_panel_title: backing.text(value.options_panel_title()),
        commands_panel_title: backing.text(value.commands_panel_title()),
        errors_panel_title: backing.text(value.errors_panel_title()),
        list_delimiter: backing.text(value.list_delimiter()),
        option_delimiter: backing.text(value.option_delimiter()),
    }
}

fn project_options(
    backing: &mut ResolvedBacking,
    config: &RichClickResolvedConfig,
) -> RichClickOptionsResolvedConfigDescriptor {
    let value = config.options();
    RichClickOptionsResolvedConfigDescriptor {
        styles: RichClickOptionsStylesResolvedConfigDescriptor {
            long_name: backing.text(value.styles().long_name().as_str()),
            negative_long_name: backing
                .optional_style(value.styles().negative_long_name().as_ref()),
            short_name: backing.text(value.styles().short_name().as_str()),
            negative_short_name: backing
                .optional_style(value.styles().negative_short_name().as_ref()),
            argument_name: backing.text(value.styles().argument_name().as_str()),
            metavar: backing.text(value.styles().metavar().as_str()),
            appended_metavar: backing.text(value.styles().appended_metavar().as_str()),
            appended_range: backing.optional_style(value.styles().appended_range().as_ref()),
            help: backing.text(value.styles().help().as_str()),
            default_value: backing.text(value.styles().default().as_str()),
            envvar: backing.text(value.styles().envvar().as_str()),
            required_marker: backing.text(value.styles().required_marker().as_str()),
            required_text: backing.text(value.styles().required_text().as_str()),
        },
        panel: RichClickOptionsPanelResolvedConfigDescriptor {
            border_style: backing.text(value.panel().border_style().as_str()),
            box_kind: value.panel().box_kind() as u32,
            help_style: backing.text(value.panel().help_style().as_str()),
            title_style: backing.text(value.panel().title_style().as_str()),
            padding: resolved_padding(value.panel().padding()),
            style: backing.text(value.panel().style().as_str()),
            align: value.panel().align() as u32,
            expand: u8::from(value.panel().expand()),
        },
        table: RichClickOptionsTableResolvedConfigDescriptor {
            show_lines: u8::from(value.table().show_lines()),
            leading: value.table().leading(),
            pad_edge: u8::from(value.table().pad_edge()),
            padding: resolved_padding(value.table().padding()),
            collapse_padding: u8::from(value.table().collapse_padding()),
            expand: u8::from(value.table().expand()),
            box_kind: resolved_optional_box(value.table().box_kind()),
            row_styles: backing.style_list(value.table().row_styles()),
            border_style: backing.text(value.table().border_style().as_str()),
            columns: backing.option_columns(value.table().columns()),
            help_sections: backing.option_help_sections(value.table().help_sections()),
        },
        prompt: RichClickOptionsPromptResolvedConfigDescriptor {
            show: u8::from(value.prompt().show()),
            normal: backing.text(value.prompt().normal()),
            confirm: backing.text(value.prompt().confirm()),
            hidden: backing.text(value.prompt().hidden()),
            confirm_hidden: backing.text(value.prompt().confirm_hidden()),
        },
        show_metavars_column: resolved_optional_bool(value.show_metavars_column()),
        append_metavars_to_help: resolved_optional_bool(value.append_metavars_to_help()),
    }
}

fn project_commands(
    backing: &mut ResolvedBacking,
    config: &RichClickResolvedConfig,
) -> RichClickCommandsResolvedConfigDescriptor {
    let value = config.commands();
    RichClickCommandsResolvedConfigDescriptor {
        styles: RichClickCommandsStylesResolvedConfigDescriptor {
            name: backing.text(value.styles().name().as_str()),
            alias: backing.text(value.styles().alias().as_str()),
            help: backing.text(value.styles().help().as_str()),
        },
        panel: RichClickCommandsPanelResolvedConfigDescriptor {
            border_style: backing.text(value.panel().border_style().as_str()),
            box_kind: value.panel().box_kind() as u32,
            help_style: backing.text(value.panel().help_style().as_str()),
            title_style: backing.text(value.panel().title_style().as_str()),
            padding: resolved_padding(value.panel().padding()),
            style: backing.text(value.panel().style().as_str()),
            align: value.panel().align() as u32,
            expand: u8::from(value.panel().expand()),
        },
        table: RichClickCommandsTableResolvedConfigDescriptor {
            show_lines: u8::from(value.table().show_lines()),
            leading: value.table().leading(),
            pad_edge: u8::from(value.table().pad_edge()),
            padding: resolved_padding(value.table().padding()),
            collapse_padding: u8::from(value.table().collapse_padding()),
            expand: u8::from(value.table().expand()),
            box_kind: resolved_optional_box(value.table().box_kind()),
            row_styles: backing.style_list(value.table().row_styles()),
            border_style: backing.text(value.table().border_style().as_str()),
            column_width_ratio: resolved_ratio(value.table().column_width_ratio()),
            columns: backing.command_columns(value.table().columns()),
            help_sections: backing.command_help_sections(value.table().help_sections()),
        },
        show: resolved_optional_bool(value.show()),
        use_short_help: u8::from(value.use_short_help()),
        show_aliases_in_help_text: u8::from(value.show_aliases_in_help_text()),
    }
}

fn project_arguments(
    backing: &mut ResolvedBacking,
    config: &RichClickResolvedConfig,
) -> RichClickArgumentsResolvedConfigDescriptor {
    let value = config.arguments();
    RichClickArgumentsResolvedConfigDescriptor {
        show: resolved_optional_bool(value.show()),
        panel: RichClickArgumentsPanelResolvedConfigDescriptor {
            box_kind: value.panel().box_kind() as u32,
            border_style: backing.text(value.panel().border_style().as_str()),
            title_style: backing.text(value.panel().title_style().as_str()),
            style: backing.text(value.panel().style().as_str()),
            padding: resolved_padding(value.panel().padding()),
            align: value.panel().align() as u32,
            expand: u8::from(value.panel().expand()),
        },
        table: RichClickArgumentsTableResolvedConfigDescriptor {
            show_lines: u8::from(value.table().show_lines()),
            leading: value.table().leading(),
            pad_edge: u8::from(value.table().pad_edge()),
            padding: resolved_padding(value.table().padding()),
            collapse_padding: u8::from(value.table().collapse_padding()),
            expand: u8::from(value.table().expand()),
            box_kind: resolved_optional_box(value.table().box_kind()),
            row_styles: backing.style_list(value.table().row_styles()),
            border_style: backing.text(value.table().border_style().as_str()),
        },
    }
}

pub(crate) fn project_resolved_config(
    config: &RichClickResolvedConfig,
) -> OwnedResolvedConfigProjection {
    let mut backing = ResolvedBacking::default();
    let option_groups = project_option_groups(&mut backing, config.groups().options());
    let command_groups = project_command_groups(&mut backing, config.groups().commands());

    let resolved = RichClickResolvedConfigFieldsDescriptor {
        console: RichClickConsoleResolvedConfigDescriptor {
            color_system: config.console().color_system() as u32,
            max_width: resolved_optional_u32(config.console().max_width()),
            terminal_output: resolved_optional_bool(config.console().terminal_output()),
            width: resolved_optional_u32(config.console().width()),
        },
        layout: RichClickLayoutResolvedConfigDescriptor {
            commands_before_options: u8::from(config.layout().commands_before_options()),
            default_panels_first: u8::from(config.layout().default_panels_first()),
            group_arguments_options: u8::from(config.layout().group_arguments_options()),
            inline_panel_help: u8::from(config.layout().inline_panel_help()),
            inline_panel_help_delimiter: backing
                .text(config.layout().inline_panel_help_delimiter()),
            panel_title_padding: config.layout().panel_title_padding(),
        },
        usage: RichClickUsageResolvedConfigDescriptor {
            style: backing.text(config.usage().style().as_str()),
            command_style: backing.text(config.usage().command_style().as_str()),
            padding: resolved_padding(config.usage().padding()),
            padding_style: backing.text(config.usage().padding_style().as_str()),
        },
        text: RichClickTextResolvedConfigDescriptor {
            header: RichClickTextHeaderResolvedConfigDescriptor {
                content: backing.optional_text(config.text().header().content()),
                style: backing.text(config.text().header().style().as_str()),
                padding: resolved_padding(config.text().header().padding()),
            },
            epilog: RichClickTextEpilogResolvedConfigDescriptor {
                style: backing.text(config.text().epilog().style().as_str()),
                padding: resolved_padding(config.text().epilog().padding()),
                padding_style: backing.text(config.text().epilog().padding_style().as_str()),
            },
            footer: RichClickTextFooterResolvedConfigDescriptor {
                content: backing.optional_text(config.text().footer().content()),
                style: backing.text(config.text().footer().style().as_str()),
                padding: resolved_padding(config.text().footer().padding()),
            },
            markup: config.text().markup() as u32,
            emojis: resolved_optional_bool(config.text().emojis()),
            paragraph_linebreaks: backing.optional_text(config.text().paragraph_linebreaks()),
        },
        help_text: RichClickHelpTextResolvedConfigDescriptor {
            first_line_style: backing.text(config.help_text().first_line_style().as_str()),
            style: backing.text(config.help_text().style().as_str()),
            alias_style: backing.optional_style(config.help_text().alias_style()),
            padding: resolved_padding(config.help_text().padding()),
            padding_style: backing.text(config.help_text().padding_style().as_str()),
            deprecated_padding: resolved_padding(config.help_text().deprecated_padding()),
            first_line_padding: resolved_padding(config.help_text().first_line_padding()),
            deprecated_style: backing.text(config.help_text().deprecated_style().as_str()),
        },
        errors: RichClickErrorsResolvedConfigDescriptor {
            panel: RichClickErrorsPanelResolvedConfigDescriptor {
                border_style: backing.text(config.errors().panel().border_style().as_str()),
                box_kind: resolved_optional_box(config.errors().panel().box_kind()),
                align: config.errors().panel().align() as u32,
                padding: resolved_padding(config.errors().panel().padding()),
            },
            suggestion_style: backing.optional_style(config.errors().suggestion_style()),
            suggestion_command_style: backing
                .optional_style(config.errors().suggestion_command_style()),
            message_style: backing.text(config.errors().message_style().as_str()),
            aborted_style: backing.text(config.errors().aborted_style().as_str()),
            suggestion_padding: resolved_padding(config.errors().suggestion_padding()),
            epilogue_padding: resolved_padding(config.errors().epilogue_padding()),
            suggestion: backing.optional_text(config.errors().suggestion()),
            epilogue: backing.optional_text(config.errors().epilogue()),
            show_parameter_source: u8::from(config.errors().show_parameter_source()),
            parameter_source_template: backing
                .text(config.errors().parameter_source_template().as_str()),
            aborted_text: backing.text(config.errors().aborted_text()),
        },
        strings: project_strings(&mut backing, config),
        groups: RichClickGroupsResolvedConfigDescriptor {
            options: option_groups,
            commands: command_groups,
        },
        options: project_options(&mut backing, config),
        commands: project_commands(&mut backing, config),
        arguments: project_arguments(&mut backing, config),
    };
    let theme = config.theme();
    OwnedResolvedConfigProjection {
        descriptor: RichClickResolvedConfigDescriptor {
            abi_size: size_of::<RichClickResolvedConfigDescriptor>() as u32,
            schema_major: GENERATED_CONFIG_SCHEMA_MAJOR,
            schema_minor: GENERATED_CONFIG_SCHEMA_MINOR,
            reserved: [0; 4],
            theme_preset: RichClickConfigThemePresetDescriptor {
                color: theme.color as u32,
                format: theme.format as u32,
            },
            resolved,
        },
        _backing: backing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(value: &[u8]) -> RichClickConfigUtf8ViewDescriptor {
        if value.is_empty() {
            RichClickConfigUtf8ViewDescriptor::default()
        } else {
            RichClickConfigUtf8ViewDescriptor {
                data: value.as_ptr(),
                len: value.len() as u64,
            }
        }
    }

    #[test]
    fn default_input_and_patch_preserve_all_presence_states() {
        assert_eq!(
            copy_config_input(RichClickConfigInputDescriptor::default()).unwrap(),
            RichClickConfigInput::default()
        );
        assert_eq!(
            copy_config_patch(RichClickConfigPatchDescriptor::default()).unwrap(),
            RichClickConfigPatch::default()
        );
    }

    #[test]
    fn representative_values_cover_every_descriptor_value_family() {
        let text = b" :: ";
        let style = b"bold green";
        let template = b"value={}";
        let row_style = b"dim";
        let row_views = [view(row_style)];
        let option_columns = [OptionColumn::OptLong as u32, OptionColumn::Help as u32];
        let item_ids = [7_u64, 9];
        let group_name = b"Network";
        let option_group = RichClickConfigOptionGroupDescriptor {
            command_graph_fingerprint: [3; 32],
            target_command_id: 42,
            name: view(group_name),
            item_ids: RichClickConfigU64SliceDescriptor {
                data: item_ids.as_ptr(),
                len: item_ids.len() as u64,
            },
            ..RichClickConfigOptionGroupDescriptor::default()
        };
        let groups = [option_group];

        let mut descriptor = RichClickConfigInputDescriptor::default();
        descriptor.ledger.layout.commands_before_options.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.layout.commands_before_options.value = 1;
        descriptor.ledger.layout.panel_title_padding.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.layout.panel_title_padding.value = 17;
        descriptor.ledger.console.color_system.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.console.color_system.value = ColorSystemMode::EightBit as u32;
        descriptor.ledger.layout.inline_panel_help_delimiter.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.layout.inline_panel_help_delimiter.value = view(text);
        descriptor.ledger.usage.style.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.usage.style.value = view(style);
        descriptor.ledger.strings.default_template.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.strings.default_template.value = view(template);
        descriptor.ledger.usage.padding.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.usage.padding.value.axes = [1, 2, 3, 4];
        descriptor.ledger.options.table.columns.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.options.table.columns.value =
            RichClickConfigOptionColumnSliceDescriptor {
                data: option_columns.as_ptr(),
                len: option_columns.len() as u64,
            };
        descriptor.ledger.options.table.row_styles.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.options.table.row_styles.value = RichClickConfigStyleSliceDescriptor {
            data: row_views.as_ptr(),
            len: row_views.len() as u64,
        };
        descriptor.ledger.commands.table.column_width_ratio.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.commands.table.column_width_ratio.value =
            RichClickConfigColumnWidthRatioDescriptor {
                first: RichClickConfigOptionalU32Descriptor {
                    present: 1,
                    value: 2,
                    ..RichClickConfigOptionalU32Descriptor::default()
                },
                second: RichClickConfigOptionalU32Descriptor {
                    present: 1,
                    value: 3,
                    ..RichClickConfigOptionalU32Descriptor::default()
                },
            };
        descriptor.ledger.groups.options.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.groups.options.value = RichClickConfigOptionGroupSliceDescriptor {
            data: groups.as_ptr(),
            len: groups.len() as u64,
        };

        let output = copy_config_input(descriptor).unwrap();
        assert_eq!(
            output.ledger.layout.commands_before_options,
            Ledger::Value(true)
        );
        assert_eq!(output.ledger.layout.panel_title_padding, Ledger::Value(17));
        assert_eq!(
            output.ledger.console.color_system,
            Ledger::Value(ColorSystemMode::EightBit)
        );
        assert_eq!(
            output.ledger.layout.inline_panel_help_delimiter,
            Ledger::Value(" :: ".to_owned())
        );
        assert_eq!(
            output.ledger.usage.style,
            Ledger::Value(StyleSpec::parse("bold green").unwrap())
        );
        assert_eq!(
            output.ledger.strings.default_template,
            Ledger::Value(TemplateSpec::parse("value={}").unwrap())
        );
        assert_eq!(
            output.ledger.usage.padding,
            Ledger::Value(Padding::new([1, 2, 3, 4]).unwrap())
        );
        assert_eq!(
            output.ledger.options.table.columns,
            Ledger::Value(vec![OptionColumn::OptLong, OptionColumn::Help])
        );
        assert_eq!(
            output.ledger.options.table.row_styles,
            Ledger::Value(vec![StyleSpec::parse("dim").unwrap()])
        );
        assert_eq!(
            output.ledger.commands.table.column_width_ratio,
            Ledger::Value(CommandWidthRatio::new(Some(2), Some(3)).unwrap())
        );
        let Ledger::Value(groups) = output.ledger.groups.options else {
            panic!("expected copied group")
        };
        assert_eq!(groups[0].name(), "Network");
        assert_eq!(groups[0].item_ids(), [7, 9]);
    }

    #[test]
    fn snapshot_owns_early_bytes_before_late_semantic_validation() {
        let mut source = b"stable".to_vec();
        let mut descriptor = RichClickConfigInputDescriptor::default();
        descriptor.ledger.layout.inline_panel_help_delimiter.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.layout.inline_panel_help_delimiter.value = view(&source);
        let (snapshot, _backing) = snapshot_input(descriptor).unwrap();
        source.fill(b'x');
        let copied = decode_config_input(snapshot).unwrap();
        assert_eq!(
            copied.ledger.layout.inline_panel_help_delimiter,
            Ledger::Value("stable".to_owned())
        );

        let mut late_failure = RichClickConfigInputDescriptor::default();
        late_failure.ledger.layout.inline_panel_help_delimiter.state =
            RICH_CLICK_CONFIG_STATE_VALUE;
        late_failure.ledger.layout.inline_panel_help_delimiter.value = view(b"copied first");
        late_failure.theme_preset.format = u32::MAX;
        let failure = copy_config_input(late_failure).unwrap_err();
        assert_eq!(failure.code, ConfigErrorCode::InvalidEnum);
        assert_eq!(failure.path, "theme.format");
    }

    #[test]
    fn malformed_state_bool_utf8_and_reserved_are_stable_errors() {
        let mut descriptor = RichClickConfigInputDescriptor::default();
        descriptor.reserved[3] = 1;
        assert_eq!(
            copy_config_input(descriptor).unwrap_err().code,
            ConfigErrorCode::ReservedNonzero
        );

        let mut descriptor = RichClickConfigInputDescriptor::default();
        descriptor.ledger.console.color_system.state = RICH_CLICK_CONFIG_STATE_ABSENT;
        assert_eq!(
            copy_config_input(descriptor).unwrap_err().path,
            "console.color_system"
        );

        let mut descriptor = RichClickConfigInputDescriptor::default();
        descriptor.ledger.usage.style.state = RICH_CLICK_CONFIG_STATE_NULL;
        let failure = copy_config_input(descriptor).unwrap_err();
        assert_eq!(failure.code, ConfigErrorCode::NullNotAllowed);
        assert_eq!(failure.path, "usage.style");

        let mut descriptor = RichClickConfigInputDescriptor::default();
        descriptor.ledger.layout.commands_before_options.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.layout.commands_before_options.value = 2;
        assert_eq!(
            copy_config_input(descriptor).unwrap_err().code,
            ConfigErrorCode::TypeMismatch
        );

        let invalid = [0xff_u8];
        let mut descriptor = RichClickConfigInputDescriptor::default();
        descriptor.ledger.layout.inline_panel_help_delimiter.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.layout.inline_panel_help_delimiter.value = view(&invalid);
        assert_eq!(
            copy_config_input(descriptor).unwrap_err().code,
            ConfigErrorCode::MalformedUtf8
        );

        let mut descriptor = RichClickConfigInputDescriptor::default();
        descriptor.ledger.usage.style.reserved[0] = 1;
        assert_eq!(
            copy_config_input(descriptor).unwrap_err().code,
            ConfigErrorCode::ReservedNonzero
        );

        let mut group = RichClickConfigOptionGroupDescriptor::default();
        group.reserved[0] = 1;
        let groups = [group];
        let mut descriptor = RichClickConfigInputDescriptor::default();
        descriptor.ledger.groups.options.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.groups.options.value = RichClickConfigOptionGroupSliceDescriptor {
            data: groups.as_ptr(),
            len: 1,
        };
        let failure = copy_config_input(descriptor).unwrap_err();
        assert_eq!(failure.code, ConfigErrorCode::ReservedNonzero);
        assert_eq!(failure.path, "groups.options");

        let mut descriptor = RichClickConfigInputDescriptor::default();
        descriptor.ledger.options.table.columns.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.ledger.options.table.columns.value =
            RichClickConfigOptionColumnSliceDescriptor {
                data: std::ptr::NonNull::<u32>::dangling().as_ptr(),
                len: MAX_LIST_ITEMS + 1,
            };
        let failure = copy_config_input(descriptor).unwrap_err();
        assert_eq!(failure.code, ConfigErrorCode::LimitExceeded);
        assert_eq!(failure.path, "options.table.columns");
    }

    #[test]
    fn patch_states_keep_absent_inherit_null_and_false_distinct() {
        let mut descriptor = RichClickConfigPatchDescriptor::default();
        descriptor.patch.console.width.state = RICH_CLICK_CONFIG_STATE_NULL;
        descriptor.patch.console.max_width.state = RICH_CLICK_CONFIG_STATE_INHERIT;
        descriptor.patch.layout.commands_before_options.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.patch.layout.commands_before_options.value = 0;
        let patch = copy_config_patch(descriptor).unwrap();
        assert_eq!(patch.console.width, Patch::Null);
        assert_eq!(patch.console.max_width, Patch::Inherit);
        assert_eq!(patch.layout.commands_before_options, Patch::Value(false));
        assert_eq!(patch.layout.default_panels_first, Patch::Absent);
    }

    #[test]
    fn failed_patch_does_not_change_builder_and_projection_owns_views() {
        let mut builder = rich_click_rs::generated_config::RichClickConfigBuilder::default();
        let fingerprint = builder.resolved().fingerprint();
        let mut descriptor = RichClickConfigPatchDescriptor::default();
        descriptor.patch.console.width.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.patch.console.width.value = 40;
        descriptor.patch.console.max_width.state = RICH_CLICK_CONFIG_STATE_VALUE;
        descriptor.patch.console.max_width.value = 20;
        let patch = copy_config_patch(descriptor).unwrap();
        assert!(builder.apply_patch(patch).is_err());
        assert_eq!(builder.resolved().fingerprint(), fingerprint);

        let projection = project_resolved_config(builder.resolved());
        let projection = std::hint::black_box(projection);
        let descriptor = projection.descriptor();
        assert_eq!(descriptor.schema_major, GENERATED_CONFIG_SCHEMA_MAJOR);
        assert_eq!(
            descriptor.resolved.console.color_system,
            ColorSystemMode::Auto as u32
        );
        assert!(!descriptor.resolved.usage.style.data.is_null());
        let mut budget = DescriptorCopyBudget::default();
        let usage_style = copy_utf8(
            RichClickBytes {
                data: descriptor.resolved.usage.style.data,
                len: descriptor.resolved.usage.style.len,
            },
            MAX_STYLE_BYTES,
            "usage.style",
            &mut budget,
        )
        .unwrap();
        assert_eq!(usage_style, "yellow");
    }
}
