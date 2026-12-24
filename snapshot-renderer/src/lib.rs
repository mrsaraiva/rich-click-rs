#![forbid(unsafe_code)]
//! Bounded, process-independent rendering of canonical Click snapshots.
//!
//! This crate intentionally consumes owned snapshot bytes instead of Click
//! command or context handles. Rendering is controlled entirely by the
//! supplied [`RenderOptions`].

mod decode;
mod render;

pub use decode::{
    CommandKind, CommandNode, CommandSnapshot, DecodeError, DecodeErrorCode, ErrorSnapshot,
    HelpSnapshot, ParameterKind, ParameterPresentation, Registration, Snapshot, SnapshotLimits,
};
pub use render::{
    AnsiColor, RenderError, RenderFailureCode, RenderKind, RenderOptions, RenderedSnapshot,
    RendererCapabilities, capabilities, render_snapshot,
};
