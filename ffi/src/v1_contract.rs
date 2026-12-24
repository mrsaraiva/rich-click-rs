//! Frozen scalar and layout invariants for renderer ABI v1.

use std::mem::{align_of, size_of};
use std::ptr;

pub(crate) const ABI_VERSION: u32 = 1;
pub(crate) const DEFAULT_MAX_OUTPUT_BYTES: u64 = 16 * 1024 * 1024;
pub(crate) const HARD_MAX_OUTPUT_BYTES: u64 = 64 * 1024 * 1024;
pub(crate) const DEFAULT_MAX_WORK_ITEMS: u64 = 1_000_000;
pub(crate) const HARD_MAX_WORK_ITEMS: u64 = 4_000_000;
pub(crate) const DEFAULT_MAX_INTERMEDIATE_BYTES: u64 = 64 * 1024 * 1024;
pub(crate) const HARD_MAX_INTERMEDIATE_BYTES: u64 = 256 * 1024 * 1024;
pub(crate) const DEFAULT_MAX_OWNED_ALLOCATION_BYTES: u64 = 128 * 1024 * 1024;
pub(crate) const HARD_MAX_OWNED_ALLOCATION_BYTES: u64 = 512 * 1024 * 1024;
pub(crate) const MAX_FAILURE_FIELD_PATH_BYTES: usize = 4_096;
pub(crate) const MAX_FAILURE_DIAGNOSTIC_BYTES: usize = 16_384;
pub(crate) const SNAPSHOT_KIND_HELP_BUNDLE: u32 = 4;
pub(crate) const SNAPSHOT_KIND_ERROR_BUNDLE: u32 = 5;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ResultCode(pub(crate) u32);

pub(crate) const OK: ResultCode = ResultCode(0);
pub(crate) const ERROR_NULL_ARGUMENT: ResultCode = ResultCode(1);
pub(crate) const ERROR_INVALID_ARGUMENT: ResultCode = ResultCode(2);
pub(crate) const ERROR_INVALID_CONFIG: ResultCode = ResultCode(3);
pub(crate) const ERROR_INVALID_SNAPSHOT: ResultCode = ResultCode(4);
pub(crate) const ERROR_UNSUPPORTED_SNAPSHOT_VERSION: ResultCode = ResultCode(5);
pub(crate) const ERROR_UNSUPPORTED_SNAPSHOT_FEATURE: ResultCode = ResultCode(6);
pub(crate) const ERROR_LIMIT_EXCEEDED: ResultCode = ResultCode(7);
pub(crate) const ERROR_RENDER: ResultCode = ResultCode(8);
pub(crate) const ERROR_PANIC: ResultCode = ResultCode(9);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct SupportedSchema {
    pub(crate) artifact_kind: u32,
    pub(crate) schema_major: u32,
    pub(crate) schema_minor: u32,
    pub(crate) allowed_header_features: u32,
    pub(crate) supported_graph_features: u64,
    pub(crate) schema_sha256: [u8; 32],
}

impl SupportedSchema {
    pub(crate) fn exact_match(
        self,
        artifact_kind: u32,
        schema_major: u32,
        schema_minor: u32,
        schema_sha256: [u8; 32],
    ) -> Result<bool, ()> {
        if !matches!(
            artifact_kind,
            SNAPSHOT_KIND_HELP_BUNDLE | SNAPSHOT_KIND_ERROR_BUNDLE
        ) {
            return Err(());
        }
        Ok(self.artifact_kind == artifact_kind
            && self.schema_major == schema_major
            && self.schema_minor == schema_minor
            && self.schema_sha256 == schema_sha256)
    }

    pub(crate) fn supports(
        self,
        artifact_kind: u32,
        schema_major: u32,
        schema_minor: u32,
        required_header_features: u32,
        required_graph_features: u64,
        schema_sha256: [u8; 32],
    ) -> Result<bool, ()> {
        Ok(
            self.exact_match(artifact_kind, schema_major, schema_minor, schema_sha256)?
                && required_header_features & !self.allowed_header_features == 0
                && required_graph_features & !self.supported_graph_features == 0,
        )
    }
}

#[repr(C)]
#[derive(Debug)]
pub(crate) struct Buffer {
    pub(crate) data: *mut u8,
    pub(crate) len: u64,
}

impl Default for Buffer {
    fn default() -> Self {
        Self {
            data: ptr::null_mut(),
            len: 0,
        }
    }
}

impl Buffer {
    pub(crate) fn from_vec(bytes: Vec<u8>) -> Self {
        if bytes.is_empty() {
            return Self::default();
        }
        let boxed = bytes.into_boxed_slice();
        let len = boxed.len() as u64;
        let data = Box::into_raw(boxed).cast::<u8>();
        Self { data, len }
    }

