//! Exact schema identities used by the renderer ABI-v1 metadata exports.

use crate::v1_contract::{SNAPSHOT_KIND_ERROR_BUNDLE, SNAPSHOT_KIND_HELP_BUNDLE, SupportedSchema};

pub(crate) const PACKAGE_VERSION: &str = env!("CARGO_PKG_VERSION");

pub(crate) fn supported_snapshot_schemas() -> [SupportedSchema; 2] {
    let common = SupportedSchema {
        artifact_kind: 0,
        schema_major: u32::from(click::snapshot::SCHEMA_MAJOR),
        schema_minor: u32::from(click::snapshot::SCHEMA_MINOR),
        allowed_header_features: click::snapshot::RENDER_BUNDLE_HEADER_FEATURE_MASK,
        supported_graph_features: click::snapshot::KNOWN_GRAPH_FEATURE_MASK,
        schema_sha256: click::snapshot::SCHEMA_SOURCE_SHA256,
    };
    [
        SupportedSchema {
            artifact_kind: SNAPSHOT_KIND_HELP_BUNDLE,
            ..common
        },
        SupportedSchema {
            artifact_kind: SNAPSHOT_KIND_ERROR_BUNDLE,
            ..common
        },
    ]
}

pub(crate) fn config_schema_identity() -> (u16, u16, &'static str, &'static [u8]) {
    (
        u16::try_from(rich_click_rs::generated_config::CONFIG_SCHEMA_MAJOR)
            .expect("config schema major fits the frozen ABI field"),
        u16::try_from(rich_click_rs::generated_config::CONFIG_SCHEMA_MINOR)
            .expect("config schema minor fits the frozen ABI field"),
        rich_click_rs::generated_config::CONFIG_SCHEMA_SHA256,
        rich_click_rs::generated_config::CONFIG_SCHEMA_BYTES,
    )
}

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    use super::*;
    use crate::config_descriptor_generated::GENERATED_CONFIG_SCHEMA_SHA256_BYTES;

    #[test]
    fn snapshot_metadata_is_exact_for_both_renderer_bundle_kinds() {
        let schemas = supported_snapshot_schemas();
        assert_eq!(schemas[0].artifact_kind, SNAPSHOT_KIND_HELP_BUNDLE);
        assert_eq!(schemas[1].artifact_kind, SNAPSHOT_KIND_ERROR_BUNDLE);
        for schema in schemas {
            assert_eq!(schema.schema_major, 1);
            assert_eq!(schema.schema_minor, 0);
            assert_eq!(schema.allowed_header_features, 0);
            assert_eq!(schema.supported_graph_features, 1);
            assert_eq!(schema.schema_sha256, click::snapshot::SCHEMA_SOURCE_SHA256);
        }
    }

    #[test]
    fn config_schema_source_hash_matches_core_and_generated_descriptors() {
        let (major, minor, text_hash, bytes) = config_schema_identity();
        assert_eq!((major, minor), (1, 0));
        let actual_hash: [u8; 32] = Sha256::digest(bytes).into();
        assert_eq!(actual_hash, GENERATED_CONFIG_SCHEMA_SHA256_BYTES);
        let rendered = GENERATED_CONFIG_SCHEMA_SHA256_BYTES
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        assert_eq!(text_hash, rendered);
        assert!(!PACKAGE_VERSION.is_empty());
    }
}
