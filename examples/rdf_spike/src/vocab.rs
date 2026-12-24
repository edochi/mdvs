//! The fixed terms of the graph, the same for every vault.

use oxrdf::NamedNodeRef;

/// Declares the namespace of the `mdvs:` terms, and the terms in it.
macro_rules! mdvs_terms {
    ($namespace:literal $($(#[$doc:meta])* $name:ident = $local:literal;)*) => {
        /// The namespace of the terms of this module.
        pub const NAMESPACE: &str = $namespace;
        $($(#[$doc])* pub const $name: NamedNodeRef<'static> =
            NamedNodeRef::new_unchecked(concat!($namespace, $local));)*
    };
}

mdvs_terms! {
    "https://edochi.github.io/mdvs/ns#"

    /// Class of every note.
    NOTE = "Note";
    /// Class of every body section, one per heading.
    SECTION = "Section";
    /// Class of a link target that no note matches.
    MISSING_TARGET = "MissingTarget";
    /// Class of a link target that several notes match.
    AMBIGUOUS_TARGET = "AmbiguousTarget";
    /// Class of a link target that is a file of the vault but not a note.
    ATTACHMENT = "Attachment";

    /// Block class: a paragraph.
    PARAGRAPH = "Paragraph";
    /// Block class: an ordered or unordered list.
    LIST = "List";
    /// Block class: a table.
    TABLE = "Table";
    /// Block class: a fenced or indented code block.
    CODE = "Code";
    /// Block class: a block quote.
    QUOTE = "Quote";
    /// Block class: raw HTML, comments included.
    HTML = "Html";
    /// Block class: a thematic break.
    RULE = "Rule";
    /// Block class: a footnote definition.
    FOOTNOTE = "Footnote";

    /// Note to its path, relative to the vault, with `/` separators.
    PATH = "path";
    /// Note to the reason its frontmatter could not be read.
    FRONTMATTER_ERROR = "frontmatterError";
    /// Note to a field that is present with an explicit null.
    NULL_FIELD = "nullField";
    /// Note to a field that is present with an empty list, an empty object or, in
    /// a field of links, an empty string.
    EMPTY_FIELD = "emptyField";
    /// Note, or section, to what its body links to.
    LINKS_TO = "linksTo";
    /// Unresolved target to the text the author wrote.
    TARGET_TEXT = "targetText";

    /// Note, or section, to a section directly under it.
    HAS_SECTION = "hasSection";
    /// Note, or section, to a block directly under it.
    HAS_BLOCK = "hasBlock";
    /// Section to its heading level, 1 to 6.
    LEVEL = "level";
    /// Section to its heading text.
    HEADING = "heading";
    /// Section or block to its 1-based place among everything directly under
    /// the same parent, sections and blocks counted together.
    POSITION = "position";
}

/// `rdf:JSON`, for the one frontmatter shape with no RDF counterpart here: an
/// object or a list inside a list.
pub const RDF_JSON: NamedNodeRef<'static> =
    NamedNodeRef::new_unchecked("http://www.w3.org/1999/02/22-rdf-syntax-ns#JSON");

/// The OWL terms the declarations need.
pub mod owl {
    use oxrdf::NamedNodeRef;

    /// `owl:Class`.
    pub const CLASS: NamedNodeRef<'static> =
        NamedNodeRef::new_unchecked("http://www.w3.org/2002/07/owl#Class");
    /// `owl:ObjectProperty`.
    pub const OBJECT_PROPERTY: NamedNodeRef<'static> =
        NamedNodeRef::new_unchecked("http://www.w3.org/2002/07/owl#ObjectProperty");
    /// `owl:DatatypeProperty`.
    pub const DATATYPE_PROPERTY: NamedNodeRef<'static> =
        NamedNodeRef::new_unchecked("http://www.w3.org/2002/07/owl#DatatypeProperty");
    /// `owl:AnnotationProperty`.
    pub const ANNOTATION_PROPERTY: NamedNodeRef<'static> =
        NamedNodeRef::new_unchecked("http://www.w3.org/2002/07/owl#AnnotationProperty");
}

/// The fixed classes.
pub const CLASSES: &[NamedNodeRef<'static>] = &[
    NOTE,
    SECTION,
    MISSING_TARGET,
    AMBIGUOUS_TARGET,
    ATTACHMENT,
    PARAGRAPH,
    LIST,
    TABLE,
    CODE,
    QUOTE,
    HTML,
    RULE,
    FOOTNOTE,
];

/// The fixed properties whose values are nodes.
pub const OBJECT_PROPERTIES: &[NamedNodeRef<'static>] = &[LINKS_TO, HAS_SECTION, HAS_BLOCK];

/// The fixed properties whose values are literals.
pub const DATATYPE_PROPERTIES: &[NamedNodeRef<'static>] = &[
    PATH,
    FRONTMATTER_ERROR,
    TARGET_TEXT,
    LEVEL,
    HEADING,
    POSITION,
];

/// The fixed properties whose values are other properties. OWL only allows that
/// for annotations.
pub const ANNOTATION_PROPERTIES: &[NamedNodeRef<'static>] = &[NULL_FIELD, EMPTY_FIELD];