    /// # Safety
    ///
    /// A nonneutral value must be the unique live owner returned by
    /// `Buffer::from_vec`; copied, stale, forged, wrong-library, and
    /// concurrently accessed values violate the raw C ownership contract.
    pub(crate) unsafe fn destroy(&mut self) {
        if self.data.is_null() && self.len == 0 {
            return;
        }
        if self.data.is_null() || self.len == 0 || self.len > isize::MAX as u64 {
            return;
        }
        let Ok(len) = usize::try_from(self.len) else {
            return;
        };
        // SAFETY: upheld by this method's unique-owner precondition; the
        // allocation was created from a boxed slice with this exact length.
        unsafe {
            drop(Box::from_raw(ptr::slice_from_raw_parts_mut(self.data, len)));
        }
        *self = Self::default();
    }
}

#[repr(C)]
#[derive(Debug)]
pub(crate) struct Failure {
    pub(crate) struct_size: u32,
    pub(crate) domain: u32,
    pub(crate) detail_code: u32,
    pub(crate) reserved_u32: u32,
    pub(crate) has_snapshot_offset: u8,
    pub(crate) reserved_u8: [u8; 7],
    pub(crate) snapshot_offset: u64,
    pub(crate) field_path: Buffer,
    pub(crate) diagnostic: Buffer,
}

impl Default for Failure {
    fn default() -> Self {
        Self {
            struct_size: size_of::<Self>() as u32,
            domain: 0,
            detail_code: 0,
            reserved_u32: 0,
            has_snapshot_offset: 0,
            reserved_u8: [0; 7],
            snapshot_offset: 0,
            field_path: Buffer::default(),
            diagnostic: Buffer::default(),
        }
    }
}

