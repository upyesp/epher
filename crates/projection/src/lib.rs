//! The document model and the markdown projection, extracted from the
//! language server so a hosted Extension can link the same analysis
//! instead of speaking LSP to it (ADR-0088, ADR-0100).
//!
//! `epher-lsp` re-exports both modules, so every path through the
//! server keeps working.

pub mod analysis;
pub mod markdown;

/// The LSP wire types the analysis speaks: positions, ranges, inlay
/// hints and diagnostics. Re-exported so a hosted caller can read the
/// analysis without a second, separately pinned copy of the protocol
/// crate (ADR-0100).
pub use lsp_types;
