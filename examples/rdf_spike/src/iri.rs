//! Names for everything in a vault.

use std::path::{Component, Path};

use anyhow::Context;
use oxrdf::NamedNode;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

use crate::vocab;

/// Everything but the unreserved characters of RFC 3986 is escaped, so any file
/// or field name gives a valid IRI.
const SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Mints the IRIs of one vault, all under one base.
#[derive(Debug, Clone)]
pub struct VaultIris {
    base: NamedNode,
}

impl VaultIris {
    /// The base used when the caller has no better one.
    pub const DEFAULT_BASE: &str = "vault:///";

    /// `base` is an absolute IRI ending with `/`.
    pub fn new(base: &str) -> anyhow::Result<Self> {
        anyhow::ensure!(
            base.ends_with('/'),
            "the base IRI '{base}' must end with '/'"
        );
        let base = NamedNode::new(base).with_context(|| format!("invalid base IRI '{base}'"))?;
        Ok(Self { base })
    }

    /// The base every IRI starts with.
    pub fn base(&self) -> &str {
        self.base.as_str()
    }

    /// A note, from its path relative to the vault.
    pub fn note(&self, path: &Path) -> NamedNode {
        self.mint("note", &path_segments(path))
    }

    /// The class of the notes directly in a folder.
    pub fn class(&self, folder: &Path) -> NamedNode {
        self.mint("class", &path_segments(folder))
    }

    /// A frontmatter field, from its dotted name.
    pub fn field(&self, name: &str) -> NamedNode {
        self.mint("field", &[name.to_string()])
    }

    /// A name that no file, or more than one, has.
    pub fn name(&self, name: &str) -> NamedNode {
        self.mint("name", &[name.to_string()])
    }

    /// A path that is not a note's, whether or not a file is there, from the
    /// names along it.
    pub fn file(&self, segments: &[String]) -> NamedNode {
        self.mint("file", segments)
    }

    /// The prefixes that make queries and Turtle files readable.
    pub fn prefixes(&self) -> [(&'static str, String); 3] {
        [
            ("mdvs", vocab::NAMESPACE.to_string()),
            ("class", self.under("class")),
            ("field", self.under("field")),
        ]
    }

    /// The `index`-th section or block of a note, in document order.
    pub fn part(note: &NamedNode, index: usize) -> NamedNode {
        NamedNode::new_unchecked(format!("{}#p{index}", note.as_str()))
    }

    /// Where the IRIs of one kind start.
    fn under(&self, kind: &str) -> String {
        format!("{}{kind}/", self.base())
    }

    fn mint(&self, kind: &str, segments: &[String]) -> NamedNode {
        let escaped: Vec<String> = segments
            .iter()
            .map(|segment| utf8_percent_encode(segment, SEGMENT).to_string())
            .collect();
        NamedNode::new_unchecked(format!("{}{}", self.under(kind), escaped.join("/")))
    }
}

/// The names along a relative path, whatever separator the platform uses.
pub(crate) fn path_segments(path: &Path) -> Vec<String> {
    path.components()
        .filter_map(|component| match component {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            Component::Prefix(_)
            | Component::RootDir
            | Component::CurDir
            | Component::ParentDir => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_file_name_gives_a_valid_iri() {
        let iris = VaultIris::new(VaultIris::DEFAULT_BASE).unwrap();
        for name in ["film/La città #1.md", "a b/100%.md", "x/<y>|\"z\".md"] {
            let iri = iris.note(Path::new(name));
            NamedNode::new(iri.as_str()).unwrap();
        }
        assert_eq!(
            iris.note(Path::new("film/La città.md")).as_str(),
            "vault:///note/film/La%20citt%C3%A0.md"
        );
    }

    #[test]
    fn a_base_without_a_final_slash_is_refused() {
        let error = VaultIris::new("https://example.org/vault").unwrap_err();
        assert!(error.to_string().contains("must end with '/'"), "{error}");
    }
}
