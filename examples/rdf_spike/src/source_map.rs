//! Where in the files each part of the graph comes from.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use oxrdf::NamedNode;

/// A line of a file of the vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceSpot {
    /// Path relative to the vault.
    pub path: PathBuf,
    /// 1-based line in the file.
    pub line: usize,
}

/// Leads from a node, or from a field of a note, back to a line. Kept beside
/// the graph rather than in it, so a reasoner or a validator never sees it.
#[derive(Debug, Default)]
pub struct SourceMap {
    nodes: HashMap<NamedNode, SourceSpot>,
    fields: HashMap<(NamedNode, NamedNode), SourceSpot>,
}

impl SourceMap {
    /// The line to show for a focus node and, when the finding is about one
    /// field, its property. Falls back to the line of the node.
    pub fn locate(&self, node: &NamedNode, property: Option<&NamedNode>) -> Option<&SourceSpot> {
        property
            .and_then(|property| self.fields.get(&(node.clone(), property.clone())))
            .or_else(|| self.nodes.get(node))
    }

    pub(crate) fn add_node(&mut self, node: NamedNode, path: &Path, line: usize) {
        self.nodes.insert(
            node,
            SourceSpot {
                path: path.to_path_buf(),
                line,
            },
        );
    }

    pub(crate) fn add_field(
        &mut self,
        note: NamedNode,
        field: NamedNode,
        path: &Path,
        line: usize,
    ) {
        self.fields.insert(
            (note, field),
            SourceSpot {
                path: path.to_path_buf(),
                line,
            },
        );
    }
}

/// The line of a field in the lines of a frontmatter, searched as text because
/// the parsed frontmatter carries no positions. A nested field gets the line of
/// the outermost key or TOML table that holds it.
///
/// In JSON the first key of that name counts, however deep it is, and `None` is
/// returned for keys that do not start their line.
pub(crate) fn field_line(frontmatter: &[&str], name: &str) -> Option<usize> {
    let is_json = frontmatter
        .iter()
        .find(|line| !line.trim().is_empty())
        .is_some_and(|line| line.trim_start().starts_with('{'));
    let find = |key: &str| {
        // After a table header, a TOML key belongs to that table.
        let mut in_table = false;
        frontmatter.iter().position(|line| {
            if is_json {
                return is_key(line.trim_start_matches(['{', ' ', '\t']), key);
            }
            if let Some(header) = line.strip_prefix('[') {
                in_table = true;
                let table = header.trim_start_matches('[').split([']', '.']).next();
                return table.is_some_and(|table| table.trim() == key);
            }
            !in_table && is_key(line, key)
        })
    };
    // A key may itself contain dots, so the whole name is tried first.
    let outermost = name.split('.').next().unwrap_or(name);
    find(name)
        .or_else(|| find(outermost))
        .map(|index| index + 1)
}

/// Whether a line starts with `key`, bare or quoted, and its separator.
fn is_key(line: &str, key: &str) -> bool {
    ["\"", "'"]
        .iter()
        .find_map(|quote| {
            line.strip_prefix(quote)?
                .strip_prefix(key)?
                .strip_prefix(quote)
        })
        .or_else(|| line.strip_prefix(key))
        .is_some_and(|rest| rest.trim_start().starts_with([':', '=']))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(frontmatter: &str, name: &str) -> Option<usize> {
        field_line(&frontmatter.lines().collect::<Vec<_>>(), name)
    }

    #[test]
    fn a_nested_key_does_not_hide_a_top_level_one() {
        let yaml = "---\nuscita:\n  titolo: a\n\"titolo\": b\nx.y: 1\n---";
        assert_eq!(line(yaml, "titolo"), Some(4));
        assert_eq!(line(yaml, "uscita.titolo"), Some(2));
        assert_eq!(line(yaml, "x.y"), Some(5));
        assert_eq!(line(yaml, "tit"), None);
    }

    #[test]
    fn toml_tables_and_json_keys_have_a_line() {
        let toml = "+++\nanno = 1\n[uscita]\ntitolo = \"a\"\n+++";
        assert_eq!(line(toml, "anno"), Some(2));
        assert_eq!(line(toml, "uscita.titolo"), Some(3));
        assert_eq!(line(toml, "titolo"), None);
        assert_eq!(line("{\n\t\"anno\": 1\n}", "anno"), Some(2));
    }
}
