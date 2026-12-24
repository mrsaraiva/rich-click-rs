// The snapshot-renderer crate currently exposes a convenience that renders
// plain and ANSI together. The C ABI selects exactly one mode, so this module
// compiles the same reviewed implementation and exposes a crate-private entry
// that calls its one-mode bounded writer directly.
#[allow(dead_code)]
mod implementation {
    pub(crate) fn render_selected(
        bytes: &[u8],
        limits: SnapshotLimits,
        options: RenderOptions,
        ansi: bool,
    ) -> Result<Vec<u8>, RenderError> {
        validate_options(options)?;
        let snapshot = Snapshot::decode(bytes, limits)?;
        validate_render_content(&snapshot)?;
        if matches!(snapshot, Snapshot::Command(_)) {
            return Err(RenderError::UnsupportedArtifact(
                "Command snapshots have no render outcome",
            ));
        }
        let color_system = ansi.then(|| options.ansi_color.rich());
        render_one(&snapshot, options, color_system)
    }

    include!("../../snapshot-renderer/src/render.rs");
}

pub(crate) use implementation::render_selected;
pub(crate) use implementation::{AnsiColor, RenderError, RenderFailureCode, RenderOptions};

// This module is the invariant CSB-v1 intake and graph-binding slice. It is
// wired into the exported renderer only when the generated configuration
// schema reaches its reviewed zero-pending checkpoint; until then the public
// ABI remains the previously reviewed pre-v1 surface.
#[allow(dead_code)]
pub(crate) mod v1 {
    use std::collections::HashSet;

    use click::snapshot::{
        CommandKind, HelpBundle, OptionSpelling, ParameterKind, RenderOperationRole,
        SnapshotArtifact, SnapshotDocument, SnapshotError, SnapshotLimits, SpellingBranch,
    };
    use sha2::{Digest, Sha256};

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(crate) enum Operation {
        Help,
        Usage,
        Error,
    }

    #[derive(Debug)]
    pub(crate) enum DecodeFailure {
        Snapshot(SnapshotError),
        OperationMismatch,
    }

    impl From<SnapshotError> for DecodeFailure {
        fn from(value: SnapshotError) -> Self {
            Self::Snapshot(value)
        }
    }

    #[derive(Debug)]
    pub(crate) struct DecodedInput {
        pub(crate) document: SnapshotDocument,
        pub(crate) render_request_id: u64,
        pub(crate) receipt_role: u32,
        pub(crate) input_sha256: [u8; 32],
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(crate) enum SpellingStyleSlot {
        Long,
        NegativeLong,
        Short,
        NegativeShort,
    }