impl Failure {
    /// # Safety
    ///
    /// Both nested buffers, when nonneutral, must be unique live owners from
    /// this library. Callers destroy the family object without separately
    /// destroying or copying its nested buffers.
    pub(crate) unsafe fn destroy(&mut self) {
        // SAFETY: inherited from this method's family-ownership precondition.
        unsafe {
            self.field_path.destroy();
            self.diagnostic.destroy();
        }
        *self = Self::default();
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RenderLimits {
    pub(crate) struct_size: u32,
    pub(crate) reserved_u32: u32,
    pub(crate) max_output_bytes: u64,
    pub(crate) max_work_items: u64,
    pub(crate) max_intermediate_bytes: u64,
    pub(crate) max_owned_allocation_bytes: u64,
    pub(crate) reserved: [u64; 4],
}

impl Default for RenderLimits {
    fn default() -> Self {
        Self {
            struct_size: size_of::<Self>() as u32,
            reserved_u32: 0,
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
            max_work_items: DEFAULT_MAX_WORK_ITEMS,
            max_intermediate_bytes: DEFAULT_MAX_INTERMEDIATE_BYTES,
            max_owned_allocation_bytes: DEFAULT_MAX_OWNED_ALLOCATION_BYTES,
            reserved: [0; 4],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LimitsFailure {
    StructSize,
    ReservedNonzero,
    OutOfRange,
}

impl RenderLimits {
    pub(crate) fn validate(self) -> Result<Self, LimitsFailure> {
        if self.struct_size != size_of::<Self>() as u32 {
            return Err(LimitsFailure::StructSize);
        }
        if self.reserved_u32 != 0 || self.reserved != [0; 4] {
            return Err(LimitsFailure::ReservedNonzero);
        }
        let valid = (1..=HARD_MAX_OUTPUT_BYTES).contains(&self.max_output_bytes)
            && (1..=HARD_MAX_WORK_ITEMS).contains(&self.max_work_items)
            && (1..=HARD_MAX_INTERMEDIATE_BYTES).contains(&self.max_intermediate_bytes)
            && (1..=HARD_MAX_OWNED_ALLOCATION_BYTES).contains(&self.max_owned_allocation_bytes);
        if !valid {
            return Err(LimitsFailure::OutOfRange);
        }
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BudgetFailure {
    Output,
    Work,
    IntermediateBytes,
    OwnedAllocationBytes,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RenderBudget {
    limits: RenderLimits,
    work_items: u64,
    intermediate_bytes: u64,
    owned_allocation_bytes: u64,
}

impl RenderBudget {
    pub(crate) fn new(limits: RenderLimits) -> Result<Self, LimitsFailure> {
        Ok(Self {
            limits: limits.validate()?,
            work_items: 0,
            intermediate_bytes: 0,
            owned_allocation_bytes: 0,
        })
    }

    pub(crate) fn charge_work(&mut self, amount: u64) -> Result<(), BudgetFailure> {
        charge(
            &mut self.work_items,
            amount,
            self.limits.max_work_items,
            BudgetFailure::Work,
        )
    }

    pub(crate) fn charge_intermediate(&mut self, amount: u64) -> Result<(), BudgetFailure> {
        charge(
            &mut self.intermediate_bytes,
            amount,
            self.limits.max_intermediate_bytes,
            BudgetFailure::IntermediateBytes,
        )
    }

    pub(crate) fn charge_owned_allocation(&mut self, amount: u64) -> Result<(), BudgetFailure> {
        charge(
            &mut self.owned_allocation_bytes,
            amount,
            self.limits.max_owned_allocation_bytes,
            BudgetFailure::OwnedAllocationBytes,
        )
    }

    pub(crate) fn check_output(&self, length: u64) -> Result<(), BudgetFailure> {
        if length > self.limits.max_output_bytes {
            Err(BudgetFailure::Output)
        } else {
            Ok(())
        }
    }
}

fn charge(
    current: &mut u64,
    amount: u64,
    maximum: u64,
    failure: BudgetFailure,
) -> Result<(), BudgetFailure> {
    let candidate = current.checked_add(amount).ok_or(failure)?;
    if candidate > maximum {
        return Err(failure);
    }
    *current = candidate;
    Ok(())
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct RenderReceipt {
    pub(crate) render_request_id: u64,
    pub(crate) operation_role: u32,
    pub(crate) reserved_u32: u32,
    pub(crate) input_artifact_sha256: [u8; 32],
    pub(crate) output_len: u64,
    pub(crate) reserved: [u64; 2],
}

impl RenderReceipt {
    pub(crate) fn success(
        render_request_id: u64,
        operation_role: u32,
        input_artifact_sha256: [u8; 32],
        output_len: u64,
    ) -> Option<Self> {
        (render_request_id != 0 && (1..=5).contains(&operation_role)).then_some(Self {
            render_request_id,
            operation_role,
            reserved_u32: 0,
            input_artifact_sha256,
            output_len,
            reserved: [0; 2],
        })
    }
}

const _: () = assert!(size_of::<RenderReceipt>() == 72);
const _: () = assert!(align_of::<RenderReceipt>() == 8);

#[cfg(test)]
mod tests {
    use std::mem::{MaybeUninit, align_of, size_of};
    use std::ptr;

    use super::*;

    macro_rules! offset_of {
        ($ty:ty, $field:ident) => {{
            let value = MaybeUninit::<$ty>::uninit();
            let base = value.as_ptr() as usize;
            // SAFETY: `addr_of!` forms the field address without reading the
            // uninitialized value.
            let field = unsafe { ptr::addr_of!((*value.as_ptr()).$field) as usize };
            field - base
        }};
    }

    #[test]
    fn receipt_layout_and_neutral_state_are_exact() {
        assert_eq!(ABI_VERSION, 1);
        assert_eq!(
            [
                OK,
                ERROR_NULL_ARGUMENT,
                ERROR_INVALID_ARGUMENT,
                ERROR_INVALID_CONFIG,
                ERROR_INVALID_SNAPSHOT,
                ERROR_UNSUPPORTED_SNAPSHOT_VERSION,
                ERROR_UNSUPPORTED_SNAPSHOT_FEATURE,
                ERROR_LIMIT_EXCEEDED,
                ERROR_RENDER,
                ERROR_PANIC,
            ]
            .map(|value| value.0),
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]
        );
        assert_eq!(size_of::<RenderReceipt>(), 72);
        assert_eq!(align_of::<RenderReceipt>(), 8);
        assert_eq!(offset_of!(RenderReceipt, render_request_id), 0);
        assert_eq!(offset_of!(RenderReceipt, operation_role), 8);
        assert_eq!(offset_of!(RenderReceipt, reserved_u32), 12);
        assert_eq!(offset_of!(RenderReceipt, input_artifact_sha256), 16);
        assert_eq!(offset_of!(RenderReceipt, output_len), 48);
        assert_eq!(offset_of!(RenderReceipt, reserved), 56);
        assert_eq!(RenderReceipt::default(), unsafe {
            // SAFETY: every field is an integer or byte array and all-zero is
            // the specified neutral value.
            std::mem::zeroed()
        });
    }

    #[test]
    fn limits_accept_only_tightening_values_and_zero_reserved_fields() {
        assert!(RenderLimits::default().validate().is_ok());
        let invalid = [
            RenderLimits {
                max_output_bytes: 0,
                ..RenderLimits::default()
            },
            RenderLimits {
                max_work_items: HARD_MAX_WORK_ITEMS + 1,
                ..RenderLimits::default()
            },
            RenderLimits {
                reserved: [0, 0, 1, 0],
                ..RenderLimits::default()
            },
        ];
        assert_eq!(invalid[0].validate(), Err(LimitsFailure::OutOfRange));
        assert_eq!(invalid[1].validate(), Err(LimitsFailure::OutOfRange));
        assert_eq!(invalid[2].validate(), Err(LimitsFailure::ReservedNonzero));
    }

    #[test]
    fn render_budget_is_checked_and_never_partially_charged() {
        let limits = RenderLimits {
            max_output_bytes: 3,
            max_work_items: 2,
            max_intermediate_bytes: 3,
            max_owned_allocation_bytes: 4,
            ..RenderLimits::default()
        };
        let mut budget = RenderBudget::new(limits).unwrap();
        budget.charge_work(2).unwrap();
        assert_eq!(budget.charge_work(1), Err(BudgetFailure::Work));
        assert_eq!(budget.work_items, 2);
        budget.charge_intermediate(3).unwrap();
        assert_eq!(
            budget.charge_intermediate(u64::MAX),
            Err(BudgetFailure::IntermediateBytes)
        );
        assert_eq!(budget.intermediate_bytes, 3);
        budget.charge_owned_allocation(4).unwrap();
        assert_eq!(
            budget.charge_owned_allocation(1),
            Err(BudgetFailure::OwnedAllocationBytes)
        );
        assert!(budget.check_output(3).is_ok());
        assert_eq!(budget.check_output(4), Err(BudgetFailure::Output));
    }

    #[test]
    fn schema_support_is_exact_and_masks_only_reduce_support() {
        let schema = SupportedSchema {
            artifact_kind: SNAPSHOT_KIND_HELP_BUNDLE,
            schema_major: 1,
            schema_minor: 0,
            allowed_header_features: 0,
            supported_graph_features: 1,
            schema_sha256: [7; 32],
        };
        assert_eq!(schema.supports(4, 1, 0, 0, 1, [7; 32]), Ok(true));
        assert_eq!(schema.supports(4, 1, 1, 0, 1, [7; 32]), Ok(false));
        assert_eq!(schema.supports(4, 1, 0, 1, 1, [7; 32]), Ok(false));
        assert_eq!(schema.supports(4, 1, 0, 0, 2, [7; 32]), Ok(false));
        assert_eq!(schema.supports(4, 1, 0, 0, 1, [8; 32]), Ok(false));
        assert_eq!(schema.supports(3, 1, 0, 0, 0, [7; 32]), Err(()));
    }

    #[test]
    fn receipt_success_rejects_neutral_and_unknown_roles() {
        assert!(RenderReceipt::success(0, 1, [1; 32], 4).is_none());
        assert!(RenderReceipt::success(1, 0, [1; 32], 4).is_none());
        assert!(RenderReceipt::success(1, 6, [1; 32], 4).is_none());
        assert_eq!(
            RenderReceipt::success(9, 5, [2; 32], 17).unwrap(),
            RenderReceipt {
                render_request_id: 9,
                operation_role: 5,
                input_artifact_sha256: [2; 32],
                output_len: 17,
                ..RenderReceipt::default()
            }
        );
    }

    #[test]
    fn owned_buffers_and_failure_family_destroy_to_neutral() {
        assert_eq!(MAX_FAILURE_FIELD_PATH_BYTES, 4_096);
        assert_eq!(MAX_FAILURE_DIAGNOSTIC_BYTES, 16_384);
        let mut buffer = Buffer::from_vec(b"owned".to_vec());
        assert!(!buffer.data.is_null());
        assert_eq!(buffer.len, 5);
        // SAFETY: this test retains the unique owner and destroys it once.
        unsafe { buffer.destroy() };
        assert!(buffer.data.is_null());
        assert_eq!(buffer.len, 0);

        let mut failure = Failure {
            domain: 2,
            detail_code: 17,
            field_path: Buffer::from_vec(b"config.field".to_vec()),
            diagnostic: Buffer::from_vec(b"invalid descriptor".to_vec()),
            ..Failure::default()
        };
        // SAFETY: both nested allocations are unique owners from this module.
        unsafe { failure.destroy() };
        assert_eq!(failure.domain, 0);
        assert_eq!(failure.detail_code, 0);
        assert!(failure.field_path.data.is_null());
        assert!(failure.diagnostic.data.is_null());
    }
}
