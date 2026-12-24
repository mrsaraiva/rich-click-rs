//! Generated stable-ID group configuration.

use std::collections::HashSet;

use click::snapshot::{CommandKind, ParameterKind, RenderGraphIndex};

use super::{ConfigError, ConfigErrorCode, Ledger, Patch, StyleSpec, MAX_TEXT_BYTES};

const MAX_GROUPS: usize = 1_024;
const MAX_ITEMS_PER_GROUP: usize = 4_096;
const MAX_TOTAL_ITEM_REFERENCES: usize = 65_536;
const MAX_CANONICAL_GROUP_BYTES: usize = 1_048_576;

/// A stable-ID option panel rule bound to one exact Click command graph.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct OptionGroup {
    pub command_graph_fingerprint: [u8; 32],
    pub target_command_id: u64,
    pub name: String,
    pub item_ids: Vec<u64>,
    pub help: Option<String>,
    pub inline_help_in_title: Option<bool>,
    pub title_style: Option<StyleSpec>,
    pub help_style: Option<StyleSpec>,
}

impl OptionGroup {
    pub fn command_graph_fingerprint(&self) -> &[u8; 32] {
        &self.command_graph_fingerprint
    }

    pub fn target_command_id(&self) -> u64 {
        self.target_command_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn item_ids(&self) -> &[u64] {
        &self.item_ids
    }

    pub fn help(&self) -> Option<&str> {
        self.help.as_deref()
    }

    pub fn inline_help_in_title(&self) -> Option<bool> {
        self.inline_help_in_title
    }

    pub fn title_style(&self) -> Option<&StyleSpec> {
        self.title_style.as_ref()
    }

    pub fn help_style(&self) -> Option<&StyleSpec> {
        self.help_style.as_ref()
    }
}

/// A stable-registration-ID command panel rule bound to one exact Click graph.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct CommandGroup {
    pub command_graph_fingerprint: [u8; 32],
    pub target_command_id: u64,
    pub name: String,
    pub item_ids: Vec<u64>,
    pub help: Option<String>,
    pub inline_help_in_title: Option<bool>,
    pub title_style: Option<StyleSpec>,
    pub help_style: Option<StyleSpec>,
}

impl CommandGroup {
    pub fn command_graph_fingerprint(&self) -> &[u8; 32] {
        &self.command_graph_fingerprint
    }

    pub fn target_command_id(&self) -> u64 {
        self.target_command_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn item_ids(&self) -> &[u64] {
        &self.item_ids
    }

    pub fn help(&self) -> Option<&str> {
        self.help.as_deref()
    }

    pub fn inline_help_in_title(&self) -> Option<bool> {
        self.inline_help_in_title
    }

    pub fn title_style(&self) -> Option<&StyleSpec> {
        self.title_style.as_ref()
    }

    pub fn help_style(&self) -> Option<&StyleSpec> {
        self.help_style.as_ref()
    }
}

/// Presence-bearing constructor ledger for generated group rules.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GroupsLedger {
    pub options: Ledger<Vec<OptionGroup>>,
    pub commands: Ledger<Vec<CommandGroup>>,
}

/// Incremental patch for generated group rules.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GroupsPatch {
    pub options: Patch<Vec<OptionGroup>>,
    pub commands: Patch<Vec<CommandGroup>>,
}

/// Validated immutable group configuration consumed by the renderer.
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Serialize)]
pub struct ResolvedGroupsConfig {
    options: Vec<OptionGroup>,
    commands: Vec<CommandGroup>,
}

impl ResolvedGroupsConfig {
    pub fn options(&self) -> &[OptionGroup] {
        &self.options
    }

    pub fn commands(&self) -> &[CommandGroup] {
        &self.commands
    }

    pub fn options_for_target(&self, target_command_id: u64) -> impl Iterator<Item = &OptionGroup> {
        self.options
            .iter()
            .filter(move |group| group.target_command_id == target_command_id)
    }

    pub fn commands_for_target(
        &self,
        target_command_id: u64,
    ) -> impl Iterator<Item = &CommandGroup> {
        self.commands
            .iter()
            .filter(move |group| group.target_command_id == target_command_id)
    }