    /// Select the generated style slot only from the snapshot's semantic
    /// branch. Text, vector position, and common `--no-` conventions are not
    /// consulted. A missing negative override falls back to the ordinary slot.
    pub(crate) fn spelling_style_slot(
        spelling: &OptionSpelling,
        long_form: bool,
        has_negative_override: bool,
    ) -> SpellingStyleSlot {
        match (long_form, spelling.branch, has_negative_override) {
            (true, SpellingBranch::Secondary, true) => SpellingStyleSlot::NegativeLong,
            (true, _, _) => SpellingStyleSlot::Long,
            (false, SpellingBranch::Secondary, true) => SpellingStyleSlot::NegativeShort,
            (false, _, _) => SpellingStyleSlot::Short,
        }
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(crate) struct InvalidTemplate;

    /// Format the already validated canonical range fragment. The fragment is
    /// opaque presentation data: this path never parses endpoints or derives a
    /// range from a metavar.
    pub(crate) fn format_range(
        canonical_fragment: &str,
        range_template: &str,
        appended_range_template: &str,
    ) -> Result<(String, String), InvalidTemplate> {
        let dedicated = substitute_once(range_template, canonical_fragment)?;
        let appended = substitute_once(appended_range_template, &dedicated)?;
        Ok((dedicated, appended))
    }

    fn substitute_once(template: &str, value: &str) -> Result<String, InvalidTemplate> {
        let (prefix, suffix) = template.split_once("{}").ok_or(InvalidTemplate)?;
        if suffix.contains("{}") || prefix.contains(['{', '}']) || suffix.contains(['{', '}']) {
            return Err(InvalidTemplate);
        }
        let mut result = String::with_capacity(prefix.len() + value.len() + suffix.len());
        result.push_str(prefix);
        result.push_str(value);
        result.push_str(suffix);
        Ok(result)
    }

    pub(crate) fn decode_owned(
        bytes: Vec<u8>,
        limits: SnapshotLimits,
        operation: Operation,
    ) -> Result<DecodedInput, DecodeFailure> {
        let input_sha256 = Sha256::digest(&bytes).into();
        let artifact = SnapshotArtifact::from_bytes(bytes, limits)?;
        let document = artifact.decode(limits)?;
        let (render_request_id, receipt_role) = match (&document, operation) {
            (SnapshotDocument::HelpBundle(bundle), Operation::Help) => {
                (bundle.render_request_id, bundle.operation_role as u32)
            }
            (SnapshotDocument::HelpBundle(bundle), Operation::Usage) => {
                (bundle.render_request_id, 5)
            }
            (SnapshotDocument::ErrorBundle(bundle), Operation::Error)
                if bundle.operation_role == RenderOperationRole::StructuredError =>
            {
                (
                    bundle.render_request_id,
                    RenderOperationRole::StructuredError as u32,
                )
            }
            _ => return Err(DecodeFailure::OperationMismatch),
        };
        Ok(DecodedInput {
            document,
            render_request_id,
            receipt_role,
            input_sha256,
        })
    }

    #[derive(Clone, Copy, Debug)]
    pub(crate) struct GroupBinding<'a> {
        pub(crate) graph_fingerprint: &'a [u8; 32],
        pub(crate) target_command_id: u64,
        pub(crate) item_ids: &'a [u64],
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(crate) enum BindingFailureCode {
        DuplicateId = 11,
        GraphMismatch = 12,
        UnknownReference = 13,
    }

    #[derive(Debug, Eq, PartialEq)]
    pub(crate) struct BindingFailure {
        pub(crate) code: BindingFailureCode,
        pub(crate) path: String,
    }

    #[derive(Debug, Default, Eq, PartialEq)]
    pub(crate) struct ActiveBindings {
        pub(crate) option_groups: Vec<usize>,
        pub(crate) command_groups: Vec<usize>,
    }

    pub(crate) fn bind_groups(
        bundle: &HelpBundle,
        option_groups: &[GroupBinding<'_>],
        command_groups: &[GroupBinding<'_>],
    ) -> Result<ActiveBindings, BindingFailure> {
        let mut option_memberships = HashSet::new();
        for (group_index, group) in option_groups.iter().enumerate() {
            validate_common(bundle, *group, "groups.options", group_index, false)?;
            for (item_index, item_id) in group.item_ids.iter().copied().enumerate() {
                let valid = bundle.graph_index.parameters.iter().any(|identity| {
                    identity.id == item_id
                        && identity.owner_node_id == group.target_command_id
                        && identity.kind == ParameterKind::Option
                });
                if !valid {
                    return Err(binding_failure(
                        BindingFailureCode::UnknownReference,
                        "groups.options",
                        group_index,
                        Some(item_index),
                    ));
                }
                if !option_memberships.insert((group.target_command_id, item_id)) {
                    return Err(binding_failure(
                        BindingFailureCode::DuplicateId,
                        "groups.options",
                        group_index,
                        Some(item_index),
                    ));
                }
            }
        }

        let mut command_memberships = HashSet::new();
        for (group_index, group) in command_groups.iter().enumerate() {
            validate_common(bundle, *group, "groups.commands", group_index, true)?;
            for (item_index, item_id) in group.item_ids.iter().copied().enumerate() {
                let valid = bundle.graph_index.registrations.iter().any(|identity| {
                    identity.id == item_id && identity.parent_node_id == group.target_command_id
                });
                if !valid {
                    return Err(binding_failure(
                        BindingFailureCode::UnknownReference,
                        "groups.commands",
                        group_index,
                        Some(item_index),
                    ));
                }
                if !command_memberships.insert((group.target_command_id, item_id)) {
                    return Err(binding_failure(
                        BindingFailureCode::DuplicateId,
                        "groups.commands",
                        group_index,
                        Some(item_index),
                    ));
                }
            }
        }

        Ok(ActiveBindings {
            option_groups: option_groups
                .iter()
                .enumerate()
                .filter_map(|(index, group)| {
                    (group.target_command_id == bundle.target_node_id).then_some(index)
                })
                .collect(),
            command_groups: command_groups
                .iter()
                .enumerate()
                .filter_map(|(index, group)| {
                    (group.target_command_id == bundle.target_node_id).then_some(index)
                })
                .collect(),
        })
    }

    fn validate_common(
        bundle: &HelpBundle,
        group: GroupBinding<'_>,
        root: &str,
        group_index: usize,
        requires_children: bool,
    ) -> Result<(), BindingFailure> {
        if group.graph_fingerprint != &bundle.graph_fingerprint {
            return Err(binding_failure(
                BindingFailureCode::GraphMismatch,
                root,
                group_index,
                None,
            ));
        }
        if !bundle.graph_index.nodes.iter().any(|node| {
            node.id == group.target_command_id
                && (!requires_children
                    || matches!(node.kind, CommandKind::Group | CommandKind::Collection))
        }) {
            return Err(binding_failure(
                BindingFailureCode::UnknownReference,
                root,
                group_index,
                None,
            ));
        }
        Ok(())
    }

    fn binding_failure(
        code: BindingFailureCode,
        root: &str,
        group_index: usize,
        item_index: Option<usize>,
    ) -> BindingFailure {
        let path = item_index.map_or_else(
            || format!("{root}[{group_index}].target_command_id"),
            |item_index| format!("{root}[{group_index}].item_ids[{item_index}]"),
        );
        BindingFailure { code, path }
    }

    #[cfg(test)]
    mod tests {
        use click::snapshot::{
            CommandKind, HelpBundle, OptionSpelling, RenderCommandView, RenderContextView,
            RenderGraphIndex, RenderNodeIdentity, RenderOperationRole, RenderParameterIdentity,
            RenderRegistrationIdentity, SnapshotArtifact, SnapshotDocument, SnapshotLimits,
        };
        use sha2::Digest;

        use super::{
            BindingFailureCode, GroupBinding, Operation, SpellingStyleSlot, bind_groups,
            decode_owned, format_range, spelling_style_slot,
        };

        fn help_bundle() -> HelpBundle {
            HelpBundle {
                command: RenderCommandView {
                    target_node_id: 1,
                    kind: CommandKind::Group,
                    target_registration_id: None,
                    canonical_name: Some("root".to_owned()),
                    command_path: "root".to_owned(),
                    usage: "Usage: root [OPTIONS]\n".to_owned(),
                    help: Some("help".to_owned()),
                    epilog: None,
                    short_help: None,
                    deprecated_reason: None,
                    effective_parameters: Vec::new(),
                    effective_registrations: Vec::new(),
                    graph_feature_bits: 0,
                },
                context: RenderContextView {
                    active_context_id: 1,
                    command_path: "root".to_owned(),
                    terminal_width: 80,
                    terminal_height: 24,
                    maximum_content_width: None,
                    terminal_capability_bits: 1,
                    color_policy: 1,
                    show_default_policy: 1,
                    help_option_names: vec!["--help".to_owned()],
                    parameter_sources: Vec::new(),
                },
                graph_fingerprint: [7; 32],
                target_node_id: 1,
                target_registration_id: None,
                render_request_id: 41,
                graph_index: RenderGraphIndex {
                    nodes: vec![
                        RenderNodeIdentity {
                            id: 1,
                            kind: CommandKind::Group,
                        },
                        RenderNodeIdentity {
                            id: 2,
                            kind: CommandKind::Group,
                        },
                        RenderNodeIdentity {
                            id: 3,
                            kind: CommandKind::Command,
                        },
                    ],
                    parameters: vec![RenderParameterIdentity {
                        id: 10,
                        owner_node_id: 1,
                        kind: click::snapshot::ParameterKind::Option,
                    }],
                    registrations: vec![
                        RenderRegistrationIdentity {
                            id: 20,
                            parent_node_id: 1,
                            target_node_id: 2,
                        },
                        RenderRegistrationIdentity {
                            id: 21,
                            parent_node_id: 2,
                            target_node_id: 3,
                        },
                    ],
                    maximum_node_id: 3,
                    maximum_parameter_id: 10,
                    maximum_registration_id: 21,
                    graph_feature_bits: 0,
                },
                operation_role: RenderOperationRole::GroupHelp,
            }
        }

        #[test]
        fn decoder_preserves_request_role_and_private_copy_hash() {
            let artifact = SnapshotArtifact::encode(
                &SnapshotDocument::HelpBundle(help_bundle()),
                SnapshotLimits::default(),
            )
            .unwrap();
            let bytes = artifact.into_bytes();
            let expected_hash: [u8; 32] = sha2::Sha256::digest(&bytes).into();
            let decoded = decode_owned(bytes, SnapshotLimits::default(), Operation::Help).unwrap();
            assert_eq!(decoded.render_request_id, 41);
            assert_eq!(decoded.receipt_role, 2);
            assert_eq!(decoded.input_sha256, expected_hash);
            assert!(matches!(decoded.document, SnapshotDocument::HelpBundle(_)));
        }

        #[test]
        fn usage_role_is_standalone_and_wrong_bundle_operation_rejects() {
            let artifact = SnapshotArtifact::encode(
                &SnapshotDocument::HelpBundle(help_bundle()),
                SnapshotLimits::default(),
            )
            .unwrap();
            let bytes = artifact.as_bytes().to_vec();
            let decoded =
                decode_owned(bytes.clone(), SnapshotLimits::default(), Operation::Usage).unwrap();
            assert_eq!(decoded.render_request_id, 41);
            assert_eq!(decoded.receipt_role, 5);
            assert!(decode_owned(bytes, SnapshotLimits::default(), Operation::Error).is_err());
        }

        #[test]
        fn group_binding_validates_inactive_rules_before_target_selection() {
            let bundle = help_bundle();
            let good_option_ids = [10];
            let good_command_ids = [20];
            let good_options = [GroupBinding {
                graph_fingerprint: &bundle.graph_fingerprint,
                target_command_id: 1,
                item_ids: &good_option_ids,
            }];
            let good_commands = [GroupBinding {
                graph_fingerprint: &bundle.graph_fingerprint,
                target_command_id: 1,
                item_ids: &good_command_ids,
            }];
            let active = bind_groups(&bundle, &good_options, &good_commands).unwrap();
            assert_eq!(active.option_groups, vec![0]);
            assert_eq!(active.command_groups, vec![0]);

            let unknown_ids = [999];
            let inactive_stale = [GroupBinding {
                graph_fingerprint: &bundle.graph_fingerprint,
                target_command_id: 2,
                item_ids: &unknown_ids,
            }];
            let error = bind_groups(&bundle, &[], &inactive_stale).unwrap_err();
            assert_eq!(error.code, BindingFailureCode::UnknownReference);
            assert_eq!(error.path, "groups.commands[0].item_ids[0]");
        }

        #[test]
        fn group_binding_rejects_wrong_graph_kind_and_duplicate_membership() {
            let bundle = help_bundle();
            let ids = [10];
            let wrong_graph = [GroupBinding {
                graph_fingerprint: &[9; 32],
                target_command_id: 1,
                item_ids: &ids,
            }];
            assert_eq!(
                bind_groups(&bundle, &wrong_graph, &[]).unwrap_err().code,
                BindingFailureCode::GraphMismatch
            );

            let registration_as_option = [20];
            let wrong_kind = [GroupBinding {
                graph_fingerprint: &bundle.graph_fingerprint,
                target_command_id: 1,
                item_ids: &registration_as_option,
            }];
            assert_eq!(
                bind_groups(&bundle, &wrong_kind, &[]).unwrap_err().code,
                BindingFailureCode::UnknownReference
            );

            let wrong_target_kind = [GroupBinding {
                graph_fingerprint: &bundle.graph_fingerprint,
                target_command_id: 3,
                item_ids: &[],
            }];
            let error = bind_groups(&bundle, &[], &wrong_target_kind).unwrap_err();
            assert_eq!(error.code, BindingFailureCode::UnknownReference);
            assert_eq!(error.path, "groups.commands[0].target_command_id");

            let duplicate = [
                GroupBinding {
                    graph_fingerprint: &bundle.graph_fingerprint,
                    target_command_id: 1,
                    item_ids: &ids,
                },
                GroupBinding {
                    graph_fingerprint: &bundle.graph_fingerprint,
                    target_command_id: 1,
                    item_ids: &ids,
                },
            ];
            assert_eq!(
                bind_groups(&bundle, &duplicate, &[]).unwrap_err().code,
                BindingFailureCode::DuplicateId
            );
        }

        #[test]
        fn spelling_styles_use_only_semantic_secondary_branch() {
            let primary_named_like_negative = OptionSpelling {
                spelling: "--no-cache".to_owned(),
                branch: click::snapshot::SpellingBranch::Primary,
            };
            let secondary_without_prefix = OptionSpelling {
                spelling: "--disable".to_owned(),
                branch: click::snapshot::SpellingBranch::Secondary,
            };
            assert_eq!(
                spelling_style_slot(&primary_named_like_negative, true, true),
                SpellingStyleSlot::Long
            );
            assert_eq!(
                spelling_style_slot(&secondary_without_prefix, true, true),
                SpellingStyleSlot::NegativeLong
            );
            assert_eq!(
                spelling_style_slot(&secondary_without_prefix, false, true),
                SpellingStyleSlot::NegativeShort
            );
            assert_eq!(
                spelling_style_slot(&secondary_without_prefix, true, false),
                SpellingStyleSlot::Long
            );
        }

        #[test]
        fn range_templates_consume_the_canonical_fragment_once() {
            let (dedicated, appended) = format_range("1<=x<9", "range: {}", " [{}]").unwrap();
            assert_eq!(dedicated, "range: 1<=x<9");
            assert_eq!(appended, " [range: 1<=x<9]");
            assert!(format_range("ignored", "{} {}", "{}").is_err());
            assert!(format_range("ignored", "missing", "{}").is_err());
        }
    }
}
