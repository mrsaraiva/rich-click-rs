use click::snapshot::{
    CommandKind, ParameterKind, RenderGraphIndex, RenderNodeIdentity, RenderParameterIdentity,
    RenderRegistrationIdentity,
};
use rich_click_rs::generated_config::{
    apply_groups_patch, resolve_groups, CommandGroup, ConfigErrorCode, GroupsLedger, GroupsPatch,
    Ledger, OptionGroup, Patch, StyleSpec,
};

const FINGERPRINT: [u8; 32] = [0x5a; 32];

fn option_group(target: u64, items: Vec<u64>) -> OptionGroup {
    OptionGroup {
        command_graph_fingerprint: FINGERPRINT,
        target_command_id: target,
        name: "Primary options".to_owned(),
        item_ids: items,
        help: Some("Frequently used".to_owned()),
        inline_help_in_title: Some(true),
        title_style: Some(StyleSpec::parse("bold cyan").unwrap()),
        help_style: None,
    }
}

fn command_group(target: u64, items: Vec<u64>) -> CommandGroup {
    CommandGroup {
        command_graph_fingerprint: FINGERPRINT,
        target_command_id: target,
        name: "Commands".to_owned(),
        item_ids: items,
        help: None,
        inline_help_in_title: None,
        title_style: None,
        help_style: Some(StyleSpec::parse("dim").unwrap()),
    }
}

fn graph() -> RenderGraphIndex {
    RenderGraphIndex {
        nodes: vec![
            RenderNodeIdentity {
                id: 1,
                kind: CommandKind::Group,
            },
            RenderNodeIdentity {
                id: 2,
                kind: CommandKind::Command,
            },
        ],
        parameters: vec![RenderParameterIdentity {
            id: 10,
            owner_node_id: 1,
            kind: ParameterKind::Option,
        }],
        registrations: vec![RenderRegistrationIdentity {
            id: 20,
            parent_node_id: 1,
            target_node_id: 2,
        }],
        maximum_node_id: 2,
        maximum_parameter_id: 10,
        maximum_registration_id: 20,
        graph_feature_bits: 0,
    }
}

#[test]
fn stable_id_groups_resolve_and_bind_against_the_whole_graph() {
    let resolved = resolve_groups(&GroupsLedger {
        options: Ledger::Value(vec![option_group(1, vec![10])]),
        commands: Ledger::Value(vec![command_group(1, vec![20])]),
    })
    .unwrap();

    assert_eq!(resolved.options().len(), 1);
    assert_eq!(resolved.commands().len(), 1);
    assert_eq!(resolved.options_for_target(1).count(), 1);
    assert_eq!(resolved.commands_for_target(2).count(), 0);
    resolved.validate_binding(&FINGERPRINT, &graph()).unwrap();
}

#[test]
fn wrong_graph_is_rejected_before_inactive_target_filtering() {
    let resolved = resolve_groups(&GroupsLedger {
        options: Ledger::Value(vec![option_group(2, Vec::new())]),
        commands: Ledger::Inherit,
    })
    .unwrap();
    let error = resolved
        .validate_binding(&[0x33; 32], &graph())
        .unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::GraphMismatch);
    assert_eq!(error.path, "groups.options[0].command_graph_fingerprint");
}

#[test]
fn every_fingerprint_is_checked_before_any_reference_is_resolved() {
    let mut wrong_graph = command_group(1, vec![20]);
    wrong_graph.command_graph_fingerprint = [0x44; 32];
    let resolved = resolve_groups(&GroupsLedger {
        options: Ledger::Value(vec![option_group(99, vec![999])]),
        commands: Ledger::Value(vec![wrong_graph]),
    })
    .unwrap();

    let error = resolved
        .validate_binding(&FINGERPRINT, &graph())
        .unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::GraphMismatch);
    assert_eq!(error.path, "groups.commands[0].command_graph_fingerprint");
}

#[test]
fn option_and_registration_ids_must_match_kind_and_target() {
    let wrong_option = resolve_groups(&GroupsLedger {
        options: Ledger::Value(vec![option_group(2, vec![10])]),
        commands: Ledger::Inherit,
    })
    .unwrap();
    assert_eq!(
        wrong_option
            .validate_binding(&FINGERPRINT, &graph())
            .unwrap_err()
            .code,
        ConfigErrorCode::UnknownReference
    );

    let wrong_registration = resolve_groups(&GroupsLedger {
        options: Ledger::Inherit,
        commands: Ledger::Value(vec![command_group(2, vec![20])]),
    })
    .unwrap();
    assert_eq!(
        wrong_registration
            .validate_binding(&FINGERPRINT, &graph())
            .unwrap_err()
            .code,
        ConfigErrorCode::UnknownReference
    );
}

#[test]
fn empty_command_group_cannot_target_a_leaf_command() {
    let resolved = resolve_groups(&GroupsLedger {
        options: Ledger::Inherit,
        commands: Ledger::Value(vec![command_group(2, Vec::new())]),
    })
    .unwrap();
    let error = resolved
        .validate_binding(&FINGERPRINT, &graph())
        .unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::UnknownReference);
    assert_eq!(error.path, "groups.commands[0].target_command_id");
}

