use std::collections::{HashMap, HashSet, VecDeque};
use std::error::Error;
use std::fmt;

const MAGIC: [u8; 8] = *b"CLKSNP\r\n";
const HEADER_LEN: usize = 48;
const SCHEMA_MAJOR: u16 = 1;
const SCHEMA_MINOR: u16 = 0;
const RECORD_HEADER_LEN: usize = 16;
const FIELD_HEADER_LEN: usize = 16;

const KIND_COMMAND: u16 = 1;
const KIND_ERROR: u16 = 3;
const KIND_HELP: u16 = 4;
const KIND_ERROR_BUNDLE: u16 = 5;

const RECORD_COMMAND_TREE: u16 = 1;
const RECORD_COMMAND_NODE: u16 = 2;
const RECORD_REGISTRATION: u16 = 3;
const RECORD_PARAMETER: u16 = 4;
const RECORD_TYPE_DESCRIPTOR: u16 = 5;
const RECORD_ERROR: u16 = 10;
const RECORD_ERROR_CONTEXT: u16 = 11;
const RECORD_HELP: u16 = 12;
const RECORD_ERROR_BUNDLE: u16 = 13;
const RECORD_RENDER_COMMAND: u16 = 14;
const RECORD_RENDER_CONTEXT: u16 = 15;
const RECORD_RENDER_REGISTRATION: u16 = 16;
const RECORD_RENDER_PARAMETER: u16 = 17;
const RECORD_OPTION_SPELLING: u16 = 22;

const WIRE_U32: u8 = 3;
const WIRE_U64: u8 = 4;
const WIRE_I32: u8 = 5;
const WIRE_BOOL: u8 = 8;
const WIRE_ENUM_U16: u8 = 9;
const WIRE_UTF8: u8 = 10;
const WIRE_RECORD: u8 = 12;
const WIRE_VECTOR_UTF8: u8 = 15;
const WIRE_VECTOR_RECORD: u8 = 17;

/// Stable category for a malformed or unsupported snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeErrorCode {
    InvalidLimits,
    LimitExceeded,
    Truncated,
    InvalidMagic,
    UnsupportedVersion,
    UnsupportedKind,
    InvalidReserved,
    LengthMismatch,
    InvalidRecord,
    InvalidField,
    InvalidWireType,
    InvalidUtf8,
    InvalidValue,
    InvalidIdentity,
    InvalidGraph,
}

/// A deterministic snapshot decoding failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodeError {
    code: DecodeErrorCode,
    offset: usize,
    detail: &'static str,
}

impl DecodeError {
    fn new(code: DecodeErrorCode, offset: usize, detail: &'static str) -> Self {
        Self {
            code,
            offset,
            detail,
        }
    }

    pub const fn code(&self) -> DecodeErrorCode {
        self.code
    }

    pub const fn offset(&self) -> usize {
        self.offset
    }

    pub const fn detail(&self) -> &'static str {
        self.detail
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "snapshot {:?} at byte {}: {}",
            self.code, self.offset, self.detail
        )
    }
}

impl Error for DecodeError {}

/// Caller-selected limits, capped by stable hard maxima.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapshotLimits {
    pub max_total_bytes: usize,
    pub max_records: usize,
    pub max_fields_per_record: usize,
    pub max_vector_elements: usize,
    pub max_string_bytes: usize,
    pub max_record_depth: usize,
}

impl SnapshotLimits {
    pub const HARD_MAX_TOTAL_BYTES: usize = 64 * 1024 * 1024;
    pub const HARD_MAX_RECORDS: usize = 4_000_000;
    pub const HARD_MAX_FIELDS_PER_RECORD: usize = 256;
    pub const HARD_MAX_VECTOR_ELEMENTS: usize = 1_000_000;
    pub const HARD_MAX_STRING_BYTES: usize = 16 * 1024 * 1024;
    pub const HARD_MAX_RECORD_DEPTH: usize = 64;

    fn validate(self) -> Result<Self, DecodeError> {
        if self.max_total_bytes == 0
            || self.max_total_bytes > Self::HARD_MAX_TOTAL_BYTES
            || self.max_records == 0
            || self.max_records > Self::HARD_MAX_RECORDS
            || self.max_fields_per_record == 0
            || self.max_fields_per_record > Self::HARD_MAX_FIELDS_PER_RECORD
            || self.max_vector_elements > Self::HARD_MAX_VECTOR_ELEMENTS
            || self.max_string_bytes > Self::HARD_MAX_STRING_BYTES
            || self.max_record_depth == 0
            || self.max_record_depth > Self::HARD_MAX_RECORD_DEPTH
        {
            return Err(DecodeError::new(
                DecodeErrorCode::InvalidLimits,
                0,
                "limits must be within the stable hard maxima",
            ));
        }
        Ok(self)
    }
}

