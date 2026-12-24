//! @generated from `schema/rich_click_config.json`; do not edit by hand.
//! Schema SHA-256: 7e8d2c92f68ead3d932d1c8704133d9a33103b5fb28ab1a5ab06251e2f639937

use std::mem::size_of;
use std::ptr;

pub const RICH_CLICK_CONFIG_STATE_ABSENT: u32 = 0;
pub const RICH_CLICK_CONFIG_STATE_INHERIT: u32 = 1;
pub const RICH_CLICK_CONFIG_STATE_NULL: u32 = 2;
pub const RICH_CLICK_CONFIG_STATE_VALUE: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigUtf8ViewDescriptor {
    pub data: *const u8,
    pub len: u64,
}

impl Default for RichClickConfigUtf8ViewDescriptor {
    fn default() -> Self {
        Self {
            data: ptr::null(),
            len: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RichClickConfigPaddingDescriptor {
    pub axes: [u32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RichClickConfigOptionalU32Descriptor {
    pub present: u8,
    pub reserved_u8: [u8; 3],
    pub value: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RichClickConfigColumnWidthRatioDescriptor {
    pub first: RichClickConfigOptionalU32Descriptor,
    pub second: RichClickConfigOptionalU32Descriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigOptionColumnSliceDescriptor {
    pub data: *const u32,
    pub len: u64,
}
impl Default for RichClickConfigOptionColumnSliceDescriptor {
    fn default() -> Self {
        Self {
            data: ptr::null(),
            len: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigOptionHelpSectionSliceDescriptor {
    pub data: *const u32,
    pub len: u64,
}
impl Default for RichClickConfigOptionHelpSectionSliceDescriptor {
    fn default() -> Self {
        Self {
            data: ptr::null(),
            len: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigCommandColumnSliceDescriptor {
    pub data: *const u32,
    pub len: u64,
}
impl Default for RichClickConfigCommandColumnSliceDescriptor {
    fn default() -> Self {
        Self {
            data: ptr::null(),
            len: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigCommandHelpSectionSliceDescriptor {
    pub data: *const u32,
    pub len: u64,
}
impl Default for RichClickConfigCommandHelpSectionSliceDescriptor {
    fn default() -> Self {
        Self {
            data: ptr::null(),
            len: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigStyleSliceDescriptor {
    pub data: *const RichClickConfigUtf8ViewDescriptor,
    pub len: u64,
}
impl Default for RichClickConfigStyleSliceDescriptor {
    fn default() -> Self {
        Self {
            data: ptr::null(),
            len: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigU64SliceDescriptor {
    pub data: *const u64,
    pub len: u64,
}
impl Default for RichClickConfigU64SliceDescriptor {
    fn default() -> Self {
        Self {
            data: ptr::null(),
            len: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConfigOptionalUtf8ViewDescriptor {
    pub present: u8,
    pub reserved_u8: [u8; 7],
    pub value: RichClickConfigUtf8ViewDescriptor,
    pub reserved: [u64; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConfigOptionalBoolDescriptor {
    pub present: u8,
    pub reserved_u8: [u8; 7],
    pub value: u8,
    pub reserved: [u64; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigOptionGroupDescriptor {
    pub abi_size: u32,
    pub reserved_u32: u32,
    pub command_graph_fingerprint: [u8; 32],
    pub target_command_id: u64,
    pub name: RichClickConfigUtf8ViewDescriptor,
    pub item_ids: RichClickConfigU64SliceDescriptor,
    pub help: RichClickConfigOptionalUtf8ViewDescriptor,
    pub inline_help_in_title: RichClickConfigOptionalBoolDescriptor,
    pub title_style: RichClickConfigOptionalUtf8ViewDescriptor,
    pub help_style: RichClickConfigOptionalUtf8ViewDescriptor,
    pub reserved: [u64; 4],
}
impl Default for RichClickConfigOptionGroupDescriptor {
    fn default() -> Self {
        Self {
            abi_size: size_of::<Self>() as u32,
            reserved_u32: 0,
            command_graph_fingerprint: [0; 32],
            target_command_id: 0,
            name: RichClickConfigUtf8ViewDescriptor::default(),
            item_ids: RichClickConfigU64SliceDescriptor::default(),
            help: RichClickConfigOptionalUtf8ViewDescriptor::default(),
            inline_help_in_title: RichClickConfigOptionalBoolDescriptor::default(),
            title_style: RichClickConfigOptionalUtf8ViewDescriptor::default(),
            help_style: RichClickConfigOptionalUtf8ViewDescriptor::default(),
            reserved: [0; 4],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigCommandGroupDescriptor {
    pub abi_size: u32,
    pub reserved_u32: u32,
    pub command_graph_fingerprint: [u8; 32],
    pub target_command_id: u64,
    pub name: RichClickConfigUtf8ViewDescriptor,
    pub item_ids: RichClickConfigU64SliceDescriptor,
    pub help: RichClickConfigOptionalUtf8ViewDescriptor,
    pub inline_help_in_title: RichClickConfigOptionalBoolDescriptor,
    pub title_style: RichClickConfigOptionalUtf8ViewDescriptor,
    pub help_style: RichClickConfigOptionalUtf8ViewDescriptor,
    pub reserved: [u64; 4],
}
impl Default for RichClickConfigCommandGroupDescriptor {
    fn default() -> Self {
        Self {
            abi_size: size_of::<Self>() as u32,
            reserved_u32: 0,
            command_graph_fingerprint: [0; 32],
            target_command_id: 0,
            name: RichClickConfigUtf8ViewDescriptor::default(),
            item_ids: RichClickConfigU64SliceDescriptor::default(),
            help: RichClickConfigOptionalUtf8ViewDescriptor::default(),
            inline_help_in_title: RichClickConfigOptionalBoolDescriptor::default(),
            title_style: RichClickConfigOptionalUtf8ViewDescriptor::default(),
            help_style: RichClickConfigOptionalUtf8ViewDescriptor::default(),
            reserved: [0; 4],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigOptionGroupSliceDescriptor {
    pub data: *const RichClickConfigOptionGroupDescriptor,
    pub len: u64,
}
impl Default for RichClickConfigOptionGroupSliceDescriptor {
    fn default() -> Self {
        Self {
            data: ptr::null(),
            len: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigCommandGroupSliceDescriptor {
    pub data: *const RichClickConfigCommandGroupDescriptor,
    pub len: u64,
}
impl Default for RichClickConfigCommandGroupSliceDescriptor {
    fn default() -> Self {
        Self {
            data: ptr::null(),
            len: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigBoolInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: u8,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigBoolInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: u8::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigBoolPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: u8,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigBoolPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: u8::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigU32InputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: u32,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigU32InputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: u32::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigU32PatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: u32,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigU32PatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: u32::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigTextInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigUtf8ViewDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigTextInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: RichClickConfigUtf8ViewDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigTextPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigUtf8ViewDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigTextPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: RichClickConfigUtf8ViewDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigStyleInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigUtf8ViewDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigStyleInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: RichClickConfigUtf8ViewDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigStylePatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigUtf8ViewDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigStylePatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: RichClickConfigUtf8ViewDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigTemplateInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigUtf8ViewDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigTemplateInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: RichClickConfigUtf8ViewDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigTemplatePatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigUtf8ViewDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigTemplatePatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: RichClickConfigUtf8ViewDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigPaddingInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigPaddingDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigPaddingInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: RichClickConfigPaddingDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigPaddingPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigPaddingDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigPaddingPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: RichClickConfigPaddingDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigBoxKindInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: u32,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigBoxKindInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: u32::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigBoxKindPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: u32,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigBoxKindPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: u32::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigAlignInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: u32,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigAlignInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: u32::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigAlignPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: u32,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigAlignPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: u32::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigColorSystemModeInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: u32,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigColorSystemModeInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: u32::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigColorSystemModePatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: u32,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigColorSystemModePatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: u32::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigTextMarkupInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: u32,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigTextMarkupInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: u32::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigTextMarkupPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: u32,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigTextMarkupPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: u32::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigOptionColumnListInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigOptionColumnSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigOptionColumnListInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: RichClickConfigOptionColumnSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigOptionColumnListPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigOptionColumnSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigOptionColumnListPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: RichClickConfigOptionColumnSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigOptionHelpSectionListInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigOptionHelpSectionSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigOptionHelpSectionListInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: RichClickConfigOptionHelpSectionSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigOptionHelpSectionListPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigOptionHelpSectionSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigOptionHelpSectionListPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: RichClickConfigOptionHelpSectionSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigCommandColumnListInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigCommandColumnSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigCommandColumnListInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: RichClickConfigCommandColumnSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigCommandColumnListPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigCommandColumnSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigCommandColumnListPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: RichClickConfigCommandColumnSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigCommandHelpSectionListInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigCommandHelpSectionSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigCommandHelpSectionListInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: RichClickConfigCommandHelpSectionSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigCommandHelpSectionListPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigCommandHelpSectionSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigCommandHelpSectionListPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: RichClickConfigCommandHelpSectionSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigStyleListInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigStyleSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigStyleListInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: RichClickConfigStyleSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigStyleListPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigStyleSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigStyleListPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: RichClickConfigStyleSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigColumnWidthRatioInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigColumnWidthRatioDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigColumnWidthRatioInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: RichClickConfigColumnWidthRatioDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigColumnWidthRatioPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigColumnWidthRatioDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigColumnWidthRatioPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: RichClickConfigColumnWidthRatioDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigOptionGroupListInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigOptionGroupSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigOptionGroupListInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: RichClickConfigOptionGroupSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigOptionGroupListPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigOptionGroupSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigOptionGroupListPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: RichClickConfigOptionGroupSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigCommandGroupListInputCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigCommandGroupSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigCommandGroupListInputCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_INHERIT,
            reserved_u32: 0,
            value: RichClickConfigCommandGroupSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigCommandGroupListPatchCellDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigCommandGroupSliceDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigCommandGroupListPatchCellDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: RichClickConfigCommandGroupSliceDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConfigOptionalBoolResolvedDescriptor {
    pub present: u8,
    pub reserved_u8: [u8; 7],
    pub value: u8,
    pub reserved: [u64; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConfigOptionalU32ResolvedDescriptor {
    pub present: u8,
    pub reserved_u8: [u8; 7],
    pub value: u32,
    pub reserved: [u64; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConfigOptionalTextResolvedDescriptor {
    pub present: u8,
    pub reserved_u8: [u8; 7],
    pub value: RichClickConfigUtf8ViewDescriptor,
    pub reserved: [u64; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConfigOptionalStyleResolvedDescriptor {
    pub present: u8,
    pub reserved_u8: [u8; 7],
    pub value: RichClickConfigUtf8ViewDescriptor,
    pub reserved: [u64; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConfigOptionalBoxKindResolvedDescriptor {
    pub present: u8,
    pub reserved_u8: [u8; 7],
    pub value: u32,
    pub reserved: [u64; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConfigOptionalColumnWidthRatioResolvedDescriptor {
    pub present: u8,
    pub reserved_u8: [u8; 7],
    pub value: RichClickConfigColumnWidthRatioDescriptor,
    pub reserved: [u64; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickArgumentsPanelConfigInputLedgerDescriptor {
    pub align: RichClickConfigAlignInputCellDescriptor,
    pub border_style: RichClickConfigStyleInputCellDescriptor,
    pub box_kind: RichClickConfigBoxKindInputCellDescriptor,
    pub expand: RichClickConfigBoolInputCellDescriptor,
    pub padding: RichClickConfigPaddingInputCellDescriptor,
    pub style: RichClickConfigStyleInputCellDescriptor,
    pub title_style: RichClickConfigStyleInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickArgumentsTableConfigInputLedgerDescriptor {
    pub border_style: RichClickConfigStyleInputCellDescriptor,
    pub box_kind: RichClickConfigBoxKindInputCellDescriptor,
    pub collapse_padding: RichClickConfigBoolInputCellDescriptor,
    pub expand: RichClickConfigBoolInputCellDescriptor,
    pub leading: RichClickConfigU32InputCellDescriptor,
    pub pad_edge: RichClickConfigBoolInputCellDescriptor,
    pub padding: RichClickConfigPaddingInputCellDescriptor,
    pub row_styles: RichClickConfigStyleListInputCellDescriptor,
    pub show_lines: RichClickConfigBoolInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickArgumentsConfigInputLedgerDescriptor {
    pub panel: RichClickArgumentsPanelConfigInputLedgerDescriptor,
    pub show: RichClickConfigBoolInputCellDescriptor,
    pub table: RichClickArgumentsTableConfigInputLedgerDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickCommandsPanelConfigInputLedgerDescriptor {
    pub align: RichClickConfigAlignInputCellDescriptor,
    pub border_style: RichClickConfigStyleInputCellDescriptor,
    pub box_kind: RichClickConfigBoxKindInputCellDescriptor,
    pub expand: RichClickConfigBoolInputCellDescriptor,
    pub help_style: RichClickConfigStyleInputCellDescriptor,
    pub padding: RichClickConfigPaddingInputCellDescriptor,
    pub style: RichClickConfigStyleInputCellDescriptor,
    pub title_style: RichClickConfigStyleInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickCommandsStylesConfigInputLedgerDescriptor {
    pub alias: RichClickConfigStyleInputCellDescriptor,
    pub help: RichClickConfigStyleInputCellDescriptor,
    pub name: RichClickConfigStyleInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickCommandsTableConfigInputLedgerDescriptor {
    pub border_style: RichClickConfigStyleInputCellDescriptor,
    pub box_kind: RichClickConfigBoxKindInputCellDescriptor,
    pub collapse_padding: RichClickConfigBoolInputCellDescriptor,
    pub column_width_ratio: RichClickConfigColumnWidthRatioInputCellDescriptor,
    pub columns: RichClickConfigCommandColumnListInputCellDescriptor,
    pub expand: RichClickConfigBoolInputCellDescriptor,
    pub help_sections: RichClickConfigCommandHelpSectionListInputCellDescriptor,
    pub leading: RichClickConfigU32InputCellDescriptor,
    pub pad_edge: RichClickConfigBoolInputCellDescriptor,
    pub padding: RichClickConfigPaddingInputCellDescriptor,
    pub row_styles: RichClickConfigStyleListInputCellDescriptor,
    pub show_lines: RichClickConfigBoolInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickCommandsConfigInputLedgerDescriptor {
    pub panel: RichClickCommandsPanelConfigInputLedgerDescriptor,
    pub show: RichClickConfigBoolInputCellDescriptor,
    pub show_aliases_in_help_text: RichClickConfigBoolInputCellDescriptor,
    pub styles: RichClickCommandsStylesConfigInputLedgerDescriptor,
    pub table: RichClickCommandsTableConfigInputLedgerDescriptor,
    pub use_short_help: RichClickConfigBoolInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConsoleConfigInputLedgerDescriptor {
    pub color_system: RichClickConfigColorSystemModeInputCellDescriptor,
    pub max_width: RichClickConfigU32InputCellDescriptor,
    pub terminal_output: RichClickConfigBoolInputCellDescriptor,
    pub width: RichClickConfigU32InputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickErrorsPanelConfigInputLedgerDescriptor {
    pub align: RichClickConfigAlignInputCellDescriptor,
    pub border_style: RichClickConfigStyleInputCellDescriptor,
    pub box_kind: RichClickConfigBoxKindInputCellDescriptor,
    pub padding: RichClickConfigPaddingInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickErrorsConfigInputLedgerDescriptor {
    pub aborted_style: RichClickConfigStyleInputCellDescriptor,
    pub aborted_text: RichClickConfigTextInputCellDescriptor,
    pub epilogue: RichClickConfigTextInputCellDescriptor,
    pub epilogue_padding: RichClickConfigPaddingInputCellDescriptor,
    pub message_style: RichClickConfigStyleInputCellDescriptor,
    pub panel: RichClickErrorsPanelConfigInputLedgerDescriptor,
    pub parameter_source_template: RichClickConfigTemplateInputCellDescriptor,
    pub show_parameter_source: RichClickConfigBoolInputCellDescriptor,
    pub suggestion: RichClickConfigTextInputCellDescriptor,
    pub suggestion_command_style: RichClickConfigStyleInputCellDescriptor,
    pub suggestion_padding: RichClickConfigPaddingInputCellDescriptor,
    pub suggestion_style: RichClickConfigStyleInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickGroupsConfigInputLedgerDescriptor {
    pub commands: RichClickConfigCommandGroupListInputCellDescriptor,
    pub options: RichClickConfigOptionGroupListInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickHelpTextConfigInputLedgerDescriptor {
    pub alias_style: RichClickConfigStyleInputCellDescriptor,
    pub deprecated_padding: RichClickConfigPaddingInputCellDescriptor,
    pub deprecated_style: RichClickConfigStyleInputCellDescriptor,
    pub first_line_padding: RichClickConfigPaddingInputCellDescriptor,
    pub first_line_style: RichClickConfigStyleInputCellDescriptor,
    pub padding: RichClickConfigPaddingInputCellDescriptor,
    pub padding_style: RichClickConfigStyleInputCellDescriptor,
    pub style: RichClickConfigStyleInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickLayoutConfigInputLedgerDescriptor {
    pub commands_before_options: RichClickConfigBoolInputCellDescriptor,
    pub default_panels_first: RichClickConfigBoolInputCellDescriptor,
    pub group_arguments_options: RichClickConfigBoolInputCellDescriptor,
    pub inline_panel_help: RichClickConfigBoolInputCellDescriptor,
    pub inline_panel_help_delimiter: RichClickConfigTextInputCellDescriptor,
    pub panel_title_padding: RichClickConfigU32InputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsPanelConfigInputLedgerDescriptor {
    pub align: RichClickConfigAlignInputCellDescriptor,
    pub border_style: RichClickConfigStyleInputCellDescriptor,
    pub box_kind: RichClickConfigBoxKindInputCellDescriptor,
    pub expand: RichClickConfigBoolInputCellDescriptor,
    pub help_style: RichClickConfigStyleInputCellDescriptor,
    pub padding: RichClickConfigPaddingInputCellDescriptor,
    pub style: RichClickConfigStyleInputCellDescriptor,
    pub title_style: RichClickConfigStyleInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsPromptConfigInputLedgerDescriptor {
    pub confirm: RichClickConfigTextInputCellDescriptor,
    pub confirm_hidden: RichClickConfigTextInputCellDescriptor,
    pub hidden: RichClickConfigTextInputCellDescriptor,
    pub normal: RichClickConfigTextInputCellDescriptor,
    pub show: RichClickConfigBoolInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsStylesConfigInputLedgerDescriptor {
    pub appended_metavar: RichClickConfigStyleInputCellDescriptor,
    pub appended_range: RichClickConfigStyleInputCellDescriptor,
    pub argument_name: RichClickConfigStyleInputCellDescriptor,
    pub default_value: RichClickConfigStyleInputCellDescriptor,
    pub envvar: RichClickConfigStyleInputCellDescriptor,
    pub help: RichClickConfigStyleInputCellDescriptor,
    pub long_name: RichClickConfigStyleInputCellDescriptor,
    pub metavar: RichClickConfigStyleInputCellDescriptor,
    pub negative_long_name: RichClickConfigStyleInputCellDescriptor,
    pub negative_short_name: RichClickConfigStyleInputCellDescriptor,
    pub required_marker: RichClickConfigStyleInputCellDescriptor,
    pub required_text: RichClickConfigStyleInputCellDescriptor,
    pub short_name: RichClickConfigStyleInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsTableConfigInputLedgerDescriptor {
    pub border_style: RichClickConfigStyleInputCellDescriptor,
    pub box_kind: RichClickConfigBoxKindInputCellDescriptor,
    pub collapse_padding: RichClickConfigBoolInputCellDescriptor,
    pub columns: RichClickConfigOptionColumnListInputCellDescriptor,
    pub expand: RichClickConfigBoolInputCellDescriptor,
    pub help_sections: RichClickConfigOptionHelpSectionListInputCellDescriptor,
    pub leading: RichClickConfigU32InputCellDescriptor,
    pub pad_edge: RichClickConfigBoolInputCellDescriptor,
    pub padding: RichClickConfigPaddingInputCellDescriptor,
    pub row_styles: RichClickConfigStyleListInputCellDescriptor,
    pub show_lines: RichClickConfigBoolInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsConfigInputLedgerDescriptor {
    pub append_metavars_to_help: RichClickConfigBoolInputCellDescriptor,
    pub panel: RichClickOptionsPanelConfigInputLedgerDescriptor,
    pub prompt: RichClickOptionsPromptConfigInputLedgerDescriptor,
    pub show_metavars_column: RichClickConfigBoolInputCellDescriptor,
    pub styles: RichClickOptionsStylesConfigInputLedgerDescriptor,
    pub table: RichClickOptionsTableConfigInputLedgerDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickStringsConfigInputLedgerDescriptor {
    pub aliases_template: RichClickConfigTemplateInputCellDescriptor,
    pub appended_metavar_template: RichClickConfigTemplateInputCellDescriptor,
    pub appended_range_template: RichClickConfigTemplateInputCellDescriptor,
    pub arguments_panel_title: RichClickConfigTextInputCellDescriptor,
    pub commands_panel_title: RichClickConfigTextInputCellDescriptor,
    pub default_template: RichClickConfigTemplateInputCellDescriptor,
    pub deprecated: RichClickConfigTextInputCellDescriptor,
    pub deprecated_reason_template: RichClickConfigTemplateInputCellDescriptor,
    pub environment_template: RichClickConfigTemplateInputCellDescriptor,
    pub errors_panel_title: RichClickConfigTextInputCellDescriptor,
    pub list_delimiter: RichClickConfigTextInputCellDescriptor,
    pub option_delimiter: RichClickConfigTextInputCellDescriptor,
    pub options_panel_title: RichClickConfigTextInputCellDescriptor,
    pub panel_title_template: RichClickConfigTemplateInputCellDescriptor,
    pub range_template: RichClickConfigTemplateInputCellDescriptor,
    pub required_marker: RichClickConfigTextInputCellDescriptor,
    pub required_text: RichClickConfigTextInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickTextEpilogConfigInputLedgerDescriptor {
    pub padding: RichClickConfigPaddingInputCellDescriptor,
    pub padding_style: RichClickConfigStyleInputCellDescriptor,
    pub style: RichClickConfigStyleInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickTextFooterConfigInputLedgerDescriptor {
    pub content: RichClickConfigTextInputCellDescriptor,
    pub padding: RichClickConfigPaddingInputCellDescriptor,
    pub style: RichClickConfigStyleInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickTextHeaderConfigInputLedgerDescriptor {
    pub content: RichClickConfigTextInputCellDescriptor,
    pub padding: RichClickConfigPaddingInputCellDescriptor,
    pub style: RichClickConfigStyleInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickTextConfigInputLedgerDescriptor {
    pub emojis: RichClickConfigBoolInputCellDescriptor,
    pub epilog: RichClickTextEpilogConfigInputLedgerDescriptor,
    pub footer: RichClickTextFooterConfigInputLedgerDescriptor,
    pub header: RichClickTextHeaderConfigInputLedgerDescriptor,
    pub markup: RichClickConfigTextMarkupInputCellDescriptor,
    pub paragraph_linebreaks: RichClickConfigTextInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickUsageConfigInputLedgerDescriptor {
    pub command_style: RichClickConfigStyleInputCellDescriptor,
    pub padding: RichClickConfigPaddingInputCellDescriptor,
    pub padding_style: RichClickConfigStyleInputCellDescriptor,
    pub style: RichClickConfigStyleInputCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConfigInputLedgerDescriptor {
    pub arguments: RichClickArgumentsConfigInputLedgerDescriptor,
    pub commands: RichClickCommandsConfigInputLedgerDescriptor,
    pub console: RichClickConsoleConfigInputLedgerDescriptor,
    pub errors: RichClickErrorsConfigInputLedgerDescriptor,
    pub groups: RichClickGroupsConfigInputLedgerDescriptor,
    pub help_text: RichClickHelpTextConfigInputLedgerDescriptor,
    pub layout: RichClickLayoutConfigInputLedgerDescriptor,
    pub options: RichClickOptionsConfigInputLedgerDescriptor,
    pub strings: RichClickStringsConfigInputLedgerDescriptor,
    pub text: RichClickTextConfigInputLedgerDescriptor,
    pub usage: RichClickUsageConfigInputLedgerDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickArgumentsPanelConfigDeltaPatchDescriptor {
    pub align: RichClickConfigAlignPatchCellDescriptor,
    pub border_style: RichClickConfigStylePatchCellDescriptor,
    pub box_kind: RichClickConfigBoxKindPatchCellDescriptor,
    pub expand: RichClickConfigBoolPatchCellDescriptor,
    pub padding: RichClickConfigPaddingPatchCellDescriptor,
    pub style: RichClickConfigStylePatchCellDescriptor,
    pub title_style: RichClickConfigStylePatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickArgumentsTableConfigDeltaPatchDescriptor {
    pub border_style: RichClickConfigStylePatchCellDescriptor,
    pub box_kind: RichClickConfigBoxKindPatchCellDescriptor,
    pub collapse_padding: RichClickConfigBoolPatchCellDescriptor,
    pub expand: RichClickConfigBoolPatchCellDescriptor,
    pub leading: RichClickConfigU32PatchCellDescriptor,
    pub pad_edge: RichClickConfigBoolPatchCellDescriptor,
    pub padding: RichClickConfigPaddingPatchCellDescriptor,
    pub row_styles: RichClickConfigStyleListPatchCellDescriptor,
    pub show_lines: RichClickConfigBoolPatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickArgumentsConfigDeltaPatchDescriptor {
    pub panel: RichClickArgumentsPanelConfigDeltaPatchDescriptor,
    pub show: RichClickConfigBoolPatchCellDescriptor,
    pub table: RichClickArgumentsTableConfigDeltaPatchDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickCommandsPanelConfigDeltaPatchDescriptor {
    pub align: RichClickConfigAlignPatchCellDescriptor,
    pub border_style: RichClickConfigStylePatchCellDescriptor,
    pub box_kind: RichClickConfigBoxKindPatchCellDescriptor,
    pub expand: RichClickConfigBoolPatchCellDescriptor,
    pub help_style: RichClickConfigStylePatchCellDescriptor,
    pub padding: RichClickConfigPaddingPatchCellDescriptor,
    pub style: RichClickConfigStylePatchCellDescriptor,
    pub title_style: RichClickConfigStylePatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickCommandsStylesConfigDeltaPatchDescriptor {
    pub alias: RichClickConfigStylePatchCellDescriptor,
    pub help: RichClickConfigStylePatchCellDescriptor,
    pub name: RichClickConfigStylePatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickCommandsTableConfigDeltaPatchDescriptor {
    pub border_style: RichClickConfigStylePatchCellDescriptor,
    pub box_kind: RichClickConfigBoxKindPatchCellDescriptor,
    pub collapse_padding: RichClickConfigBoolPatchCellDescriptor,
    pub column_width_ratio: RichClickConfigColumnWidthRatioPatchCellDescriptor,
    pub columns: RichClickConfigCommandColumnListPatchCellDescriptor,
    pub expand: RichClickConfigBoolPatchCellDescriptor,
    pub help_sections: RichClickConfigCommandHelpSectionListPatchCellDescriptor,
    pub leading: RichClickConfigU32PatchCellDescriptor,
    pub pad_edge: RichClickConfigBoolPatchCellDescriptor,
    pub padding: RichClickConfigPaddingPatchCellDescriptor,
    pub row_styles: RichClickConfigStyleListPatchCellDescriptor,
    pub show_lines: RichClickConfigBoolPatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickCommandsConfigDeltaPatchDescriptor {
    pub panel: RichClickCommandsPanelConfigDeltaPatchDescriptor,
    pub show: RichClickConfigBoolPatchCellDescriptor,
    pub show_aliases_in_help_text: RichClickConfigBoolPatchCellDescriptor,
    pub styles: RichClickCommandsStylesConfigDeltaPatchDescriptor,
    pub table: RichClickCommandsTableConfigDeltaPatchDescriptor,
    pub use_short_help: RichClickConfigBoolPatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConsoleConfigDeltaPatchDescriptor {
    pub color_system: RichClickConfigColorSystemModePatchCellDescriptor,
    pub max_width: RichClickConfigU32PatchCellDescriptor,
    pub terminal_output: RichClickConfigBoolPatchCellDescriptor,
    pub width: RichClickConfigU32PatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickErrorsPanelConfigDeltaPatchDescriptor {
    pub align: RichClickConfigAlignPatchCellDescriptor,
    pub border_style: RichClickConfigStylePatchCellDescriptor,
    pub box_kind: RichClickConfigBoxKindPatchCellDescriptor,
    pub padding: RichClickConfigPaddingPatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickErrorsConfigDeltaPatchDescriptor {
    pub aborted_style: RichClickConfigStylePatchCellDescriptor,
    pub aborted_text: RichClickConfigTextPatchCellDescriptor,
    pub epilogue: RichClickConfigTextPatchCellDescriptor,
    pub epilogue_padding: RichClickConfigPaddingPatchCellDescriptor,
    pub message_style: RichClickConfigStylePatchCellDescriptor,
    pub panel: RichClickErrorsPanelConfigDeltaPatchDescriptor,
    pub parameter_source_template: RichClickConfigTemplatePatchCellDescriptor,
    pub show_parameter_source: RichClickConfigBoolPatchCellDescriptor,
    pub suggestion: RichClickConfigTextPatchCellDescriptor,
    pub suggestion_command_style: RichClickConfigStylePatchCellDescriptor,
    pub suggestion_padding: RichClickConfigPaddingPatchCellDescriptor,
    pub suggestion_style: RichClickConfigStylePatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickGroupsConfigDeltaPatchDescriptor {
    pub commands: RichClickConfigCommandGroupListPatchCellDescriptor,
    pub options: RichClickConfigOptionGroupListPatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickHelpTextConfigDeltaPatchDescriptor {
    pub alias_style: RichClickConfigStylePatchCellDescriptor,
    pub deprecated_padding: RichClickConfigPaddingPatchCellDescriptor,
    pub deprecated_style: RichClickConfigStylePatchCellDescriptor,
    pub first_line_padding: RichClickConfigPaddingPatchCellDescriptor,
    pub first_line_style: RichClickConfigStylePatchCellDescriptor,
    pub padding: RichClickConfigPaddingPatchCellDescriptor,
    pub padding_style: RichClickConfigStylePatchCellDescriptor,
    pub style: RichClickConfigStylePatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickLayoutConfigDeltaPatchDescriptor {
    pub commands_before_options: RichClickConfigBoolPatchCellDescriptor,
    pub default_panels_first: RichClickConfigBoolPatchCellDescriptor,
    pub group_arguments_options: RichClickConfigBoolPatchCellDescriptor,
    pub inline_panel_help: RichClickConfigBoolPatchCellDescriptor,
    pub inline_panel_help_delimiter: RichClickConfigTextPatchCellDescriptor,
    pub panel_title_padding: RichClickConfigU32PatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsPanelConfigDeltaPatchDescriptor {
    pub align: RichClickConfigAlignPatchCellDescriptor,
    pub border_style: RichClickConfigStylePatchCellDescriptor,
    pub box_kind: RichClickConfigBoxKindPatchCellDescriptor,
    pub expand: RichClickConfigBoolPatchCellDescriptor,
    pub help_style: RichClickConfigStylePatchCellDescriptor,
    pub padding: RichClickConfigPaddingPatchCellDescriptor,
    pub style: RichClickConfigStylePatchCellDescriptor,
    pub title_style: RichClickConfigStylePatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsPromptConfigDeltaPatchDescriptor {
    pub confirm: RichClickConfigTextPatchCellDescriptor,
    pub confirm_hidden: RichClickConfigTextPatchCellDescriptor,
    pub hidden: RichClickConfigTextPatchCellDescriptor,
    pub normal: RichClickConfigTextPatchCellDescriptor,
    pub show: RichClickConfigBoolPatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsStylesConfigDeltaPatchDescriptor {
    pub appended_metavar: RichClickConfigStylePatchCellDescriptor,
    pub appended_range: RichClickConfigStylePatchCellDescriptor,
    pub argument_name: RichClickConfigStylePatchCellDescriptor,
    pub default_value: RichClickConfigStylePatchCellDescriptor,
    pub envvar: RichClickConfigStylePatchCellDescriptor,
    pub help: RichClickConfigStylePatchCellDescriptor,
    pub long_name: RichClickConfigStylePatchCellDescriptor,
    pub metavar: RichClickConfigStylePatchCellDescriptor,
    pub negative_long_name: RichClickConfigStylePatchCellDescriptor,
    pub negative_short_name: RichClickConfigStylePatchCellDescriptor,
    pub required_marker: RichClickConfigStylePatchCellDescriptor,
    pub required_text: RichClickConfigStylePatchCellDescriptor,
    pub short_name: RichClickConfigStylePatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsTableConfigDeltaPatchDescriptor {
    pub border_style: RichClickConfigStylePatchCellDescriptor,
    pub box_kind: RichClickConfigBoxKindPatchCellDescriptor,
    pub collapse_padding: RichClickConfigBoolPatchCellDescriptor,
    pub columns: RichClickConfigOptionColumnListPatchCellDescriptor,
    pub expand: RichClickConfigBoolPatchCellDescriptor,
    pub help_sections: RichClickConfigOptionHelpSectionListPatchCellDescriptor,
    pub leading: RichClickConfigU32PatchCellDescriptor,
    pub pad_edge: RichClickConfigBoolPatchCellDescriptor,
    pub padding: RichClickConfigPaddingPatchCellDescriptor,
    pub row_styles: RichClickConfigStyleListPatchCellDescriptor,
    pub show_lines: RichClickConfigBoolPatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsConfigDeltaPatchDescriptor {
    pub append_metavars_to_help: RichClickConfigBoolPatchCellDescriptor,
    pub panel: RichClickOptionsPanelConfigDeltaPatchDescriptor,
    pub prompt: RichClickOptionsPromptConfigDeltaPatchDescriptor,
    pub show_metavars_column: RichClickConfigBoolPatchCellDescriptor,
    pub styles: RichClickOptionsStylesConfigDeltaPatchDescriptor,
    pub table: RichClickOptionsTableConfigDeltaPatchDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickStringsConfigDeltaPatchDescriptor {
    pub aliases_template: RichClickConfigTemplatePatchCellDescriptor,
    pub appended_metavar_template: RichClickConfigTemplatePatchCellDescriptor,
    pub appended_range_template: RichClickConfigTemplatePatchCellDescriptor,
    pub arguments_panel_title: RichClickConfigTextPatchCellDescriptor,
    pub commands_panel_title: RichClickConfigTextPatchCellDescriptor,
    pub default_template: RichClickConfigTemplatePatchCellDescriptor,
    pub deprecated: RichClickConfigTextPatchCellDescriptor,
    pub deprecated_reason_template: RichClickConfigTemplatePatchCellDescriptor,
    pub environment_template: RichClickConfigTemplatePatchCellDescriptor,
    pub errors_panel_title: RichClickConfigTextPatchCellDescriptor,
    pub list_delimiter: RichClickConfigTextPatchCellDescriptor,
    pub option_delimiter: RichClickConfigTextPatchCellDescriptor,
    pub options_panel_title: RichClickConfigTextPatchCellDescriptor,
    pub panel_title_template: RichClickConfigTemplatePatchCellDescriptor,
    pub range_template: RichClickConfigTemplatePatchCellDescriptor,
    pub required_marker: RichClickConfigTextPatchCellDescriptor,
    pub required_text: RichClickConfigTextPatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickTextEpilogConfigDeltaPatchDescriptor {
    pub padding: RichClickConfigPaddingPatchCellDescriptor,
    pub padding_style: RichClickConfigStylePatchCellDescriptor,
    pub style: RichClickConfigStylePatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickTextFooterConfigDeltaPatchDescriptor {
    pub content: RichClickConfigTextPatchCellDescriptor,
    pub padding: RichClickConfigPaddingPatchCellDescriptor,
    pub style: RichClickConfigStylePatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickTextHeaderConfigDeltaPatchDescriptor {
    pub content: RichClickConfigTextPatchCellDescriptor,
    pub padding: RichClickConfigPaddingPatchCellDescriptor,
    pub style: RichClickConfigStylePatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickTextConfigDeltaPatchDescriptor {
    pub emojis: RichClickConfigBoolPatchCellDescriptor,
    pub epilog: RichClickTextEpilogConfigDeltaPatchDescriptor,
    pub footer: RichClickTextFooterConfigDeltaPatchDescriptor,
    pub header: RichClickTextHeaderConfigDeltaPatchDescriptor,
    pub markup: RichClickConfigTextMarkupPatchCellDescriptor,
    pub paragraph_linebreaks: RichClickConfigTextPatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickUsageConfigDeltaPatchDescriptor {
    pub command_style: RichClickConfigStylePatchCellDescriptor,
    pub padding: RichClickConfigPaddingPatchCellDescriptor,
    pub padding_style: RichClickConfigStylePatchCellDescriptor,
    pub style: RichClickConfigStylePatchCellDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConfigDeltaPatchDescriptor {
    pub arguments: RichClickArgumentsConfigDeltaPatchDescriptor,
    pub commands: RichClickCommandsConfigDeltaPatchDescriptor,
    pub console: RichClickConsoleConfigDeltaPatchDescriptor,
    pub errors: RichClickErrorsConfigDeltaPatchDescriptor,
    pub groups: RichClickGroupsConfigDeltaPatchDescriptor,
    pub help_text: RichClickHelpTextConfigDeltaPatchDescriptor,
    pub layout: RichClickLayoutConfigDeltaPatchDescriptor,
    pub options: RichClickOptionsConfigDeltaPatchDescriptor,
    pub strings: RichClickStringsConfigDeltaPatchDescriptor,
    pub text: RichClickTextConfigDeltaPatchDescriptor,
    pub usage: RichClickUsageConfigDeltaPatchDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickArgumentsPanelResolvedConfigDescriptor {
    pub align: u32,
    pub border_style: RichClickConfigUtf8ViewDescriptor,
    pub box_kind: u32,
    pub expand: u8,
    pub padding: RichClickConfigPaddingDescriptor,
    pub style: RichClickConfigUtf8ViewDescriptor,
    pub title_style: RichClickConfigUtf8ViewDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickArgumentsTableResolvedConfigDescriptor {
    pub border_style: RichClickConfigUtf8ViewDescriptor,
    pub box_kind: RichClickConfigOptionalBoxKindResolvedDescriptor,
    pub collapse_padding: u8,
    pub expand: u8,
    pub leading: u32,
    pub pad_edge: u8,
    pub padding: RichClickConfigPaddingDescriptor,
    pub row_styles: RichClickConfigStyleSliceDescriptor,
    pub show_lines: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickArgumentsResolvedConfigDescriptor {
    pub panel: RichClickArgumentsPanelResolvedConfigDescriptor,
    pub show: RichClickConfigOptionalBoolResolvedDescriptor,
    pub table: RichClickArgumentsTableResolvedConfigDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickCommandsPanelResolvedConfigDescriptor {
    pub align: u32,
    pub border_style: RichClickConfigUtf8ViewDescriptor,
    pub box_kind: u32,
    pub expand: u8,
    pub help_style: RichClickConfigUtf8ViewDescriptor,
    pub padding: RichClickConfigPaddingDescriptor,
    pub style: RichClickConfigUtf8ViewDescriptor,
    pub title_style: RichClickConfigUtf8ViewDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickCommandsStylesResolvedConfigDescriptor {
    pub alias: RichClickConfigUtf8ViewDescriptor,
    pub help: RichClickConfigUtf8ViewDescriptor,
    pub name: RichClickConfigUtf8ViewDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickCommandsTableResolvedConfigDescriptor {
    pub border_style: RichClickConfigUtf8ViewDescriptor,
    pub box_kind: RichClickConfigOptionalBoxKindResolvedDescriptor,
    pub collapse_padding: u8,
    pub column_width_ratio: RichClickConfigOptionalColumnWidthRatioResolvedDescriptor,
    pub columns: RichClickConfigCommandColumnSliceDescriptor,
    pub expand: u8,
    pub help_sections: RichClickConfigCommandHelpSectionSliceDescriptor,
    pub leading: u32,
    pub pad_edge: u8,
    pub padding: RichClickConfigPaddingDescriptor,
    pub row_styles: RichClickConfigStyleSliceDescriptor,
    pub show_lines: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickCommandsResolvedConfigDescriptor {
    pub panel: RichClickCommandsPanelResolvedConfigDescriptor,
    pub show: RichClickConfigOptionalBoolResolvedDescriptor,
    pub show_aliases_in_help_text: u8,
    pub styles: RichClickCommandsStylesResolvedConfigDescriptor,
    pub table: RichClickCommandsTableResolvedConfigDescriptor,
    pub use_short_help: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConsoleResolvedConfigDescriptor {
    pub color_system: u32,
    pub max_width: RichClickConfigOptionalU32ResolvedDescriptor,
    pub terminal_output: RichClickConfigOptionalBoolResolvedDescriptor,
    pub width: RichClickConfigOptionalU32ResolvedDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickErrorsPanelResolvedConfigDescriptor {
    pub align: u32,
    pub border_style: RichClickConfigUtf8ViewDescriptor,
    pub box_kind: RichClickConfigOptionalBoxKindResolvedDescriptor,
    pub padding: RichClickConfigPaddingDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickErrorsResolvedConfigDescriptor {
    pub aborted_style: RichClickConfigUtf8ViewDescriptor,
    pub aborted_text: RichClickConfigUtf8ViewDescriptor,
    pub epilogue: RichClickConfigOptionalTextResolvedDescriptor,
    pub epilogue_padding: RichClickConfigPaddingDescriptor,
    pub message_style: RichClickConfigUtf8ViewDescriptor,
    pub panel: RichClickErrorsPanelResolvedConfigDescriptor,
    pub parameter_source_template: RichClickConfigUtf8ViewDescriptor,
    pub show_parameter_source: u8,
    pub suggestion: RichClickConfigOptionalTextResolvedDescriptor,
    pub suggestion_command_style: RichClickConfigOptionalStyleResolvedDescriptor,
    pub suggestion_padding: RichClickConfigPaddingDescriptor,
    pub suggestion_style: RichClickConfigOptionalStyleResolvedDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickGroupsResolvedConfigDescriptor {
    pub commands: RichClickConfigCommandGroupSliceDescriptor,
    pub options: RichClickConfigOptionGroupSliceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickHelpTextResolvedConfigDescriptor {
    pub alias_style: RichClickConfigOptionalStyleResolvedDescriptor,
    pub deprecated_padding: RichClickConfigPaddingDescriptor,
    pub deprecated_style: RichClickConfigUtf8ViewDescriptor,
    pub first_line_padding: RichClickConfigPaddingDescriptor,
    pub first_line_style: RichClickConfigUtf8ViewDescriptor,
    pub padding: RichClickConfigPaddingDescriptor,
    pub padding_style: RichClickConfigUtf8ViewDescriptor,
    pub style: RichClickConfigUtf8ViewDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickLayoutResolvedConfigDescriptor {
    pub commands_before_options: u8,
    pub default_panels_first: u8,
    pub group_arguments_options: u8,
    pub inline_panel_help: u8,
    pub inline_panel_help_delimiter: RichClickConfigUtf8ViewDescriptor,
    pub panel_title_padding: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsPanelResolvedConfigDescriptor {
    pub align: u32,
    pub border_style: RichClickConfigUtf8ViewDescriptor,
    pub box_kind: u32,
    pub expand: u8,
    pub help_style: RichClickConfigUtf8ViewDescriptor,
    pub padding: RichClickConfigPaddingDescriptor,
    pub style: RichClickConfigUtf8ViewDescriptor,
    pub title_style: RichClickConfigUtf8ViewDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsPromptResolvedConfigDescriptor {
    pub confirm: RichClickConfigUtf8ViewDescriptor,
    pub confirm_hidden: RichClickConfigUtf8ViewDescriptor,
    pub hidden: RichClickConfigUtf8ViewDescriptor,
    pub normal: RichClickConfigUtf8ViewDescriptor,
    pub show: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsStylesResolvedConfigDescriptor {
    pub appended_metavar: RichClickConfigUtf8ViewDescriptor,
    pub appended_range: RichClickConfigOptionalStyleResolvedDescriptor,
    pub argument_name: RichClickConfigUtf8ViewDescriptor,
    pub default_value: RichClickConfigUtf8ViewDescriptor,
    pub envvar: RichClickConfigUtf8ViewDescriptor,
    pub help: RichClickConfigUtf8ViewDescriptor,
    pub long_name: RichClickConfigUtf8ViewDescriptor,
    pub metavar: RichClickConfigUtf8ViewDescriptor,
    pub negative_long_name: RichClickConfigOptionalStyleResolvedDescriptor,
    pub negative_short_name: RichClickConfigOptionalStyleResolvedDescriptor,
    pub required_marker: RichClickConfigUtf8ViewDescriptor,
    pub required_text: RichClickConfigUtf8ViewDescriptor,
    pub short_name: RichClickConfigUtf8ViewDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsTableResolvedConfigDescriptor {
    pub border_style: RichClickConfigUtf8ViewDescriptor,
    pub box_kind: RichClickConfigOptionalBoxKindResolvedDescriptor,
    pub collapse_padding: u8,
    pub columns: RichClickConfigOptionColumnSliceDescriptor,
    pub expand: u8,
    pub help_sections: RichClickConfigOptionHelpSectionSliceDescriptor,
    pub leading: u32,
    pub pad_edge: u8,
    pub padding: RichClickConfigPaddingDescriptor,
    pub row_styles: RichClickConfigStyleSliceDescriptor,
    pub show_lines: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickOptionsResolvedConfigDescriptor {
    pub append_metavars_to_help: RichClickConfigOptionalBoolResolvedDescriptor,
    pub panel: RichClickOptionsPanelResolvedConfigDescriptor,
    pub prompt: RichClickOptionsPromptResolvedConfigDescriptor,
    pub show_metavars_column: RichClickConfigOptionalBoolResolvedDescriptor,
    pub styles: RichClickOptionsStylesResolvedConfigDescriptor,
    pub table: RichClickOptionsTableResolvedConfigDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickStringsResolvedConfigDescriptor {
    pub aliases_template: RichClickConfigUtf8ViewDescriptor,
    pub appended_metavar_template: RichClickConfigUtf8ViewDescriptor,
    pub appended_range_template: RichClickConfigUtf8ViewDescriptor,
    pub arguments_panel_title: RichClickConfigUtf8ViewDescriptor,
    pub commands_panel_title: RichClickConfigUtf8ViewDescriptor,
    pub default_template: RichClickConfigUtf8ViewDescriptor,
    pub deprecated: RichClickConfigUtf8ViewDescriptor,
    pub deprecated_reason_template: RichClickConfigUtf8ViewDescriptor,
    pub environment_template: RichClickConfigUtf8ViewDescriptor,
    pub errors_panel_title: RichClickConfigUtf8ViewDescriptor,
    pub list_delimiter: RichClickConfigUtf8ViewDescriptor,
    pub option_delimiter: RichClickConfigUtf8ViewDescriptor,
    pub options_panel_title: RichClickConfigUtf8ViewDescriptor,
    pub panel_title_template: RichClickConfigUtf8ViewDescriptor,
    pub range_template: RichClickConfigUtf8ViewDescriptor,
    pub required_marker: RichClickConfigUtf8ViewDescriptor,
    pub required_text: RichClickConfigUtf8ViewDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickTextEpilogResolvedConfigDescriptor {
    pub padding: RichClickConfigPaddingDescriptor,
    pub padding_style: RichClickConfigUtf8ViewDescriptor,
    pub style: RichClickConfigUtf8ViewDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickTextFooterResolvedConfigDescriptor {
    pub content: RichClickConfigOptionalTextResolvedDescriptor,
    pub padding: RichClickConfigPaddingDescriptor,
    pub style: RichClickConfigUtf8ViewDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickTextHeaderResolvedConfigDescriptor {
    pub content: RichClickConfigOptionalTextResolvedDescriptor,
    pub padding: RichClickConfigPaddingDescriptor,
    pub style: RichClickConfigUtf8ViewDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickTextResolvedConfigDescriptor {
    pub emojis: RichClickConfigOptionalBoolResolvedDescriptor,
    pub epilog: RichClickTextEpilogResolvedConfigDescriptor,
    pub footer: RichClickTextFooterResolvedConfigDescriptor,
    pub header: RichClickTextHeaderResolvedConfigDescriptor,
    pub markup: u32,
    pub paragraph_linebreaks: RichClickConfigOptionalTextResolvedDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickUsageResolvedConfigDescriptor {
    pub command_style: RichClickConfigUtf8ViewDescriptor,
    pub padding: RichClickConfigPaddingDescriptor,
    pub padding_style: RichClickConfigUtf8ViewDescriptor,
    pub style: RichClickConfigUtf8ViewDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickResolvedConfigFieldsDescriptor {
    pub arguments: RichClickArgumentsResolvedConfigDescriptor,
    pub commands: RichClickCommandsResolvedConfigDescriptor,
    pub console: RichClickConsoleResolvedConfigDescriptor,
    pub errors: RichClickErrorsResolvedConfigDescriptor,
    pub groups: RichClickGroupsResolvedConfigDescriptor,
    pub help_text: RichClickHelpTextResolvedConfigDescriptor,
    pub layout: RichClickLayoutResolvedConfigDescriptor,
    pub options: RichClickOptionsResolvedConfigDescriptor,
    pub strings: RichClickStringsResolvedConfigDescriptor,
    pub text: RichClickTextResolvedConfigDescriptor,
    pub usage: RichClickUsageResolvedConfigDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RichClickConfigThemePresetDescriptor {
    pub color: u32,
    pub format: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigThemePresetPatchDescriptor {
    pub state: u32,
    pub reserved_u32: u32,
    pub value: RichClickConfigThemePresetDescriptor,
    pub reserved: [u64; 2],
}
impl Default for RichClickConfigThemePresetPatchDescriptor {
    fn default() -> Self {
        Self {
            state: RICH_CLICK_CONFIG_STATE_ABSENT,
            reserved_u32: 0,
            value: RichClickConfigThemePresetDescriptor::default(),
            reserved: [0; 2],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigInputDescriptor {
    pub abi_size: u32,
    pub schema_major: u16,
    pub schema_minor: u16,
    pub reserved: [u64; 4],
    pub theme_preset: RichClickConfigThemePresetDescriptor,
    pub ledger: RichClickConfigInputLedgerDescriptor,
}
impl Default for RichClickConfigInputDescriptor {
    fn default() -> Self {
        Self {
            abi_size: size_of::<Self>() as u32,
            schema_major: 1,
            schema_minor: 0,
            reserved: [0; 4],
            theme_preset: RichClickConfigThemePresetDescriptor::default(),
            ledger: RichClickConfigInputLedgerDescriptor::default(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickConfigPatchDescriptor {
    pub abi_size: u32,
    pub schema_major: u16,
    pub schema_minor: u16,
    pub reserved: [u64; 4],
    pub theme_preset: RichClickConfigThemePresetPatchDescriptor,
    pub patch: RichClickConfigDeltaPatchDescriptor,
}
impl Default for RichClickConfigPatchDescriptor {
    fn default() -> Self {
        Self {
            abi_size: size_of::<Self>() as u32,
            schema_major: 1,
            schema_minor: 0,
            reserved: [0; 4],
            theme_preset: RichClickConfigThemePresetPatchDescriptor::default(),
            patch: RichClickConfigDeltaPatchDescriptor::default(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickResolvedConfigDescriptor {
    pub abi_size: u32,
    pub schema_major: u16,
    pub schema_minor: u16,
    pub reserved: [u64; 4],
    pub theme_preset: RichClickConfigThemePresetDescriptor,
    pub resolved: RichClickResolvedConfigFieldsDescriptor,
}
impl Default for RichClickResolvedConfigDescriptor {
    fn default() -> Self {
        Self {
            abi_size: size_of::<Self>() as u32,
            schema_major: 1,
            schema_minor: 0,
            reserved: [0; 4],
            theme_preset: RichClickConfigThemePresetDescriptor::default(),
            resolved: RichClickResolvedConfigFieldsDescriptor::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RichClickConfigEnumConstant {
    pub(crate) enum_name: &'static str,
    pub(crate) value_name: &'static str,
    pub(crate) value: u32,
}

pub const RICH_CLICK_CONFIG_ALIGN_LEFT: u32 = 0;
pub const RICH_CLICK_CONFIG_ALIGN_CENTER: u32 = 1;
pub const RICH_CLICK_CONFIG_ALIGN_RIGHT: u32 = 2;
pub const RICH_CLICK_CONFIG_BOX_KIND_ASCII: u32 = 0;
pub const RICH_CLICK_CONFIG_BOX_KIND_ASCII2: u32 = 1;
pub const RICH_CLICK_CONFIG_BOX_KIND_ASCII_DOUBLE_HEAD: u32 = 2;
pub const RICH_CLICK_CONFIG_BOX_KIND_SQUARE: u32 = 3;
pub const RICH_CLICK_CONFIG_BOX_KIND_SQUARE_DOUBLE_HEAD: u32 = 4;
pub const RICH_CLICK_CONFIG_BOX_KIND_MINIMAL: u32 = 5;
pub const RICH_CLICK_CONFIG_BOX_KIND_MINIMAL_HEAVY_HEAD: u32 = 6;
pub const RICH_CLICK_CONFIG_BOX_KIND_MINIMAL_DOUBLE_HEAD: u32 = 7;
pub const RICH_CLICK_CONFIG_BOX_KIND_SIMPLE: u32 = 8;
pub const RICH_CLICK_CONFIG_BOX_KIND_SIMPLE_HEAD: u32 = 9;
pub const RICH_CLICK_CONFIG_BOX_KIND_SIMPLE_HEAVY: u32 = 10;
pub const RICH_CLICK_CONFIG_BOX_KIND_HORIZONTALS: u32 = 11;
pub const RICH_CLICK_CONFIG_BOX_KIND_ROUNDED: u32 = 12;
pub const RICH_CLICK_CONFIG_BOX_KIND_HEAVY: u32 = 13;
pub const RICH_CLICK_CONFIG_BOX_KIND_HEAVY_EDGE: u32 = 14;
pub const RICH_CLICK_CONFIG_BOX_KIND_HEAVY_HEAD: u32 = 15;
pub const RICH_CLICK_CONFIG_BOX_KIND_DOUBLE: u32 = 16;
pub const RICH_CLICK_CONFIG_BOX_KIND_DOUBLE_EDGE: u32 = 17;
pub const RICH_CLICK_CONFIG_BOX_KIND_MARKDOWN: u32 = 18;
pub const RICH_CLICK_CONFIG_COLOR_SYSTEM_MODE_AUTO: u32 = 0;
pub const RICH_CLICK_CONFIG_COLOR_SYSTEM_MODE_STANDARD: u32 = 1;
pub const RICH_CLICK_CONFIG_COLOR_SYSTEM_MODE_EIGHT_BIT: u32 = 2;
pub const RICH_CLICK_CONFIG_COLOR_SYSTEM_MODE_TRUE_COLOR: u32 = 3;
pub const RICH_CLICK_CONFIG_COLOR_SYSTEM_MODE_NONE: u32 = 4;
pub const RICH_CLICK_CONFIG_COLOR_THEME_DEFAULT: u32 = 0;
pub const RICH_CLICK_CONFIG_COLOR_THEME_SOLARIZED: u32 = 1;
pub const RICH_CLICK_CONFIG_COLOR_THEME_NORD: u32 = 2;
pub const RICH_CLICK_CONFIG_COLOR_THEME_MAGENTA2: u32 = 3;
pub const RICH_CLICK_CONFIG_COMMAND_COLUMN_NAME: u32 = 0;
pub const RICH_CLICK_CONFIG_COMMAND_COLUMN_ALIASES: u32 = 1;
pub const RICH_CLICK_CONFIG_COMMAND_COLUMN_NAME_WITH_ALIASES: u32 = 2;
pub const RICH_CLICK_CONFIG_COMMAND_COLUMN_HELP: u32 = 3;
pub const RICH_CLICK_CONFIG_COMMAND_HELP_SECTION_HELP: u32 = 0;
pub const RICH_CLICK_CONFIG_COMMAND_HELP_SECTION_DEPRECATED: u32 = 1;
pub const RICH_CLICK_CONFIG_FORMAT_THEME_BOX: u32 = 0;
pub const RICH_CLICK_CONFIG_FORMAT_THEME_NU: u32 = 1;
pub const RICH_CLICK_CONFIG_FORMAT_THEME_SLIM: u32 = 2;
pub const RICH_CLICK_CONFIG_FORMAT_THEME_MODERN: u32 = 3;
pub const RICH_CLICK_CONFIG_OPTION_COLUMN_REQUIRED: u32 = 0;
pub const RICH_CLICK_CONFIG_OPTION_COLUMN_OPT_LONG: u32 = 1;
pub const RICH_CLICK_CONFIG_OPTION_COLUMN_OPT_SHORT: u32 = 2;
pub const RICH_CLICK_CONFIG_OPTION_COLUMN_OPT_ALL: u32 = 3;
pub const RICH_CLICK_CONFIG_OPTION_COLUMN_OPT_LONG_METAVAR: u32 = 4;
pub const RICH_CLICK_CONFIG_OPTION_COLUMN_OPT_ALL_METAVAR: u32 = 5;
pub const RICH_CLICK_CONFIG_OPTION_COLUMN_METAVAR: u32 = 6;
pub const RICH_CLICK_CONFIG_OPTION_COLUMN_METAVAR_SHORT: u32 = 7;
pub const RICH_CLICK_CONFIG_OPTION_COLUMN_HELP: u32 = 8;
pub const RICH_CLICK_CONFIG_OPTION_HELP_SECTION_HELP: u32 = 0;
pub const RICH_CLICK_CONFIG_OPTION_HELP_SECTION_DEPRECATED: u32 = 1;
pub const RICH_CLICK_CONFIG_OPTION_HELP_SECTION_ENVVAR: u32 = 2;
pub const RICH_CLICK_CONFIG_OPTION_HELP_SECTION_DEFAULT: u32 = 3;
pub const RICH_CLICK_CONFIG_OPTION_HELP_SECTION_REQUIRED: u32 = 4;
pub const RICH_CLICK_CONFIG_OPTION_HELP_SECTION_METAVAR: u32 = 5;
pub const RICH_CLICK_CONFIG_OPTION_HELP_SECTION_RANGE: u32 = 6;
pub const RICH_CLICK_CONFIG_OPTION_HELP_SECTION_PROMPT: u32 = 7;
pub const RICH_CLICK_CONFIG_TEXT_MARKUP_ANSI: u32 = 0;
pub const RICH_CLICK_CONFIG_TEXT_MARKUP_RICH: u32 = 1;
pub const RICH_CLICK_CONFIG_TEXT_MARKUP_MARKDOWN: u32 = 2;
pub const RICH_CLICK_CONFIG_TEXT_MARKUP_NONE: u32 = 3;

pub(crate) const GENERATED_CONFIG_ENUM_VALUE_COUNT: u32 = 62;
pub(crate) const GENERATED_CONFIG_ENUM_VALUES: &[RichClickConfigEnumConstant] = &[
    RichClickConfigEnumConstant {
        enum_name: "align",
        value_name: "left",
        value: 0,
    },
    RichClickConfigEnumConstant {
        enum_name: "align",
        value_name: "center",
        value: 1,
    },
    RichClickConfigEnumConstant {
        enum_name: "align",
        value_name: "right",
        value: 2,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "ascii",
        value: 0,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "ascii2",
        value: 1,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "ascii-double-head",
        value: 2,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "square",
        value: 3,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "square-double-head",
        value: 4,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "minimal",
        value: 5,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "minimal-heavy-head",
        value: 6,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "minimal-double-head",
        value: 7,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "simple",
        value: 8,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "simple-head",
        value: 9,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "simple-heavy",
        value: 10,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "horizontals",
        value: 11,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "rounded",
        value: 12,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "heavy",
        value: 13,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "heavy-edge",
        value: 14,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "heavy-head",
        value: 15,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "double",
        value: 16,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "double-edge",
        value: 17,
    },
    RichClickConfigEnumConstant {
        enum_name: "box_kind",
        value_name: "markdown",
        value: 18,
    },
    RichClickConfigEnumConstant {
        enum_name: "color_system_mode",
        value_name: "auto",
        value: 0,
    },
    RichClickConfigEnumConstant {
        enum_name: "color_system_mode",
        value_name: "standard",
        value: 1,
    },
    RichClickConfigEnumConstant {
        enum_name: "color_system_mode",
        value_name: "eight-bit",
        value: 2,
    },
    RichClickConfigEnumConstant {
        enum_name: "color_system_mode",
        value_name: "true-color",
        value: 3,
    },
    RichClickConfigEnumConstant {
        enum_name: "color_system_mode",
        value_name: "none",
        value: 4,
    },
    RichClickConfigEnumConstant {
        enum_name: "color_theme",
        value_name: "default",
        value: 0,
    },
    RichClickConfigEnumConstant {
        enum_name: "color_theme",
        value_name: "solarized",
        value: 1,
    },
    RichClickConfigEnumConstant {
        enum_name: "color_theme",
        value_name: "nord",
        value: 2,
    },
    RichClickConfigEnumConstant {
        enum_name: "color_theme",
        value_name: "magenta2",
        value: 3,
    },
    RichClickConfigEnumConstant {
        enum_name: "command_column",
        value_name: "name",
        value: 0,
    },
    RichClickConfigEnumConstant {
        enum_name: "command_column",
        value_name: "aliases",
        value: 1,
    },
    RichClickConfigEnumConstant {
        enum_name: "command_column",
        value_name: "name-with-aliases",
        value: 2,
    },
    RichClickConfigEnumConstant {
        enum_name: "command_column",
        value_name: "help",
        value: 3,
    },
    RichClickConfigEnumConstant {
        enum_name: "command_help_section",
        value_name: "help",
        value: 0,
    },
    RichClickConfigEnumConstant {
        enum_name: "command_help_section",
        value_name: "deprecated",
        value: 1,
    },
    RichClickConfigEnumConstant {
        enum_name: "format_theme",
        value_name: "box",
        value: 0,
    },
    RichClickConfigEnumConstant {
        enum_name: "format_theme",
        value_name: "nu",
        value: 1,
    },
    RichClickConfigEnumConstant {
        enum_name: "format_theme",
        value_name: "slim",
        value: 2,
    },
    RichClickConfigEnumConstant {
        enum_name: "format_theme",
        value_name: "modern",
        value: 3,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_column",
        value_name: "required",
        value: 0,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_column",
        value_name: "opt-long",
        value: 1,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_column",
        value_name: "opt-short",
        value: 2,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_column",
        value_name: "opt-all",
        value: 3,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_column",
        value_name: "opt-long-metavar",
        value: 4,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_column",
        value_name: "opt-all-metavar",
        value: 5,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_column",
        value_name: "metavar",
        value: 6,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_column",
        value_name: "metavar-short",
        value: 7,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_column",
        value_name: "help",
        value: 8,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_help_section",
        value_name: "help",
        value: 0,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_help_section",
        value_name: "deprecated",
        value: 1,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_help_section",
        value_name: "envvar",
        value: 2,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_help_section",
        value_name: "default",
        value: 3,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_help_section",
        value_name: "required",
        value: 4,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_help_section",
        value_name: "metavar",
        value: 5,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_help_section",
        value_name: "range",
        value: 6,
    },
    RichClickConfigEnumConstant {
        enum_name: "option_help_section",
        value_name: "prompt",
        value: 7,
    },
    RichClickConfigEnumConstant {
        enum_name: "text_markup",
        value_name: "ansi",
        value: 0,
    },
    RichClickConfigEnumConstant {
        enum_name: "text_markup",
        value_name: "rich",
        value: 1,
    },
    RichClickConfigEnumConstant {
        enum_name: "text_markup",
        value_name: "markdown",
        value: 2,
    },
    RichClickConfigEnumConstant {
        enum_name: "text_markup",
        value_name: "none",
        value: 3,
    },
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RichClickConfigFieldInfo {
    pub(crate) id: u32,
    pub(crate) path: &'static str,
    pub(crate) schema_type: &'static str,
    pub(crate) nullable: bool,
    pub(crate) default_json: &'static str,
    pub(crate) limit_json: Option<&'static str>,
    pub(crate) validators: &'static [&'static str],
    pub(crate) preset_owner: &'static str,
}

pub(crate) const GENERATED_CONFIG_SCHEMA_SHA256: &str =
    "7e8d2c92f68ead3d932d1c8704133d9a33103b5fb28ab1a5ab06251e2f639937";
pub(crate) const GENERATED_CONFIG_SCHEMA_SHA256_BYTES: [u8; 32] = [
    126, 141, 44, 146, 246, 142, 173, 61, 147, 45, 28, 135, 4, 19, 61, 154, 51, 16, 59, 95, 178,
    138, 177, 165, 171, 6, 37, 30, 47, 99, 153, 55,
];
pub(crate) const GENERATED_CONFIG_SCHEMA_MAJOR: u16 = 1;
pub(crate) const GENERATED_CONFIG_SCHEMA_MINOR: u16 = 0;
pub(crate) const GENERATED_CONFIG_FIELD_COUNT: u32 = 152;
pub const GENERATED_CONFIG_LIMIT_CONFIG_BYTES: u64 = 1048576;
pub const GENERATED_CONFIG_LIMIT_DIMENSION: u64 = 65535;
pub const GENERATED_CONFIG_LIMIT_GROUP_ITEM_REFERENCES: u64 = 65536;
pub const GENERATED_CONFIG_LIMIT_GROUP_ITEMS: u64 = 4096;
pub const GENERATED_CONFIG_LIMIT_GROUPS: u64 = 1024;
pub const GENERATED_CONFIG_LIMIT_LIST_ITEMS: u64 = 4096;
pub const GENERATED_CONFIG_LIMIT_ROW_STYLES: u64 = 256;
pub const GENERATED_CONFIG_LIMIT_STYLE_BYTES: u64 = 4096;
pub const GENERATED_CONFIG_LIMIT_TEXT_BYTES: u64 = 65535;
pub(crate) const GENERATED_CONFIG_THEME_COUNT: u32 = 16;
pub(crate) const GENERATED_CONFIG_THEMES: &[&str] = &[
    "default-box",
    "default-nu",
    "default-slim",
    "default-modern",
    "solarized-box",
    "solarized-nu",
    "solarized-slim",
    "solarized-modern",
    "nord-box",
    "nord-nu",
    "nord-slim",
    "nord-modern",
    "magenta2-box",
    "magenta2-nu",
    "magenta2-slim",
    "magenta2-modern",
];
pub(crate) const GENERATED_CONFIG_FIELDS: &[RichClickConfigFieldInfo] = &[
    RichClickConfigFieldInfo {
        id: 1,
        path: "console.color_system",
        schema_type: "ColorSystemMode",
        nullable: false,
        default_json: "\"auto\"",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 2,
        path: "console.max_width",
        schema_type: "u32",
        nullable: true,
        default_json: "null",
        limit_json: Some("{\"maximum\":65535}"),
        validators: &["unsigned_32", "dimension_bound"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 3,
        path: "console.terminal_output",
        schema_type: "bool",
        nullable: true,
        default_json: "null",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 4,
        path: "console.width",
        schema_type: "u32",
        nullable: true,
        default_json: "null",
        limit_json: Some("{\"maximum\":65535}"),
        validators: &["unsigned_32", "dimension_bound"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 5,
        path: "layout.commands_before_options",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 6,
        path: "layout.default_panels_first",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 7,
        path: "layout.group_arguments_options",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 8,
        path: "layout.inline_panel_help",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 9,
        path: "layout.inline_panel_help_delimiter",
        schema_type: "text",
        nullable: false,
        default_json: "\" - \"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 10,
        path: "layout.panel_title_padding",
        schema_type: "u32",
        nullable: false,
        default_json: "0",
        limit_json: Some("{\"maximum\":65535}"),
        validators: &["unsigned_32", "dimension_bound"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 11,
        path: "usage.style",
        schema_type: "style",
        nullable: false,
        default_json: "\"yellow\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 12,
        path: "usage.command_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"bold\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 13,
        path: "usage.padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[1,1,1,1]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 14,
        path: "usage.padding_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 15,
        path: "text.header.content",
        schema_type: "text",
        nullable: true,
        default_json: "null",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 16,
        path: "text.header.style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 17,
        path: "text.header.padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[1,1,0,1]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 18,
        path: "help_text.first_line_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 19,
        path: "help_text.style",
        schema_type: "style",
        nullable: false,
        default_json: "\"dim\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 20,
        path: "help_text.alias_style",
        schema_type: "style",
        nullable: true,
        default_json: "null",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 21,
        path: "help_text.padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[0,1,1,1]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 22,
        path: "help_text.padding_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 23,
        path: "help_text.deprecated_padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[0,0,0,0]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 24,
        path: "help_text.first_line_padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[0,0,0,0]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 25,
        path: "help_text.deprecated_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"red\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 26,
        path: "text.epilog.style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 27,
        path: "text.epilog.padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[1,1,1,1]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 28,
        path: "text.epilog.padding_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 29,
        path: "text.footer.content",
        schema_type: "text",
        nullable: true,
        default_json: "null",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 30,
        path: "text.footer.style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 31,
        path: "text.footer.padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[1,1,1,1]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 32,
        path: "text.markup",
        schema_type: "TextMarkup",
        nullable: false,
        default_json: "\"ansi\"",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 33,
        path: "text.emojis",
        schema_type: "bool",
        nullable: true,
        default_json: "null",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 34,
        path: "text.paragraph_linebreaks",
        schema_type: "text",
        nullable: true,
        default_json: "null",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 35,
        path: "errors.panel.border_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"red\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 36,
        path: "errors.panel.box",
        schema_type: "box",
        nullable: true,
        default_json: "\"rounded\"",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 37,
        path: "errors.panel.align",
        schema_type: "align",
        nullable: false,
        default_json: "\"left\"",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 38,
        path: "errors.suggestion_style",
        schema_type: "style",
        nullable: true,
        default_json: "null",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 39,
        path: "errors.suggestion_command_style",
        schema_type: "style",
        nullable: true,
        default_json: "null",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 40,
        path: "errors.message_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 41,
        path: "errors.aborted_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"red\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 42,
        path: "errors.panel.padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[0,0,1,0]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 43,
        path: "errors.suggestion_padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[0,1,0,1]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 44,
        path: "errors.epilogue_padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[0,1,1,1]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 45,
        path: "errors.suggestion",
        schema_type: "text",
        nullable: true,
        default_json: "null",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 46,
        path: "errors.epilogue",
        schema_type: "text",
        nullable: true,
        default_json: "null",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 47,
        path: "errors.show_parameter_source",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 48,
        path: "errors.parameter_source_template",
        schema_type: "template",
        nullable: false,
        default_json: "\" (from {})\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes", "exactly_one_replacement_token"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 49,
        path: "errors.aborted_text",
        schema_type: "text",
        nullable: false,
        default_json: "\"Aborted.\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 50,
        path: "strings.panel_title_template",
        schema_type: "template",
        nullable: false,
        default_json: "\"{}\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes", "exactly_one_replacement_token"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 51,
        path: "strings.deprecated",
        schema_type: "text",
        nullable: false,
        default_json: "\"[deprecated]\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 52,
        path: "strings.deprecated_reason_template",
        schema_type: "template",
        nullable: false,
        default_json: "\"[deprecated: {}]\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes", "exactly_one_replacement_token"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 53,
        path: "strings.default_template",
        schema_type: "template",
        nullable: false,
        default_json: "\"[default: {}]\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes", "exactly_one_replacement_token"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 54,
        path: "strings.environment_template",
        schema_type: "template",
        nullable: false,
        default_json: "\"[env var: {}]\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes", "exactly_one_replacement_token"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 55,
        path: "strings.required_marker",
        schema_type: "text",
        nullable: false,
        default_json: "\"*\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 56,
        path: "strings.required_text",
        schema_type: "text",
        nullable: false,
        default_json: "\"[required]\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 57,
        path: "strings.range_template",
        schema_type: "template",
        nullable: false,
        default_json: "\"[{}]\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes", "exactly_one_replacement_token"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 58,
        path: "strings.appended_metavar_template",
        schema_type: "template",
        nullable: false,
        default_json: "\"({})\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes", "exactly_one_replacement_token"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 59,
        path: "strings.appended_range_template",
        schema_type: "template",
        nullable: false,
        default_json: "\"[range: {}]\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes", "exactly_one_replacement_token"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 60,
        path: "strings.aliases_template",
        schema_type: "template",
        nullable: false,
        default_json: "\"Aliases: {}\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes", "exactly_one_replacement_token"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 61,
        path: "strings.arguments_panel_title",
        schema_type: "text",
        nullable: false,
        default_json: "\"Arguments\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 62,
        path: "strings.options_panel_title",
        schema_type: "text",
        nullable: false,
        default_json: "\"Options\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 63,
        path: "strings.commands_panel_title",
        schema_type: "text",
        nullable: false,
        default_json: "\"Commands\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 64,
        path: "strings.errors_panel_title",
        schema_type: "text",
        nullable: false,
        default_json: "\"Error\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 65,
        path: "strings.list_delimiter",
        schema_type: "text",
        nullable: false,
        default_json: "\",\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 66,
        path: "strings.option_delimiter",
        schema_type: "text",
        nullable: false,
        default_json: "\"/\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 67,
        path: "groups.options",
        schema_type: "list<OptionGroup>",
        nullable: false,
        default_json: "[]",
        limit_json: Some("{\"items\":1024}"),
        validators: &["replace_as_unit", "max_items", "closed_enum_domain"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 68,
        path: "groups.commands",
        schema_type: "list<CommandGroup>",
        nullable: false,
        default_json: "[]",
        limit_json: Some("{\"items\":1024}"),
        validators: &["replace_as_unit", "max_items", "closed_enum_domain"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 69,
        path: "options.styles.long_name",
        schema_type: "style",
        nullable: false,
        default_json: "\"bold cyan\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 70,
        path: "options.styles.negative_long_name",
        schema_type: "style",
        nullable: true,
        default_json: "null",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 71,
        path: "options.styles.short_name",
        schema_type: "style",
        nullable: false,
        default_json: "\"bold green\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 72,
        path: "options.styles.negative_short_name",
        schema_type: "style",
        nullable: true,
        default_json: "null",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 73,
        path: "options.styles.argument_name",
        schema_type: "style",
        nullable: false,
        default_json: "\"bold cyan\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 74,
        path: "options.styles.metavar",
        schema_type: "style",
        nullable: false,
        default_json: "\"bold yellow\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 75,
        path: "options.styles.appended_metavar",
        schema_type: "style",
        nullable: false,
        default_json: "\"dim yellow\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 76,
        path: "options.styles.appended_range",
        schema_type: "style",
        nullable: true,
        default_json: "null",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 77,
        path: "options.styles.help",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 78,
        path: "options.styles.default",
        schema_type: "style",
        nullable: false,
        default_json: "\"dim\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 79,
        path: "options.styles.envvar",
        schema_type: "style",
        nullable: false,
        default_json: "\"dim yellow\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 80,
        path: "options.styles.required_marker",
        schema_type: "style",
        nullable: false,
        default_json: "\"red\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 81,
        path: "options.styles.required_text",
        schema_type: "style",
        nullable: false,
        default_json: "\"dim red\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 82,
        path: "options.panel.border_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"dim\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 83,
        path: "options.panel.box",
        schema_type: "box",
        nullable: false,
        default_json: "\"rounded\"",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 84,
        path: "options.panel.help_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"dim\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 85,
        path: "options.panel.title_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 86,
        path: "options.panel.padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[0,1,0,1]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 87,
        path: "options.panel.style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 88,
        path: "options.panel.align",
        schema_type: "align",
        nullable: false,
        default_json: "\"left\"",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 89,
        path: "options.panel.expand",
        schema_type: "bool",
        nullable: false,
        default_json: "true",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 90,
        path: "options.table.show_lines",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 91,
        path: "options.table.leading",
        schema_type: "u32",
        nullable: false,
        default_json: "0",
        limit_json: Some("{\"maximum\":65535}"),
        validators: &["unsigned_32", "dimension_bound"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 92,
        path: "options.table.pad_edge",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 93,
        path: "options.table.padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[0,1,0,1]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 94,
        path: "options.table.collapse_padding",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 95,
        path: "options.table.expand",
        schema_type: "bool",
        nullable: false,
        default_json: "true",
        limit_json: None,
        validators: &[],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 96,
        path: "options.table.box",
        schema_type: "box",
        nullable: true,
        default_json: "null",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 97,
        path: "options.table.row_styles",
        schema_type: "list<style>",
        nullable: false,
        default_json: "[]",
        limit_json: Some("{\"items\":256}"),
        validators: &["replace_as_unit", "max_items"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 98,
        path: "options.table.border_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"dim\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 99,
        path: "options.table.columns",
        schema_type: "list<OptionColumn>",
        nullable: false,
        default_json: "[\"required\",\"opt-long\",\"opt-short\",\"metavar\",\"help\"]",
        limit_json: Some("{\"items\":4096}"),
        validators: &["replace_as_unit", "max_items", "closed_enum_domain"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 100,
        path: "options.table.help_sections",
        schema_type: "list<OptionHelpSection>",
        nullable: false,
        default_json: "[\"help\",\"deprecated\",\"envvar\",\"default\",\"required\"]",
        limit_json: Some("{\"items\":4096}"),
        validators: &["replace_as_unit", "max_items", "closed_enum_domain"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 101,
        path: "options.prompt.show",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 102,
        path: "options.prompt.normal",
        schema_type: "text",
        nullable: false,
        default_json: "\"[prompt]\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 103,
        path: "options.prompt.confirm",
        schema_type: "text",
        nullable: false,
        default_json: "\"[prompt (confirm)]\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 104,
        path: "options.prompt.hidden",
        schema_type: "text",
        nullable: false,
        default_json: "\"[prompt (hidden)]\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 105,
        path: "options.prompt.confirm_hidden",
        schema_type: "text",
        nullable: false,
        default_json: "\"[prompt (confirm, hidden)]\"",
        limit_json: Some("{\"bytes\":65535}"),
        validators: &["strict_utf8", "max_bytes"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 106,
        path: "options.show_metavars_column",
        schema_type: "bool",
        nullable: true,
        default_json: "null",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 107,
        path: "options.append_metavars_to_help",
        schema_type: "bool",
        nullable: true,
        default_json: "null",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 108,
        path: "commands.styles.name",
        schema_type: "style",
        nullable: false,
        default_json: "\"bold cyan\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 109,
        path: "commands.styles.alias",
        schema_type: "style",
        nullable: false,
        default_json: "\"bold green\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 110,
        path: "commands.styles.help",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 111,
        path: "commands.panel.border_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"dim\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 112,
        path: "commands.panel.box",
        schema_type: "box",
        nullable: false,
        default_json: "\"rounded\"",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 113,
        path: "commands.panel.help_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"dim\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 114,
        path: "commands.panel.title_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 115,
        path: "commands.panel.padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[0,1,0,1]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 116,
        path: "commands.panel.style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 117,
        path: "commands.panel.align",
        schema_type: "align",
        nullable: false,
        default_json: "\"left\"",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 118,
        path: "commands.panel.expand",
        schema_type: "bool",
        nullable: false,
        default_json: "true",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 119,
        path: "commands.table.show_lines",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 120,
        path: "commands.table.leading",
        schema_type: "u32",
        nullable: false,
        default_json: "0",
        limit_json: Some("{\"maximum\":65535}"),
        validators: &["unsigned_32", "dimension_bound"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 121,
        path: "commands.table.pad_edge",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 122,
        path: "commands.table.padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[0,1,0,1]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 123,
        path: "commands.table.collapse_padding",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 124,
        path: "commands.table.expand",
        schema_type: "bool",
        nullable: false,
        default_json: "true",
        limit_json: None,
        validators: &[],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 125,
        path: "commands.table.box",
        schema_type: "box",
        nullable: true,
        default_json: "null",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 126,
        path: "commands.table.row_styles",
        schema_type: "list<style>",
        nullable: false,
        default_json: "[]",
        limit_json: Some("{\"items\":256}"),
        validators: &["replace_as_unit", "max_items"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 127,
        path: "commands.table.border_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"dim\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 128,
        path: "commands.table.column_width_ratio",
        schema_type: "[u32?,u32?]",
        nullable: true,
        default_json: "null",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 129,
        path: "commands.table.columns",
        schema_type: "list<CommandColumn>",
        nullable: false,
        default_json: "[\"name\",\"aliases\",\"help\"]",
        limit_json: Some("{\"items\":4096}"),
        validators: &["replace_as_unit", "max_items", "closed_enum_domain"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 130,
        path: "commands.table.help_sections",
        schema_type: "list<CommandHelpSection>",
        nullable: false,
        default_json: "[\"help\",\"deprecated\"]",
        limit_json: Some("{\"items\":4096}"),
        validators: &["replace_as_unit", "max_items", "closed_enum_domain"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 131,
        path: "commands.show",
        schema_type: "bool",
        nullable: true,
        default_json: "null",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 132,
        path: "commands.use_short_help",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 133,
        path: "commands.show_aliases_in_help_text",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 134,
        path: "arguments.show",
        schema_type: "bool",
        nullable: true,
        default_json: "null",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 135,
        path: "arguments.panel.box",
        schema_type: "box",
        nullable: false,
        default_json: "\"rounded\"",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 136,
        path: "arguments.panel.border_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"dim\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 137,
        path: "arguments.panel.title_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 138,
        path: "arguments.panel.style",
        schema_type: "style",
        nullable: false,
        default_json: "\"\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 139,
        path: "arguments.panel.padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[0,1,0,1]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "format",
    },
    RichClickConfigFieldInfo {
        id: 140,
        path: "arguments.panel.align",
        schema_type: "align",
        nullable: false,
        default_json: "\"left\"",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 141,
        path: "arguments.panel.expand",
        schema_type: "bool",
        nullable: false,
        default_json: "true",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 142,
        path: "arguments.table.show_lines",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 143,
        path: "arguments.table.leading",
        schema_type: "u32",
        nullable: false,
        default_json: "0",
        limit_json: Some("{\"maximum\":65535}"),
        validators: &["unsigned_32", "dimension_bound"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 144,
        path: "arguments.table.pad_edge",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 145,
        path: "arguments.table.padding",
        schema_type: "padding",
        nullable: false,
        default_json: "[0,2,0,2]",
        limit_json: Some("{\"axes\":4,\"maximum\":65535}"),
        validators: &["four_axis", "dimension_bound"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 146,
        path: "arguments.table.collapse_padding",
        schema_type: "bool",
        nullable: false,
        default_json: "true",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 147,
        path: "arguments.table.expand",
        schema_type: "bool",
        nullable: false,
        default_json: "false",
        limit_json: None,
        validators: &[],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 148,
        path: "arguments.table.box",
        schema_type: "box",
        nullable: true,
        default_json: "null",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 149,
        path: "arguments.table.row_styles",
        schema_type: "list<style>",
        nullable: false,
        default_json: "[]",
        limit_json: Some("{\"items\":256}"),
        validators: &["replace_as_unit", "max_items"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 150,
        path: "arguments.table.border_style",
        schema_type: "style",
        nullable: false,
        default_json: "\"dim\"",
        limit_json: Some("{\"bytes\":4096}"),
        validators: &["strict_utf8", "max_bytes", "rich_style_grammar"],
        preset_owner: "color",
    },
    RichClickConfigFieldInfo {
        id: 151,
        path: "theme.color",
        schema_type: "ColorTheme",
        nullable: false,
        default_json: "\"default\"",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "baseline",
    },
    RichClickConfigFieldInfo {
        id: 152,
        path: "theme.format",
        schema_type: "FormatTheme",
        nullable: false,
        default_json: "\"box\"",
        limit_json: None,
        validators: &["closed_enum_domain"],
        preset_owner: "baseline",
    },
];

pub(crate) const GENERATED_CONFIG_DESCRIPTOR_LAYOUT_COUNT: u32 = 138;
#[cfg(test)]
mod generated_layout_tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};
    #[test]
    fn every_descriptor_layout_matches_the_frozen_64_bit_c_abi() {
        assert_eq!(
            size_of::<*const u8>(),
            8,
            "v1 generated descriptors currently require a 64-bit target"
        );
        assert_eq!(size_of::<RichClickConfigUtf8ViewDescriptor>(), 16);
        assert_eq!(align_of::<RichClickConfigUtf8ViewDescriptor>(), 8);
        assert_eq!(offset_of!(RichClickConfigUtf8ViewDescriptor, data), 0);
        assert_eq!(offset_of!(RichClickConfigUtf8ViewDescriptor, len), 8);
        assert_eq!(size_of::<RichClickConfigPaddingDescriptor>(), 16);
        assert_eq!(align_of::<RichClickConfigPaddingDescriptor>(), 4);
        assert_eq!(offset_of!(RichClickConfigPaddingDescriptor, axes), 0);
        assert_eq!(size_of::<RichClickConfigOptionalU32Descriptor>(), 8);
        assert_eq!(align_of::<RichClickConfigOptionalU32Descriptor>(), 4);
        assert_eq!(offset_of!(RichClickConfigOptionalU32Descriptor, present), 0);
        assert_eq!(
            offset_of!(RichClickConfigOptionalU32Descriptor, reserved_u8),
            1
        );
        assert_eq!(offset_of!(RichClickConfigOptionalU32Descriptor, value), 4);
        assert_eq!(size_of::<RichClickConfigColumnWidthRatioDescriptor>(), 16);
        assert_eq!(align_of::<RichClickConfigColumnWidthRatioDescriptor>(), 4);
        assert_eq!(
            offset_of!(RichClickConfigColumnWidthRatioDescriptor, first),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigColumnWidthRatioDescriptor, second),
            8
        );
        assert_eq!(size_of::<RichClickConfigOptionColumnSliceDescriptor>(), 16);
        assert_eq!(align_of::<RichClickConfigOptionColumnSliceDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigOptionColumnSliceDescriptor, data),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionColumnSliceDescriptor, len),
            8
        );
        assert_eq!(
            size_of::<RichClickConfigOptionHelpSectionSliceDescriptor>(),
            16
        );
        assert_eq!(
            align_of::<RichClickConfigOptionHelpSectionSliceDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionHelpSectionSliceDescriptor, data),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionHelpSectionSliceDescriptor, len),
            8
        );
        assert_eq!(size_of::<RichClickConfigCommandColumnSliceDescriptor>(), 16);
        assert_eq!(align_of::<RichClickConfigCommandColumnSliceDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigCommandColumnSliceDescriptor, data),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandColumnSliceDescriptor, len),
            8
        );
        assert_eq!(
            size_of::<RichClickConfigCommandHelpSectionSliceDescriptor>(),
            16
        );
        assert_eq!(
            align_of::<RichClickConfigCommandHelpSectionSliceDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandHelpSectionSliceDescriptor, data),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandHelpSectionSliceDescriptor, len),
            8
        );
        assert_eq!(size_of::<RichClickConfigStyleSliceDescriptor>(), 16);
        assert_eq!(align_of::<RichClickConfigStyleSliceDescriptor>(), 8);
        assert_eq!(offset_of!(RichClickConfigStyleSliceDescriptor, data), 0);
        assert_eq!(offset_of!(RichClickConfigStyleSliceDescriptor, len), 8);
        assert_eq!(size_of::<RichClickConfigU64SliceDescriptor>(), 16);
        assert_eq!(align_of::<RichClickConfigU64SliceDescriptor>(), 8);
        assert_eq!(offset_of!(RichClickConfigU64SliceDescriptor, data), 0);
        assert_eq!(offset_of!(RichClickConfigU64SliceDescriptor, len), 8);
        assert_eq!(size_of::<RichClickConfigOptionGroupSliceDescriptor>(), 16);
        assert_eq!(align_of::<RichClickConfigOptionGroupSliceDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupSliceDescriptor, data),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupSliceDescriptor, len),
            8
        );
        assert_eq!(size_of::<RichClickConfigCommandGroupSliceDescriptor>(), 16);
        assert_eq!(align_of::<RichClickConfigCommandGroupSliceDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupSliceDescriptor, data),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupSliceDescriptor, len),
            8
        );
        assert_eq!(size_of::<RichClickConfigOptionalUtf8ViewDescriptor>(), 40);
        assert_eq!(align_of::<RichClickConfigOptionalUtf8ViewDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigOptionalUtf8ViewDescriptor, present),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalUtf8ViewDescriptor, reserved_u8),
            1
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalUtf8ViewDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalUtf8ViewDescriptor, reserved),
            24
        );
        assert_eq!(size_of::<RichClickConfigOptionalBoolDescriptor>(), 32);
        assert_eq!(align_of::<RichClickConfigOptionalBoolDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigOptionalBoolDescriptor, present),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalBoolDescriptor, reserved_u8),
            1
        );
        assert_eq!(offset_of!(RichClickConfigOptionalBoolDescriptor, value), 8);
        assert_eq!(
            offset_of!(RichClickConfigOptionalBoolDescriptor, reserved),
            16
        );
        assert_eq!(size_of::<RichClickConfigOptionGroupDescriptor>(), 264);
        assert_eq!(align_of::<RichClickConfigOptionGroupDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupDescriptor, abi_size),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionGroupDescriptor,
                command_graph_fingerprint
            ),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupDescriptor, target_command_id),
            40
        );
        assert_eq!(offset_of!(RichClickConfigOptionGroupDescriptor, name), 48);
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupDescriptor, item_ids),
            64
        );
        assert_eq!(offset_of!(RichClickConfigOptionGroupDescriptor, help), 80);
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupDescriptor, inline_help_in_title),
            120
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupDescriptor, title_style),
            152
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupDescriptor, help_style),
            192
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupDescriptor, reserved),
            232
        );
        assert_eq!(size_of::<RichClickConfigCommandGroupDescriptor>(), 264);
        assert_eq!(align_of::<RichClickConfigCommandGroupDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupDescriptor, abi_size),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandGroupDescriptor,
                command_graph_fingerprint
            ),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupDescriptor, target_command_id),
            40
        );
        assert_eq!(offset_of!(RichClickConfigCommandGroupDescriptor, name), 48);
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupDescriptor, item_ids),
            64
        );
        assert_eq!(offset_of!(RichClickConfigCommandGroupDescriptor, help), 80);
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupDescriptor, inline_help_in_title),
            120
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupDescriptor, title_style),
            152
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupDescriptor, help_style),
            192
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupDescriptor, reserved),
            232
        );
        assert_eq!(size_of::<RichClickConfigBoolInputCellDescriptor>(), 32);
        assert_eq!(align_of::<RichClickConfigBoolInputCellDescriptor>(), 8);
        assert_eq!(offset_of!(RichClickConfigBoolInputCellDescriptor, state), 0);
        assert_eq!(
            offset_of!(RichClickConfigBoolInputCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(offset_of!(RichClickConfigBoolInputCellDescriptor, value), 8);
        assert_eq!(
            offset_of!(RichClickConfigBoolInputCellDescriptor, reserved),
            16
        );
        assert_eq!(size_of::<RichClickConfigBoolPatchCellDescriptor>(), 32);
        assert_eq!(align_of::<RichClickConfigBoolPatchCellDescriptor>(), 8);
        assert_eq!(offset_of!(RichClickConfigBoolPatchCellDescriptor, state), 0);
        assert_eq!(
            offset_of!(RichClickConfigBoolPatchCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(offset_of!(RichClickConfigBoolPatchCellDescriptor, value), 8);
        assert_eq!(
            offset_of!(RichClickConfigBoolPatchCellDescriptor, reserved),
            16
        );
        assert_eq!(size_of::<RichClickConfigU32InputCellDescriptor>(), 32);
        assert_eq!(align_of::<RichClickConfigU32InputCellDescriptor>(), 8);
        assert_eq!(offset_of!(RichClickConfigU32InputCellDescriptor, state), 0);
        assert_eq!(
            offset_of!(RichClickConfigU32InputCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(offset_of!(RichClickConfigU32InputCellDescriptor, value), 8);
        assert_eq!(
            offset_of!(RichClickConfigU32InputCellDescriptor, reserved),
            16
        );
        assert_eq!(size_of::<RichClickConfigU32PatchCellDescriptor>(), 32);
        assert_eq!(align_of::<RichClickConfigU32PatchCellDescriptor>(), 8);
        assert_eq!(offset_of!(RichClickConfigU32PatchCellDescriptor, state), 0);
        assert_eq!(
            offset_of!(RichClickConfigU32PatchCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(offset_of!(RichClickConfigU32PatchCellDescriptor, value), 8);
        assert_eq!(
            offset_of!(RichClickConfigU32PatchCellDescriptor, reserved),
            16
        );
        assert_eq!(size_of::<RichClickConfigTextInputCellDescriptor>(), 40);
        assert_eq!(align_of::<RichClickConfigTextInputCellDescriptor>(), 8);
        assert_eq!(offset_of!(RichClickConfigTextInputCellDescriptor, state), 0);
        assert_eq!(
            offset_of!(RichClickConfigTextInputCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(offset_of!(RichClickConfigTextInputCellDescriptor, value), 8);
        assert_eq!(
            offset_of!(RichClickConfigTextInputCellDescriptor, reserved),
            24
        );
        assert_eq!(size_of::<RichClickConfigTextPatchCellDescriptor>(), 40);
        assert_eq!(align_of::<RichClickConfigTextPatchCellDescriptor>(), 8);
        assert_eq!(offset_of!(RichClickConfigTextPatchCellDescriptor, state), 0);
        assert_eq!(
            offset_of!(RichClickConfigTextPatchCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(offset_of!(RichClickConfigTextPatchCellDescriptor, value), 8);
        assert_eq!(
            offset_of!(RichClickConfigTextPatchCellDescriptor, reserved),
            24
        );
        assert_eq!(size_of::<RichClickConfigStyleInputCellDescriptor>(), 40);
        assert_eq!(align_of::<RichClickConfigStyleInputCellDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigStyleInputCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigStyleInputCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigStyleInputCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigStyleInputCellDescriptor, reserved),
            24
        );
        assert_eq!(size_of::<RichClickConfigStylePatchCellDescriptor>(), 40);
        assert_eq!(align_of::<RichClickConfigStylePatchCellDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigStylePatchCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigStylePatchCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigStylePatchCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigStylePatchCellDescriptor, reserved),
            24
        );
        assert_eq!(size_of::<RichClickConfigTemplateInputCellDescriptor>(), 40);
        assert_eq!(align_of::<RichClickConfigTemplateInputCellDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigTemplateInputCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigTemplateInputCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigTemplateInputCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigTemplateInputCellDescriptor, reserved),
            24
        );
        assert_eq!(size_of::<RichClickConfigTemplatePatchCellDescriptor>(), 40);
        assert_eq!(align_of::<RichClickConfigTemplatePatchCellDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigTemplatePatchCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigTemplatePatchCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigTemplatePatchCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigTemplatePatchCellDescriptor, reserved),
            24
        );
        assert_eq!(size_of::<RichClickConfigPaddingInputCellDescriptor>(), 40);
        assert_eq!(align_of::<RichClickConfigPaddingInputCellDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigPaddingInputCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigPaddingInputCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigPaddingInputCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigPaddingInputCellDescriptor, reserved),
            24
        );
        assert_eq!(size_of::<RichClickConfigPaddingPatchCellDescriptor>(), 40);
        assert_eq!(align_of::<RichClickConfigPaddingPatchCellDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigPaddingPatchCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigPaddingPatchCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigPaddingPatchCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigPaddingPatchCellDescriptor, reserved),
            24
        );
        assert_eq!(size_of::<RichClickConfigBoxKindInputCellDescriptor>(), 32);
        assert_eq!(align_of::<RichClickConfigBoxKindInputCellDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigBoxKindInputCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigBoxKindInputCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigBoxKindInputCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigBoxKindInputCellDescriptor, reserved),
            16
        );
        assert_eq!(size_of::<RichClickConfigBoxKindPatchCellDescriptor>(), 32);
        assert_eq!(align_of::<RichClickConfigBoxKindPatchCellDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigBoxKindPatchCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigBoxKindPatchCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigBoxKindPatchCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigBoxKindPatchCellDescriptor, reserved),
            16
        );
        assert_eq!(size_of::<RichClickConfigAlignInputCellDescriptor>(), 32);
        assert_eq!(align_of::<RichClickConfigAlignInputCellDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigAlignInputCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigAlignInputCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigAlignInputCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigAlignInputCellDescriptor, reserved),
            16
        );
        assert_eq!(size_of::<RichClickConfigAlignPatchCellDescriptor>(), 32);
        assert_eq!(align_of::<RichClickConfigAlignPatchCellDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigAlignPatchCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigAlignPatchCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigAlignPatchCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigAlignPatchCellDescriptor, reserved),
            16
        );
        assert_eq!(
            size_of::<RichClickConfigColorSystemModeInputCellDescriptor>(),
            32
        );
        assert_eq!(
            align_of::<RichClickConfigColorSystemModeInputCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigColorSystemModeInputCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigColorSystemModeInputCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigColorSystemModeInputCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigColorSystemModeInputCellDescriptor, reserved),
            16
        );
        assert_eq!(
            size_of::<RichClickConfigColorSystemModePatchCellDescriptor>(),
            32
        );
        assert_eq!(
            align_of::<RichClickConfigColorSystemModePatchCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigColorSystemModePatchCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigColorSystemModePatchCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigColorSystemModePatchCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigColorSystemModePatchCellDescriptor, reserved),
            16
        );
        assert_eq!(
            size_of::<RichClickConfigTextMarkupInputCellDescriptor>(),
            32
        );
        assert_eq!(
            align_of::<RichClickConfigTextMarkupInputCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigTextMarkupInputCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigTextMarkupInputCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigTextMarkupInputCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigTextMarkupInputCellDescriptor, reserved),
            16
        );
        assert_eq!(
            size_of::<RichClickConfigTextMarkupPatchCellDescriptor>(),
            32
        );
        assert_eq!(
            align_of::<RichClickConfigTextMarkupPatchCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigTextMarkupPatchCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigTextMarkupPatchCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigTextMarkupPatchCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigTextMarkupPatchCellDescriptor, reserved),
            16
        );
        assert_eq!(
            size_of::<RichClickConfigOptionColumnListInputCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigOptionColumnListInputCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionColumnListInputCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionColumnListInputCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionColumnListInputCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionColumnListInputCellDescriptor, reserved),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigOptionColumnListPatchCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigOptionColumnListPatchCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionColumnListPatchCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionColumnListPatchCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionColumnListPatchCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionColumnListPatchCellDescriptor, reserved),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigOptionHelpSectionListInputCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigOptionHelpSectionListInputCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionHelpSectionListInputCellDescriptor,
                state
            ),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionHelpSectionListInputCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionHelpSectionListInputCellDescriptor,
                value
            ),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionHelpSectionListInputCellDescriptor,
                reserved
            ),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigOptionHelpSectionListPatchCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigOptionHelpSectionListPatchCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionHelpSectionListPatchCellDescriptor,
                state
            ),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionHelpSectionListPatchCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionHelpSectionListPatchCellDescriptor,
                value
            ),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionHelpSectionListPatchCellDescriptor,
                reserved
            ),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigCommandColumnListInputCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigCommandColumnListInputCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandColumnListInputCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandColumnListInputCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandColumnListInputCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandColumnListInputCellDescriptor,
                reserved
            ),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigCommandColumnListPatchCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigCommandColumnListPatchCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandColumnListPatchCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandColumnListPatchCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandColumnListPatchCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandColumnListPatchCellDescriptor,
                reserved
            ),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigCommandHelpSectionListInputCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigCommandHelpSectionListInputCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandHelpSectionListInputCellDescriptor,
                state
            ),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandHelpSectionListInputCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandHelpSectionListInputCellDescriptor,
                value
            ),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandHelpSectionListInputCellDescriptor,
                reserved
            ),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigCommandHelpSectionListPatchCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigCommandHelpSectionListPatchCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandHelpSectionListPatchCellDescriptor,
                state
            ),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandHelpSectionListPatchCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandHelpSectionListPatchCellDescriptor,
                value
            ),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandHelpSectionListPatchCellDescriptor,
                reserved
            ),
            24
        );
        assert_eq!(size_of::<RichClickConfigStyleListInputCellDescriptor>(), 40);
        assert_eq!(align_of::<RichClickConfigStyleListInputCellDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigStyleListInputCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigStyleListInputCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigStyleListInputCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigStyleListInputCellDescriptor, reserved),
            24
        );
        assert_eq!(size_of::<RichClickConfigStyleListPatchCellDescriptor>(), 40);
        assert_eq!(align_of::<RichClickConfigStyleListPatchCellDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigStyleListPatchCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigStyleListPatchCellDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigStyleListPatchCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigStyleListPatchCellDescriptor, reserved),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigColumnWidthRatioInputCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigColumnWidthRatioInputCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigColumnWidthRatioInputCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigColumnWidthRatioInputCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigColumnWidthRatioInputCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigColumnWidthRatioInputCellDescriptor, reserved),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigColumnWidthRatioPatchCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigColumnWidthRatioPatchCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigColumnWidthRatioPatchCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigColumnWidthRatioPatchCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigColumnWidthRatioPatchCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigColumnWidthRatioPatchCellDescriptor, reserved),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigOptionGroupListInputCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigOptionGroupListInputCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupListInputCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionGroupListInputCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupListInputCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupListInputCellDescriptor, reserved),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigOptionGroupListPatchCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigOptionGroupListPatchCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupListPatchCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionGroupListPatchCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupListPatchCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionGroupListPatchCellDescriptor, reserved),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigCommandGroupListInputCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigCommandGroupListInputCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupListInputCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandGroupListInputCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupListInputCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupListInputCellDescriptor, reserved),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigCommandGroupListPatchCellDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigCommandGroupListPatchCellDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupListPatchCellDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigCommandGroupListPatchCellDescriptor,
                reserved_u32
            ),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupListPatchCellDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigCommandGroupListPatchCellDescriptor, reserved),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigOptionalBoolResolvedDescriptor>(),
            32
        );
        assert_eq!(
            align_of::<RichClickConfigOptionalBoolResolvedDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalBoolResolvedDescriptor, present),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalBoolResolvedDescriptor, reserved_u8),
            1
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalBoolResolvedDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalBoolResolvedDescriptor, reserved),
            16
        );
        assert_eq!(
            size_of::<RichClickConfigOptionalU32ResolvedDescriptor>(),
            32
        );
        assert_eq!(
            align_of::<RichClickConfigOptionalU32ResolvedDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalU32ResolvedDescriptor, present),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalU32ResolvedDescriptor, reserved_u8),
            1
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalU32ResolvedDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalU32ResolvedDescriptor, reserved),
            16
        );
        assert_eq!(
            size_of::<RichClickConfigOptionalTextResolvedDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigOptionalTextResolvedDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalTextResolvedDescriptor, present),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalTextResolvedDescriptor, reserved_u8),
            1
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalTextResolvedDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalTextResolvedDescriptor, reserved),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigOptionalStyleResolvedDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigOptionalStyleResolvedDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalStyleResolvedDescriptor, present),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalStyleResolvedDescriptor, reserved_u8),
            1
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalStyleResolvedDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalStyleResolvedDescriptor, reserved),
            24
        );
        assert_eq!(
            size_of::<RichClickConfigOptionalBoxKindResolvedDescriptor>(),
            32
        );
        assert_eq!(
            align_of::<RichClickConfigOptionalBoxKindResolvedDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalBoxKindResolvedDescriptor, present),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionalBoxKindResolvedDescriptor,
                reserved_u8
            ),
            1
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalBoxKindResolvedDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigOptionalBoxKindResolvedDescriptor, reserved),
            16
        );
        assert_eq!(
            size_of::<RichClickConfigOptionalColumnWidthRatioResolvedDescriptor>(),
            40
        );
        assert_eq!(
            align_of::<RichClickConfigOptionalColumnWidthRatioResolvedDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionalColumnWidthRatioResolvedDescriptor,
                present
            ),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionalColumnWidthRatioResolvedDescriptor,
                reserved_u8
            ),
            1
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionalColumnWidthRatioResolvedDescriptor,
                value
            ),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickConfigOptionalColumnWidthRatioResolvedDescriptor,
                reserved
            ),
            24
        );
        assert_eq!(
            size_of::<RichClickArgumentsPanelConfigInputLedgerDescriptor>(),
            256
        );
        assert_eq!(
            align_of::<RichClickArgumentsPanelConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelConfigInputLedgerDescriptor, align),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsPanelConfigInputLedgerDescriptor,
                border_style
            ),
            32
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelConfigInputLedgerDescriptor, box_kind),
            72
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelConfigInputLedgerDescriptor, expand),
            104
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelConfigInputLedgerDescriptor, padding),
            136
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelConfigInputLedgerDescriptor, style),
            176
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsPanelConfigInputLedgerDescriptor,
                title_style
            ),
            216
        );
        assert_eq!(
            size_of::<RichClickArgumentsTableConfigInputLedgerDescriptor>(),
            312
        );
        assert_eq!(
            align_of::<RichClickArgumentsTableConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsTableConfigInputLedgerDescriptor,
                border_style
            ),
            0
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableConfigInputLedgerDescriptor, box_kind),
            40
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsTableConfigInputLedgerDescriptor,
                collapse_padding
            ),
            72
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableConfigInputLedgerDescriptor, expand),
            104
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableConfigInputLedgerDescriptor, leading),
            136
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableConfigInputLedgerDescriptor, pad_edge),
            168
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableConfigInputLedgerDescriptor, padding),
            200
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsTableConfigInputLedgerDescriptor,
                row_styles
            ),
            240
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsTableConfigInputLedgerDescriptor,
                show_lines
            ),
            280
        );
        assert_eq!(
            size_of::<RichClickArgumentsConfigInputLedgerDescriptor>(),
            600
        );
        assert_eq!(
            align_of::<RichClickArgumentsConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickArgumentsConfigInputLedgerDescriptor, panel),
            0
        );
        assert_eq!(
            offset_of!(RichClickArgumentsConfigInputLedgerDescriptor, show),
            256
        );
        assert_eq!(
            offset_of!(RichClickArgumentsConfigInputLedgerDescriptor, table),
            288
        );
        assert_eq!(
            size_of::<RichClickCommandsPanelConfigInputLedgerDescriptor>(),
            296
        );
        assert_eq!(
            align_of::<RichClickCommandsPanelConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelConfigInputLedgerDescriptor, align),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsPanelConfigInputLedgerDescriptor,
                border_style
            ),
            32
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelConfigInputLedgerDescriptor, box_kind),
            72
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelConfigInputLedgerDescriptor, expand),
            104
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsPanelConfigInputLedgerDescriptor,
                help_style
            ),
            136
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelConfigInputLedgerDescriptor, padding),
            176
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelConfigInputLedgerDescriptor, style),
            216
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsPanelConfigInputLedgerDescriptor,
                title_style
            ),
            256
        );
        assert_eq!(
            size_of::<RichClickCommandsStylesConfigInputLedgerDescriptor>(),
            120
        );
        assert_eq!(
            align_of::<RichClickCommandsStylesConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickCommandsStylesConfigInputLedgerDescriptor, alias),
            0
        );
        assert_eq!(
            offset_of!(RichClickCommandsStylesConfigInputLedgerDescriptor, help),
            40
        );
        assert_eq!(
            offset_of!(RichClickCommandsStylesConfigInputLedgerDescriptor, name),
            80
        );
        assert_eq!(
            size_of::<RichClickCommandsTableConfigInputLedgerDescriptor>(),
            432
        );
        assert_eq!(
            align_of::<RichClickCommandsTableConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsTableConfigInputLedgerDescriptor,
                border_style
            ),
            0
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigInputLedgerDescriptor, box_kind),
            40
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsTableConfigInputLedgerDescriptor,
                collapse_padding
            ),
            72
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsTableConfigInputLedgerDescriptor,
                column_width_ratio
            ),
            104
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigInputLedgerDescriptor, columns),
            144
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigInputLedgerDescriptor, expand),
            184
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsTableConfigInputLedgerDescriptor,
                help_sections
            ),
            216
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigInputLedgerDescriptor, leading),
            256
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigInputLedgerDescriptor, pad_edge),
            288
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigInputLedgerDescriptor, padding),
            320
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsTableConfigInputLedgerDescriptor,
                row_styles
            ),
            360
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsTableConfigInputLedgerDescriptor,
                show_lines
            ),
            400
        );
        assert_eq!(
            size_of::<RichClickCommandsConfigInputLedgerDescriptor>(),
            944
        );
        assert_eq!(
            align_of::<RichClickCommandsConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickCommandsConfigInputLedgerDescriptor, panel),
            0
        );
        assert_eq!(
            offset_of!(RichClickCommandsConfigInputLedgerDescriptor, show),
            296
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsConfigInputLedgerDescriptor,
                show_aliases_in_help_text
            ),
            328
        );
        assert_eq!(
            offset_of!(RichClickCommandsConfigInputLedgerDescriptor, styles),
            360
        );
        assert_eq!(
            offset_of!(RichClickCommandsConfigInputLedgerDescriptor, table),
            480
        );
        assert_eq!(
            offset_of!(RichClickCommandsConfigInputLedgerDescriptor, use_short_help),
            912
        );
        assert_eq!(
            size_of::<RichClickConsoleConfigInputLedgerDescriptor>(),
            128
        );
        assert_eq!(align_of::<RichClickConsoleConfigInputLedgerDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConsoleConfigInputLedgerDescriptor, color_system),
            0
        );
        assert_eq!(
            offset_of!(RichClickConsoleConfigInputLedgerDescriptor, max_width),
            32
        );
        assert_eq!(
            offset_of!(RichClickConsoleConfigInputLedgerDescriptor, terminal_output),
            64
        );
        assert_eq!(
            offset_of!(RichClickConsoleConfigInputLedgerDescriptor, width),
            96
        );
        assert_eq!(
            size_of::<RichClickErrorsPanelConfigInputLedgerDescriptor>(),
            144
        );
        assert_eq!(
            align_of::<RichClickErrorsPanelConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickErrorsPanelConfigInputLedgerDescriptor, align),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickErrorsPanelConfigInputLedgerDescriptor,
                border_style
            ),
            32
        );
        assert_eq!(
            offset_of!(RichClickErrorsPanelConfigInputLedgerDescriptor, box_kind),
            72
        );
        assert_eq!(
            offset_of!(RichClickErrorsPanelConfigInputLedgerDescriptor, padding),
            104
        );
        assert_eq!(size_of::<RichClickErrorsConfigInputLedgerDescriptor>(), 576);
        assert_eq!(align_of::<RichClickErrorsConfigInputLedgerDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickErrorsConfigInputLedgerDescriptor, aborted_style),
            0
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigInputLedgerDescriptor, aborted_text),
            40
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigInputLedgerDescriptor, epilogue),
            80
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigInputLedgerDescriptor, epilogue_padding),
            120
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigInputLedgerDescriptor, message_style),
            160
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigInputLedgerDescriptor, panel),
            200
        );
        assert_eq!(
            offset_of!(
                RichClickErrorsConfigInputLedgerDescriptor,
                parameter_source_template
            ),
            344
        );
        assert_eq!(
            offset_of!(
                RichClickErrorsConfigInputLedgerDescriptor,
                show_parameter_source
            ),
            384
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigInputLedgerDescriptor, suggestion),
            416
        );
        assert_eq!(
            offset_of!(
                RichClickErrorsConfigInputLedgerDescriptor,
                suggestion_command_style
            ),
            456
        );
        assert_eq!(
            offset_of!(
                RichClickErrorsConfigInputLedgerDescriptor,
                suggestion_padding
            ),
            496
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigInputLedgerDescriptor, suggestion_style),
            536
        );
        assert_eq!(size_of::<RichClickGroupsConfigInputLedgerDescriptor>(), 80);
        assert_eq!(align_of::<RichClickGroupsConfigInputLedgerDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickGroupsConfigInputLedgerDescriptor, commands),
            0
        );
        assert_eq!(
            offset_of!(RichClickGroupsConfigInputLedgerDescriptor, options),
            40
        );
        assert_eq!(
            size_of::<RichClickHelpTextConfigInputLedgerDescriptor>(),
            320
        );
        assert_eq!(
            align_of::<RichClickHelpTextConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickHelpTextConfigInputLedgerDescriptor, alias_style),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickHelpTextConfigInputLedgerDescriptor,
                deprecated_padding
            ),
            40
        );
        assert_eq!(
            offset_of!(
                RichClickHelpTextConfigInputLedgerDescriptor,
                deprecated_style
            ),
            80
        );
        assert_eq!(
            offset_of!(
                RichClickHelpTextConfigInputLedgerDescriptor,
                first_line_padding
            ),
            120
        );
        assert_eq!(
            offset_of!(
                RichClickHelpTextConfigInputLedgerDescriptor,
                first_line_style
            ),
            160
        );
        assert_eq!(
            offset_of!(RichClickHelpTextConfigInputLedgerDescriptor, padding),
            200
        );
        assert_eq!(
            offset_of!(RichClickHelpTextConfigInputLedgerDescriptor, padding_style),
            240
        );
        assert_eq!(
            offset_of!(RichClickHelpTextConfigInputLedgerDescriptor, style),
            280
        );
        assert_eq!(size_of::<RichClickLayoutConfigInputLedgerDescriptor>(), 200);
        assert_eq!(align_of::<RichClickLayoutConfigInputLedgerDescriptor>(), 8);
        assert_eq!(
            offset_of!(
                RichClickLayoutConfigInputLedgerDescriptor,
                commands_before_options
            ),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickLayoutConfigInputLedgerDescriptor,
                default_panels_first
            ),
            32
        );
        assert_eq!(
            offset_of!(
                RichClickLayoutConfigInputLedgerDescriptor,
                group_arguments_options
            ),
            64
        );
        assert_eq!(
            offset_of!(
                RichClickLayoutConfigInputLedgerDescriptor,
                inline_panel_help
            ),
            96
        );
        assert_eq!(
            offset_of!(
                RichClickLayoutConfigInputLedgerDescriptor,
                inline_panel_help_delimiter
            ),
            128
        );
        assert_eq!(
            offset_of!(
                RichClickLayoutConfigInputLedgerDescriptor,
                panel_title_padding
            ),
            168
        );
        assert_eq!(
            size_of::<RichClickOptionsPanelConfigInputLedgerDescriptor>(),
            296
        );
        assert_eq!(
            align_of::<RichClickOptionsPanelConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelConfigInputLedgerDescriptor, align),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsPanelConfigInputLedgerDescriptor,
                border_style
            ),
            32
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelConfigInputLedgerDescriptor, box_kind),
            72
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelConfigInputLedgerDescriptor, expand),
            104
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelConfigInputLedgerDescriptor, help_style),
            136
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelConfigInputLedgerDescriptor, padding),
            176
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelConfigInputLedgerDescriptor, style),
            216
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsPanelConfigInputLedgerDescriptor,
                title_style
            ),
            256
        );
        assert_eq!(
            size_of::<RichClickOptionsPromptConfigInputLedgerDescriptor>(),
            192
        );
        assert_eq!(
            align_of::<RichClickOptionsPromptConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickOptionsPromptConfigInputLedgerDescriptor, confirm),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsPromptConfigInputLedgerDescriptor,
                confirm_hidden
            ),
            40
        );
        assert_eq!(
            offset_of!(RichClickOptionsPromptConfigInputLedgerDescriptor, hidden),
            80
        );
        assert_eq!(
            offset_of!(RichClickOptionsPromptConfigInputLedgerDescriptor, normal),
            120
        );
        assert_eq!(
            offset_of!(RichClickOptionsPromptConfigInputLedgerDescriptor, show),
            160
        );
        assert_eq!(
            size_of::<RichClickOptionsStylesConfigInputLedgerDescriptor>(),
            520
        );
        assert_eq!(
            align_of::<RichClickOptionsStylesConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigInputLedgerDescriptor,
                appended_metavar
            ),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigInputLedgerDescriptor,
                appended_range
            ),
            40
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigInputLedgerDescriptor,
                argument_name
            ),
            80
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigInputLedgerDescriptor,
                default_value
            ),
            120
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesConfigInputLedgerDescriptor, envvar),
            160
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesConfigInputLedgerDescriptor, help),
            200
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesConfigInputLedgerDescriptor, long_name),
            240
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesConfigInputLedgerDescriptor, metavar),
            280
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigInputLedgerDescriptor,
                negative_long_name
            ),
            320
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigInputLedgerDescriptor,
                negative_short_name
            ),
            360
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigInputLedgerDescriptor,
                required_marker
            ),
            400
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigInputLedgerDescriptor,
                required_text
            ),
            440
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigInputLedgerDescriptor,
                short_name
            ),
            480
        );
        assert_eq!(
            size_of::<RichClickOptionsTableConfigInputLedgerDescriptor>(),
            392
        );
        assert_eq!(
            align_of::<RichClickOptionsTableConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsTableConfigInputLedgerDescriptor,
                border_style
            ),
            0
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigInputLedgerDescriptor, box_kind),
            40
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsTableConfigInputLedgerDescriptor,
                collapse_padding
            ),
            72
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigInputLedgerDescriptor, columns),
            104
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigInputLedgerDescriptor, expand),
            144
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsTableConfigInputLedgerDescriptor,
                help_sections
            ),
            176
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigInputLedgerDescriptor, leading),
            216
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigInputLedgerDescriptor, pad_edge),
            248
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigInputLedgerDescriptor, padding),
            280
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigInputLedgerDescriptor, row_styles),
            320
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigInputLedgerDescriptor, show_lines),
            360
        );
        assert_eq!(
            size_of::<RichClickOptionsConfigInputLedgerDescriptor>(),
            1464
        );
        assert_eq!(align_of::<RichClickOptionsConfigInputLedgerDescriptor>(), 8);
        assert_eq!(
            offset_of!(
                RichClickOptionsConfigInputLedgerDescriptor,
                append_metavars_to_help
            ),
            0
        );
        assert_eq!(
            offset_of!(RichClickOptionsConfigInputLedgerDescriptor, panel),
            32
        );
        assert_eq!(
            offset_of!(RichClickOptionsConfigInputLedgerDescriptor, prompt),
            328
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsConfigInputLedgerDescriptor,
                show_metavars_column
            ),
            520
        );
        assert_eq!(
            offset_of!(RichClickOptionsConfigInputLedgerDescriptor, styles),
            552
        );
        assert_eq!(
            offset_of!(RichClickOptionsConfigInputLedgerDescriptor, table),
            1072
        );
        assert_eq!(
            size_of::<RichClickStringsConfigInputLedgerDescriptor>(),
            680
        );
        assert_eq!(align_of::<RichClickStringsConfigInputLedgerDescriptor>(), 8);
        assert_eq!(
            offset_of!(
                RichClickStringsConfigInputLedgerDescriptor,
                aliases_template
            ),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigInputLedgerDescriptor,
                appended_metavar_template
            ),
            40
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigInputLedgerDescriptor,
                appended_range_template
            ),
            80
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigInputLedgerDescriptor,
                arguments_panel_title
            ),
            120
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigInputLedgerDescriptor,
                commands_panel_title
            ),
            160
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigInputLedgerDescriptor,
                default_template
            ),
            200
        );
        assert_eq!(
            offset_of!(RichClickStringsConfigInputLedgerDescriptor, deprecated),
            240
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigInputLedgerDescriptor,
                deprecated_reason_template
            ),
            280
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigInputLedgerDescriptor,
                environment_template
            ),
            320
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigInputLedgerDescriptor,
                errors_panel_title
            ),
            360
        );
        assert_eq!(
            offset_of!(RichClickStringsConfigInputLedgerDescriptor, list_delimiter),
            400
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigInputLedgerDescriptor,
                option_delimiter
            ),
            440
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigInputLedgerDescriptor,
                options_panel_title
            ),
            480
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigInputLedgerDescriptor,
                panel_title_template
            ),
            520
        );
        assert_eq!(
            offset_of!(RichClickStringsConfigInputLedgerDescriptor, range_template),
            560
        );
        assert_eq!(
            offset_of!(RichClickStringsConfigInputLedgerDescriptor, required_marker),
            600
        );
        assert_eq!(
            offset_of!(RichClickStringsConfigInputLedgerDescriptor, required_text),
            640
        );
        assert_eq!(
            size_of::<RichClickTextEpilogConfigInputLedgerDescriptor>(),
            120
        );
        assert_eq!(
            align_of::<RichClickTextEpilogConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickTextEpilogConfigInputLedgerDescriptor, padding),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickTextEpilogConfigInputLedgerDescriptor,
                padding_style
            ),
            40
        );
        assert_eq!(
            offset_of!(RichClickTextEpilogConfigInputLedgerDescriptor, style),
            80
        );
        assert_eq!(
            size_of::<RichClickTextFooterConfigInputLedgerDescriptor>(),
            120
        );
        assert_eq!(
            align_of::<RichClickTextFooterConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickTextFooterConfigInputLedgerDescriptor, content),
            0
        );
        assert_eq!(
            offset_of!(RichClickTextFooterConfigInputLedgerDescriptor, padding),
            40
        );
        assert_eq!(
            offset_of!(RichClickTextFooterConfigInputLedgerDescriptor, style),
            80
        );
        assert_eq!(
            size_of::<RichClickTextHeaderConfigInputLedgerDescriptor>(),
            120
        );
        assert_eq!(
            align_of::<RichClickTextHeaderConfigInputLedgerDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickTextHeaderConfigInputLedgerDescriptor, content),
            0
        );
        assert_eq!(
            offset_of!(RichClickTextHeaderConfigInputLedgerDescriptor, padding),
            40
        );
        assert_eq!(
            offset_of!(RichClickTextHeaderConfigInputLedgerDescriptor, style),
            80
        );
        assert_eq!(size_of::<RichClickTextConfigInputLedgerDescriptor>(), 464);
        assert_eq!(align_of::<RichClickTextConfigInputLedgerDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickTextConfigInputLedgerDescriptor, emojis),
            0
        );
        assert_eq!(
            offset_of!(RichClickTextConfigInputLedgerDescriptor, epilog),
            32
        );
        assert_eq!(
            offset_of!(RichClickTextConfigInputLedgerDescriptor, footer),
            152
        );
        assert_eq!(
            offset_of!(RichClickTextConfigInputLedgerDescriptor, header),
            272
        );
        assert_eq!(
            offset_of!(RichClickTextConfigInputLedgerDescriptor, markup),
            392
        );
        assert_eq!(
            offset_of!(
                RichClickTextConfigInputLedgerDescriptor,
                paragraph_linebreaks
            ),
            424
        );
        assert_eq!(size_of::<RichClickUsageConfigInputLedgerDescriptor>(), 160);
        assert_eq!(align_of::<RichClickUsageConfigInputLedgerDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickUsageConfigInputLedgerDescriptor, command_style),
            0
        );
        assert_eq!(
            offset_of!(RichClickUsageConfigInputLedgerDescriptor, padding),
            40
        );
        assert_eq!(
            offset_of!(RichClickUsageConfigInputLedgerDescriptor, padding_style),
            80
        );
        assert_eq!(
            offset_of!(RichClickUsageConfigInputLedgerDescriptor, style),
            120
        );
        assert_eq!(size_of::<RichClickConfigInputLedgerDescriptor>(), 5616);
        assert_eq!(align_of::<RichClickConfigInputLedgerDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigInputLedgerDescriptor, arguments),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigInputLedgerDescriptor, commands),
            600
        );
        assert_eq!(
            offset_of!(RichClickConfigInputLedgerDescriptor, console),
            1544
        );
        assert_eq!(
            offset_of!(RichClickConfigInputLedgerDescriptor, errors),
            1672
        );
        assert_eq!(
            offset_of!(RichClickConfigInputLedgerDescriptor, groups),
            2248
        );
        assert_eq!(
            offset_of!(RichClickConfigInputLedgerDescriptor, help_text),
            2328
        );
        assert_eq!(
            offset_of!(RichClickConfigInputLedgerDescriptor, layout),
            2648
        );
        assert_eq!(
            offset_of!(RichClickConfigInputLedgerDescriptor, options),
            2848
        );
        assert_eq!(
            offset_of!(RichClickConfigInputLedgerDescriptor, strings),
            4312
        );
        assert_eq!(offset_of!(RichClickConfigInputLedgerDescriptor, text), 4992);
        assert_eq!(
            offset_of!(RichClickConfigInputLedgerDescriptor, usage),
            5456
        );
        assert_eq!(
            size_of::<RichClickArgumentsPanelConfigDeltaPatchDescriptor>(),
            256
        );
        assert_eq!(
            align_of::<RichClickArgumentsPanelConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelConfigDeltaPatchDescriptor, align),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsPanelConfigDeltaPatchDescriptor,
                border_style
            ),
            32
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelConfigDeltaPatchDescriptor, box_kind),
            72
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelConfigDeltaPatchDescriptor, expand),
            104
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelConfigDeltaPatchDescriptor, padding),
            136
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelConfigDeltaPatchDescriptor, style),
            176
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsPanelConfigDeltaPatchDescriptor,
                title_style
            ),
            216
        );
        assert_eq!(
            size_of::<RichClickArgumentsTableConfigDeltaPatchDescriptor>(),
            312
        );
        assert_eq!(
            align_of::<RichClickArgumentsTableConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsTableConfigDeltaPatchDescriptor,
                border_style
            ),
            0
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableConfigDeltaPatchDescriptor, box_kind),
            40
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsTableConfigDeltaPatchDescriptor,
                collapse_padding
            ),
            72
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableConfigDeltaPatchDescriptor, expand),
            104
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableConfigDeltaPatchDescriptor, leading),
            136
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableConfigDeltaPatchDescriptor, pad_edge),
            168
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableConfigDeltaPatchDescriptor, padding),
            200
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsTableConfigDeltaPatchDescriptor,
                row_styles
            ),
            240
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsTableConfigDeltaPatchDescriptor,
                show_lines
            ),
            280
        );
        assert_eq!(
            size_of::<RichClickArgumentsConfigDeltaPatchDescriptor>(),
            600
        );
        assert_eq!(
            align_of::<RichClickArgumentsConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickArgumentsConfigDeltaPatchDescriptor, panel),
            0
        );
        assert_eq!(
            offset_of!(RichClickArgumentsConfigDeltaPatchDescriptor, show),
            256
        );
        assert_eq!(
            offset_of!(RichClickArgumentsConfigDeltaPatchDescriptor, table),
            288
        );
        assert_eq!(
            size_of::<RichClickCommandsPanelConfigDeltaPatchDescriptor>(),
            296
        );
        assert_eq!(
            align_of::<RichClickCommandsPanelConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelConfigDeltaPatchDescriptor, align),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsPanelConfigDeltaPatchDescriptor,
                border_style
            ),
            32
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelConfigDeltaPatchDescriptor, box_kind),
            72
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelConfigDeltaPatchDescriptor, expand),
            104
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelConfigDeltaPatchDescriptor, help_style),
            136
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelConfigDeltaPatchDescriptor, padding),
            176
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelConfigDeltaPatchDescriptor, style),
            216
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsPanelConfigDeltaPatchDescriptor,
                title_style
            ),
            256
        );
        assert_eq!(
            size_of::<RichClickCommandsStylesConfigDeltaPatchDescriptor>(),
            120
        );
        assert_eq!(
            align_of::<RichClickCommandsStylesConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickCommandsStylesConfigDeltaPatchDescriptor, alias),
            0
        );
        assert_eq!(
            offset_of!(RichClickCommandsStylesConfigDeltaPatchDescriptor, help),
            40
        );
        assert_eq!(
            offset_of!(RichClickCommandsStylesConfigDeltaPatchDescriptor, name),
            80
        );
        assert_eq!(
            size_of::<RichClickCommandsTableConfigDeltaPatchDescriptor>(),
            432
        );
        assert_eq!(
            align_of::<RichClickCommandsTableConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsTableConfigDeltaPatchDescriptor,
                border_style
            ),
            0
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigDeltaPatchDescriptor, box_kind),
            40
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsTableConfigDeltaPatchDescriptor,
                collapse_padding
            ),
            72
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsTableConfigDeltaPatchDescriptor,
                column_width_ratio
            ),
            104
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigDeltaPatchDescriptor, columns),
            144
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigDeltaPatchDescriptor, expand),
            184
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsTableConfigDeltaPatchDescriptor,
                help_sections
            ),
            216
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigDeltaPatchDescriptor, leading),
            256
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigDeltaPatchDescriptor, pad_edge),
            288
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigDeltaPatchDescriptor, padding),
            320
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigDeltaPatchDescriptor, row_styles),
            360
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableConfigDeltaPatchDescriptor, show_lines),
            400
        );
        assert_eq!(
            size_of::<RichClickCommandsConfigDeltaPatchDescriptor>(),
            944
        );
        assert_eq!(align_of::<RichClickCommandsConfigDeltaPatchDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickCommandsConfigDeltaPatchDescriptor, panel),
            0
        );
        assert_eq!(
            offset_of!(RichClickCommandsConfigDeltaPatchDescriptor, show),
            296
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsConfigDeltaPatchDescriptor,
                show_aliases_in_help_text
            ),
            328
        );
        assert_eq!(
            offset_of!(RichClickCommandsConfigDeltaPatchDescriptor, styles),
            360
        );
        assert_eq!(
            offset_of!(RichClickCommandsConfigDeltaPatchDescriptor, table),
            480
        );
        assert_eq!(
            offset_of!(RichClickCommandsConfigDeltaPatchDescriptor, use_short_help),
            912
        );
        assert_eq!(size_of::<RichClickConsoleConfigDeltaPatchDescriptor>(), 128);
        assert_eq!(align_of::<RichClickConsoleConfigDeltaPatchDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConsoleConfigDeltaPatchDescriptor, color_system),
            0
        );
        assert_eq!(
            offset_of!(RichClickConsoleConfigDeltaPatchDescriptor, max_width),
            32
        );
        assert_eq!(
            offset_of!(RichClickConsoleConfigDeltaPatchDescriptor, terminal_output),
            64
        );
        assert_eq!(
            offset_of!(RichClickConsoleConfigDeltaPatchDescriptor, width),
            96
        );
        assert_eq!(
            size_of::<RichClickErrorsPanelConfigDeltaPatchDescriptor>(),
            144
        );
        assert_eq!(
            align_of::<RichClickErrorsPanelConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickErrorsPanelConfigDeltaPatchDescriptor, align),
            0
        );
        assert_eq!(
            offset_of!(RichClickErrorsPanelConfigDeltaPatchDescriptor, border_style),
            32
        );
        assert_eq!(
            offset_of!(RichClickErrorsPanelConfigDeltaPatchDescriptor, box_kind),
            72
        );
        assert_eq!(
            offset_of!(RichClickErrorsPanelConfigDeltaPatchDescriptor, padding),
            104
        );
        assert_eq!(size_of::<RichClickErrorsConfigDeltaPatchDescriptor>(), 576);
        assert_eq!(align_of::<RichClickErrorsConfigDeltaPatchDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickErrorsConfigDeltaPatchDescriptor, aborted_style),
            0
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigDeltaPatchDescriptor, aborted_text),
            40
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigDeltaPatchDescriptor, epilogue),
            80
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigDeltaPatchDescriptor, epilogue_padding),
            120
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigDeltaPatchDescriptor, message_style),
            160
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigDeltaPatchDescriptor, panel),
            200
        );
        assert_eq!(
            offset_of!(
                RichClickErrorsConfigDeltaPatchDescriptor,
                parameter_source_template
            ),
            344
        );
        assert_eq!(
            offset_of!(
                RichClickErrorsConfigDeltaPatchDescriptor,
                show_parameter_source
            ),
            384
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigDeltaPatchDescriptor, suggestion),
            416
        );
        assert_eq!(
            offset_of!(
                RichClickErrorsConfigDeltaPatchDescriptor,
                suggestion_command_style
            ),
            456
        );
        assert_eq!(
            offset_of!(
                RichClickErrorsConfigDeltaPatchDescriptor,
                suggestion_padding
            ),
            496
        );
        assert_eq!(
            offset_of!(RichClickErrorsConfigDeltaPatchDescriptor, suggestion_style),
            536
        );
        assert_eq!(size_of::<RichClickGroupsConfigDeltaPatchDescriptor>(), 80);
        assert_eq!(align_of::<RichClickGroupsConfigDeltaPatchDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickGroupsConfigDeltaPatchDescriptor, commands),
            0
        );
        assert_eq!(
            offset_of!(RichClickGroupsConfigDeltaPatchDescriptor, options),
            40
        );
        assert_eq!(
            size_of::<RichClickHelpTextConfigDeltaPatchDescriptor>(),
            320
        );
        assert_eq!(align_of::<RichClickHelpTextConfigDeltaPatchDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickHelpTextConfigDeltaPatchDescriptor, alias_style),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickHelpTextConfigDeltaPatchDescriptor,
                deprecated_padding
            ),
            40
        );
        assert_eq!(
            offset_of!(
                RichClickHelpTextConfigDeltaPatchDescriptor,
                deprecated_style
            ),
            80
        );
        assert_eq!(
            offset_of!(
                RichClickHelpTextConfigDeltaPatchDescriptor,
                first_line_padding
            ),
            120
        );
        assert_eq!(
            offset_of!(
                RichClickHelpTextConfigDeltaPatchDescriptor,
                first_line_style
            ),
            160
        );
        assert_eq!(
            offset_of!(RichClickHelpTextConfigDeltaPatchDescriptor, padding),
            200
        );
        assert_eq!(
            offset_of!(RichClickHelpTextConfigDeltaPatchDescriptor, padding_style),
            240
        );
        assert_eq!(
            offset_of!(RichClickHelpTextConfigDeltaPatchDescriptor, style),
            280
        );
        assert_eq!(size_of::<RichClickLayoutConfigDeltaPatchDescriptor>(), 200);
        assert_eq!(align_of::<RichClickLayoutConfigDeltaPatchDescriptor>(), 8);
        assert_eq!(
            offset_of!(
                RichClickLayoutConfigDeltaPatchDescriptor,
                commands_before_options
            ),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickLayoutConfigDeltaPatchDescriptor,
                default_panels_first
            ),
            32
        );
        assert_eq!(
            offset_of!(
                RichClickLayoutConfigDeltaPatchDescriptor,
                group_arguments_options
            ),
            64
        );
        assert_eq!(
            offset_of!(RichClickLayoutConfigDeltaPatchDescriptor, inline_panel_help),
            96
        );
        assert_eq!(
            offset_of!(
                RichClickLayoutConfigDeltaPatchDescriptor,
                inline_panel_help_delimiter
            ),
            128
        );
        assert_eq!(
            offset_of!(
                RichClickLayoutConfigDeltaPatchDescriptor,
                panel_title_padding
            ),
            168
        );
        assert_eq!(
            size_of::<RichClickOptionsPanelConfigDeltaPatchDescriptor>(),
            296
        );
        assert_eq!(
            align_of::<RichClickOptionsPanelConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelConfigDeltaPatchDescriptor, align),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsPanelConfigDeltaPatchDescriptor,
                border_style
            ),
            32
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelConfigDeltaPatchDescriptor, box_kind),
            72
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelConfigDeltaPatchDescriptor, expand),
            104
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelConfigDeltaPatchDescriptor, help_style),
            136
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelConfigDeltaPatchDescriptor, padding),
            176
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelConfigDeltaPatchDescriptor, style),
            216
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelConfigDeltaPatchDescriptor, title_style),
            256
        );
        assert_eq!(
            size_of::<RichClickOptionsPromptConfigDeltaPatchDescriptor>(),
            192
        );
        assert_eq!(
            align_of::<RichClickOptionsPromptConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickOptionsPromptConfigDeltaPatchDescriptor, confirm),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsPromptConfigDeltaPatchDescriptor,
                confirm_hidden
            ),
            40
        );
        assert_eq!(
            offset_of!(RichClickOptionsPromptConfigDeltaPatchDescriptor, hidden),
            80
        );
        assert_eq!(
            offset_of!(RichClickOptionsPromptConfigDeltaPatchDescriptor, normal),
            120
        );
        assert_eq!(
            offset_of!(RichClickOptionsPromptConfigDeltaPatchDescriptor, show),
            160
        );
        assert_eq!(
            size_of::<RichClickOptionsStylesConfigDeltaPatchDescriptor>(),
            520
        );
        assert_eq!(
            align_of::<RichClickOptionsStylesConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigDeltaPatchDescriptor,
                appended_metavar
            ),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigDeltaPatchDescriptor,
                appended_range
            ),
            40
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigDeltaPatchDescriptor,
                argument_name
            ),
            80
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigDeltaPatchDescriptor,
                default_value
            ),
            120
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesConfigDeltaPatchDescriptor, envvar),
            160
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesConfigDeltaPatchDescriptor, help),
            200
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesConfigDeltaPatchDescriptor, long_name),
            240
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesConfigDeltaPatchDescriptor, metavar),
            280
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigDeltaPatchDescriptor,
                negative_long_name
            ),
            320
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigDeltaPatchDescriptor,
                negative_short_name
            ),
            360
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigDeltaPatchDescriptor,
                required_marker
            ),
            400
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesConfigDeltaPatchDescriptor,
                required_text
            ),
            440
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesConfigDeltaPatchDescriptor, short_name),
            480
        );
        assert_eq!(
            size_of::<RichClickOptionsTableConfigDeltaPatchDescriptor>(),
            392
        );
        assert_eq!(
            align_of::<RichClickOptionsTableConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsTableConfigDeltaPatchDescriptor,
                border_style
            ),
            0
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigDeltaPatchDescriptor, box_kind),
            40
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsTableConfigDeltaPatchDescriptor,
                collapse_padding
            ),
            72
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigDeltaPatchDescriptor, columns),
            104
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigDeltaPatchDescriptor, expand),
            144
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsTableConfigDeltaPatchDescriptor,
                help_sections
            ),
            176
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigDeltaPatchDescriptor, leading),
            216
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigDeltaPatchDescriptor, pad_edge),
            248
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigDeltaPatchDescriptor, padding),
            280
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigDeltaPatchDescriptor, row_styles),
            320
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableConfigDeltaPatchDescriptor, show_lines),
            360
        );
        assert_eq!(
            size_of::<RichClickOptionsConfigDeltaPatchDescriptor>(),
            1464
        );
        assert_eq!(align_of::<RichClickOptionsConfigDeltaPatchDescriptor>(), 8);
        assert_eq!(
            offset_of!(
                RichClickOptionsConfigDeltaPatchDescriptor,
                append_metavars_to_help
            ),
            0
        );
        assert_eq!(
            offset_of!(RichClickOptionsConfigDeltaPatchDescriptor, panel),
            32
        );
        assert_eq!(
            offset_of!(RichClickOptionsConfigDeltaPatchDescriptor, prompt),
            328
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsConfigDeltaPatchDescriptor,
                show_metavars_column
            ),
            520
        );
        assert_eq!(
            offset_of!(RichClickOptionsConfigDeltaPatchDescriptor, styles),
            552
        );
        assert_eq!(
            offset_of!(RichClickOptionsConfigDeltaPatchDescriptor, table),
            1072
        );
        assert_eq!(size_of::<RichClickStringsConfigDeltaPatchDescriptor>(), 680);
        assert_eq!(align_of::<RichClickStringsConfigDeltaPatchDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickStringsConfigDeltaPatchDescriptor, aliases_template),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigDeltaPatchDescriptor,
                appended_metavar_template
            ),
            40
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigDeltaPatchDescriptor,
                appended_range_template
            ),
            80
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigDeltaPatchDescriptor,
                arguments_panel_title
            ),
            120
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigDeltaPatchDescriptor,
                commands_panel_title
            ),
            160
        );
        assert_eq!(
            offset_of!(RichClickStringsConfigDeltaPatchDescriptor, default_template),
            200
        );
        assert_eq!(
            offset_of!(RichClickStringsConfigDeltaPatchDescriptor, deprecated),
            240
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigDeltaPatchDescriptor,
                deprecated_reason_template
            ),
            280
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigDeltaPatchDescriptor,
                environment_template
            ),
            320
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigDeltaPatchDescriptor,
                errors_panel_title
            ),
            360
        );
        assert_eq!(
            offset_of!(RichClickStringsConfigDeltaPatchDescriptor, list_delimiter),
            400
        );
        assert_eq!(
            offset_of!(RichClickStringsConfigDeltaPatchDescriptor, option_delimiter),
            440
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigDeltaPatchDescriptor,
                options_panel_title
            ),
            480
        );
        assert_eq!(
            offset_of!(
                RichClickStringsConfigDeltaPatchDescriptor,
                panel_title_template
            ),
            520
        );
        assert_eq!(
            offset_of!(RichClickStringsConfigDeltaPatchDescriptor, range_template),
            560
        );
        assert_eq!(
            offset_of!(RichClickStringsConfigDeltaPatchDescriptor, required_marker),
            600
        );
        assert_eq!(
            offset_of!(RichClickStringsConfigDeltaPatchDescriptor, required_text),
            640
        );
        assert_eq!(
            size_of::<RichClickTextEpilogConfigDeltaPatchDescriptor>(),
            120
        );
        assert_eq!(
            align_of::<RichClickTextEpilogConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickTextEpilogConfigDeltaPatchDescriptor, padding),
            0
        );
        assert_eq!(
            offset_of!(RichClickTextEpilogConfigDeltaPatchDescriptor, padding_style),
            40
        );
        assert_eq!(
            offset_of!(RichClickTextEpilogConfigDeltaPatchDescriptor, style),
            80
        );
        assert_eq!(
            size_of::<RichClickTextFooterConfigDeltaPatchDescriptor>(),
            120
        );
        assert_eq!(
            align_of::<RichClickTextFooterConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickTextFooterConfigDeltaPatchDescriptor, content),
            0
        );
        assert_eq!(
            offset_of!(RichClickTextFooterConfigDeltaPatchDescriptor, padding),
            40
        );
        assert_eq!(
            offset_of!(RichClickTextFooterConfigDeltaPatchDescriptor, style),
            80
        );
        assert_eq!(
            size_of::<RichClickTextHeaderConfigDeltaPatchDescriptor>(),
            120
        );
        assert_eq!(
            align_of::<RichClickTextHeaderConfigDeltaPatchDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickTextHeaderConfigDeltaPatchDescriptor, content),
            0
        );
        assert_eq!(
            offset_of!(RichClickTextHeaderConfigDeltaPatchDescriptor, padding),
            40
        );
        assert_eq!(
            offset_of!(RichClickTextHeaderConfigDeltaPatchDescriptor, style),
            80
        );
        assert_eq!(size_of::<RichClickTextConfigDeltaPatchDescriptor>(), 464);
        assert_eq!(align_of::<RichClickTextConfigDeltaPatchDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickTextConfigDeltaPatchDescriptor, emojis),
            0
        );
        assert_eq!(
            offset_of!(RichClickTextConfigDeltaPatchDescriptor, epilog),
            32
        );
        assert_eq!(
            offset_of!(RichClickTextConfigDeltaPatchDescriptor, footer),
            152
        );
        assert_eq!(
            offset_of!(RichClickTextConfigDeltaPatchDescriptor, header),
            272
        );
        assert_eq!(
            offset_of!(RichClickTextConfigDeltaPatchDescriptor, markup),
            392
        );
        assert_eq!(
            offset_of!(
                RichClickTextConfigDeltaPatchDescriptor,
                paragraph_linebreaks
            ),
            424
        );
        assert_eq!(size_of::<RichClickUsageConfigDeltaPatchDescriptor>(), 160);
        assert_eq!(align_of::<RichClickUsageConfigDeltaPatchDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickUsageConfigDeltaPatchDescriptor, command_style),
            0
        );
        assert_eq!(
            offset_of!(RichClickUsageConfigDeltaPatchDescriptor, padding),
            40
        );
        assert_eq!(
            offset_of!(RichClickUsageConfigDeltaPatchDescriptor, padding_style),
            80
        );
        assert_eq!(
            offset_of!(RichClickUsageConfigDeltaPatchDescriptor, style),
            120
        );
        assert_eq!(size_of::<RichClickConfigDeltaPatchDescriptor>(), 5616);
        assert_eq!(align_of::<RichClickConfigDeltaPatchDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigDeltaPatchDescriptor, arguments),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigDeltaPatchDescriptor, commands),
            600
        );
        assert_eq!(
            offset_of!(RichClickConfigDeltaPatchDescriptor, console),
            1544
        );
        assert_eq!(
            offset_of!(RichClickConfigDeltaPatchDescriptor, errors),
            1672
        );
        assert_eq!(
            offset_of!(RichClickConfigDeltaPatchDescriptor, groups),
            2248
        );
        assert_eq!(
            offset_of!(RichClickConfigDeltaPatchDescriptor, help_text),
            2328
        );
        assert_eq!(
            offset_of!(RichClickConfigDeltaPatchDescriptor, layout),
            2648
        );
        assert_eq!(
            offset_of!(RichClickConfigDeltaPatchDescriptor, options),
            2848
        );
        assert_eq!(
            offset_of!(RichClickConfigDeltaPatchDescriptor, strings),
            4312
        );
        assert_eq!(offset_of!(RichClickConfigDeltaPatchDescriptor, text), 4992);
        assert_eq!(offset_of!(RichClickConfigDeltaPatchDescriptor, usage), 5456);
        assert_eq!(
            size_of::<RichClickArgumentsPanelResolvedConfigDescriptor>(),
            80
        );
        assert_eq!(
            align_of::<RichClickArgumentsPanelResolvedConfigDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelResolvedConfigDescriptor, align),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsPanelResolvedConfigDescriptor,
                border_style
            ),
            8
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelResolvedConfigDescriptor, box_kind),
            24
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelResolvedConfigDescriptor, expand),
            28
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelResolvedConfigDescriptor, padding),
            32
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelResolvedConfigDescriptor, style),
            48
        );
        assert_eq!(
            offset_of!(RichClickArgumentsPanelResolvedConfigDescriptor, title_style),
            64
        );
        assert_eq!(
            size_of::<RichClickArgumentsTableResolvedConfigDescriptor>(),
            104
        );
        assert_eq!(
            align_of::<RichClickArgumentsTableResolvedConfigDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsTableResolvedConfigDescriptor,
                border_style
            ),
            0
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableResolvedConfigDescriptor, box_kind),
            16
        );
        assert_eq!(
            offset_of!(
                RichClickArgumentsTableResolvedConfigDescriptor,
                collapse_padding
            ),
            48
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableResolvedConfigDescriptor, expand),
            49
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableResolvedConfigDescriptor, leading),
            52
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableResolvedConfigDescriptor, pad_edge),
            56
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableResolvedConfigDescriptor, padding),
            60
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableResolvedConfigDescriptor, row_styles),
            80
        );
        assert_eq!(
            offset_of!(RichClickArgumentsTableResolvedConfigDescriptor, show_lines),
            96
        );
        assert_eq!(size_of::<RichClickArgumentsResolvedConfigDescriptor>(), 216);
        assert_eq!(align_of::<RichClickArgumentsResolvedConfigDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickArgumentsResolvedConfigDescriptor, panel),
            0
        );
        assert_eq!(
            offset_of!(RichClickArgumentsResolvedConfigDescriptor, show),
            80
        );
        assert_eq!(
            offset_of!(RichClickArgumentsResolvedConfigDescriptor, table),
            112
        );
        assert_eq!(
            size_of::<RichClickCommandsPanelResolvedConfigDescriptor>(),
            96
        );
        assert_eq!(
            align_of::<RichClickCommandsPanelResolvedConfigDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelResolvedConfigDescriptor, align),
            0
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelResolvedConfigDescriptor, border_style),
            8
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelResolvedConfigDescriptor, box_kind),
            24
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelResolvedConfigDescriptor, expand),
            28
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelResolvedConfigDescriptor, help_style),
            32
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelResolvedConfigDescriptor, padding),
            48
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelResolvedConfigDescriptor, style),
            64
        );
        assert_eq!(
            offset_of!(RichClickCommandsPanelResolvedConfigDescriptor, title_style),
            80
        );
        assert_eq!(
            size_of::<RichClickCommandsStylesResolvedConfigDescriptor>(),
            48
        );
        assert_eq!(
            align_of::<RichClickCommandsStylesResolvedConfigDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickCommandsStylesResolvedConfigDescriptor, alias),
            0
        );
        assert_eq!(
            offset_of!(RichClickCommandsStylesResolvedConfigDescriptor, help),
            16
        );
        assert_eq!(
            offset_of!(RichClickCommandsStylesResolvedConfigDescriptor, name),
            32
        );
        assert_eq!(
            size_of::<RichClickCommandsTableResolvedConfigDescriptor>(),
            184
        );
        assert_eq!(
            align_of::<RichClickCommandsTableResolvedConfigDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableResolvedConfigDescriptor, border_style),
            0
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableResolvedConfigDescriptor, box_kind),
            16
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsTableResolvedConfigDescriptor,
                collapse_padding
            ),
            48
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsTableResolvedConfigDescriptor,
                column_width_ratio
            ),
            56
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableResolvedConfigDescriptor, columns),
            96
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableResolvedConfigDescriptor, expand),
            112
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsTableResolvedConfigDescriptor,
                help_sections
            ),
            120
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableResolvedConfigDescriptor, leading),
            136
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableResolvedConfigDescriptor, pad_edge),
            140
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableResolvedConfigDescriptor, padding),
            144
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableResolvedConfigDescriptor, row_styles),
            160
        );
        assert_eq!(
            offset_of!(RichClickCommandsTableResolvedConfigDescriptor, show_lines),
            176
        );
        assert_eq!(size_of::<RichClickCommandsResolvedConfigDescriptor>(), 376);
        assert_eq!(align_of::<RichClickCommandsResolvedConfigDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickCommandsResolvedConfigDescriptor, panel),
            0
        );
        assert_eq!(
            offset_of!(RichClickCommandsResolvedConfigDescriptor, show),
            96
        );
        assert_eq!(
            offset_of!(
                RichClickCommandsResolvedConfigDescriptor,
                show_aliases_in_help_text
            ),
            128
        );
        assert_eq!(
            offset_of!(RichClickCommandsResolvedConfigDescriptor, styles),
            136
        );
        assert_eq!(
            offset_of!(RichClickCommandsResolvedConfigDescriptor, table),
            184
        );
        assert_eq!(
            offset_of!(RichClickCommandsResolvedConfigDescriptor, use_short_help),
            368
        );
        assert_eq!(size_of::<RichClickConsoleResolvedConfigDescriptor>(), 104);
        assert_eq!(align_of::<RichClickConsoleResolvedConfigDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConsoleResolvedConfigDescriptor, color_system),
            0
        );
        assert_eq!(
            offset_of!(RichClickConsoleResolvedConfigDescriptor, max_width),
            8
        );
        assert_eq!(
            offset_of!(RichClickConsoleResolvedConfigDescriptor, terminal_output),
            40
        );
        assert_eq!(
            offset_of!(RichClickConsoleResolvedConfigDescriptor, width),
            72
        );
        assert_eq!(
            size_of::<RichClickErrorsPanelResolvedConfigDescriptor>(),
            72
        );
        assert_eq!(
            align_of::<RichClickErrorsPanelResolvedConfigDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickErrorsPanelResolvedConfigDescriptor, align),
            0
        );
        assert_eq!(
            offset_of!(RichClickErrorsPanelResolvedConfigDescriptor, border_style),
            8
        );
        assert_eq!(
            offset_of!(RichClickErrorsPanelResolvedConfigDescriptor, box_kind),
            24
        );
        assert_eq!(
            offset_of!(RichClickErrorsPanelResolvedConfigDescriptor, padding),
            56
        );
        assert_eq!(size_of::<RichClickErrorsResolvedConfigDescriptor>(), 336);
        assert_eq!(align_of::<RichClickErrorsResolvedConfigDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickErrorsResolvedConfigDescriptor, aborted_style),
            0
        );
        assert_eq!(
            offset_of!(RichClickErrorsResolvedConfigDescriptor, aborted_text),
            16
        );
        assert_eq!(
            offset_of!(RichClickErrorsResolvedConfigDescriptor, epilogue),
            32
        );
        assert_eq!(
            offset_of!(RichClickErrorsResolvedConfigDescriptor, epilogue_padding),
            72
        );
        assert_eq!(
            offset_of!(RichClickErrorsResolvedConfigDescriptor, message_style),
            88
        );
        assert_eq!(
            offset_of!(RichClickErrorsResolvedConfigDescriptor, panel),
            104
        );
        assert_eq!(
            offset_of!(
                RichClickErrorsResolvedConfigDescriptor,
                parameter_source_template
            ),
            176
        );
        assert_eq!(
            offset_of!(
                RichClickErrorsResolvedConfigDescriptor,
                show_parameter_source
            ),
            192
        );
        assert_eq!(
            offset_of!(RichClickErrorsResolvedConfigDescriptor, suggestion),
            200
        );
        assert_eq!(
            offset_of!(
                RichClickErrorsResolvedConfigDescriptor,
                suggestion_command_style
            ),
            240
        );
        assert_eq!(
            offset_of!(RichClickErrorsResolvedConfigDescriptor, suggestion_padding),
            280
        );
        assert_eq!(
            offset_of!(RichClickErrorsResolvedConfigDescriptor, suggestion_style),
            296
        );
        assert_eq!(size_of::<RichClickGroupsResolvedConfigDescriptor>(), 32);
        assert_eq!(align_of::<RichClickGroupsResolvedConfigDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickGroupsResolvedConfigDescriptor, commands),
            0
        );
        assert_eq!(
            offset_of!(RichClickGroupsResolvedConfigDescriptor, options),
            16
        );
        assert_eq!(size_of::<RichClickHelpTextResolvedConfigDescriptor>(), 152);
        assert_eq!(align_of::<RichClickHelpTextResolvedConfigDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickHelpTextResolvedConfigDescriptor, alias_style),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickHelpTextResolvedConfigDescriptor,
                deprecated_padding
            ),
            40
        );
        assert_eq!(
            offset_of!(RichClickHelpTextResolvedConfigDescriptor, deprecated_style),
            56
        );
        assert_eq!(
            offset_of!(
                RichClickHelpTextResolvedConfigDescriptor,
                first_line_padding
            ),
            72
        );
        assert_eq!(
            offset_of!(RichClickHelpTextResolvedConfigDescriptor, first_line_style),
            88
        );
        assert_eq!(
            offset_of!(RichClickHelpTextResolvedConfigDescriptor, padding),
            104
        );
        assert_eq!(
            offset_of!(RichClickHelpTextResolvedConfigDescriptor, padding_style),
            120
        );
        assert_eq!(
            offset_of!(RichClickHelpTextResolvedConfigDescriptor, style),
            136
        );
        assert_eq!(size_of::<RichClickLayoutResolvedConfigDescriptor>(), 32);
        assert_eq!(align_of::<RichClickLayoutResolvedConfigDescriptor>(), 8);
        assert_eq!(
            offset_of!(
                RichClickLayoutResolvedConfigDescriptor,
                commands_before_options
            ),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickLayoutResolvedConfigDescriptor,
                default_panels_first
            ),
            1
        );
        assert_eq!(
            offset_of!(
                RichClickLayoutResolvedConfigDescriptor,
                group_arguments_options
            ),
            2
        );
        assert_eq!(
            offset_of!(RichClickLayoutResolvedConfigDescriptor, inline_panel_help),
            3
        );
        assert_eq!(
            offset_of!(
                RichClickLayoutResolvedConfigDescriptor,
                inline_panel_help_delimiter
            ),
            8
        );
        assert_eq!(
            offset_of!(RichClickLayoutResolvedConfigDescriptor, panel_title_padding),
            24
        );
        assert_eq!(
            size_of::<RichClickOptionsPanelResolvedConfigDescriptor>(),
            96
        );
        assert_eq!(
            align_of::<RichClickOptionsPanelResolvedConfigDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelResolvedConfigDescriptor, align),
            0
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelResolvedConfigDescriptor, border_style),
            8
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelResolvedConfigDescriptor, box_kind),
            24
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelResolvedConfigDescriptor, expand),
            28
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelResolvedConfigDescriptor, help_style),
            32
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelResolvedConfigDescriptor, padding),
            48
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelResolvedConfigDescriptor, style),
            64
        );
        assert_eq!(
            offset_of!(RichClickOptionsPanelResolvedConfigDescriptor, title_style),
            80
        );
        assert_eq!(
            size_of::<RichClickOptionsPromptResolvedConfigDescriptor>(),
            72
        );
        assert_eq!(
            align_of::<RichClickOptionsPromptResolvedConfigDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickOptionsPromptResolvedConfigDescriptor, confirm),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsPromptResolvedConfigDescriptor,
                confirm_hidden
            ),
            16
        );
        assert_eq!(
            offset_of!(RichClickOptionsPromptResolvedConfigDescriptor, hidden),
            32
        );
        assert_eq!(
            offset_of!(RichClickOptionsPromptResolvedConfigDescriptor, normal),
            48
        );
        assert_eq!(
            offset_of!(RichClickOptionsPromptResolvedConfigDescriptor, show),
            64
        );
        assert_eq!(
            size_of::<RichClickOptionsStylesResolvedConfigDescriptor>(),
            280
        );
        assert_eq!(
            align_of::<RichClickOptionsStylesResolvedConfigDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesResolvedConfigDescriptor,
                appended_metavar
            ),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesResolvedConfigDescriptor,
                appended_range
            ),
            16
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesResolvedConfigDescriptor,
                argument_name
            ),
            56
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesResolvedConfigDescriptor,
                default_value
            ),
            72
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesResolvedConfigDescriptor, envvar),
            88
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesResolvedConfigDescriptor, help),
            104
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesResolvedConfigDescriptor, long_name),
            120
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesResolvedConfigDescriptor, metavar),
            136
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesResolvedConfigDescriptor,
                negative_long_name
            ),
            152
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesResolvedConfigDescriptor,
                negative_short_name
            ),
            192
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesResolvedConfigDescriptor,
                required_marker
            ),
            232
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsStylesResolvedConfigDescriptor,
                required_text
            ),
            248
        );
        assert_eq!(
            offset_of!(RichClickOptionsStylesResolvedConfigDescriptor, short_name),
            264
        );
        assert_eq!(
            size_of::<RichClickOptionsTableResolvedConfigDescriptor>(),
            144
        );
        assert_eq!(
            align_of::<RichClickOptionsTableResolvedConfigDescriptor>(),
            8
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableResolvedConfigDescriptor, border_style),
            0
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableResolvedConfigDescriptor, box_kind),
            16
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsTableResolvedConfigDescriptor,
                collapse_padding
            ),
            48
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableResolvedConfigDescriptor, columns),
            56
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableResolvedConfigDescriptor, expand),
            72
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableResolvedConfigDescriptor, help_sections),
            80
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableResolvedConfigDescriptor, leading),
            96
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableResolvedConfigDescriptor, pad_edge),
            100
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableResolvedConfigDescriptor, padding),
            104
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableResolvedConfigDescriptor, row_styles),
            120
        );
        assert_eq!(
            offset_of!(RichClickOptionsTableResolvedConfigDescriptor, show_lines),
            136
        );
        assert_eq!(size_of::<RichClickOptionsResolvedConfigDescriptor>(), 656);
        assert_eq!(align_of::<RichClickOptionsResolvedConfigDescriptor>(), 8);
        assert_eq!(
            offset_of!(
                RichClickOptionsResolvedConfigDescriptor,
                append_metavars_to_help
            ),
            0
        );
        assert_eq!(
            offset_of!(RichClickOptionsResolvedConfigDescriptor, panel),
            32
        );
        assert_eq!(
            offset_of!(RichClickOptionsResolvedConfigDescriptor, prompt),
            128
        );
        assert_eq!(
            offset_of!(
                RichClickOptionsResolvedConfigDescriptor,
                show_metavars_column
            ),
            200
        );
        assert_eq!(
            offset_of!(RichClickOptionsResolvedConfigDescriptor, styles),
            232
        );
        assert_eq!(
            offset_of!(RichClickOptionsResolvedConfigDescriptor, table),
            512
        );
        assert_eq!(size_of::<RichClickStringsResolvedConfigDescriptor>(), 272);
        assert_eq!(align_of::<RichClickStringsResolvedConfigDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickStringsResolvedConfigDescriptor, aliases_template),
            0
        );
        assert_eq!(
            offset_of!(
                RichClickStringsResolvedConfigDescriptor,
                appended_metavar_template
            ),
            16
        );
        assert_eq!(
            offset_of!(
                RichClickStringsResolvedConfigDescriptor,
                appended_range_template
            ),
            32
        );
        assert_eq!(
            offset_of!(
                RichClickStringsResolvedConfigDescriptor,
                arguments_panel_title
            ),
            48
        );
        assert_eq!(
            offset_of!(
                RichClickStringsResolvedConfigDescriptor,
                commands_panel_title
            ),
            64
        );
        assert_eq!(
            offset_of!(RichClickStringsResolvedConfigDescriptor, default_template),
            80
        );
        assert_eq!(
            offset_of!(RichClickStringsResolvedConfigDescriptor, deprecated),
            96
        );
        assert_eq!(
            offset_of!(
                RichClickStringsResolvedConfigDescriptor,
                deprecated_reason_template
            ),
            112
        );
        assert_eq!(
            offset_of!(
                RichClickStringsResolvedConfigDescriptor,
                environment_template
            ),
            128
        );
        assert_eq!(
            offset_of!(RichClickStringsResolvedConfigDescriptor, errors_panel_title),
            144
        );
        assert_eq!(
            offset_of!(RichClickStringsResolvedConfigDescriptor, list_delimiter),
            160
        );
        assert_eq!(
            offset_of!(RichClickStringsResolvedConfigDescriptor, option_delimiter),
            176
        );
        assert_eq!(
            offset_of!(
                RichClickStringsResolvedConfigDescriptor,
                options_panel_title
            ),
            192
        );
        assert_eq!(
            offset_of!(
                RichClickStringsResolvedConfigDescriptor,
                panel_title_template
            ),
            208
        );
        assert_eq!(
            offset_of!(RichClickStringsResolvedConfigDescriptor, range_template),
            224
        );
        assert_eq!(
            offset_of!(RichClickStringsResolvedConfigDescriptor, required_marker),
            240
        );
        assert_eq!(
            offset_of!(RichClickStringsResolvedConfigDescriptor, required_text),
            256
        );
        assert_eq!(size_of::<RichClickTextEpilogResolvedConfigDescriptor>(), 48);
        assert_eq!(align_of::<RichClickTextEpilogResolvedConfigDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickTextEpilogResolvedConfigDescriptor, padding),
            0
        );
        assert_eq!(
            offset_of!(RichClickTextEpilogResolvedConfigDescriptor, padding_style),
            16
        );
        assert_eq!(
            offset_of!(RichClickTextEpilogResolvedConfigDescriptor, style),
            32
        );
        assert_eq!(size_of::<RichClickTextFooterResolvedConfigDescriptor>(), 72);
        assert_eq!(align_of::<RichClickTextFooterResolvedConfigDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickTextFooterResolvedConfigDescriptor, content),
            0
        );
        assert_eq!(
            offset_of!(RichClickTextFooterResolvedConfigDescriptor, padding),
            40
        );
        assert_eq!(
            offset_of!(RichClickTextFooterResolvedConfigDescriptor, style),
            56
        );
        assert_eq!(size_of::<RichClickTextHeaderResolvedConfigDescriptor>(), 72);
        assert_eq!(align_of::<RichClickTextHeaderResolvedConfigDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickTextHeaderResolvedConfigDescriptor, content),
            0
        );
        assert_eq!(
            offset_of!(RichClickTextHeaderResolvedConfigDescriptor, padding),
            40
        );
        assert_eq!(
            offset_of!(RichClickTextHeaderResolvedConfigDescriptor, style),
            56
        );
        assert_eq!(size_of::<RichClickTextResolvedConfigDescriptor>(), 272);
        assert_eq!(align_of::<RichClickTextResolvedConfigDescriptor>(), 8);
        assert_eq!(offset_of!(RichClickTextResolvedConfigDescriptor, emojis), 0);
        assert_eq!(
            offset_of!(RichClickTextResolvedConfigDescriptor, epilog),
            32
        );
        assert_eq!(
            offset_of!(RichClickTextResolvedConfigDescriptor, footer),
            80
        );
        assert_eq!(
            offset_of!(RichClickTextResolvedConfigDescriptor, header),
            152
        );
        assert_eq!(
            offset_of!(RichClickTextResolvedConfigDescriptor, markup),
            224
        );
        assert_eq!(
            offset_of!(RichClickTextResolvedConfigDescriptor, paragraph_linebreaks),
            232
        );
        assert_eq!(size_of::<RichClickUsageResolvedConfigDescriptor>(), 64);
        assert_eq!(align_of::<RichClickUsageResolvedConfigDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickUsageResolvedConfigDescriptor, command_style),
            0
        );
        assert_eq!(
            offset_of!(RichClickUsageResolvedConfigDescriptor, padding),
            16
        );
        assert_eq!(
            offset_of!(RichClickUsageResolvedConfigDescriptor, padding_style),
            32
        );
        assert_eq!(
            offset_of!(RichClickUsageResolvedConfigDescriptor, style),
            48
        );
        assert_eq!(size_of::<RichClickResolvedConfigFieldsDescriptor>(), 2512);
        assert_eq!(align_of::<RichClickResolvedConfigFieldsDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickResolvedConfigFieldsDescriptor, arguments),
            0
        );
        assert_eq!(
            offset_of!(RichClickResolvedConfigFieldsDescriptor, commands),
            216
        );
        assert_eq!(
            offset_of!(RichClickResolvedConfigFieldsDescriptor, console),
            592
        );
        assert_eq!(
            offset_of!(RichClickResolvedConfigFieldsDescriptor, errors),
            696
        );
        assert_eq!(
            offset_of!(RichClickResolvedConfigFieldsDescriptor, groups),
            1032
        );
        assert_eq!(
            offset_of!(RichClickResolvedConfigFieldsDescriptor, help_text),
            1064
        );
        assert_eq!(
            offset_of!(RichClickResolvedConfigFieldsDescriptor, layout),
            1216
        );
        assert_eq!(
            offset_of!(RichClickResolvedConfigFieldsDescriptor, options),
            1248
        );
        assert_eq!(
            offset_of!(RichClickResolvedConfigFieldsDescriptor, strings),
            1904
        );
        assert_eq!(
            offset_of!(RichClickResolvedConfigFieldsDescriptor, text),
            2176
        );
        assert_eq!(
            offset_of!(RichClickResolvedConfigFieldsDescriptor, usage),
            2448
        );
        assert_eq!(size_of::<RichClickConfigThemePresetDescriptor>(), 8);
        assert_eq!(align_of::<RichClickConfigThemePresetDescriptor>(), 4);
        assert_eq!(offset_of!(RichClickConfigThemePresetDescriptor, color), 0);
        assert_eq!(offset_of!(RichClickConfigThemePresetDescriptor, format), 4);
        assert_eq!(size_of::<RichClickConfigThemePresetPatchDescriptor>(), 32);
        assert_eq!(align_of::<RichClickConfigThemePresetPatchDescriptor>(), 8);
        assert_eq!(
            offset_of!(RichClickConfigThemePresetPatchDescriptor, state),
            0
        );
        assert_eq!(
            offset_of!(RichClickConfigThemePresetPatchDescriptor, reserved_u32),
            4
        );
        assert_eq!(
            offset_of!(RichClickConfigThemePresetPatchDescriptor, value),
            8
        );
        assert_eq!(
            offset_of!(RichClickConfigThemePresetPatchDescriptor, reserved),
            16
        );
        assert_eq!(size_of::<RichClickConfigInputDescriptor>(), 5664);
        assert_eq!(align_of::<RichClickConfigInputDescriptor>(), 8);
        assert_eq!(offset_of!(RichClickConfigInputDescriptor, abi_size), 0);
        assert_eq!(offset_of!(RichClickConfigInputDescriptor, schema_major), 4);
        assert_eq!(offset_of!(RichClickConfigInputDescriptor, schema_minor), 6);
        assert_eq!(offset_of!(RichClickConfigInputDescriptor, reserved), 8);
        assert_eq!(offset_of!(RichClickConfigInputDescriptor, theme_preset), 40);
        assert_eq!(offset_of!(RichClickConfigInputDescriptor, ledger), 48);
        assert_eq!(size_of::<RichClickConfigPatchDescriptor>(), 5688);
        assert_eq!(align_of::<RichClickConfigPatchDescriptor>(), 8);
        assert_eq!(offset_of!(RichClickConfigPatchDescriptor, abi_size), 0);
        assert_eq!(offset_of!(RichClickConfigPatchDescriptor, schema_major), 4);
        assert_eq!(offset_of!(RichClickConfigPatchDescriptor, schema_minor), 6);
        assert_eq!(offset_of!(RichClickConfigPatchDescriptor, reserved), 8);
        assert_eq!(offset_of!(RichClickConfigPatchDescriptor, theme_preset), 40);
        assert_eq!(offset_of!(RichClickConfigPatchDescriptor, patch), 72);
        assert_eq!(size_of::<RichClickResolvedConfigDescriptor>(), 2560);
        assert_eq!(align_of::<RichClickResolvedConfigDescriptor>(), 8);
        assert_eq!(offset_of!(RichClickResolvedConfigDescriptor, abi_size), 0);
        assert_eq!(
            offset_of!(RichClickResolvedConfigDescriptor, schema_major),
            4
        );
        assert_eq!(
            offset_of!(RichClickResolvedConfigDescriptor, schema_minor),
            6
        );
        assert_eq!(offset_of!(RichClickResolvedConfigDescriptor, reserved), 8);
        assert_eq!(
            offset_of!(RichClickResolvedConfigDescriptor, theme_preset),
            40
        );
        assert_eq!(offset_of!(RichClickResolvedConfigDescriptor, resolved), 48);
        assert_eq!(GENERATED_CONFIG_DESCRIPTOR_LAYOUT_COUNT, 138);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventories_are_exact_and_contiguous() {
        assert_eq!(GENERATED_CONFIG_FIELD_COUNT, 152);
        assert_eq!(GENERATED_CONFIG_FIELDS.len(), 152);
        for (index, field) in GENERATED_CONFIG_FIELDS.iter().enumerate() {
            assert_eq!(field.id as u64, index as u64 + 1);
        }
        assert_eq!(
            GENERATED_CONFIG_ENUM_VALUES.len() as u32,
            GENERATED_CONFIG_ENUM_VALUE_COUNT
        );
        let hash = GENERATED_CONFIG_SCHEMA_SHA256_BYTES
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        assert_eq!(hash, GENERATED_CONFIG_SCHEMA_SHA256);
    }
    #[test]
    fn defaults_distinguish_constructor_and_delta_presence() {
        let input = RichClickConfigInputDescriptor::default();
        let patch = RichClickConfigPatchDescriptor::default();
        assert_eq!(
            input.theme_preset.color,
            RICH_CLICK_CONFIG_COLOR_THEME_DEFAULT
        );
        assert_eq!(
            input.theme_preset.format,
            RICH_CLICK_CONFIG_FORMAT_THEME_BOX
        );
        assert_eq!(patch.theme_preset.state, RICH_CLICK_CONFIG_STATE_ABSENT);
        assert_eq!(
            patch.theme_preset.value.color,
            RICH_CLICK_CONFIG_COLOR_THEME_DEFAULT
        );
        assert_eq!(
            patch.theme_preset.value.format,
            RICH_CLICK_CONFIG_FORMAT_THEME_BOX
        );
        assert_eq!(
            input.ledger.console.color_system.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.console.color_system.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.console.max_width.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.console.max_width.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.console.terminal_output.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.console.terminal_output.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.console.width.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.console.width.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.layout.commands_before_options.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.layout.commands_before_options.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.layout.default_panels_first.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.layout.default_panels_first.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.layout.group_arguments_options.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.layout.group_arguments_options.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.layout.inline_panel_help.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.layout.inline_panel_help.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.layout.inline_panel_help_delimiter.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.layout.inline_panel_help_delimiter.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.layout.panel_title_padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.layout.panel_title_padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.usage.style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.usage.style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.usage.command_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.usage.command_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.usage.padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.usage.padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.usage.padding_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.usage.padding_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.text.header.content.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.text.header.content.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.text.header.style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.text.header.style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.text.header.padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.text.header.padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.help_text.first_line_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.help_text.first_line_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.help_text.style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.help_text.style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.help_text.alias_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.help_text.alias_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.help_text.padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.help_text.padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.help_text.padding_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.help_text.padding_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.help_text.deprecated_padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.help_text.deprecated_padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.help_text.first_line_padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.help_text.first_line_padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.help_text.deprecated_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.help_text.deprecated_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.text.epilog.style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.text.epilog.style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.text.epilog.padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.text.epilog.padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.text.epilog.padding_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.text.epilog.padding_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.text.footer.content.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.text.footer.content.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.text.footer.style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.text.footer.style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.text.footer.padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.text.footer.padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.text.markup.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.text.markup.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.text.emojis.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.text.emojis.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.text.paragraph_linebreaks.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.text.paragraph_linebreaks.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.panel.border_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.panel.border_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.panel.box_kind.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.panel.box_kind.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.panel.align.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.panel.align.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.suggestion_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.suggestion_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.suggestion_command_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.suggestion_command_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.message_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.message_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.aborted_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.aborted_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.panel.padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.panel.padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.suggestion_padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.suggestion_padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.epilogue_padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.epilogue_padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.suggestion.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.suggestion.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.epilogue.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.epilogue.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.show_parameter_source.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.show_parameter_source.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.parameter_source_template.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.parameter_source_template.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.errors.aborted_text.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.errors.aborted_text.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.panel_title_template.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.panel_title_template.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.deprecated.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.deprecated.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.deprecated_reason_template.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.deprecated_reason_template.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.default_template.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.default_template.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.environment_template.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.environment_template.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.required_marker.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.required_marker.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.required_text.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.required_text.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.range_template.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.range_template.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.appended_metavar_template.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.appended_metavar_template.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.appended_range_template.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.appended_range_template.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.aliases_template.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.aliases_template.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.arguments_panel_title.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.arguments_panel_title.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.options_panel_title.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.options_panel_title.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.commands_panel_title.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.commands_panel_title.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.errors_panel_title.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.errors_panel_title.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.list_delimiter.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.list_delimiter.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.strings.option_delimiter.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.strings.option_delimiter.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.groups.options.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.groups.options.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.groups.commands.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.groups.commands.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.styles.long_name.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.styles.long_name.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.styles.negative_long_name.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.styles.negative_long_name.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.styles.short_name.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.styles.short_name.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.styles.negative_short_name.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.styles.negative_short_name.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.styles.argument_name.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.styles.argument_name.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.styles.metavar.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.styles.metavar.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.styles.appended_metavar.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.styles.appended_metavar.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.styles.appended_range.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.styles.appended_range.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.styles.help.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.styles.help.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.styles.default_value.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.styles.default_value.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.styles.envvar.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.styles.envvar.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.styles.required_marker.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.styles.required_marker.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.styles.required_text.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.styles.required_text.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.panel.border_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.panel.border_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.panel.box_kind.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.panel.box_kind.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.panel.help_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.panel.help_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.panel.title_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.panel.title_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.panel.padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.panel.padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.panel.style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.panel.style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.panel.align.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.panel.align.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.panel.expand.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.panel.expand.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.table.show_lines.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.table.show_lines.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.table.leading.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.table.leading.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.table.pad_edge.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.table.pad_edge.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.table.padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.table.padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.table.collapse_padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.table.collapse_padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.table.expand.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.table.expand.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.table.box_kind.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.table.box_kind.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.table.row_styles.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.table.row_styles.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.table.border_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.table.border_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.table.columns.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.table.columns.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.table.help_sections.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.table.help_sections.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.prompt.show.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.prompt.show.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.prompt.normal.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.prompt.normal.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.prompt.confirm.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.prompt.confirm.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.prompt.hidden.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.prompt.hidden.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.prompt.confirm_hidden.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.prompt.confirm_hidden.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.show_metavars_column.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.show_metavars_column.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.options.append_metavars_to_help.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.options.append_metavars_to_help.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.styles.name.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.styles.name.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.styles.alias.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.styles.alias.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.styles.help.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.styles.help.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.panel.border_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.panel.border_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.panel.box_kind.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.panel.box_kind.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.panel.help_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.panel.help_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.panel.title_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.panel.title_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.panel.padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.panel.padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.panel.style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.panel.style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.panel.align.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.panel.align.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.panel.expand.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.panel.expand.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.table.show_lines.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.table.show_lines.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.table.leading.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.table.leading.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.table.pad_edge.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.table.pad_edge.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.table.padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.table.padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.table.collapse_padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.table.collapse_padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.table.expand.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.table.expand.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.table.box_kind.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.table.box_kind.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.table.row_styles.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.table.row_styles.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.table.border_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.table.border_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.table.column_width_ratio.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.table.column_width_ratio.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.table.columns.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.table.columns.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.table.help_sections.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.table.help_sections.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.show.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.show.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.use_short_help.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.use_short_help.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.commands.show_aliases_in_help_text.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.commands.show_aliases_in_help_text.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.show.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.show.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.panel.box_kind.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.panel.box_kind.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.panel.border_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.panel.border_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.panel.title_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.panel.title_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.panel.style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.panel.style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.panel.padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.panel.padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.panel.align.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.panel.align.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.panel.expand.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.panel.expand.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.table.show_lines.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.table.show_lines.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.table.leading.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.table.leading.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.table.pad_edge.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.table.pad_edge.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.table.padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.table.padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.table.collapse_padding.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.table.collapse_padding.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.table.expand.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.table.expand.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.table.box_kind.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.table.box_kind.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.table.row_styles.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.table.row_styles.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.ledger.arguments.table.border_style.state,
            RICH_CLICK_CONFIG_STATE_INHERIT
        );
        assert_eq!(
            patch.patch.arguments.table.border_style.state,
            RICH_CLICK_CONFIG_STATE_ABSENT
        );
        assert_eq!(
            input.abi_size,
            size_of::<RichClickConfigInputDescriptor>() as u32
        );
        assert_eq!(
            patch.abi_size,
            size_of::<RichClickConfigPatchDescriptor>() as u32
        );
    }
}
