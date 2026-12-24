//! Fixed-width outer records for the generated configuration descriptor.

use std::mem::size_of;

use super::RichClickBytes;

pub(crate) const MAX_CONFIG_DESCRIPTOR_BYTES: u64 = 1_048_576;
pub(crate) const MAX_CONFIG_LIST_ITEMS: u64 = 4_096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DescriptorErrorCode {
    LimitExceeded = 10,
    ReservedNonzero = 15,
    MalformedUtf8 = 16,
    InvalidDescriptor = 17,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct DescriptorError {
    pub(crate) code: DescriptorErrorCode,
    pub(crate) path: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct DescriptorCopyBudget {
    remaining: u64,
}

impl Default for DescriptorCopyBudget {
    fn default() -> Self {
        Self {
            remaining: MAX_CONFIG_DESCRIPTOR_BYTES,
        }
    }
}

impl DescriptorCopyBudget {
    fn charge(&mut self, bytes: u64, path: &'static str) -> Result<(), DescriptorError> {
        self.remaining = self.remaining.checked_sub(bytes).ok_or(DescriptorError {
            code: DescriptorErrorCode::LimitExceeded,
            path,
        })?;
        Ok(())
    }
}

pub(crate) fn copy_utf8(
    value: RichClickBytes,
    maximum_bytes: u64,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<String, DescriptorError> {
    let bytes = copy_slice(value.data, value.len, maximum_bytes, path, budget)?;
    String::from_utf8(bytes).map_err(|_| DescriptorError {
        code: DescriptorErrorCode::MalformedUtf8,
        path,
    })
}

pub(crate) fn copy_slice<T: Copy>(
    data: *const T,
    count: u64,
    maximum_items: u64,
    path: &'static str,
    budget: &mut DescriptorCopyBudget,
) -> Result<Vec<T>, DescriptorError> {
    if count > maximum_items {
        return Err(DescriptorError {
            code: DescriptorErrorCode::LimitExceeded,
            path,
        });
    }
    if count == 0 {
        return if data.is_null() {
            Ok(Vec::new())
        } else {
            Err(DescriptorError {
                code: DescriptorErrorCode::InvalidDescriptor,
                path,
            })
        };
    }
    if data.is_null() {
        return Err(DescriptorError {
            code: DescriptorErrorCode::InvalidDescriptor,
            path,
        });
    }
    if (data as usize) % std::mem::align_of::<T>() != 0 {
        return Err(DescriptorError {
            code: DescriptorErrorCode::InvalidDescriptor,
            path,
        });
    }
    let item_size = u64::try_from(size_of::<T>()).map_err(|_| DescriptorError {
        code: DescriptorErrorCode::LimitExceeded,
        path,
    })?;
    if item_size == 0 {
        return Err(DescriptorError {
            code: DescriptorErrorCode::InvalidDescriptor,
            path,
        });
    }
    let byte_len = count.checked_mul(item_size).ok_or(DescriptorError {
        code: DescriptorErrorCode::LimitExceeded,
        path,
    })?;
    if byte_len > isize::MAX as u64 {
        return Err(DescriptorError {
            code: DescriptorErrorCode::LimitExceeded,
            path,
        });
    }
    budget.charge(byte_len, path)?;
    let length = usize::try_from(count).map_err(|_| DescriptorError {
        code: DescriptorErrorCode::LimitExceeded,
        path,
    })?;
    // SAFETY: The C descriptor contract requires this aligned range to be
    // readable and stable for the synchronous copy. Bounds and arithmetic are
    // validated above, and the returned vector no longer borrows the range.
    Ok(unsafe { std::slice::from_raw_parts(data, length) }.to_vec())
}

#[cfg(test)]
mod tests {
    use std::ptr;

    use super::*;
    use crate::config_descriptor_generated::{
        GENERATED_CONFIG_FIELD_COUNT, GENERATED_CONFIG_FIELDS, GENERATED_CONFIG_SCHEMA_SHA256,
        RichClickConfigInputDescriptor, RichClickConfigPatchDescriptor,
        RichClickResolvedConfigDescriptor,
    };

    #[test]
    fn generated_inventory_matches_canonical_core() {
        assert_eq!(GENERATED_CONFIG_FIELD_COUNT, 152);
        let generated = GENERATED_CONFIG_FIELDS
            .iter()
            .map(|field| field.path)
            .collect::<Vec<_>>();
        assert_eq!(
            generated,
            rich_click_rs::generated_config::implemented_field_paths()
        );
        assert_eq!(
            rich_click_rs::generated_config::CONFIG_SCHEMA_SHA256,
            GENERATED_CONFIG_SCHEMA_SHA256
        );
    }

    #[test]
    fn outer_descriptor_defaults_are_versioned_and_reserved_zero() {
        let input = RichClickConfigInputDescriptor::default();
        let patch = RichClickConfigPatchDescriptor::default();
        let resolved = RichClickResolvedConfigDescriptor::default();
        assert_eq!(input.reserved, [0; 4]);
        assert_eq!(patch.reserved, [0; 4]);
        assert_eq!(resolved.reserved, [0; 4]);
        assert_eq!(input.abi_size as usize, size_of_val(&input));
        assert_eq!(patch.abi_size as usize, size_of_val(&patch));
        assert_eq!(resolved.abi_size as usize, size_of_val(&resolved));
    }

    #[test]
    fn descriptor_copy_is_bounded_canonical_and_owned() {
        let source = b"hello".to_vec();
        let mut budget = DescriptorCopyBudget::default();
        let copy = copy_utf8(
            RichClickBytes {
                data: source.as_ptr(),
                len: source.len() as u64,
            },
            32,
            "field",
            &mut budget,
        )
        .unwrap();
        drop(source);
        assert_eq!(copy, "hello");

        let mut budget = DescriptorCopyBudget::default();
        assert_eq!(
            copy_slice::<u8>(ptr::null(), 1, 4, "field", &mut budget)
                .unwrap_err()
                .code,
            DescriptorErrorCode::InvalidDescriptor
        );
        assert_eq!(
            copy_slice::<u8>(std::ptr::dangling(), 0, 4, "field", &mut budget)
                .unwrap_err()
                .code,
            DescriptorErrorCode::InvalidDescriptor
        );
        assert_eq!(
            copy_slice::<u8>(std::ptr::dangling(), 5, 4, "field", &mut budget)
                .unwrap_err()
                .code,
            DescriptorErrorCode::LimitExceeded
        );
    }

    #[test]
    fn descriptor_copy_rejects_malformed_utf8_and_aggregate_overflow() {
        let invalid_utf8 = [0xff];
        let mut budget = DescriptorCopyBudget::default();
        assert_eq!(
            copy_utf8(
                RichClickBytes {
                    data: invalid_utf8.as_ptr(),
                    len: 1,
                },
                4,
                "field",
                &mut budget,
            )
            .unwrap_err()
            .code,
            DescriptorErrorCode::MalformedUtf8
        );

        let source = [0u8; 2];
        let mut budget = DescriptorCopyBudget { remaining: 1 };
        assert_eq!(
            copy_slice(source.as_ptr(), 2, 2, "field", &mut budget)
                .unwrap_err()
                .code,
            DescriptorErrorCode::LimitExceeded
        );
    }
}