#[test]
fn duplicate_membership_is_target_local_and_group_names_may_repeat() {
    let mut second = option_group(1, vec![10]);
    second.name = "Primary options".to_owned();
    let error = resolve_groups(&GroupsLedger {
        options: Ledger::Value(vec![option_group(1, vec![10]), second]),
        commands: Ledger::Inherit,
    })
    .unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::DuplicateId);
    assert_eq!(error.path, "groups.options[1].item_ids[0]");

    let distinct_target = resolve_groups(&GroupsLedger {
        options: Ledger::Value(vec![option_group(1, vec![10]), option_group(2, vec![10])]),
        commands: Ledger::Inherit,
    });
    assert!(distinct_target.is_ok());
}

#[test]
fn failed_patch_is_atomic_and_inherit_resets_to_empty() {
    let mut ledger = GroupsLedger {
        options: Ledger::Value(vec![option_group(1, vec![10])]),
        commands: Ledger::Inherit,
    };
    let before = ledger.clone();
    let mut invalid = option_group(1, vec![11]);
    invalid.name.clear();
    let error = apply_groups_patch(
        &mut ledger,
        GroupsPatch {
            options: Patch::Value(vec![invalid]),
            commands: Patch::Absent,
        },
    )
    .unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::Conflict);
    assert_eq!(ledger, before);

    let resolved = apply_groups_patch(
        &mut ledger,
        GroupsPatch {
            options: Patch::Inherit,
            commands: Patch::Absent,
        },
    )
    .unwrap();
    assert!(resolved.options().is_empty());
    assert_eq!(ledger.options, Ledger::Inherit);
}

#[test]
fn null_nonempty_and_finite_limits_are_strict() {
    let error = resolve_groups(&GroupsLedger {
        options: Ledger::Null,
        commands: Ledger::Inherit,
    })
    .unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::NullNotAllowed);

    let mut unnamed = option_group(1, Vec::new());
    unnamed.name.clear();
    assert_eq!(
        resolve_groups(&GroupsLedger {
            options: Ledger::Value(vec![unnamed]),
            commands: Ledger::Inherit,
        })
        .unwrap_err()
        .code,
        ConfigErrorCode::Conflict
    );

    let oversized = command_group(1, vec![1; 4_097]);
    assert_eq!(
        resolve_groups(&GroupsLedger {
            options: Ledger::Inherit,
            commands: Ledger::Value(vec![oversized]),
        })
        .unwrap_err()
        .code,
        ConfigErrorCode::LimitExceeded
    );

    let mut oversized_text = option_group(1, Vec::new());
    oversized_text.help = Some("x".repeat(65_536));
    assert_eq!(
        resolve_groups(&GroupsLedger {
            options: Ledger::Value(vec![oversized_text]),
            commands: Ledger::Inherit,
        })
        .unwrap_err()
        .code,
        ConfigErrorCode::LimitExceeded
    );

    let too_many_references = (0..17)
        .map(|index| {
            let start = index * 4_096 + 1;
            option_group(1, (start..start + 4_096).collect())
        })
        .collect();
    let error = resolve_groups(&GroupsLedger {
        options: Ledger::Value(too_many_references),
        commands: Ledger::Inherit,
    })
    .unwrap_err();
    assert_eq!(error.code, ConfigErrorCode::LimitExceeded);
    assert_eq!(error.path, "groups");
}

#[test]
fn resolved_serialization_and_all_record_getters_are_stable() {
    let resolved = resolve_groups(&GroupsLedger {
        options: Ledger::Value(vec![option_group(1, vec![10])]),
        commands: Ledger::Value(vec![command_group(1, vec![20])]),
    })
    .unwrap();
    let option = &resolved.options()[0];
    assert_eq!(option.command_graph_fingerprint(), &FINGERPRINT);
    assert_eq!(option.target_command_id(), 1);
    assert_eq!(option.name(), "Primary options");
    assert_eq!(option.item_ids(), &[10]);
    assert_eq!(option.help(), Some("Frequently used"));
    assert_eq!(option.inline_help_in_title(), Some(true));
    assert_eq!(option.title_style().unwrap().as_str(), "bold cyan");
    assert!(option.help_style().is_none());

    let command = &resolved.commands()[0];
    assert_eq!(command.command_graph_fingerprint(), &FINGERPRINT);
    assert_eq!(command.target_command_id(), 1);
    assert_eq!(command.name(), "Commands");
    assert_eq!(command.item_ids(), &[20]);
    assert_eq!(command.help(), None);
    assert_eq!(command.inline_help_in_title(), None);
    assert!(command.title_style().is_none());
    assert_eq!(command.help_style().unwrap().as_str(), "dim");

    let json = serde_json::to_value(&resolved).unwrap();
    assert_eq!(json["options"][0]["target_command_id"], 1);
    assert_eq!(json["commands"][0]["item_ids"], serde_json::json!([20]));
}
