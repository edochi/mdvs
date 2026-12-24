//! From the notes of a vault to triples.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

use anyhow::Context;
use mdvs::{
    discover::{
        field_type::FieldType,
        scan::{ScannedFile, ScannedFiles},
    },
    schema::config::MdvsToml,
};
use oxrdf::{
    Literal, NamedNode, NamedNodeRef, Term, Triple,
    vocab::{rdf, rdfs, xsd},
};
use oxsdatatypes::{Date, DateTime};
use serde_json::{Map, Value};

use crate::{
    body::{BlockKind, Body, BodyLink, PartKind},
    iri::{VaultIris, path_segments},
    resolve::{FileIndex, Target, as_wikilink, wikilink_name},
    source_map::{SourceMap, field_line},
    vocab,
};

/// Choices that `mdvs.toml` has no place for.
#[derive(Debug, Clone)]
pub struct EmitOptions {
    /// Names the graph.
    pub iris: VaultIris,
    /// Fields whose plain strings are note names. A field with at least one
    /// value that is a `[[wikilink]]` is one of them without being listed.
    pub reference_fields: BTreeSet<String>,
}

impl EmitOptions {
    /// The default base IRI and no listed field.
    pub fn new() -> anyhow::Result<Self> {
        Ok(Self {
            iris: VaultIris::new(VaultIris::DEFAULT_BASE)?,
            reference_fields: BTreeSet::new(),
        })
    }
}

/// A vault as triples.
#[derive(Debug, Default)]
pub struct VaultGraph {
    /// What the notes say, and which folder is inside which.
    pub data: Vec<Triple>,
    /// Which terms are classes and which kind of property the others are. Only
    /// OWL tools need them.
    pub declarations: Vec<Triple>,
    /// The way back to the files.
    pub sources: SourceMap,
}

impl VaultGraph {
    /// Read `mdvs.toml` and the notes under `root`, and emit their graph.
    pub fn from_vault(root: &Path, options: &EmitOptions) -> anyhow::Result<Self> {
        let config = MdvsToml::read(&root.join("mdvs.toml"))?;
        let scanned = ScannedFiles::scan(root, &config.scan)?;
        Self::from_scan(root, &scanned, &config, options)
    }

    /// Emit the graph of notes that are already scanned. `root` is still read,
    /// for the line numbers and to tell attachments from missing notes.
    pub fn from_scan(
        root: &Path,
        scanned: &ScannedFiles,
        config: &MdvsToml,
        options: &EmitOptions,
    ) -> anyhow::Result<Self> {
        let fields = Fields::new(scanned, config, &options.reference_fields)?;
        let mut emitter = Emitter {
            iris: &options.iris,
            index: FileIndex::new(root, scanned),
            fields,
            graph: Self::default(),
            classes: BTreeSet::new(),
        };
        for file in &scanned.files {
            let raw = fs::read_to_string(root.join(&file.path))
                .with_context(|| format!("failed to read {}", file.path.display()))?;
            emitter.note(file, &raw);
        }
        emitter.declarations();
        Ok(emitter.graph)
    }
}

/// A value of a frontmatter and the dotted name `mdvs.toml` gives it.
struct Leaf<'a> {
    name: String,
    value: &'a Value,
}

impl Leaf<'_> {
    /// The leaves of a frontmatter. An object is a path to its leaves, not a
    /// value, unless it is empty.
    fn all(data: &Map<String, Value>) -> Vec<Leaf<'_>> {
        fn walk<'a>(prefix: &str, data: &'a Map<String, Value>, found: &mut Vec<Leaf<'a>>) {
            for (key, value) in data {
                let name = format!("{prefix}{key}");
                match value {
                    Value::Object(inner) if !inner.is_empty() => {
                        walk(&format!("{name}."), inner, found);
                    }
                    Value::Null
                    | Value::Bool(_)
                    | Value::Number(_)
                    | Value::String(_)
                    | Value::Array(_)
                    | Value::Object(_) => found.push(Leaf { name, value }),
                }
            }
        }
        let mut found = Vec::new();
        walk("", data, &mut found);
        found
    }

    /// The items of a list, or the value itself.
    fn values(&self) -> &[Value] {
        match self.value {
            Value::Array(items) => items,
            Value::Object(fields) if fields.is_empty() => &[],
            Value::Null
            | Value::Bool(_)
            | Value::Number(_)
            | Value::String(_)
            | Value::Object(_) => std::slice::from_ref(self.value),
        }
    }
}