impl Default for SnapshotLimits {
    fn default() -> Self {
        Self {
            max_total_bytes: 16 * 1024 * 1024,
            max_records: 262_144,
            max_fields_per_record: 256,
            max_vector_elements: 65_536,
            max_string_bytes: 1024 * 1024,
            max_record_depth: 32,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum CommandKind {
    Command = 1,
    Group = 2,
    Collection = 3,
}

impl CommandKind {
    fn from_wire(value: u16) -> Option<Self> {
        match value {
            1 => Some(Self::Command),
            2 => Some(Self::Group),
            3 => Some(Self::Collection),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandNode {
    pub id: u64,
    pub kind: CommandKind,
    pub name: String,
    pub help: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registration {
    pub id: u64,
    pub parent_id: u64,
    pub target_id: u64,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum ParameterKind {
    Option = 1,
    Argument = 2,
}

impl ParameterKind {
    fn from_wire(value: u16) -> Option<Self> {
        match value {
            1 => Some(Self::Option),
            2 => Some(Self::Argument),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParameterPresentation {
    pub id: u64,
    pub owner_command_id: u64,
    pub kind: ParameterKind,
    pub declaration_index: u32,
    pub name: String,
    pub spellings: Vec<String>,
    pub help: Option<String>,
    pub required: bool,
    pub metavar: String,
    pub type_label: String,
    pub hidden: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandSnapshot {
    root_id: u64,
    nodes: Vec<CommandNode>,
    parameters: Vec<ParameterPresentation>,
    registrations: Vec<Registration>,
}

impl CommandSnapshot {
    pub const fn root_id(&self) -> u64 {
        self.root_id
    }

    pub fn nodes(&self) -> &[CommandNode] {
        &self.nodes
    }

    pub fn registrations(&self) -> &[Registration] {
        &self.registrations
    }

    pub fn parameters(&self) -> &[ParameterPresentation] {
        &self.parameters
    }

    pub fn root(&self) -> &CommandNode {
        self.nodes
            .iter()
            .find(|node| node.id == self.root_id)
            .expect("validated snapshots always contain their root")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpSnapshot {
    pub command: CommandSnapshot,
    pub help: String,
    pub target_command_id: u64,
}

impl HelpSnapshot {
    pub fn target_command(&self) -> Option<&CommandNode> {
        self.command
            .nodes
            .iter()
            .find(|node| node.id == self.target_command_id)
    }

    pub fn target_parameters(&self) -> impl Iterator<Item = &ParameterPresentation> {
        self.command
            .parameters
            .iter()
            .filter(|parameter| parameter.owner_command_id == self.target_command_id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorSnapshot {
    pub kind: u32,
    pub exit_code: i32,
    pub display_text: String,
    pub command_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Snapshot {
    Command(CommandSnapshot),
    Help(HelpSnapshot),
    Error(ErrorSnapshot),
}

impl Snapshot {
    /// Decode one canonical Click snapshot without retaining the input bytes.
    pub fn decode(bytes: &[u8], limits: SnapshotLimits) -> Result<Self, DecodeError> {
        Decoder::new(bytes, limits.validate()?).decode()
    }
}

#[derive(Clone, Copy)]
struct Field<'a> {
    id: u16,
    wire: u8,
    count: u32,
    payload: &'a [u8],
    offset: usize,
}

struct Decoder<'a> {
    bytes: &'a [u8],
    limits: SnapshotLimits,
    records: usize,
}

impl<'a> Decoder<'a> {
    fn new(bytes: &'a [u8], limits: SnapshotLimits) -> Self {
        Self {
            bytes,
            limits,
            records: 0,
        }
    }

    fn decode(mut self) -> Result<Snapshot, DecodeError> {
        self.limit(
            self.bytes.len(),
            self.limits.max_total_bytes,
            0,
            "artifact byte limit exceeded",
        )?;
        if self.bytes.len() < HEADER_LEN {
            return Err(self.at(
                DecodeErrorCode::Truncated,
                self.bytes.len(),
                "truncated header",
            ));
        }
        if self.bytes[..8] != MAGIC {
            return Err(self.at(DecodeErrorCode::InvalidMagic, 0, "wrong snapshot magic"));
        }
        if read_u16(self.bytes, 8)? as usize != HEADER_LEN {
            return Err(self.at(DecodeErrorCode::LengthMismatch, 8, "wrong header length"));
        }
        if read_u16(self.bytes, 10)? != SCHEMA_MAJOR || read_u16(self.bytes, 12)? != SCHEMA_MINOR {
            return Err(self.at(
                DecodeErrorCode::UnsupportedVersion,
                10,
                "unsupported snapshot schema version",
            ));
        }
        let kind = read_u16(self.bytes, 14)?;
        if read_u32(self.bytes, 16)? != 0
            || read_u32(self.bytes, 20)? != 0
            || read_u64(self.bytes, 40)? != 0
        {
            return Err(self.at(
                DecodeErrorCode::InvalidReserved,
                16,
                "nonzero feature or reserved header field",
            ));
        }
        let total_len = usize_from_u64(read_u64(self.bytes, 24)?, 24)?;
        let root_len = usize_from_u64(read_u64(self.bytes, 32)?, 32)?;
        if total_len != self.bytes.len() || root_len != self.bytes.len() - HEADER_LEN {
            return Err(self.at(
                DecodeErrorCode::LengthMismatch,
                24,
                "header lengths do not match input",
            ));
        }
        let root = &self.bytes[HEADER_LEN..];
        match kind {
            KIND_COMMAND => self
                .decode_command(root, HEADER_LEN, 1)
                .map(Snapshot::Command),
            KIND_HELP => self.decode_help(root, HEADER_LEN),
            KIND_ERROR => self.decode_error(root, HEADER_LEN),
            KIND_ERROR_BUNDLE => self.decode_error_bundle(root, HEADER_LEN),
            _ => Err(self.at(
                DecodeErrorCode::UnsupportedKind,
                14,
                "renderer supports only Command, Help, and Error snapshots",
            )),
        }
    }

    fn decode_help(&mut self, bytes: &'a [u8], base: usize) -> Result<Snapshot, DecodeError> {
        let fields = self.parse_record(bytes, base, RECORD_HELP, 1)?;
        // Distinguish the extended click-rs HelpBundle (field 1 is RECORD_RENDER_COMMAND)
        // from the legacy minimal Help record (field 1 is RECORD_COMMAND_TREE).
        let is_bundle = optional_field(&fields, 4).is_some()
            || optional_field(&fields, 6).is_some()
            || optional_field(&fields, 7).is_some()
            || optional_field(&fields, 8).is_some();
        if is_bundle {
            return self.decode_help_bundle_fields(&fields);
        }
        validate_fields(&fields, &[1, 2, 3], &[1, 2, 3])?;
        let command_field = field(&fields, 1)?;
        expect_record(command_field)?;
        let command = self.decode_command(command_field.payload, command_field.offset, 2)?;
        let help = self.utf8(field(&fields, 2)?)?.to_owned();
        let target_command_id = scalar_u64(field(&fields, 3)?, WIRE_U64)?;
        if !command
            .nodes
            .iter()
            .any(|node| node.id == target_command_id)
        {
            return Err(self.at(
                DecodeErrorCode::InvalidIdentity,
                field(&fields, 3)?.offset,
                "help target command is absent from the graph",
            ));
        }
        Ok(Snapshot::Help(HelpSnapshot {
            command,
            help,
            target_command_id,
        }))
    }

    fn decode_help_bundle_fields(&mut self, fields: &[Field<'a>]) -> Result<Snapshot, DecodeError> {
        validate_fields(fields, &[1, 2, 3, 4, 6, 7, 8], &[1, 2, 3, 4, 5, 6, 7, 8])?;
        let cmd_field = field(fields, 1)?;
        expect_record(cmd_field)?;
        let cmd_fields = self.parse_record(
            cmd_field.payload,
            cmd_field.offset,
            RECORD_RENDER_COMMAND,
            2,
        )?;
        let target_node_id = scalar_u64(field(&cmd_fields, 1)?, WIRE_U64)?;
        let kind_field = field(&cmd_fields, 2)?;
        expect_wire(kind_field, WIRE_ENUM_U16)?;
        let kind = CommandKind::from_wire(scalar_u16(kind_field)?).ok_or_else(|| {
            self.at(
                DecodeErrorCode::InvalidValue,
                kind_field.offset,
                "unknown command kind",
            )
        })?;
        let canonical_name = optional_field(&cmd_fields, 4)
            .map(|f| self.utf8(f).map(str::to_owned))
            .transpose()?
            .unwrap_or_default();
        let command_path = self.utf8(field(&cmd_fields, 5)?)?.to_owned();
        let usage = self.utf8(field(&cmd_fields, 6)?)?.to_owned();
        let cmd_help = optional_field(&cmd_fields, 7)
            .map(|f| self.utf8(f).map(str::to_owned))
            .transpose()?;
        let epilog = optional_field(&cmd_fields, 8)
            .map(|f| self.utf8(f).map(str::to_owned))
            .transpose()?;
        let mut nodes = vec![CommandNode {
            id: target_node_id,
            kind,
            name: if canonical_name.is_empty() {
                command_path.clone()
            } else {
                canonical_name
            },
            help: cmd_help.clone(),
        }];

        let mut parameters = Vec::new();
        if let Some(param_vec) = optional_field(&cmd_fields, 11) {
            let param_records = self.vector_records(param_vec, RECORD_RENDER_PARAMETER, 3)?;
            for (index, record) in param_records.into_iter().enumerate() {
                let id = scalar_u64(field(&record, 1)?, WIRE_U64)?;
                let pkind_field = field(&record, 2)?;
                expect_wire(pkind_field, WIRE_ENUM_U16)?;
                let pkind =
                    ParameterKind::from_wire(scalar_u16(pkind_field)?).ok_or_else(|| {
                        self.at(
                            DecodeErrorCode::InvalidValue,
                            pkind_field.offset,
                            "unknown parameter presentation kind",
                        )
                    })?;
                let decl_index = optional_field(&record, 3)
                    .map(|f| scalar_u32(f, WIRE_U32))
                    .transpose()?
                    .unwrap_or(index as u32);
                let name = self.utf8(field(&record, 4)?)?.to_owned();
                let mut spellings = Vec::new();
                for field_id in [5, 6] {
                    if let Some(spelling_vec) = optional_field(&record, field_id) {
                        let items = self.vector_records(spelling_vec, RECORD_OPTION_SPELLING, 4)?;
                        for item in items {
                            spellings.push(self.utf8(field(&item, 1)?)?.to_owned());
                        }
                    }
                }
                let metavar = optional_field(&record, 8)
                    .map(|f| self.utf8(f).map(str::to_owned))
                    .transpose()?
                    .unwrap_or_default();
                let help_text = optional_field(&record, 9)
                    .map(|f| self.utf8(f).map(str::to_owned))
                    .transpose()?
                    .filter(|s| !s.is_empty());
                let required = optional_field(&record, 10)
                    .map(scalar_bool)
                    .transpose()?
                    .unwrap_or(false);
                let is_flag = optional_field(&record, 15)
                    .map(scalar_bool)
                    .transpose()?
                    .unwrap_or(false);
                let is_bool_flag = optional_field(&record, 16)
                    .map(scalar_bool)
                    .transpose()?
                    .unwrap_or(false);
                let type_label = if is_bool_flag || is_flag {
                    "boolean".to_owned()
                } else if !metavar.is_empty() {
                    metavar.clone()
                } else {
                    "TEXT".to_owned()
                };
                parameters.push(ParameterPresentation {
                    id,
                    owner_command_id: target_node_id,
                    kind: pkind,
                    declaration_index: decl_index,
                    name,
                    spellings,
                    help: help_text,
                    required,
                    metavar,
                    type_label,
                    hidden: false,
                });
            }
        }

        let mut registrations = Vec::new();
        if let Some(reg_vec) = optional_field(&cmd_fields, 12) {
            let reg_records = self.vector_records(reg_vec, RECORD_RENDER_REGISTRATION, 3)?;
            for record in reg_records {
                let id = scalar_u64(field(&record, 1)?, WIRE_U64)?;
                let target_id = scalar_u64(field(&record, 2)?, WIRE_U64)?;
                let registered_name = self.utf8(field(&record, 3)?)?.to_owned();
                let reg_help = optional_field(&record, 6)
                    .map(|f| self.utf8(f).map(str::to_owned))
                    .transpose()?
                    .filter(|s| !s.is_empty());
                if !nodes.iter().any(|n| n.id == target_id) {
                    nodes.push(CommandNode {
                        id: target_id,
                        kind: CommandKind::Command,
                        name: registered_name.clone(),
                        help: reg_help,
                    });
                }
                registrations.push(Registration {
                    id,
                    parent_id: target_node_id,
                    target_id,
                    name: registered_name,
                });
            }
        }

        let mut help_lines = Vec::new();
        if !usage.is_empty() {
            help_lines.push(usage);
        }
        if let Some(text) = cmd_help.filter(|s| !s.is_empty()) {
            help_lines.push(text);
        }
        if !registrations.is_empty() {
            help_lines.push("Commands:".to_owned());
            for reg in &registrations {
                let reg_help = nodes
                    .iter()
                    .find(|n| n.id == reg.target_id)
                    .and_then(|n| n.help.as_deref())
                    .unwrap_or("");
                if reg_help.is_empty() {
                    help_lines.push(format!("  {}", reg.name));
                } else {
                    help_lines.push(format!("  {}  {}", reg.name, reg_help));
                }
            }
        }
        if let Some(text) = epilog.filter(|s| !s.is_empty()) {
            help_lines.push(text);
        }
        let target_command_id = scalar_u64(field(fields, 4)?, WIRE_U64)?;
        if !nodes.iter().any(|node| node.id == target_command_id) {
            return Err(self.at(
                DecodeErrorCode::InvalidIdentity,
                field(fields, 4)?.offset,
                "help target command is absent from the graph",
            ));
        }
        // Keep context validated for well-formedness.
        let ctx_field = field(fields, 2)?;
        expect_record(ctx_field)?;
        let _ = self.parse_record(
            ctx_field.payload,
            ctx_field.offset,
            RECORD_RENDER_CONTEXT,
            2,
        )?;

        Ok(Snapshot::Help(HelpSnapshot {
            command: CommandSnapshot {
                root_id: target_node_id,
                nodes,
                parameters,
                registrations,
            },
            help: help_lines.join("\n\n"),
            target_command_id,
        }))
    }

    fn decode_error_bundle(
        &mut self,
        bytes: &'a [u8],
        base: usize,
    ) -> Result<Snapshot, DecodeError> {
        let fields = self.parse_record(bytes, base, RECORD_ERROR_BUNDLE, 1)?;
        validate_fields(
            &fields,
            &[1, 3, 4, 7, 8, 9, 10],
            &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        )?;
        let error_field = field(&fields, 1)?;
        expect_record(error_field)?;
        self.decode_error(error_field.payload, error_field.offset)
    }

    fn decode_error(&mut self, bytes: &'a [u8], base: usize) -> Result<Snapshot, DecodeError> {
        let fields = self.parse_record(bytes, base, RECORD_ERROR, 1)?;
        validate_fields(
            &fields,
            &[1, 3, 5],
            &[
                1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 18, 19, 20, 22, 27, 28, 29,
                30, 31, 32, 33, 35,
            ],
        )?;
        let kind = scalar_u32(field(&fields, 1)?, WIRE_U32)?;
        if kind == 0 {
            return Err(self.at(
                DecodeErrorCode::InvalidValue,
                base,
                "error kind must be nonzero",
            ));
        }
        let command_path = optional_field(&fields, 17)
            .map(|context| {
                expect_record(context)?;
                let nested =
                    self.parse_record(context.payload, context.offset, RECORD_ERROR_CONTEXT, 2)?;
                validate_fields(&nested, &[1], &[1, 3, 4, 5])?;
                Ok(self.utf8(field(&nested, 1)?)?.to_owned())
            })
            .transpose()?;
        Ok(Snapshot::Error(ErrorSnapshot {
            kind,
            exit_code: scalar_i32(field(&fields, 3)?)?,
            display_text: self.utf8(field(&fields, 5)?)?.to_owned(),
            command_path,
        }))
    }

    fn decode_command(
        &mut self,
        bytes: &'a [u8],
        base: usize,
        depth: usize,
    ) -> Result<CommandSnapshot, DecodeError> {
        let fields = self.parse_record(bytes, base, RECORD_COMMAND_TREE, depth)?;
        validate_fields(&fields, &[1, 2, 3, 4], &[1, 2, 3, 4, 5, 6, 7, 8, 9])?;
        let root_id = scalar_u64(field(&fields, 1)?, WIRE_U64)?;
        let node_records =
            self.vector_records(field(&fields, 2)?, RECORD_COMMAND_NODE, depth + 1)?;
        let mut nodes = Vec::with_capacity(node_records.len());
        for record in node_records {
            validate_fields(
                &record,
                &[1, 2],
                &[
                    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
                    23,
                ],
            )?;
            let kind_field = field(&record, 2)?;
            expect_wire(kind_field, WIRE_ENUM_U16)?;
            let kind = CommandKind::from_wire(scalar_u16(kind_field)?).ok_or_else(|| {
                self.at(
                    DecodeErrorCode::InvalidValue,
                    kind_field.offset,
                    "unknown command kind",
                )
            })?;
            nodes.push(CommandNode {
                id: scalar_u64(field(&record, 1)?, WIRE_U64)?,
                kind,
                name: optional_field(&record, 3)
                    .map(|field| self.utf8(field).map(str::to_owned))
                    .transpose()?
                    .unwrap_or_default(),
                help: optional_field(&record, 4)
                    .map(|field| self.utf8(field).map(str::to_owned))
                    .transpose()?,
            });
        }
        let parameter_records =
            self.vector_records(field(&fields, 3)?, RECORD_PARAMETER, depth + 1)?;
        let mut parameters = Vec::with_capacity(parameter_records.len());
        for record in parameter_records {
            let is_extended = optional_field(&record, 17).is_some();
            if is_extended {
                validate_fields(
                    &record,
                    &[1, 2, 3, 4, 5, 11, 14, 17],
                    &[
                        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 19, 20, 21, 22, 23,
                        24, 27, 37,
                    ],
                )?;
                let kind_field = field(&record, 3)?;
                expect_wire(kind_field, WIRE_ENUM_U16)?;
                let kind = ParameterKind::from_wire(scalar_u16(kind_field)?).ok_or_else(|| {
                    self.at(
                        DecodeErrorCode::InvalidValue,
                        kind_field.offset,
                        "unknown parameter presentation kind",
                    )
                })?;
                let descriptor_field = field(&record, 17)?;
                expect_record(descriptor_field)?;
                let descriptor_fields = self.parse_record(
                    descriptor_field.payload,
                    descriptor_field.offset,
                    RECORD_TYPE_DESCRIPTOR,
                    depth + 2,
                )?;
                let type_label = self.utf8(field(&descriptor_fields, 2)?)?.to_owned();
                let mut spellings = Vec::new();
                for field_id in [21, 22] {
                    if let Some(spelling_vec) = optional_field(&record, field_id) {
                        let items =
                            self.vector_records(spelling_vec, RECORD_OPTION_SPELLING, depth + 2)?;
                        for item in items {
                            spellings.push(self.utf8(field(&item, 1)?)?.to_owned());
                        }
                    }
                }
                parameters.push(ParameterPresentation {
                    id: scalar_u64(field(&record, 1)?, WIRE_U64)?,
                    owner_command_id: scalar_u64(field(&record, 2)?, WIRE_U64)?,
                    kind,
                    declaration_index: scalar_u32(field(&record, 4)?, WIRE_U32)?,
                    name: self.utf8(field(&record, 5)?)?.to_owned(),
                    spellings,
                    help: optional_field(&record, 13)
                        .map(|field| self.utf8(field).map(str::to_owned))
                        .transpose()?,
                    required: scalar_bool(field(&record, 11)?)?,
                    metavar: optional_field(&record, 15)
                        .map(|field| self.utf8(field).map(str::to_owned))
                        .transpose()?
                        .unwrap_or_default(),
                    type_label,
                    hidden: scalar_bool(field(&record, 14)?)?,
                });
            } else {
                validate_fields(
                    &record,
                    &[1, 2, 3, 4, 5, 6, 8, 9, 10, 11],
                    &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
                )?;
                let kind_field = field(&record, 3)?;
                expect_wire(kind_field, WIRE_ENUM_U16)?;
                let kind = ParameterKind::from_wire(scalar_u16(kind_field)?).ok_or_else(|| {
                    self.at(
                        DecodeErrorCode::InvalidValue,
                        kind_field.offset,
                        "unknown parameter presentation kind",
                    )
                })?;
                parameters.push(ParameterPresentation {
                    id: scalar_u64(field(&record, 1)?, WIRE_U64)?,
                    owner_command_id: scalar_u64(field(&record, 2)?, WIRE_U64)?,
                    kind,
                    declaration_index: scalar_u32(field(&record, 4)?, WIRE_U32)?,
                    name: self.utf8(field(&record, 5)?)?.to_owned(),
                    spellings: self.vector_utf8(field(&record, 6)?)?,
                    help: optional_field(&record, 7)
                        .map(|field| self.utf8(field).map(str::to_owned))
                        .transpose()?,
                    required: scalar_bool(field(&record, 8)?)?,
                    metavar: self.utf8(field(&record, 9)?)?.to_owned(),
                    type_label: self.utf8(field(&record, 10)?)?.to_owned(),
                    hidden: scalar_bool(field(&record, 11)?)?,
                });
            }
        }
        let registration_records =
            self.vector_records(field(&fields, 4)?, RECORD_REGISTRATION, depth + 1)?;
        let mut registrations = Vec::with_capacity(registration_records.len());
        for record in registration_records {
            validate_fields(&record, &[1, 2, 3, 4], &[1, 2, 3, 4, 5, 6])?;
            registrations.push(Registration {
                id: scalar_u64(field(&record, 1)?, WIRE_U64)?,
                parent_id: scalar_u64(field(&record, 2)?, WIRE_U64)?,
                target_id: scalar_u64(field(&record, 3)?, WIRE_U64)?,
                name: self.utf8(field(&record, 4)?)?.to_owned(),
            });
        }
        let command = CommandSnapshot {
            root_id,
            nodes,
            parameters,
            registrations,
        };
        self.validate_graph(&command)?;
        Ok(command)
    }

    fn parse_record(
        &mut self,
        bytes: &'a [u8],
        base: usize,
        expected_type: u16,
        depth: usize,
    ) -> Result<Vec<Field<'a>>, DecodeError> {
        self.limit(
            depth,
            self.limits.max_record_depth,
            base,
            "record depth exceeded",
        )?;
        if bytes.len() < RECORD_HEADER_LEN {
            return Err(self.at(
                DecodeErrorCode::Truncated,
                base + bytes.len(),
                "truncated record header",
            ));
        }
        if read_u16(bytes, 0)? != expected_type {
            return Err(self.at(
                DecodeErrorCode::InvalidRecord,
                base,
                "unexpected record type",
            ));
        }
        if read_u16(bytes, 2)? != 0 {
            return Err(self.at(
                DecodeErrorCode::InvalidReserved,
                base + 2,
                "nonzero record flags",
            ));
        }
        let field_count = read_u32(bytes, 4)? as usize;
        self.limit(
            field_count,
            self.limits.max_fields_per_record,
            base + 4,
            "record field limit exceeded",
        )?;
        if usize_from_u64(read_u64(bytes, 8)?, base + 8)? != bytes.len() {
            return Err(self.at(
                DecodeErrorCode::LengthMismatch,
                base + 8,
                "record length mismatch",
            ));
        }
        self.records = self.records.checked_add(1).ok_or_else(|| {
            self.at(
                DecodeErrorCode::LimitExceeded,
                base,
                "record count overflow",
            )
        })?;
        self.limit(
            self.records,
            self.limits.max_records,
            base,
            "record count limit exceeded",
        )?;
        let minimum = field_count
            .checked_mul(FIELD_HEADER_LEN)
            .and_then(|value| value.checked_add(RECORD_HEADER_LEN))
            .ok_or_else(|| {
                self.at(
                    DecodeErrorCode::LimitExceeded,
                    base + 4,
                    "field table overflow",
                )
            })?;
        if minimum > bytes.len() {
            return Err(self.at(
                DecodeErrorCode::Truncated,
                base + RECORD_HEADER_LEN,
                "truncated field headers",
            ));
        }

        let mut fields = Vec::with_capacity(field_count);
        let mut position = RECORD_HEADER_LEN;
        let mut previous = 0u16;
        for _ in 0..field_count {
            let id = read_u16(bytes, position)?;
            if id == 0 || id <= previous {
                return Err(self.at(
                    DecodeErrorCode::InvalidField,
                    base + position,
                    "field IDs are not canonical",
                ));
            }
            previous = id;
            let wire = bytes[position + 2];
            if bytes[position + 3] != 0 {
                return Err(self.at(
                    DecodeErrorCode::InvalidReserved,
                    base + position + 3,
                    "nonzero field flags",
                ));
            }
            let count = read_u32(bytes, position + 4)?;
            let payload_len = usize_from_u64(read_u64(bytes, position + 8)?, base + position + 8)?;
            let payload_start = position + FIELD_HEADER_LEN;
            let payload_end = payload_start.checked_add(payload_len).ok_or_else(|| {
                self.at(
                    DecodeErrorCode::LimitExceeded,
                    base + position + 8,
                    "field length overflow",
                )
            })?;
            if payload_end > bytes.len() {
                return Err(self.at(
                    DecodeErrorCode::Truncated,
                    base + payload_start,
                    "truncated field payload",
                ));
            }
            fields.push(Field {
                id,
                wire,
                count,
                payload: &bytes[payload_start..payload_end],
                offset: base + payload_start,
            });
            position = payload_end;
        }
        if position != bytes.len() {
            return Err(self.at(
                DecodeErrorCode::LengthMismatch,
                base + position,
                "trailing record bytes",
            ));
        }
        Ok(fields)
    }

    fn vector_records(
        &mut self,
        value: Field<'a>,
        record_type: u16,
        depth: usize,
    ) -> Result<Vec<Vec<Field<'a>>>, DecodeError> {
        expect_wire(value, WIRE_VECTOR_RECORD)?;
        let count = usize::try_from(value.count).map_err(|_| {
            self.at(
                DecodeErrorCode::LimitExceeded,
                value.offset,
                "vector count overflow",
            )
        })?;
        self.limit(
            count,
            self.limits.max_vector_elements,
            value.offset,
            "record vector element limit exceeded",
        )?;
        let table_len = count
            .checked_add(1)
            .and_then(|value| value.checked_mul(8))
            .ok_or_else(|| {
                self.at(
                    DecodeErrorCode::LimitExceeded,
                    value.offset,
                    "vector table overflow",
                )
            })?;
        if value.payload.len() < table_len {
            return Err(self.at(
                DecodeErrorCode::Truncated,
                value.offset,
                "truncated vector offsets",
            ));
        }
        let data = &value.payload[table_len..];
        let mut offsets = Vec::with_capacity(count + 1);
        for index in 0..=count {
            offsets.push(usize_from_u64(
                read_u64(value.payload, index * 8)?,
                value.offset + index * 8,
            )?);
        }
        if offsets.first().copied() != Some(0) || offsets.last().copied() != Some(data.len()) {
            return Err(self.at(
                DecodeErrorCode::LengthMismatch,
                value.offset,
                "vector offsets do not span payload",
            ));
        }
        let mut records = Vec::with_capacity(count);
        for pair in offsets.windows(2) {
            if pair[0] > pair[1] {
                return Err(self.at(
                    DecodeErrorCode::LengthMismatch,
                    value.offset,
                    "vector offsets are not monotonic",
                ));
            }
            records.push(self.parse_record(
                &data[pair[0]..pair[1]],
                value.offset + table_len + pair[0],
                record_type,
                depth,
            )?);
        }
        Ok(records)
    }

    fn vector_utf8(&self, value: Field<'a>) -> Result<Vec<String>, DecodeError> {
        expect_wire(value, WIRE_VECTOR_UTF8)?;
        let count = usize::try_from(value.count).map_err(|_| {
            self.at(
                DecodeErrorCode::LimitExceeded,
                value.offset,
                "string vector count overflow",
            )
        })?;
        self.limit(
            count,
            self.limits.max_vector_elements,
            value.offset,
            "string vector element limit exceeded",
        )?;
        let table_len = count
            .checked_add(1)
            .and_then(|value| value.checked_mul(8))
            .ok_or_else(|| {
                self.at(
                    DecodeErrorCode::LimitExceeded,
                    value.offset,
                    "string vector table overflow",
                )
            })?;
        if value.payload.len() < table_len {
            return Err(self.at(
                DecodeErrorCode::Truncated,
                value.offset,
                "truncated string vector offsets",
            ));
        }
        let data = &value.payload[table_len..];
        let mut offsets = Vec::with_capacity(count + 1);
        for index in 0..=count {
            offsets.push(usize_from_u64(
                read_u64(value.payload, index * 8)?,
                value.offset + index * 8,
            )?);
        }
        if offsets.first().copied() != Some(0) || offsets.last().copied() != Some(data.len()) {
            return Err(self.at(
                DecodeErrorCode::LengthMismatch,
                value.offset,
                "string vector offsets do not span payload",
            ));
        }
        let mut strings = Vec::with_capacity(count);
        for pair in offsets.windows(2) {
            if pair[0] > pair[1] {
                return Err(self.at(
                    DecodeErrorCode::LengthMismatch,
                    value.offset,
                    "string vector offsets are not monotonic",
                ));
            }
            let bytes = &data[pair[0]..pair[1]];
            self.limit(
                bytes.len(),
                self.limits.max_string_bytes,
                value.offset + table_len + pair[0],
                "UTF-8 string byte limit exceeded",
            )?;
            strings.push(
                std::str::from_utf8(bytes)
                    .map_err(|_| {
                        self.at(
                            DecodeErrorCode::InvalidUtf8,
                            value.offset + table_len + pair[0],
                            "invalid UTF-8 string vector element",
                        )
                    })?
                    .to_owned(),
            );
        }
        Ok(strings)
    }

    fn utf8(&self, value: Field<'a>) -> Result<&'a str, DecodeError> {
        expect_wire(value, WIRE_UTF8)?;
        if value.count != 1 {
            return Err(self.at(
                DecodeErrorCode::InvalidField,
                value.offset,
                "scalar field count is not one",
            ));
        }
        self.limit(
            value.payload.len(),
            self.limits.max_string_bytes,
            value.offset,
            "UTF-8 string byte limit exceeded",
        )?;
        std::str::from_utf8(value.payload).map_err(|_| {
            self.at(
                DecodeErrorCode::InvalidUtf8,
                value.offset,
                "invalid UTF-8 string",
            )
        })
    }

    fn validate_graph(&self, graph: &CommandSnapshot) -> Result<(), DecodeError> {
        if graph.root_id == 0 || graph.nodes.is_empty() {
            return Err(self.at(
                DecodeErrorCode::InvalidIdentity,
                0,
                "command graph requires a nonzero root and at least one node",
            ));
        }
        let mut nodes = HashMap::with_capacity(graph.nodes.len());
        let mut previous = 0;
        for node in &graph.nodes {
            if node.id == 0 || node.id <= previous {
                return Err(self.at(
                    DecodeErrorCode::InvalidIdentity,
                    0,
                    "command node IDs are not strictly ascending",
                ));
            }
            previous = node.id;
            nodes.insert(node.id, node.kind);
        }
        if !nodes.contains_key(&graph.root_id) {
            return Err(self.at(
                DecodeErrorCode::InvalidGraph,
                0,
                "root command node is absent",
            ));
        }
        let mut previous_parameter_id = 0u64;
        let mut parameter_names = HashSet::with_capacity(graph.parameters.len());
        let mut next_declaration_index: HashMap<u64, u32> = HashMap::new();
        for parameter in &graph.parameters {
            if parameter.id == 0 || parameter.id <= previous_parameter_id {
                return Err(self.at(
                    DecodeErrorCode::InvalidIdentity,
                    0,
                    "parameter IDs are not strictly ascending",
                ));
            }
            previous_parameter_id = parameter.id;
            if !nodes.contains_key(&parameter.owner_command_id) {
                return Err(self.at(
                    DecodeErrorCode::InvalidGraph,
                    0,
                    "parameter owner command is absent",
                ));
            }
            let next_index = next_declaration_index
                .entry(parameter.owner_command_id)
                .or_default();
            if parameter.declaration_index != *next_index {
                return Err(self.at(
                    DecodeErrorCode::InvalidGraph,
                    0,
                    "parameter declaration indexes are not contiguous",
                ));
            }
            *next_index = next_index.checked_add(1).ok_or_else(|| {
                self.at(
                    DecodeErrorCode::LimitExceeded,
                    0,
                    "parameter declaration index overflow",
                )
            })?;
            if !parameter_names.insert((parameter.owner_command_id, parameter.name.as_str())) {
                return Err(self.at(
                    DecodeErrorCode::InvalidGraph,
                    0,
                    "duplicate parameter name under one command",
                ));
            }
            match parameter.kind {
                ParameterKind::Option if parameter.spellings.is_empty() => {
                    return Err(self.at(
                        DecodeErrorCode::InvalidValue,
                        0,
                        "option presentation requires at least one spelling",
                    ));
                }
                ParameterKind::Argument if !parameter.spellings.is_empty() => {
                    return Err(self.at(
                        DecodeErrorCode::InvalidValue,
                        0,
                        "argument presentation cannot have option spellings",
                    ));
                }
                ParameterKind::Option => {
                    if parameter
                        .spellings
                        .iter()
                        .any(|spelling| !spelling.starts_with('-'))
                    {
                        return Err(self.at(
                            DecodeErrorCode::InvalidValue,
                            0,
                            "option spelling must begin with a dash",
                        ));
                    }
                }
                ParameterKind::Argument => {}
            }
        }
        let mut adjacency: HashMap<u64, Vec<u64>> = HashMap::new();
        let mut indegree: HashMap<u64, usize> = nodes.keys().map(|id| (*id, 0)).collect();
        let mut names = HashSet::with_capacity(graph.registrations.len());
        previous = 0;
        for registration in &graph.registrations {
            if registration.id == 0 || registration.id <= previous {
                return Err(self.at(
                    DecodeErrorCode::InvalidIdentity,
                    0,
                    "registration IDs are not strictly ascending",
                ));
            }
            previous = registration.id;
            let Some(parent_kind) = nodes.get(&registration.parent_id) else {
                return Err(self.at(
                    DecodeErrorCode::InvalidGraph,
                    0,
                    "registration parent is absent",
                ));
            };
            if *parent_kind == CommandKind::Command {
                return Err(self.at(
                    DecodeErrorCode::InvalidGraph,
                    0,
                    "leaf command owns a registration",
                ));
            }
            if !nodes.contains_key(&registration.target_id) {
                return Err(self.at(
                    DecodeErrorCode::InvalidGraph,
                    0,
                    "registration target is absent",
                ));
            }
            if !names.insert((registration.parent_id, registration.name.as_str())) {
                return Err(self.at(
                    DecodeErrorCode::InvalidGraph,
                    0,
                    "duplicate registration name",
                ));
            }
            adjacency
                .entry(registration.parent_id)
                .or_default()
                .push(registration.target_id);
            *indegree
                .get_mut(&registration.target_id)
                .expect("target exists") += 1;
        }
        if indegree.get(&graph.root_id).copied().unwrap_or_default() != 0 {
            return Err(self.at(
                DecodeErrorCode::InvalidGraph,
                0,
                "root is a registration target",
            ));
        }
        let mut reachable = HashSet::new();
        let mut stack = vec![graph.root_id];
        while let Some(node) = stack.pop() {
            if reachable.insert(node) {
                if let Some(children) = adjacency.get(&node) {
                    stack.extend(children);
                }
            }
        }
        if reachable.len() != nodes.len() {
            return Err(self.at(
                DecodeErrorCode::InvalidGraph,
                0,
                "graph contains unreachable nodes",
            ));
        }
        let mut queue: VecDeque<u64> = indegree
            .iter()
            .filter_map(|(id, degree)| (*degree == 0).then_some(*id))
            .collect();
        let mut visited = 0usize;
        while let Some(node) = queue.pop_front() {
            visited += 1;
            if let Some(children) = adjacency.get(&node) {
                for child in children {
                    let degree = indegree.get_mut(child).expect("target exists");
                    *degree -= 1;
                    if *degree == 0 {
                        queue.push_back(*child);
                    }
                }
            }
        }
        if visited != nodes.len() {
            return Err(self.at(DecodeErrorCode::InvalidGraph, 0, "graph contains a cycle"));
        }
        Ok(())
    }

    fn limit(
        &self,
        actual: usize,
        maximum: usize,
        offset: usize,
        detail: &'static str,
    ) -> Result<(), DecodeError> {
        if actual > maximum {
            Err(self.at(DecodeErrorCode::LimitExceeded, offset, detail))
        } else {
            Ok(())
        }
    }

    fn at(&self, code: DecodeErrorCode, offset: usize, detail: &'static str) -> DecodeError {
        DecodeError::new(code, offset, detail)
    }
}

fn validate_fields(
    fields: &[Field<'_>],
    required: &[u16],
    allowed: &[u16],
) -> Result<(), DecodeError> {
    for value in fields {
        if !allowed.contains(&value.id) {
            return Err(DecodeError::new(
                DecodeErrorCode::InvalidField,
                value.offset,
                "field is not allowed in this record",
            ));
        }
    }
    for required_id in required {
        if !fields.iter().any(|value| value.id == *required_id) {
            return Err(DecodeError::new(
                DecodeErrorCode::InvalidField,
                0,
                "required field is missing",
            ));
        }
    }
    Ok(())
}

fn field<'a>(fields: &[Field<'a>], id: u16) -> Result<Field<'a>, DecodeError> {
    optional_field(fields, id).ok_or_else(|| {
        DecodeError::new(
            DecodeErrorCode::InvalidField,
            0,
            "required field is missing",
        )
    })
}

fn optional_field<'a>(fields: &[Field<'a>], id: u16) -> Option<Field<'a>> {
    fields.iter().copied().find(|value| value.id == id)
}

fn expect_wire(value: Field<'_>, expected: u8) -> Result<(), DecodeError> {
    if value.wire != expected {
        Err(DecodeError::new(
            DecodeErrorCode::InvalidWireType,
            value.offset,
            "field has the wrong wire type",
        ))
    } else {
        Ok(())
    }
}

fn expect_record(value: Field<'_>) -> Result<(), DecodeError> {
    expect_wire(value, WIRE_RECORD)?;
    if value.count != 1 {
        return Err(DecodeError::new(
            DecodeErrorCode::InvalidField,
            value.offset,
            "record field count is not one",
        ));
    }
    Ok(())
}

fn scalar_u16(value: Field<'_>) -> Result<u16, DecodeError> {
    scalar(value, WIRE_ENUM_U16, 2).map(|bytes| u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn scalar_u32(value: Field<'_>, wire: u8) -> Result<u32, DecodeError> {
    scalar(value, wire, 4)
        .map(|bytes| u32::from_le_bytes(bytes.try_into().expect("length checked")))
}

fn scalar_i32(value: Field<'_>) -> Result<i32, DecodeError> {
    scalar(value, WIRE_I32, 4)
        .map(|bytes| i32::from_le_bytes(bytes.try_into().expect("length checked")))
}

fn scalar_bool(value: Field<'_>) -> Result<bool, DecodeError> {
    let bytes = scalar(value, WIRE_BOOL, 1)?;
    match bytes[0] {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(DecodeError::new(
            DecodeErrorCode::InvalidValue,
            value.offset,
            "boolean payload must be zero or one",
        )),
    }
}

fn scalar_u64(value: Field<'_>, wire: u8) -> Result<u64, DecodeError> {
    scalar(value, wire, 8)
        .map(|bytes| u64::from_le_bytes(bytes.try_into().expect("length checked")))
}

fn scalar(value: Field<'_>, wire: u8, len: usize) -> Result<&[u8], DecodeError> {
    expect_wire(value, wire)?;
    if value.count != 1 || value.payload.len() != len {
        return Err(DecodeError::new(
            DecodeErrorCode::InvalidField,
            value.offset,
            "scalar field has a non-canonical size or count",
        ));
    }
    Ok(value.payload)
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16, DecodeError> {
    let raw = bytes
        .get(offset..offset + 2)
        .ok_or_else(|| DecodeError::new(DecodeErrorCode::Truncated, offset, "truncated u16"))?;
    Ok(u16::from_le_bytes(raw.try_into().expect("length checked")))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, DecodeError> {
    let raw = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| DecodeError::new(DecodeErrorCode::Truncated, offset, "truncated u32"))?;
    Ok(u32::from_le_bytes(raw.try_into().expect("length checked")))
}

fn read_u64(bytes: &[u8], offset: usize) -> Result<u64, DecodeError> {
    let raw = bytes
        .get(offset..offset + 8)
        .ok_or_else(|| DecodeError::new(DecodeErrorCode::Truncated, offset, "truncated u64"))?;
    Ok(u64::from_le_bytes(raw.try_into().expect("length checked")))
}

fn usize_from_u64(value: u64, offset: usize) -> Result<usize, DecodeError> {
    usize::try_from(value).map_err(|_| {
        DecodeError::new(
            DecodeErrorCode::LimitExceeded,
            offset,
            "wire length does not fit this platform",
        )
    })
}
