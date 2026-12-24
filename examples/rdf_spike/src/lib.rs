//! Turns a markdown vault into RDF triples.
//!
//! [`VaultGraph::from_vault`] is the entry point. It returns plain [`oxrdf`]
//! triples, so any crate built on `oxrdf` can take them without a conversion.

mod body;
mod graph;
mod iri;
mod resolve;
mod source_map;
pub mod vocab;

pub use graph::{EmitOptions, VaultGraph};
pub use iri::VaultIris;
pub use source_map::{SourceMap, SourceSpot};
