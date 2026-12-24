//! Native owners for ABI-v1 configuration construction and publication.
//!
//! Foreign descriptors are copied by `config_conversion` before this module
//! receives them.  A published config is immutable and owns every allocation
//! referenced by its read-only resolved descriptor.

use rich_click_rs::generated_config::{
    ConfigError, RichClickConfigBuilder as CoreBuilder, RichClickResolvedConfig,
};

use crate::config_conversion::{
    OwnedResolvedConfigProjection, copy_config_input, copy_config_patch, project_resolved_config,
};
use crate::config_descriptor_generated::{
    RichClickConfigInputDescriptor, RichClickConfigPatchDescriptor,
    RichClickResolvedConfigDescriptor,
};

pub(crate) struct ConfigBuilderOwner {
    inner: CoreBuilder,
}

impl ConfigBuilderOwner {
    pub(crate) fn from_descriptor(
        descriptor: RichClickConfigInputDescriptor,
    ) -> Result<Self, ConfigError> {
        let input = copy_config_input(descriptor)?;
        Ok(Self {
            inner: CoreBuilder::new(input)?,
        })
    }

    /// Apply one copied patch atomically.  CoreBuilder publishes neither its
    /// input ledger nor resolved value until every validation step succeeds.
    pub(crate) fn apply_patch(
        &mut self,
        descriptor: RichClickConfigPatchDescriptor,
    ) -> Result<(), ConfigError> {
        let patch = copy_config_patch(descriptor)?;
        self.inner.apply_patch(patch)
    }

    pub(crate) fn build(&self) -> ConfigOwner {
        ConfigOwner::new(self.inner.build())
    }
}

pub(crate) struct ConfigOwner {
    resolved: RichClickResolvedConfig,
    projection: OwnedResolvedConfigProjection,
    canonical_bytes: Box<[u8]>,
    fingerprint: [u8; 32],
}

impl ConfigOwner {
    fn new(resolved: RichClickResolvedConfig) -> Self {
        let projection = project_resolved_config(&resolved);
        let canonical_bytes = resolved.canonical_bytes().into_boxed_slice();
        let fingerprint = resolved.fingerprint();
        Self {
            resolved,
            projection,
            canonical_bytes,
            fingerprint,
        }
    }

    pub(crate) fn resolved(&self) -> &RichClickResolvedConfig {
        &self.resolved
    }

    pub(crate) fn descriptor(&self) -> &RichClickResolvedConfigDescriptor {
        self.projection.descriptor()
    }

    pub(crate) fn canonical_bytes(&self) -> &[u8] {
        &self.canonical_bytes
    }

    pub(crate) fn fingerprint(&self) -> [u8; 32] {
        self.fingerprint
    }
}

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    use super::*;
    use crate::config_descriptor_generated::{
        RICH_CLICK_CONFIG_STATE_VALUE, RichClickConfigBoolPatchCellDescriptor,
    };

    #[test]
    fn default_descriptor_builds_one_self_contained_immutable_owner() {
        let builder =
            ConfigBuilderOwner::from_descriptor(RichClickConfigInputDescriptor::default()).unwrap();
        let owner = builder.build();
        assert_eq!(
            owner.descriptor().abi_size as usize,
            std::mem::size_of_val(owner.descriptor())
        );
        assert!(!owner.canonical_bytes().is_empty());
        let digest: [u8; 32] = Sha256::digest(owner.canonical_bytes()).into();
        assert_eq!(owner.fingerprint(), digest);

        let moved = Box::new(owner);
        assert_eq!(moved.descriptor().schema_major, 1);
        assert_eq!(moved.descriptor().schema_minor, 0);
    }

    #[test]
    fn rejected_patch_preserves_the_previous_resolved_value() {
        let mut builder =
            ConfigBuilderOwner::from_descriptor(RichClickConfigInputDescriptor::default()).unwrap();
        let before = builder.build().canonical_bytes().to_vec();
        let mut patch = RichClickConfigPatchDescriptor::default();
        patch.patch.layout.commands_before_options = RichClickConfigBoolPatchCellDescriptor {
            state: RICH_CLICK_CONFIG_STATE_VALUE,
            value: 2,
            ..RichClickConfigBoolPatchCellDescriptor::default()
        };
        assert!(builder.apply_patch(patch).is_err());
        assert_eq!(builder.build().canonical_bytes(), before);
    }
}