/// How the values of a field are written. One kind for the whole vault: OWL
/// does not let a property have both nodes and literals as values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldKind {
    /// Every value names a note.
    Reference,
    /// Literals; a string is a date when it reads as one.
    Date,
    /// Literals; a string is a date and time when it reads as one.
    DateTime,
    /// Literals; a whole number is a double too, so that `8` and `8.5` in the
    /// same field have the same type.
    Float,
    /// Literals, typed by their JSON type.
    Plain,
}

impl From<&FieldType> for FieldKind {
    fn from(field_type: &FieldType) -> Self {
        match field_type {
            FieldType::Date => Self::Date,
            FieldType::DateTime => Self::DateTime,
            FieldType::Float => Self::Float,
            FieldType::Array(inner) => Self::from(inner.as_ref()),
            FieldType::Boolean | FieldType::Integer | FieldType::String | FieldType::Object(_) => {
                Self::Plain
            }
        }
    }
}

impl FieldKind {
    /// The value as a literal. A string that is not valid for the declared
    /// type stays a plain string, so a shape that asks for the type reports it.
    fn literal(self, value: &Value) -> Literal {
        match value {
            Value::String(text) => match self {
                Self::Date if text.parse::<Date>().is_ok() => {
                    Literal::new_typed_literal(text, xsd::DATE)
                }
                Self::DateTime if text.parse::<DateTime>().is_ok() => {
                    Literal::new_typed_literal(text, xsd::DATE_TIME)
                }
                Self::Date | Self::DateTime | Self::Float | Self::Plain | Self::Reference => {
                    Literal::from(text.as_str())
                }
            },
            Value::Bool(value) => Literal::from(*value),
            Value::Number(number) if number.is_f64() || self == Self::Float => {
                Literal::new_typed_literal(number.to_string(), xsd::DOUBLE)
            }
            Value::Number(number) => Literal::new_typed_literal(number.to_string(), xsd::INTEGER),
            Value::Null | Value::Array(_) | Value::Object(_) => {
                Literal::new_typed_literal(value.to_string(), vocab::RDF_JSON)
            }
        }
    }
}

/// Every field found in the vault, with its kind.
struct Fields {
    kinds: BTreeMap<String, FieldKind>,
}

impl Fields {
    fn new(
        scanned: &ScannedFiles,
        config: &MdvsToml,
        references: &BTreeSet<String>,
    ) -> anyhow::Result<Self> {
        let mut declared = BTreeMap::new();
        for field in &config.fields.field {
            let field_type = FieldType::try_from(&field.field_type).map_err(anyhow::Error::msg)?;
            declared.insert(field.name.as_str(), FieldKind::from(&field_type));
        }
        let mut kinds = BTreeMap::new();
        for data in scanned
            .files
            .iter()
            .filter_map(|file| file.data.as_ref()?.as_object())
        {
            for leaf in Leaf::all(data) {
                let is_reference = references.contains(&leaf.name)
                    || leaf
                        .values()
                        .iter()
                        .any(|value| value.as_str().and_then(as_wikilink).is_some());
                let literal = declared
                    .get(leaf.name.as_str())
                    .copied()
                    .unwrap_or(FieldKind::Plain);
                let kind = kinds.entry(leaf.name).or_insert(literal);
                if is_reference {
                    *kind = FieldKind::Reference;
                }
            }
        }
        Ok(Self { kinds })
    }

    fn kind(&self, name: &str) -> FieldKind {
        self.kinds.get(name).copied().unwrap_or(FieldKind::Plain)
    }
}

struct Emitter<'a> {
    iris: &'a VaultIris,
    index: FileIndex<'a>,
    fields: Fields,
    graph: VaultGraph,
    classes: BTreeSet<NamedNode>,
}