    /// Validate every selector against the bundle's whole-graph index before
    /// a renderer filters rules for the requested target.
    pub fn validate_binding(
        &self,
        command_graph_fingerprint: &[u8; 32],
        graph: &RenderGraphIndex,
    ) -> Result<(), ConfigError> {
        for (group_index, group) in self.options.iter().enumerate() {
            validate_fingerprint(
                "groups.options",
                group_index,
                &group.command_graph_fingerprint,
                command_graph_fingerprint,
            )?;
        }
        for (group_index, group) in self.commands.iter().enumerate() {
            validate_fingerprint(
                "groups.commands",
                group_index,
                &group.command_graph_fingerprint,
                command_graph_fingerprint,
            )?;
        }

        for (group_index, group) in self.options.iter().enumerate() {
            validate_target(
                "groups.options",
                group_index,
                group.target_command_id,
                graph,
                false,
            )?;
            for (item_index, item_id) in group.item_ids.iter().copied().enumerate() {
                let valid = graph.parameters.iter().any(|parameter| {
                    parameter.id == item_id
                        && parameter.owner_node_id == group.target_command_id
                        && parameter.kind == ParameterKind::Option
                });
                if !valid {
                    return Err(ConfigError::new(
                        ConfigErrorCode::UnknownReference,
                        format!("groups.options[{group_index}].item_ids[{item_index}]"),
                        "option parameter ID is unknown, wrong-kind, or owned by another target",
                    ));
                }
            }
        }

        for (group_index, group) in self.commands.iter().enumerate() {
            validate_target(
                "groups.commands",
                group_index,
                group.target_command_id,
                graph,
                true,
            )?;
            for (item_index, item_id) in group.item_ids.iter().copied().enumerate() {
                let valid = graph.registrations.iter().any(|registration| {
                    registration.id == item_id
                        && registration.parent_node_id == group.target_command_id
                });
                if !valid {
                    return Err(ConfigError::new(
                        ConfigErrorCode::UnknownReference,
                        format!("groups.commands[{group_index}].item_ids[{item_index}]"),
                        "registration ID is unknown or belongs to another target",
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Resolve a complete group ledger over the canonical empty preset.
pub fn resolve_groups(ledger: &GroupsLedger) -> Result<ResolvedGroupsConfig, ConfigError> {
    let options = required_list("groups.options", &ledger.options)?;
    let commands = required_list("groups.commands", &ledger.commands)?;
    validate_groups(options, commands)?;
    Ok(ResolvedGroupsConfig {
        options: options.to_vec(),
        commands: commands.to_vec(),
    })
}

/// Apply one replacement patch atomically and return its resolved candidate.
pub fn apply_groups_patch(
    ledger: &mut GroupsLedger,
    patch: GroupsPatch,
) -> Result<ResolvedGroupsConfig, ConfigError> {
    let mut candidate = ledger.clone();
    apply_cell(&mut candidate.options, patch.options);
    apply_cell(&mut candidate.commands, patch.commands);
    let resolved = resolve_groups(&candidate)?;
    *ledger = candidate;
    Ok(resolved)
}

fn required_list<'a, T>(path: &str, ledger: &'a Ledger<Vec<T>>) -> Result<&'a [T], ConfigError> {
    match ledger {
        Ledger::Inherit => Ok(&[]),
        Ledger::Null => Err(ConfigError::new(
            ConfigErrorCode::NullNotAllowed,
            path,
            "null is not allowed",
        )),
        Ledger::Value(value) => Ok(value),
    }
}

fn apply_cell<T>(ledger: &mut Ledger<T>, patch: Patch<T>) {
    match patch {
        Patch::Absent => {}
        Patch::Inherit => *ledger = Ledger::Inherit,
        Patch::Null => *ledger = Ledger::Null,
        Patch::Value(value) => *ledger = Ledger::Value(value),
    }
}

fn validate_groups(options: &[OptionGroup], commands: &[CommandGroup]) -> Result<(), ConfigError> {
    validate_group_counts("groups.options", options, option_fields)?;
    validate_group_counts("groups.commands", commands, command_fields)?;

    let total_references = options
        .iter()
        .map(|group| group.item_ids.len())
        .chain(commands.iter().map(|group| group.item_ids.len()))
        .try_fold(0usize, |total, count| total.checked_add(count));
    if total_references.map_or(true, |total| total > MAX_TOTAL_ITEM_REFERENCES) {
        return Err(ConfigError::new(
            ConfigErrorCode::LimitExceeded,
            "groups",
            "total group item references exceed 65536",
        ));
    }

    let canonical_bytes = options
        .iter()
        .try_fold(0usize, |total, group| {
            checked_group_bytes(
                total,
                &group.name,
                &group.item_ids,
                group.help.as_deref(),
                group.title_style.as_ref(),
                group.help_style.as_ref(),
            )
        })
        .and_then(|total| {
            commands.iter().try_fold(total, |total, group| {
                checked_group_bytes(
                    total,
                    &group.name,
                    &group.item_ids,
                    group.help.as_deref(),
                    group.title_style.as_ref(),
                    group.help_style.as_ref(),
                )
            })
        });
    if canonical_bytes.map_or(true, |bytes| bytes > MAX_CANONICAL_GROUP_BYTES) {
        return Err(ConfigError::new(
            ConfigErrorCode::LimitExceeded,
            "groups",
            "canonical group data exceed 1048576 bytes",
        ));
    }

    validate_group_list("groups.options", options, option_fields)?;
    validate_group_list("groups.commands", commands, command_fields)?;
    Ok(())
}

fn checked_group_bytes(
    total: usize,
    name: &str,
    item_ids: &[u64],
    help: Option<&str>,
    title_style: Option<&StyleSpec>,
    help_style: Option<&StyleSpec>,
) -> Option<usize> {
    // Includes the fixed fingerprint/scalars/presence tags and conservative
    // framing overhead used by the eventual canonical descriptor encoding.
    let record_bytes = 64usize
        .checked_add(name.len())?
        .checked_add(item_ids.len().checked_mul(8)?)?
        .checked_add(help.map_or(0, str::len))?
        .checked_add(title_style.map_or(0, |style| style.as_str().len()))?
        .checked_add(help_style.map_or(0, |style| style.as_str().len()))?;
    total.checked_add(record_bytes)
}

type GroupFields<'a> = (u64, &'a str, &'a [u64], Option<&'a str>);

fn option_fields(group: &OptionGroup) -> GroupFields<'_> {
    (
        group.target_command_id,
        &group.name,
        &group.item_ids,
        group.help.as_deref(),
    )
}

fn command_fields(group: &CommandGroup) -> GroupFields<'_> {
    (
        group.target_command_id,
        &group.name,
        &group.item_ids,
        group.help.as_deref(),
    )
}

fn validate_group_counts<T>(
    path: &str,
    groups: &[T],
    fields: for<'a> fn(&'a T) -> GroupFields<'a>,
) -> Result<(), ConfigError> {
    if groups.len() > MAX_GROUPS {
        return Err(ConfigError::new(
            ConfigErrorCode::LimitExceeded,
            path,
            "group count exceeds 1024",
        ));
    }
    for (group_index, group) in groups.iter().enumerate() {
        if fields(group).2.len() > MAX_ITEMS_PER_GROUP {
            return Err(ConfigError::new(
                ConfigErrorCode::LimitExceeded,
                format!("{path}[{group_index}].item_ids"),
                "group item count exceeds 4096",
            ));
        }
    }
    Ok(())
}

fn validate_group_list<T>(
    path: &str,
    groups: &[T],
    fields: for<'a> fn(&'a T) -> GroupFields<'a>,
) -> Result<(), ConfigError> {
    let mut memberships = HashSet::new();
    for (group_index, group) in groups.iter().enumerate() {
        let (target_id, name, item_ids, help) = fields(group);
        if target_id == 0 {
            return Err(ConfigError::new(
                ConfigErrorCode::OutOfRange,
                format!("{path}[{group_index}].target_command_id"),
                "stable command ID must be nonzero",
            ));
        }
        validate_text(path, group_index, "name", name, true)?;
        if let Some(help) = help {
            validate_text(path, group_index, "help", help, false)?;
        }
        for (item_index, item_id) in item_ids.iter().copied().enumerate() {
            if item_id == 0 {
                return Err(ConfigError::new(
                    ConfigErrorCode::OutOfRange,
                    format!("{path}[{group_index}].item_ids[{item_index}]"),
                    "stable item ID must be nonzero",
                ));
            }
            if !memberships.insert((target_id, item_id)) {
                return Err(ConfigError::new(
                    ConfigErrorCode::DuplicateId,
                    format!("{path}[{group_index}].item_ids[{item_index}]"),
                    "item ID occurs in more than one group for this target",
                ));
            }
        }
    }
    Ok(())
}

