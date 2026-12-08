//! The document model and the markdown projection, extracted from the
//! language server so a hosted Extension can link the same analysis
//! instead of speaking LSP to it (ADR-0088, ADR-0100).
//!
//! `epher-lsp` re-exports both modules, so every path through the
//! server keeps working.

pub mod analysis;
pub mod markdown;