impl Emitter<'_> {
    fn note(&mut self, file: &ScannedFile, raw: &str) {
        let note = self.iris.note(&file.path);
        self.graph.sources.add_node(note.clone(), &file.path, 1);
        self.add(&note, rdf::TYPE, vocab::NOTE);
        self.add(
            &note,
            vocab::PATH,
            Literal::from(path_segments(&file.path).join("/")),
        );
        if let Some(folder) = file.path.parent().filter(|folder| *folder != Path::new("")) {
            let class = self.folder_class(folder);
            self.add(&note, rdf::TYPE, class);
        }
        if let Some(error) = &file.frontmatter_error {
            self.add(
                &note,
                vocab::FRONTMATTER_ERROR,
                Literal::from(error.as_str()),
            );
            // The scan then gives the whole file as the body, frontmatter
            // included, and its lines would pass for sections and blocks.
            return;
        }

        // `body_line_offset` of the scan also counts the blank lines after the
        // body, so the first line of the body is worked out here.
        let body_start = raw
            .trim_end()
            .lines()
            .count()
            .saturating_sub(file.content.lines().count());
        if let Some(data) = file.data.as_ref().and_then(Value::as_object) {
            let frontmatter: Vec<&str> = raw.lines().take(body_start).collect();
            self.frontmatter(&note, file, data, &frontmatter);
        }
        self.body(&note, file, body_start);
    }

    /// The class of a folder, declared as a subclass of its parent folder's.
    fn folder_class(&mut self, folder: &Path) -> NamedNode {
        let class = self.iris.class(folder);
        if self.classes.insert(class.clone())
            && let Some(parent) = folder.parent().filter(|parent| *parent != Path::new(""))
        {
            let parent = self.folder_class(parent);
            self.add(&class, rdfs::SUB_CLASS_OF, parent);
        }
        class
    }

    fn frontmatter(
        &mut self,
        note: &NamedNode,
        file: &ScannedFile,
        data: &Map<String, Value>,
        frontmatter: &[&str],
    ) {
        for leaf in Leaf::all(data) {
            let field = self.iris.field(&leaf.name);
            if let Some(line) = field_line(frontmatter, &leaf.name) {
                self.graph
                    .sources
                    .add_field(note.clone(), field.clone(), &file.path, line);
            }
            if leaf.values().is_empty() {
                self.add(note, vocab::EMPTY_FIELD, field.clone());
            }
            let kind = self.fields.kind(&leaf.name);
            for value in leaf.values() {
                match (kind, value) {
                    (_, Value::Null) => self.add(note, vocab::NULL_FIELD, field.clone()),
                    (FieldKind::Reference, _) => self.reference(note, file, &field, value),
                    (_, _) => self.add(note, field.as_ref(), kind.literal(value)),
                }
            }
        }
    }

    /// A value of a field of links. Whatever it is, it is read as a name.
    fn reference(
        &mut self,
        note: &NamedNode,
        file: &ScannedFile,
        field: &NamedNode,
        value: &Value,
    ) {
        let text = value
            .as_str()
            .map_or_else(|| value.to_string(), str::to_string);
        let link = as_wikilink(&text).unwrap_or(&text);
        if link.trim().is_empty() {
            self.add(note, vocab::EMPTY_FIELD, field.clone());
            return;
        }
        let target = if wikilink_name(link).is_empty() {
            note.clone()
        } else {
            let target = self.index.wikilink(&file.path, link);
            self.target_node(&target, link)
        };
        self.add(note, field.as_ref(), target);
    }

    fn body(&mut self, note: &NamedNode, file: &ScannedFile, body_start: usize) {
        let body = Body::parse(&file.content);
        for (index, part) in body.parts.iter().enumerate() {
            let node = VaultIris::part(note, index);
            let parent = part
                .parent
                .map_or_else(|| note.clone(), |p| VaultIris::part(note, p));
            self.graph
                .sources
                .add_node(node.clone(), &file.path, body_start + part.line + 1);
            let section = match &part.kind {
                PartKind::Section { level, heading } => {
                    self.add(&parent, vocab::HAS_SECTION, node.clone());
                    self.add(&node, rdf::TYPE, vocab::SECTION);
                    self.add(&node, vocab::LEVEL, integer(usize::from(*level)));
                    self.add(&node, vocab::HEADING, Literal::from(heading.as_str()));
                    node.clone()
                }
                PartKind::Block(kind) => {
                    self.add(&parent, vocab::HAS_BLOCK, node.clone());
                    self.add(&node, rdf::TYPE, kind.class());
                    parent
                }
            };
            self.add(&node, vocab::POSITION, integer(part.position));
            for link in &part.links {
                let Some(target) = self.body_link(file, link) else {
                    continue;
                };
                self.add(note, vocab::LINKS_TO, target.clone());
                if section != *note {
                    self.add(&section, vocab::LINKS_TO, target);
                }
            }
        }
    }

    /// The node a body link points to. `None` for a link to a URL or inside the
    /// same note.
    fn body_link(&mut self, file: &ScannedFile, link: &BodyLink) -> Option<NamedNode> {
        let (target, text) = match link {
            BodyLink::Wiki(text) if wikilink_name(text).is_empty() => return None,
            BodyLink::Wiki(text) => (self.index.wikilink(&file.path, text), text),
            BodyLink::Markdown(text) => (self.index.markdown_link(&file.path, text)?, text),
        };
        Some(self.target_node(&target, text))
    }

    /// The node of a link target, described when it is not a note.
    fn target_node(&mut self, target: &Target<'_>, text: &str) -> NamedNode {
        let (node, class) = match target {
            Target::Note(path) => return self.iris.note(path),
            Target::Attachment(path) => (self.iris.file(path), vocab::ATTACHMENT),
            Target::MissingPath(path) => (self.iris.file(path), vocab::MISSING_TARGET),
            Target::MissingName(name) => (self.iris.name(name), vocab::MISSING_TARGET),
            Target::Ambiguous(name) => (self.iris.name(name), vocab::AMBIGUOUS_TARGET),
        };
        self.add(&node, rdf::TYPE, class);
        self.add(&node, vocab::TARGET_TEXT, Literal::from(text));
        node
    }

    fn declarations(&mut self) {
        let mut declare = |term: NamedNode, kind: NamedNodeRef<'_>| {
            self.graph
                .declarations
                .push(Triple::new(term, rdf::TYPE, kind));
        };
        for (terms, kind) in [
            (vocab::CLASSES, vocab::owl::CLASS),
            (vocab::OBJECT_PROPERTIES, vocab::owl::OBJECT_PROPERTY),
            (vocab::DATATYPE_PROPERTIES, vocab::owl::DATATYPE_PROPERTY),
            (
                vocab::ANNOTATION_PROPERTIES,
                vocab::owl::ANNOTATION_PROPERTY,
            ),
        ] {
            for term in terms {
                declare(term.into_owned(), kind);
            }
        }
        for class in &self.classes {
            declare(class.clone(), vocab::owl::CLASS);
        }
        for (name, kind) in &self.fields.kinds {
            let kind = match kind {
                FieldKind::Reference => vocab::owl::OBJECT_PROPERTY,
                FieldKind::Date | FieldKind::DateTime | FieldKind::Float | FieldKind::Plain => {
                    vocab::owl::DATATYPE_PROPERTY
                }
            };
            declare(self.iris.field(name), kind);
        }
    }

    fn add(&mut self, subject: &NamedNode, predicate: NamedNodeRef<'_>, object: impl Into<Term>) {
        self.graph
            .data
            .push(Triple::new(subject.clone(), predicate, object));
    }
}

impl BlockKind {
    fn class(self) -> NamedNodeRef<'static> {
        match self {
            Self::Paragraph => vocab::PARAGRAPH,
            Self::List => vocab::LIST,
            Self::Table => vocab::TABLE,
            Self::Code => vocab::CODE,
            Self::Quote => vocab::QUOTE,
            Self::Html => vocab::HTML,
            Self::Rule => vocab::RULE,
            Self::Footnote => vocab::FOOTNOTE,
        }
    }
}

fn integer(value: usize) -> Literal {
    Literal::new_typed_literal(value.to_string(), xsd::INTEGER)
}