fn validate_text(
    path: &str,
    group_index: usize,
    field: &str,
    value: &str,
    nonempty: bool,
) -> Result<(), ConfigError> {
    if nonempty && value.is_empty() {
        return Err(ConfigError::new(
            ConfigErrorCode::Conflict,
            format!("{path}[{group_index}].{field}"),
            "group name must be nonempty",
        ));
    }
    if value.len() > MAX_TEXT_BYTES {
        return Err(ConfigError::new(
            ConfigErrorCode::LimitExceeded,
            format!("{path}[{group_index}].{field}"),
            "text exceeds 65535 UTF-8 bytes",
        ));
    }
    Ok(())
}

fn validate_fingerprint(
    path: &str,
    group_index: usize,
    actual: &[u8; 32],
    expected: &[u8; 32],
) -> Result<(), ConfigError> {
    if actual != expected {
        return Err(ConfigError::new(
            ConfigErrorCode::GraphMismatch,
            format!("{path}[{group_index}].command_graph_fingerprint"),
            "group rule belongs to a different command graph",
        ));
    }
    Ok(())
}

fn validate_target(
    path: &str,
    group_index: usize,
    target_command_id: u64,
    graph: &RenderGraphIndex,
    requires_children: bool,
) -> Result<(), ConfigError> {
    if graph.nodes.iter().any(|node| {
        node.id == target_command_id
            && (!requires_children
                || matches!(node.kind, CommandKind::Group | CommandKind::Collection))
    }) {
        return Ok(());
    }
    Err(ConfigError::new(
        ConfigErrorCode::UnknownReference,
        format!("{path}[{group_index}].target_command_id"),
        "target command ID is absent or has the wrong command kind",
    ))
}
