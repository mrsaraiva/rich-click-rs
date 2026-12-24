//! Standalone C ABI for bounded Rich Click snapshot rendering.

#[cfg(feature = "fault-injection")]
use std::cell::Cell;
use std::collections::HashMap;
use std::mem::{MaybeUninit, align_of, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use rich_click_snapshot_renderer::DecodeErrorCode;
pub(crate) use rich_click_snapshot_renderer::{
    DecodeError, ErrorSnapshot, HelpSnapshot, ParameterKind, ParameterPresentation, Snapshot,
    SnapshotLimits,
};
use sha2::{Digest, Sha256};

#[allow(dead_code)]
mod config_conversion;
#[allow(dead_code)]
mod config_descriptor;
#[allow(dead_code)]
mod config_descriptor_generated;
mod selected_renderer;
#[allow(dead_code)]
mod selected_renderer_v1;
#[allow(dead_code)]
mod v1_config_owners;
#[allow(dead_code)]
mod v1_contract;
#[allow(dead_code)]
mod v1_metadata;
use selected_renderer::{
    AnsiColor, RenderError, RenderFailureCode, RenderOptions, render_selected,
};

// Deliberately pre-v1: the current snapshot has no render request ID/role and
// the renderer has no usage-only or non-default-theme operation.
pub const RICH_CLICK_ABI_MAJOR: u32 = 0;
pub const RICH_CLICK_ABI_MINOR: u32 = 1;
pub const RICH_CLICK_SNAPSHOT_MAJOR: u32 = 1;
pub const RICH_CLICK_SNAPSHOT_MINOR: u32 = 0;

pub const RICH_CLICK_FEATURE_OWNED_BUFFERS: u64 = 1 << 0;
pub const RICH_CLICK_FEATURE_CONFIG_BUILDER: u64 = 1 << 1;
pub const RICH_CLICK_FEATURE_RENDER_HELP: u64 = 1 << 2;
pub const RICH_CLICK_FEATURE_RENDER_ERROR: u64 = 1 << 3;
pub const RICH_CLICK_FEATURE_PLAIN_OUTPUT: u64 = 1 << 4;
pub const RICH_CLICK_FEATURE_ANSI_OUTPUT: u64 = 1 << 5;
pub const RICH_CLICK_FEATURE_STRUCTURED_FAILURES: u64 = 1 << 6;
pub const RICH_CLICK_FEATURE_CONCURRENT_CONFIG: u64 = 1 << 7;
pub const RICH_CLICK_FEATURE_SEMANTIC_PARAMETER_TABLES: u64 = 1 << 8;

pub const RICH_CLICK_MAX_BORROWED_BYTES: u64 = 64 * 1024 * 1024;
pub const RICH_CLICK_MAX_FAILURE_TEXT_BYTES: usize = 1024;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RichClickResult(pub u32);

pub const RICH_CLICK_OK: RichClickResult = RichClickResult(0);
pub const RICH_CLICK_ERROR_NULL_ARGUMENT: RichClickResult = RichClickResult(1);
pub const RICH_CLICK_ERROR_INVALID_ARGUMENT: RichClickResult = RichClickResult(2);
pub const RICH_CLICK_ERROR_INVALID_CONFIG: RichClickResult = RichClickResult(3);
pub const RICH_CLICK_ERROR_SNAPSHOT: RichClickResult = RichClickResult(4);
pub const RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_VERSION: RichClickResult = RichClickResult(5);
pub const RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_FEATURE: RichClickResult = RichClickResult(6);
pub const RICH_CLICK_ERROR_LIMIT_EXCEEDED: RichClickResult = RichClickResult(7);
pub const RICH_CLICK_ERROR_RENDER: RichClickResult = RichClickResult(8);
pub const RICH_CLICK_ERROR_PANIC: RichClickResult = RichClickResult(9);
pub const RICH_CLICK_ERROR_UNSUPPORTED: RichClickResult = RichClickResult(10);
pub const RICH_CLICK_ERROR_INVALID_STATE: RichClickResult = RichClickResult(11);

pub const RICH_CLICK_OUTPUT_PLAIN: u32 = 1;
pub const RICH_CLICK_OUTPUT_ANSI: u32 = 2;
pub const RICH_CLICK_ANSI_STANDARD: u32 = 1;
pub const RICH_CLICK_ANSI_EIGHT_BIT: u32 = 2;
pub const RICH_CLICK_ANSI_TRUE_COLOR: u32 = 3;
pub const RICH_CLICK_THEME_RENDERER_DEFAULT: u32 = 1;
pub const RICH_CLICK_OPERATION_HELP: u32 = 1;
pub const RICH_CLICK_OPERATION_ERROR: u32 = 2;

pub const RICH_CLICK_FAILURE_NONE: u32 = 0;
pub const RICH_CLICK_FAILURE_ARGUMENT: u32 = 1;
pub const RICH_CLICK_FAILURE_CONFIG: u32 = 2;
pub const RICH_CLICK_FAILURE_SNAPSHOT: u32 = 3;
pub const RICH_CLICK_FAILURE_RENDER: u32 = 4;
pub const RICH_CLICK_FAILURE_PANIC: u32 = 5;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RichClickAbiVersion {
    pub abi_major: u32,
    pub abi_minor: u32,
    pub snapshot_major: u32,
    pub snapshot_minor: u32,
    pub feature_flags: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickBytes {
    pub data: *const u8,
    pub len: u64,
}

impl Default for RichClickBytes {
    fn default() -> Self {
        Self {
            data: ptr::null(),
            len: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RichClickBuffer {
    pub data: *mut u8,
    pub len: u64,
    pub receipt: u64,
}

impl Default for RichClickBuffer {
    fn default() -> Self {
        Self {
            data: ptr::null_mut(),
            len: 0,
            receipt: 0,
        }
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct RichClickFailure {
    pub struct_size: u32,
    pub domain: u32,
    pub detail_code: u32,
    pub reserved_u32: u32,
    pub has_snapshot_offset: u8,
    pub reserved_u8: [u8; 7],
    pub snapshot_offset: u64,
    pub field_path: RichClickBuffer,
    pub diagnostic: RichClickBuffer,
}

impl Default for RichClickFailure {
    fn default() -> Self {
        Self {
            struct_size: size_of::<Self>() as u32,
            domain: RICH_CLICK_FAILURE_NONE,
            detail_code: 0,
            reserved_u32: 0,
            has_snapshot_offset: 0,
            reserved_u8: [0; 7],
            snapshot_offset: 0,
            field_path: RichClickBuffer::default(),
            diagnostic: RichClickBuffer::default(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RichClickRenderReceipt {
    pub operation: u32,
    pub output_mode: u32,
    pub input_sha256: [u8; 32],
    pub output_len: u64,
    pub config_fingerprint: u64,
    pub reserved: [u64; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RichClickConfigInput {
    pub struct_size: u32,
    pub width: u32,
    pub height: u32,
    pub output_mode: u32,
    pub ansi_color: u32,
    pub theme: u32,
    pub reserved_u32: [u32; 2],
    pub max_output_bytes: u64,
    pub max_total_bytes: u64,
    pub max_records: u64,
    pub max_fields_per_record: u64,
    pub max_vector_elements: u64,
    pub max_string_bytes: u64,
    pub max_record_depth: u64,
    pub reserved: [u64; 4],
}

impl Default for RichClickConfigInput {
    fn default() -> Self {
        let limits = SnapshotLimits::default();
        let options = RenderOptions::default();
        Self {
            struct_size: size_of::<Self>() as u32,
            width: options.width as u32,
            height: options.height as u32,
            output_mode: RICH_CLICK_OUTPUT_PLAIN,
            ansi_color: RICH_CLICK_ANSI_EIGHT_BIT,
            theme: RICH_CLICK_THEME_RENDERER_DEFAULT,
            reserved_u32: [0; 2],
            max_output_bytes: options.max_output_bytes as u64,
            max_total_bytes: limits.max_total_bytes as u64,
            max_records: limits.max_records as u64,
            max_fields_per_record: limits.max_fields_per_record as u64,
            max_vector_elements: limits.max_vector_elements as u64,
            max_string_bytes: limits.max_string_bytes as u64,
            max_record_depth: limits.max_record_depth as u64,
            reserved: [0; 4],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RichClickAbiLayout {
    pub struct_size: u32,
    pub struct_align: u32,
    pub result_size: u32,
    pub result_align: u32,
    pub abi_version_size: u32,
    pub abi_version_align: u32,
    pub bytes_size: u32,
    pub bytes_align: u32,
    pub buffer_size: u32,
    pub buffer_align: u32,
    pub failure_size: u32,
    pub failure_align: u32,
    pub receipt_size: u32,
    pub receipt_align: u32,
    pub config_input_size: u32,
    pub config_input_align: u32,
    pub bytes_data_offset: u32,
    pub bytes_len_offset: u32,
    pub buffer_data_offset: u32,
    pub buffer_len_offset: u32,
    pub buffer_receipt_offset: u32,
    pub failure_domain_offset: u32,
    pub failure_detail_code_offset: u32,
    pub failure_snapshot_offset_offset: u32,
    pub failure_field_path_offset: u32,
    pub failure_diagnostic_offset: u32,
    pub receipt_input_sha256_offset: u32,
    pub receipt_output_len_offset: u32,
    pub config_input_max_output_bytes_offset: u32,
    pub reserved: [u64; 4],
}

#[derive(Clone, Copy, Debug)]
struct ConfigValues {
    input: RichClickConfigInput,
}

pub struct RichClickConfigBuilder {
    values: ConfigValues,
}

pub struct RichClickConfig {
    values: ConfigValues,
}

struct Allocation {
    bytes: Box<[u8]>,
}

static NEXT_RECEIPT: AtomicU64 = AtomicU64::new(1);
static ALLOCATIONS: OnceLock<Mutex<HashMap<u64, Allocation>>> = OnceLock::new();
#[cfg(feature = "fault-injection")]
thread_local! {
    static TEST_FAULT_STAGE: Cell<u32> = const { Cell::new(0) };
}

fn allocations() -> &'static Mutex<HashMap<u64, Allocation>> {
    ALLOCATIONS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn owned_buffer(bytes: Vec<u8>) -> RichClickBuffer {
    if bytes.is_empty() {
        return RichClickBuffer::default();
    }
    let boxed = bytes.into_boxed_slice();
    let data = boxed.as_ptr() as *mut u8;
    let len = boxed.len() as u64;
    let receipt = NEXT_RECEIPT.fetch_add(1, Ordering::Relaxed);
    assert_ne!(receipt, 0, "owned-buffer receipt space exhausted");
    let replaced = allocations()
        .lock()
        .expect("allocation registry poisoned")
        .insert(receipt, Allocation { bytes: boxed });
    assert!(replaced.is_none(), "owned-buffer receipt collision");
    RichClickBuffer { data, len, receipt }
}

fn validate_buffer_locked(
    registry: &HashMap<u64, Allocation>,
    buffer: &RichClickBuffer,
) -> Result<(), RichClickResult> {
    if buffer.data.is_null() && buffer.len == 0 && buffer.receipt == 0 {
        return Ok(());
    }
    if buffer.data.is_null() || buffer.len == 0 || buffer.receipt == 0 {
        return Err(RICH_CLICK_ERROR_INVALID_STATE);
    }
    let Some(allocation) = registry.get(&buffer.receipt) else {
        return Err(RICH_CLICK_ERROR_INVALID_STATE);
    };
    if allocation.bytes.as_ptr() != buffer.data.cast_const()
        || allocation.bytes.len() as u64 != buffer.len
    {
        return Err(RICH_CLICK_ERROR_INVALID_STATE);
    }
    Ok(())
}

fn release_buffer(buffer: &mut RichClickBuffer) -> RichClickResult {
    let mut registry = allocations().lock().expect("allocation registry poisoned");
    if let Err(error) = validate_buffer_locked(&registry, buffer) {
        return error;
    }
    if buffer.receipt != 0 {
        registry.remove(&buffer.receipt);
    }
    *buffer = RichClickBuffer::default();
    RICH_CLICK_OK
}

fn contain_panic(action: impl FnOnce() -> RichClickResult) -> RichClickResult {
    catch_unwind(AssertUnwindSafe(action)).unwrap_or(RICH_CLICK_ERROR_PANIC)
}

#[cfg(feature = "fault-injection")]
fn maybe_fault(stage: u32) {
    if TEST_FAULT_STAGE.get() == stage {
        panic!("forced Rich Click render-stage panic {stage}");
    }
}

#[cfg(not(feature = "fault-injection"))]
fn maybe_fault(_stage: u32) {}

macro_rules! field_offset {
    ($ty:ty, $field:ident) => {{
        let value = MaybeUninit::<$ty>::uninit();
        let base = value.as_ptr() as usize;
        // SAFETY: addr_of forms an address without reading the value.
        let field = unsafe { ptr::addr_of!((*value.as_ptr()).$field) as usize };
        u32::try_from(field - base).expect("ABI field offset fits u32")
    }};
}

fn copy_bytes(view: RichClickBytes) -> Result<Vec<u8>, RichClickResult> {
    if view.data.is_null() {
        return if view.len == 0 {
            Ok(Vec::new())
        } else {
            Err(RICH_CLICK_ERROR_NULL_ARGUMENT)
        };
    }
    if view.len > RICH_CLICK_MAX_BORROWED_BYTES || view.len > isize::MAX as u64 {
        return Err(RICH_CLICK_ERROR_LIMIT_EXCEEDED);
    }
    let len = usize::try_from(view.len).map_err(|_| RICH_CLICK_ERROR_LIMIT_EXCEEDED)?;
    // SAFETY: The C contract requires a readable range stable for this call.
    Ok(unsafe { std::slice::from_raw_parts(view.data, len) }.to_vec())
}

fn validate_config(input: RichClickConfigInput) -> Result<ConfigValues, RichClickResult> {
    if input.struct_size != size_of::<RichClickConfigInput>() as u32
        || input.reserved_u32 != [0; 2]
        || input.reserved != [0; 4]
    {
        return Err(RICH_CLICK_ERROR_INVALID_ARGUMENT);
    }
    if input.theme != RICH_CLICK_THEME_RENDERER_DEFAULT {
        return Err(RICH_CLICK_ERROR_UNSUPPORTED);
    }
    if !matches!(
        input.output_mode,
        RICH_CLICK_OUTPUT_PLAIN | RICH_CLICK_OUTPUT_ANSI
    ) || !matches!(
        input.ansi_color,
        RICH_CLICK_ANSI_STANDARD | RICH_CLICK_ANSI_EIGHT_BIT | RICH_CLICK_ANSI_TRUE_COLOR
    ) {
        return Err(RICH_CLICK_ERROR_INVALID_ARGUMENT);
    }
    let width = usize::try_from(input.width).map_err(|_| RICH_CLICK_ERROR_LIMIT_EXCEEDED)?;
    let height = usize::try_from(input.height).map_err(|_| RICH_CLICK_ERROR_LIMIT_EXCEEDED)?;
    let max_output =
        usize::try_from(input.max_output_bytes).map_err(|_| RICH_CLICK_ERROR_LIMIT_EXCEEDED)?;
    if !(20..=4096).contains(&width)
        || !(1..=4096).contains(&height)
        || !(1..=64 * 1024 * 1024).contains(&max_output)
    {
        return Err(RICH_CLICK_ERROR_LIMIT_EXCEEDED);
    }
    let limits = snapshot_limits(input)?;
    if Snapshot::decode(&[], limits)
        .is_err_and(|error| error.code() == DecodeErrorCode::InvalidLimits)
    {
        return Err(RICH_CLICK_ERROR_LIMIT_EXCEEDED);
    }
    Ok(ConfigValues { input })
}

fn snapshot_limits(input: RichClickConfigInput) -> Result<SnapshotLimits, RichClickResult> {
    Ok(SnapshotLimits {
        max_total_bytes: usize::try_from(input.max_total_bytes)
            .map_err(|_| RICH_CLICK_ERROR_LIMIT_EXCEEDED)?,
        max_records: usize::try_from(input.max_records)
            .map_err(|_| RICH_CLICK_ERROR_LIMIT_EXCEEDED)?,
        max_fields_per_record: usize::try_from(input.max_fields_per_record)
            .map_err(|_| RICH_CLICK_ERROR_LIMIT_EXCEEDED)?,
        max_vector_elements: usize::try_from(input.max_vector_elements)
            .map_err(|_| RICH_CLICK_ERROR_LIMIT_EXCEEDED)?,
        max_string_bytes: usize::try_from(input.max_string_bytes)
            .map_err(|_| RICH_CLICK_ERROR_LIMIT_EXCEEDED)?,
        max_record_depth: usize::try_from(input.max_record_depth)
            .map_err(|_| RICH_CLICK_ERROR_LIMIT_EXCEEDED)?,
    })
}

fn render_options(input: RichClickConfigInput) -> RenderOptions {
    RenderOptions {
        width: input.width as usize,
        height: input.height as usize,
        ansi_color: match input.ansi_color {
            RICH_CLICK_ANSI_STANDARD => AnsiColor::Standard,
            RICH_CLICK_ANSI_TRUE_COLOR => AnsiColor::TrueColor,
            _ => AnsiColor::EightBit,
        },
        max_output_bytes: input.max_output_bytes as usize,
    }
}

fn failure_for(error: &RenderError) -> RichClickFailure {
    match error {
        RenderError::Decode(decode) => RichClickFailure {
            struct_size: size_of::<RichClickFailure>() as u32,
            domain: RICH_CLICK_FAILURE_SNAPSHOT,
            detail_code: decode_detail(decode.code()),
            reserved_u32: 0,
            has_snapshot_offset: 1,
            reserved_u8: [0; 7],
            snapshot_offset: decode.offset() as u64,
            field_path: owned_buffer(b"snapshot".to_vec()),
            diagnostic: owned_buffer(bounded_diagnostic(decode.to_string())),
        },
        other => RichClickFailure {
            struct_size: size_of::<RichClickFailure>() as u32,
            domain: if matches!(other.code(), RenderFailureCode::InvalidOptions) {
                RICH_CLICK_FAILURE_CONFIG
            } else {
                RICH_CLICK_FAILURE_RENDER
            },
            detail_code: render_detail(other.code()),
            reserved_u32: 0,
            has_snapshot_offset: 0,
            reserved_u8: [0; 7],
            snapshot_offset: 0,
            field_path: RichClickBuffer::default(),
            diagnostic: owned_buffer(bounded_diagnostic(other.to_string())),
        },
    }
}

fn scalar_failure(domain: u32, detail_code: u32) -> RichClickFailure {
    RichClickFailure {
        domain,
        detail_code,
        ..RichClickFailure::default()
    }
}

fn failure_metadata_is_valid(failure: &RichClickFailure) -> bool {
    if failure.struct_size != size_of::<RichClickFailure>() as u32
        || failure.reserved_u32 != 0
        || failure.reserved_u8 != [0; 7]
        || failure.has_snapshot_offset > 1
        || failure.domain > RICH_CLICK_FAILURE_PANIC
    {
        return false;
    }
    let offset_absent = failure.has_snapshot_offset == 0 && failure.snapshot_offset == 0;
    match failure.domain {
        RICH_CLICK_FAILURE_NONE => {
            failure.detail_code == 0
                && offset_absent
                && failure.field_path.data.is_null()
                && failure.field_path.len == 0
                && failure.field_path.receipt == 0
                && failure.diagnostic.data.is_null()
                && failure.diagnostic.len == 0
                && failure.diagnostic.receipt == 0
        }
        RICH_CLICK_FAILURE_SNAPSHOT => {
            failure.has_snapshot_offset == 1 || failure.snapshot_offset == 0
        }
        RICH_CLICK_FAILURE_PANIC => failure.detail_code == 0 && offset_absent,
        RICH_CLICK_FAILURE_ARGUMENT | RICH_CLICK_FAILURE_CONFIG | RICH_CLICK_FAILURE_RENDER => {
            offset_absent
        }
        _ => false,
    }
}

fn bounded_diagnostic(value: String) -> Vec<u8> {
    let bytes = value.into_bytes();
    bytes[..bytes.len().min(RICH_CLICK_MAX_FAILURE_TEXT_BYTES)].to_vec()
}

fn decode_detail(code: DecodeErrorCode) -> u32 {
    code as u32 + 1
}

fn render_detail(code: RenderFailureCode) -> u32 {
    code as u32 + 1
}

fn decode_result(error: &DecodeError, bytes: &[u8]) -> RichClickResult {
    match error.code() {
        DecodeErrorCode::UnsupportedVersion => RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_VERSION,
        DecodeErrorCode::InvalidReserved if has_unsupported_header_features(bytes) => {
            RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_FEATURE
        }
        DecodeErrorCode::LimitExceeded | DecodeErrorCode::InvalidLimits => {
            RICH_CLICK_ERROR_LIMIT_EXCEEDED
        }
        _ => RICH_CLICK_ERROR_SNAPSHOT,
    }
}

fn has_unsupported_header_features(bytes: &[u8]) -> bool {
    if bytes.len() < 20 || &bytes[..8] != b"CLKSNP\r\n" {
        return false;
    }
    let u16_at = |offset| u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
    let u32_at = |offset| {
        u32::from_le_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ])
    };
    u16_at(8) == 48
        && u16_at(10) == RICH_CLICK_SNAPSHOT_MAJOR as u16
        && u16_at(12) == RICH_CLICK_SNAPSHOT_MINOR as u16
        && u32_at(16) != 0
}

fn address_range<T>(pointer: *const T) -> Option<(usize, usize)> {
    let start = pointer as usize;
    start.checked_add(size_of::<T>()).map(|end| (start, end))
}

enum BorrowedRange {
    Empty,
    Span((usize, usize)),
    Invalid,
}

fn byte_range(view: RichClickBytes) -> BorrowedRange {
    if view.data.is_null() || view.len == 0 {
        return BorrowedRange::Empty;
    }
    let Ok(len) = usize::try_from(view.len) else {
        return BorrowedRange::Invalid;
    };
    let start = view.data as usize;
    match start.checked_add(len) {
        Some(end) => BorrowedRange::Span((start, end)),
        None => BorrowedRange::Invalid,
    }
}

fn overlaps(left: (usize, usize), right: (usize, usize)) -> bool {
    left.0 < right.1 && right.0 < left.1
}

fn render_storage_is_disjoint(
    snapshot: RichClickBytes,
    config: *const RichClickConfig,
    out_rendered: *mut RichClickBuffer,
    out_receipt: *mut RichClickRenderReceipt,
    out_failure: *mut RichClickFailure,
) -> bool {
    if config.is_null() || out_rendered.is_null() || out_receipt.is_null() || out_failure.is_null()
    {
        return true;
    }
    if (config as usize) % align_of::<RichClickConfig>() != 0
        || (out_rendered as usize) % align_of::<RichClickBuffer>() != 0
        || (out_receipt as usize) % align_of::<RichClickRenderReceipt>() != 0
        || (out_failure as usize) % align_of::<RichClickFailure>() != 0
    {
        return false;
    }
    let Some(config_range) = address_range(config) else {
        return false;
    };
    let Some(rendered_range) = address_range(out_rendered.cast_const()) else {
        return false;
    };
    let Some(receipt_range) = address_range(out_receipt.cast_const()) else {
        return false;
    };
    let Some(failure_range) = address_range(out_failure.cast_const()) else {
        return false;
    };
    let outputs = [rendered_range, receipt_range, failure_range];
    if overlaps(outputs[0], outputs[1])
        || overlaps(outputs[0], outputs[2])
        || overlaps(outputs[1], outputs[2])
        || outputs.iter().any(|output| overlaps(config_range, *output))
    {
        return false;
    }
    match byte_range(snapshot) {
        BorrowedRange::Empty => true,
        BorrowedRange::Span(snapshot_range) => !outputs
            .iter()
            .any(|output| overlaps(snapshot_range, *output)),
        BorrowedRange::Invalid => false,
    }
}

fn config_fingerprint(input: RichClickConfigInput) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for value in [
        input.width as u64,
        input.height as u64,
        input.output_mode as u64,
        input.ansi_color as u64,
        input.theme as u64,
        input.max_output_bytes,
        input.max_total_bytes,
        input.max_records,
        input.max_fields_per_record,
        input.max_vector_elements,
        input.max_string_bytes,
        input.max_record_depth,
    ] {
        for byte in value.to_le_bytes() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    hash
}

fn render_operation(
    operation: u32,
    snapshot: RichClickBytes,
    config: *const RichClickConfig,
    out_rendered: *mut RichClickBuffer,
    out_receipt: *mut RichClickRenderReceipt,
    out_failure: *mut RichClickFailure,
) -> RichClickResult {
    // Overlapping foreign storage is a raw-C contract violation. Detect it
    // before initializing outputs so no write can mutate the snapshot/config
    // bytes that would otherwise be copied or borrowed.
    if !render_storage_is_disjoint(snapshot, config, out_rendered, out_receipt, out_failure) {
        return RICH_CLICK_ERROR_INVALID_ARGUMENT;
    }
    // SAFETY: Each non-null output denotes writable storage by ABI contract.
    unsafe {
        if !out_rendered.is_null() {
            out_rendered.write(RichClickBuffer::default());
        }
        if !out_receipt.is_null() {
            out_receipt.write(RichClickRenderReceipt::default());
        }
        if !out_failure.is_null() {
            out_failure.write(RichClickFailure::default());
        }
    }
    if out_rendered.is_null() || out_receipt.is_null() || out_failure.is_null() || config.is_null()
    {
        if !out_failure.is_null() {
            // SAFETY: Non-null outputs are initialized even when another
            // required pointer is absent.
            unsafe { out_failure.write(scalar_failure(RICH_CLICK_FAILURE_ARGUMENT, 1)) };
        }
        return RICH_CLICK_ERROR_NULL_ARGUMENT;
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        maybe_fault(1);
        let copied = match copy_bytes(snapshot) {
            Ok(bytes) if !bytes.is_empty() => bytes,
            Ok(_) => {
                // SAFETY: Validated failure output pointer.
                unsafe { out_failure.write(scalar_failure(RICH_CLICK_FAILURE_SNAPSHOT, 1)) };
                return RICH_CLICK_ERROR_SNAPSHOT;
            }
            Err(error) => {
                // SAFETY: Validated failure output pointer.
                let detail = if error == RICH_CLICK_ERROR_LIMIT_EXCEEDED {
                    5
                } else {
                    1
                };
                unsafe { out_failure.write(scalar_failure(RICH_CLICK_FAILURE_ARGUMENT, detail)) };
                return error;
            }
        };
        // SAFETY: Caller keeps this immutable config owner alive through the call.
        let input = unsafe { (*config).values.input };
        let limits = match snapshot_limits(input) {
            Ok(limits) => limits,
            Err(error) => {
                // SAFETY: Validated failure output pointer.
                unsafe { out_failure.write(scalar_failure(RICH_CLICK_FAILURE_CONFIG, 1)) };
                return error;
            }
        };
        let decoded = match Snapshot::decode(&copied, limits) {
            Ok(decoded) => decoded,
            Err(error) => {
                let result = decode_result(&error, &copied);
                // Reuse the renderer's stable decode mapping for diagnostics.
                let failure = failure_for(&RenderError::Decode(error));
                // SAFETY: Outputs were validated and remain exclusively writable.
                unsafe { out_failure.write(failure) };
                return result;
            }
        };
        maybe_fault(2);
        let kind_matches = matches!(
            (operation, &decoded),
            (RICH_CLICK_OPERATION_HELP, Snapshot::Help(_))
                | (RICH_CLICK_OPERATION_ERROR, Snapshot::Error(_))
        );
        if !kind_matches {
            let failure = RichClickFailure {
                struct_size: size_of::<RichClickFailure>() as u32,
                domain: RICH_CLICK_FAILURE_SNAPSHOT,
                detail_code: render_detail(RenderFailureCode::UnsupportedArtifact),
                reserved_u32: 0,
                has_snapshot_offset: 0,
                reserved_u8: [0; 7],
                snapshot_offset: 0,
                field_path: owned_buffer(b"snapshot.kind".to_vec()),
                diagnostic: owned_buffer(b"snapshot kind does not match render operation".to_vec()),
            };
            // SAFETY: Validated output pointer.
            unsafe { out_failure.write(failure) };
            return RICH_CLICK_ERROR_SNAPSHOT;
        }
        let options = render_options(input);
        let selected = match render_selected(
            &copied,
            limits,
            options,
            input.output_mode == RICH_CLICK_OUTPUT_ANSI,
        ) {
            Ok(selected) => selected,
            Err(error) => {
                let result = match error.code() {
                    RenderFailureCode::Decode => match &error {
                        RenderError::Decode(decode) => decode_result(decode, &copied),
                        _ => unreachable!(),
                    },
                    RenderFailureCode::UnsupportedArtifact => RICH_CLICK_ERROR_UNSUPPORTED,
                    RenderFailureCode::LimitExceeded => RICH_CLICK_ERROR_LIMIT_EXCEEDED,
                    RenderFailureCode::InvalidContent | RenderFailureCode::InvalidOptions => {
                        RICH_CLICK_ERROR_RENDER
                    }
                };
                let failure = failure_for(&error);
                // SAFETY: Validated output pointer.
                unsafe { out_failure.write(failure) };
                return result;
            }
        };
        maybe_fault(3);
        let mut digest = [0u8; 32];
        digest.copy_from_slice(&Sha256::digest(&copied));
        let receipt = RichClickRenderReceipt {
            operation,
            output_mode: input.output_mode,
            input_sha256: digest,
            output_len: selected.len() as u64,
            config_fingerprint: config_fingerprint(input),
            reserved: [0; 2],
        };
        let output = owned_buffer(selected);
        // SAFETY: Validated output pointers.
        unsafe {
            out_rendered.write(output);
            out_receipt.write(receipt);
        }
        RICH_CLICK_OK
    }));
    match result {
        Ok(result) => result,
        Err(_) => {
            // SAFETY: Render outputs were neutralized before entering the
            // panic guard, and the failure pointer is valid.
            unsafe { out_failure.write(scalar_failure(RICH_CLICK_FAILURE_PANIC, 0)) };
            RICH_CLICK_ERROR_PANIC
        }
    }
}

#[unsafe(no_mangle)]
/// Writes immutable ABI version and executable-feature metadata.
///
/// # Safety
///
/// `out_version` must be null or point to aligned, writable storage for one
/// `RichClickAbiVersion` for the duration of this call.
pub unsafe extern "C" fn rich_click_abi_version(
    out_version: *mut RichClickAbiVersion,
) -> RichClickResult {
    if out_version.is_null() {
        return RICH_CLICK_ERROR_NULL_ARGUMENT;
    }
    // SAFETY: Non-null writable output required by ABI.
    unsafe { out_version.write(RichClickAbiVersion::default()) };
    contain_panic(|| {
        let version = RichClickAbiVersion {
            abi_major: RICH_CLICK_ABI_MAJOR,
            abi_minor: RICH_CLICK_ABI_MINOR,
            snapshot_major: RICH_CLICK_SNAPSHOT_MAJOR,
            snapshot_minor: RICH_CLICK_SNAPSHOT_MINOR,
            feature_flags: RICH_CLICK_FEATURE_OWNED_BUFFERS
                | RICH_CLICK_FEATURE_CONFIG_BUILDER
                | RICH_CLICK_FEATURE_RENDER_HELP
                | RICH_CLICK_FEATURE_RENDER_ERROR
                | RICH_CLICK_FEATURE_PLAIN_OUTPUT
                | RICH_CLICK_FEATURE_ANSI_OUTPUT
                | RICH_CLICK_FEATURE_STRUCTURED_FAILURES
                | RICH_CLICK_FEATURE_CONCURRENT_CONFIG
                | RICH_CLICK_FEATURE_SEMANTIC_PARAMETER_TABLES,
        };
        // SAFETY: Validated output pointer.
        unsafe { out_version.write(version) };
        RICH_CLICK_OK
    })
}

#[unsafe(no_mangle)]
/// Writes fixed-width layout and selected field-offset metadata.
///
/// # Safety
///
/// `out_layout` must be null or point to aligned, writable storage for one
/// `RichClickAbiLayout` for the duration of this call.
pub unsafe extern "C" fn rich_click_abi_layout(
    out_layout: *mut RichClickAbiLayout,
) -> RichClickResult {
    if out_layout.is_null() {
        return RICH_CLICK_ERROR_NULL_ARGUMENT;
    }
    // SAFETY: Non-null writable output required by ABI.
    unsafe { out_layout.write(RichClickAbiLayout::default()) };
    contain_panic(|| {
        let layout = RichClickAbiLayout {
            struct_size: size_of::<RichClickAbiLayout>() as u32,
            struct_align: align_of::<RichClickAbiLayout>() as u32,
            result_size: size_of::<RichClickResult>() as u32,
            result_align: align_of::<RichClickResult>() as u32,
            abi_version_size: size_of::<RichClickAbiVersion>() as u32,
            abi_version_align: align_of::<RichClickAbiVersion>() as u32,
            bytes_size: size_of::<RichClickBytes>() as u32,
            bytes_align: align_of::<RichClickBytes>() as u32,
            buffer_size: size_of::<RichClickBuffer>() as u32,
            buffer_align: align_of::<RichClickBuffer>() as u32,
            failure_size: size_of::<RichClickFailure>() as u32,
            failure_align: align_of::<RichClickFailure>() as u32,
            receipt_size: size_of::<RichClickRenderReceipt>() as u32,
            receipt_align: align_of::<RichClickRenderReceipt>() as u32,
            config_input_size: size_of::<RichClickConfigInput>() as u32,
            config_input_align: align_of::<RichClickConfigInput>() as u32,
            bytes_data_offset: field_offset!(RichClickBytes, data),
            bytes_len_offset: field_offset!(RichClickBytes, len),
            buffer_data_offset: field_offset!(RichClickBuffer, data),
            buffer_len_offset: field_offset!(RichClickBuffer, len),
            buffer_receipt_offset: field_offset!(RichClickBuffer, receipt),
            failure_domain_offset: field_offset!(RichClickFailure, domain),
            failure_detail_code_offset: field_offset!(RichClickFailure, detail_code),
            failure_snapshot_offset_offset: field_offset!(RichClickFailure, snapshot_offset),
            failure_field_path_offset: field_offset!(RichClickFailure, field_path),
            failure_diagnostic_offset: field_offset!(RichClickFailure, diagnostic),
            receipt_input_sha256_offset: field_offset!(RichClickRenderReceipt, input_sha256),
            receipt_output_len_offset: field_offset!(RichClickRenderReceipt, output_len),
            config_input_max_output_bytes_offset: field_offset!(
                RichClickConfigInput,
                max_output_bytes
            ),
            reserved: [0; 4],
        };
        // SAFETY: Validated output pointer.
        unsafe { out_layout.write(layout) };
        RICH_CLICK_OK
    })
}

#[unsafe(no_mangle)]
/// Writes the complete deterministic pre-v1 configuration defaults.
///
/// # Safety
///
/// `out_input` must be null or point to aligned, writable storage for one
/// `RichClickConfigInput` for the duration of this call.
pub unsafe extern "C" fn rich_click_config_input_default(
    out_input: *mut RichClickConfigInput,
) -> RichClickResult {
    if out_input.is_null() {
        return RICH_CLICK_ERROR_NULL_ARGUMENT;
    }
    // SAFETY: Non-null writable output required by ABI.
    unsafe { out_input.write(RichClickConfigInput::default()) };
    RICH_CLICK_OK
}

#[unsafe(no_mangle)]
/// Allocates a mutable configuration builder initialized to pre-v1 defaults.
///
/// # Safety
///
/// `out_builder` must be null or point to aligned, writable storage for one
/// owner pointer. A successful non-null owner must later be passed exactly
/// once to finish or the matching builder destructor.
pub unsafe extern "C" fn rich_click_config_builder_new(
    out_builder: *mut *mut RichClickConfigBuilder,
) -> RichClickResult {
    if out_builder.is_null() {
        return RICH_CLICK_ERROR_NULL_ARGUMENT;
    }
    // SAFETY: Non-null writable output required by ABI.
    unsafe { out_builder.write(ptr::null_mut()) };
    contain_panic(|| {
        let builder = Box::new(RichClickConfigBuilder {
            values: ConfigValues {
                input: RichClickConfigInput::default(),
            },
        });
        // SAFETY: Validated output pointer.
        unsafe { out_builder.write(Box::into_raw(builder)) };
        RICH_CLICK_OK
    })
}

#[unsafe(no_mangle)]
/// Copies and validates one complete fixed-width configuration into a builder.
///
/// # Safety
///
/// `builder` must be a live, exclusively accessed owner returned by this exact
/// library. `input` must point to a readable, aligned `RichClickConfigInput`
/// that remains stable for this call. The two ranges must not overlap.
pub unsafe extern "C" fn rich_click_config_builder_apply(
    builder: *mut RichClickConfigBuilder,
    input: *const RichClickConfigInput,
) -> RichClickResult {
    if builder.is_null() || input.is_null() {
        return RICH_CLICK_ERROR_NULL_ARGUMENT;
    }
    contain_panic(|| {
        // SAFETY: Both pointers are valid for this call by ABI contract. Input
        // is copied before validation so no pointer is retained.
        let candidate = unsafe { input.read() };
        let values = match validate_config(candidate) {
            Ok(values) => values,
            Err(error) => return error,
        };
        // SAFETY: Builder is uniquely mutable for this call.
        unsafe { (*builder).values = values };
        RICH_CLICK_OK
    })
}

#[unsafe(no_mangle)]
/// Consumes a builder and produces an immutable, concurrently readable config.
///
/// # Safety
///
/// `builder` must point to an exclusively accessed live owner slot returned by
/// this exact library. `out_config` must point to a distinct aligned, writable
/// pointer slot. A successful config must be destroyed after all render calls
/// using it have completed.
pub unsafe extern "C" fn rich_click_config_builder_finish(
    builder: *mut *mut RichClickConfigBuilder,
    out_config: *mut *mut RichClickConfig,
) -> RichClickResult {
    if out_config.is_null() {
        return RICH_CLICK_ERROR_NULL_ARGUMENT;
    }
    // SAFETY: Non-null writable output required by ABI.
    unsafe { out_config.write(ptr::null_mut()) };
    if builder.is_null() {
        return RICH_CLICK_ERROR_NULL_ARGUMENT;
    }
    // SAFETY: Pointer-to-owner is readable for this call.
    let raw = unsafe { *builder };
    if raw.is_null() {
        return RICH_CLICK_ERROR_INVALID_STATE;
    }
    contain_panic(|| {
        // SAFETY: Valid live builder owner is consumed exactly once.
        let values = unsafe { (*raw).values };
        let config = Box::new(RichClickConfig { values });
        // SAFETY: Valid owner slot and output pointer.
        unsafe {
            *builder = ptr::null_mut();
            drop(Box::from_raw(raw));
            out_config.write(Box::into_raw(config));
        }
        RICH_CLICK_OK
    })
}

#[unsafe(no_mangle)]
/// Destroys and nulls a configuration-builder owner slot.
///
/// # Safety
///
/// `builder` must be null or point to an exclusively accessed owner slot whose
/// value is null or was returned by this exact library and not yet consumed.
pub unsafe extern "C" fn rich_click_config_builder_destroy(
    builder: *mut *mut RichClickConfigBuilder,
) -> RichClickResult {
    if builder.is_null() {
        return RICH_CLICK_ERROR_NULL_ARGUMENT;
    }
    contain_panic(|| {
        // SAFETY: Valid owner slot; null is an idempotent no-op.
        let raw = unsafe { *builder };
        if !raw.is_null() {
            unsafe { drop(Box::from_raw(raw)) };
        }
        unsafe { *builder = ptr::null_mut() };
        RICH_CLICK_OK
    })
}

#[unsafe(no_mangle)]
/// Destroys and nulls an immutable configuration owner slot.
///
/// # Safety
///
/// `config` must be null or point to an exclusively accessed owner slot whose
/// value is null or was returned by this exact library. Every concurrent render
/// borrowing the config must have completed before this call.
pub unsafe extern "C" fn rich_click_config_destroy(
    config: *mut *mut RichClickConfig,
) -> RichClickResult {
    if config.is_null() {
        return RICH_CLICK_ERROR_NULL_ARGUMENT;
    }
    contain_panic(|| {
        // SAFETY: Valid owner slot; caller guarantees no concurrent readers.
        let raw = unsafe { *config };
        if !raw.is_null() {
            unsafe { drop(Box::from_raw(raw)) };
        }
        unsafe { *config = ptr::null_mut() };
        RICH_CLICK_OK
    })
}

#[unsafe(no_mangle)]
/// Validates, releases, and neutralizes one owned-buffer receipt.
///
/// # Safety
///
/// `buffer` must be null or point to an exclusively writable
/// `RichClickBuffer`. A non-neutral receipt must be the unmodified, live owner
/// produced by this exact library; copied receipts are aliases, not owners.
pub unsafe extern "C" fn rich_click_buffer_destroy(
    buffer: *mut RichClickBuffer,
) -> RichClickResult {
    if buffer.is_null() {
        return RICH_CLICK_ERROR_NULL_ARGUMENT;
    }
    contain_panic(|| {
        // SAFETY: Valid exclusively writable buffer receipt.
        release_buffer(unsafe { &mut *buffer })
    })
}

#[unsafe(no_mangle)]
/// Validates, releases, and neutralizes a structured failure and its buffers.
///
/// # Safety
///
/// `failure` must be null or point to an exclusively writable neutral failure
/// or the unmodified, live failure owner produced by this exact library.
pub unsafe extern "C" fn rich_click_failure_destroy(
    failure: *mut RichClickFailure,
) -> RichClickResult {
    if failure.is_null() {
        return RICH_CLICK_ERROR_NULL_ARGUMENT;
    }
    contain_panic(|| {
        // SAFETY: Valid exclusively writable failure owner.
        let failure = unsafe { &mut *failure };
        let all_zero = failure.struct_size == 0
            && failure.domain == 0
            && failure.detail_code == 0
            && failure.reserved_u32 == 0
            && failure.has_snapshot_offset == 0
            && failure.reserved_u8 == [0; 7]
            && failure.snapshot_offset == 0
            && failure.field_path.data.is_null()
            && failure.field_path.len == 0
            && failure.field_path.receipt == 0
            && failure.diagnostic.data.is_null()
            && failure.diagnostic.len == 0
            && failure.diagnostic.receipt == 0;
        if !all_zero && !failure_metadata_is_valid(failure) {
            return RICH_CLICK_ERROR_INVALID_STATE;
        }
        let mut registry = allocations().lock().expect("allocation registry poisoned");
        if let Err(error) = validate_buffer_locked(&registry, &failure.field_path) {
            return error;
        }
        if let Err(error) = validate_buffer_locked(&registry, &failure.diagnostic) {
            return error;
        }
        if failure.field_path.receipt != 0 {
            registry.remove(&failure.field_path.receipt);
        }
        if failure.diagnostic.receipt != 0 {
            registry.remove(&failure.diagnostic.receipt);
        }
        *failure = RichClickFailure::default();
        RICH_CLICK_OK
    })
}

#[unsafe(no_mangle)]
/// Copies, validates, and renders one semantic Help snapshot.
///
/// # Safety
///
/// `snapshot.data` must be null only when `snapshot.len` is zero; otherwise it
/// must identify a readable range stable for this call. `config` must remain a
/// live immutable owner through the call. Snapshot and config storage must not
/// overlap any output struct. All three output pointers must be non-null,
/// aligned, exclusively writable, mutually non-overlapping, and point to
/// storage large enough for their declared types. Detectable overlap returns
/// `RICH_CLICK_ERROR_INVALID_ARGUMENT` before any output is initialized.
pub unsafe extern "C" fn rich_click_render_help(
    snapshot: RichClickBytes,
    config: *const RichClickConfig,
    out_rendered: *mut RichClickBuffer,
    out_receipt: *mut RichClickRenderReceipt,
    out_failure: *mut RichClickFailure,
) -> RichClickResult {
    render_operation(
        RICH_CLICK_OPERATION_HELP,
        snapshot,
        config,
        out_rendered,
        out_receipt,
        out_failure,
    )
}

#[unsafe(no_mangle)]
/// Copies, validates, and renders one semantic Error snapshot.
///
/// # Safety
///
/// `snapshot.data` must be null only when `snapshot.len` is zero; otherwise it
/// must identify a readable range stable for this call. `config` must remain a
/// live immutable owner through the call. Snapshot and config storage must not
/// overlap any output struct. All three output pointers must be non-null,
/// aligned, exclusively writable, mutually non-overlapping, and point to
/// storage large enough for their declared types. Detectable overlap returns
/// `RICH_CLICK_ERROR_INVALID_ARGUMENT` before any output is initialized.
pub unsafe extern "C" fn rich_click_render_error(
    snapshot: RichClickBytes,
    config: *const RichClickConfig,
    out_rendered: *mut RichClickBuffer,
    out_receipt: *mut RichClickRenderReceipt,
    out_failure: *mut RichClickFailure,
) -> RichClickResult {
    render_operation(
        RICH_CLICK_OPERATION_ERROR,
        snapshot,
        config,
        out_rendered,
        out_receipt,
        out_failure,
    )
}

#[cfg(feature = "fault-injection")]
#[unsafe(no_mangle)]
/// Executes the ABI panic-containment seam.
///
/// # Safety
///
/// This function accepts no pointers and has no caller-side safety preconditions.
pub unsafe extern "C" fn rich_click_test_force_panic() -> RichClickResult {
    contain_panic(|| panic!("forced Rich Click FFI panic"))
}

#[cfg(feature = "fault-injection")]
#[unsafe(no_mangle)]
/// Selects a render-stage panic seam (`0` disables, `1..=3` selects a stage).
///
/// # Safety
///
/// This function accepts no pointers. Tests must serialize updates with calls
/// whose fault behavior they assert.
pub unsafe extern "C" fn rich_click_test_set_fault(stage: u32) -> RichClickResult {
    if stage > 3 {
        return RICH_CLICK_ERROR_INVALID_ARGUMENT;
    }
    TEST_FAULT_STAGE.set(stage);
    RICH_CLICK_OK
}
