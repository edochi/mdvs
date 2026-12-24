//! The graph of the fixture vault, and of small vaults for the edge cases.

use std::{collections::BTreeSet, fs, path::Path};

use oxrdf::{
    Literal, NamedNode, Term, Triple,
    vocab::{rdf, rdfs, xsd},
};
use rdf_spike::{EmitOptions, VaultGraph, VaultIris, vocab};

const CONFIG: &str = "[scan]\nglob = \"**\"\ninclude_bare_files = true\n[fields]\n";

fn fixture() -> VaultGraph {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("vault");
    VaultGraph::from_vault(&root, &EmitOptions::new().unwrap()).unwrap()
}

/// The graph of a vault made of `(path, content)` files.
fn vault(files: &[(&str, &str)], options: &EmitOptions) -> VaultGraph {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("mdvs.toml"), CONFIG).unwrap();
    for (path, content) in files {
        let path = root.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    VaultGraph::from_vault(root.path(), options).unwrap()
}

fn iris() -> VaultIris {
    VaultIris::new(VaultIris::DEFAULT_BASE).unwrap()
}

fn note(path: &str) -> NamedNode {
    iris().note(Path::new(path))
}

/// The values of a property of a node, in the order they were emitted.
fn values(graph: &VaultGraph, node: &NamedNode, property: &NamedNode) -> Vec<Term> {
    graph
        .data
        .iter()
        .filter(|triple| triple.subject == node.clone().into() && triple.predicate == *property)
        .map(|triple| triple.object.clone())
        .collect()
}

#[test]
fn a_nested_folder_is_a_subclass_and_a_note_has_only_its_own_folder_as_class() {
    let graph = fixture();
    let (film, noir) = (
        iris().class(Path::new("film")),
        iris().class(Path::new("film/noir")),
    );
    assert_eq!(
        values(&graph, &noir, &rdfs::SUB_CLASS_OF.into_owned()),
        [Term::from(film)]
    );
    assert_eq!(
        values(&graph, &note("film/noir/Laura.md"), &rdf::TYPE.into_owned()),
        [Term::from(vocab::NOTE.into_owned()), noir.into()]
    );
}

#[test]
fn literals_carry_the_type_of_the_value_or_of_the_schema() {
    let graph = fixture();
    let film = note("film/Interstellar.md");
    let one = |name: &str| values(&graph, &film, &iris().field(name)).pop().unwrap();
    assert_eq!(
        one("anno"),
        Literal::new_typed_literal("2014", xsd::INTEGER).into()
    );
    assert_eq!(
        one("voto"),
        Literal::new_typed_literal("8.7", xsd::DOUBLE).into()
    );
    assert_eq!(
        one("distribuzione.uscita"),
        Literal::new_typed_literal("2014-11-07", xsd::DATE).into()
    );
    assert_eq!(one("tipo"), Literal::from("lungometraggio").into());
}

#[test]
fn every_frontmatter_link_leads_to_the_right_kind_of_target() {
    let graph = fixture();
    let director = |film: &str| {
        values(&graph, &note(film), &iris().field("director"))
            .pop()
            .unwrap()
    };
    let kind = |target: Term| {
        let Term::NamedNode(target) = target else {
            panic!("{target} is not a node")
        };
        values(&graph, &target, &rdf::TYPE.into_owned()).remove(0)
    };
    // A bare name, and a path from the root.
    assert_eq!(
        director("film/Inception.md"),
        note("persone/Christopher Nolan.md").into()
    );
    assert_eq!(
        director("film/Interstellar.md"),
        note("persone/Christopher Nolan.md").into()
    );
    assert_eq!(
        director("film/Regista libro.md"),
        note("libri/Dune.md").into()
    );
    assert_eq!(
        kind(director("film/Regista ambiguo.md")),
        vocab::AMBIGUOUS_TARGET.into_owned().into()
    );
    assert_eq!(
        kind(director("film/Regista inesistente.md")),
        vocab::MISSING_TARGET.into_owned().into()
    );
}

#[test]
fn null_empty_and_unreadable_fields_are_told_apart_from_absent_ones() {
    let graph = fixture();
    let film = note("film/Regista nullo.md");
    let iris = iris();
    assert_eq!(values(&graph, &film, &iris.field("director")), []);
    assert_eq!(
        values(&graph, &film, &vocab::NULL_FIELD.into_owned()),
        [Term::from(iris.field("director"))]
    );
    assert_eq!(
        values(&graph, &film, &vocab::EMPTY_FIELD.into_owned()),
        [Term::from(iris.field("generi"))]
    );
    let broken = note("film/Frontmatter rotto.md");
    assert_eq!(
        values(&graph, &broken, &vocab::FRONTMATTER_ERROR.into_owned()).len(),
        1
    );
}

#[test]
fn a_field_with_one_link_is_a_relation_in_every_note() {
    let graph = vault(
        &[
            ("a.md", "---\nautore: \"[[b]]\"\n---\n"),
            ("b.md", "---\nautore: A\n---\n"),
            ("c.md", "---\nautore: Ignoto\n---\n"),
        ],
        &EmitOptions::new().unwrap(),
    );
    let author = iris().field("autore");
    assert_eq!(
        values(&graph, &note("a.md"), &author),
        [Term::from(note("b.md"))]
    );
    assert_eq!(
        values(&graph, &note("b.md"), &author),
        [Term::from(note("a.md"))]
    );
    let unknown = iris().name("Ignoto");
    assert_eq!(
        values(&graph, &note("c.md"), &author),
        [Term::from(unknown.clone())]
    );
    assert_eq!(
        values(&graph, &unknown, &vocab::TARGET_TEXT.into_owned()),
        [Term::from(Literal::from("Ignoto"))]
    );
    let kinds: Vec<&Triple> = graph
        .declarations
        .iter()
        .filter(|triple| triple.subject == author.clone().into())
        .collect();
    assert_eq!(
        kinds,
        [&Triple::new(author, rdf::TYPE, vocab::owl::OBJECT_PROPERTY)]
    );
}

#[test]
fn a_listed_field_is_a_relation_without_any_wikilink() {
    let files = [("a.md", "---\nautore: b\n---\n"), ("b.md", "")];
    let author = iris().field("autore");
    let mut options = EmitOptions::new().unwrap();
    let plain = vault(&files, &options);
    assert_eq!(
        values(&plain, &note("a.md"), &author),
        [Term::from(Literal::from("b"))]
    );
    options.reference_fields = BTreeSet::from(["autore".to_string()]);
    let listed = vault(&files, &options);
    assert_eq!(
        values(&listed, &note("a.md"), &author),
        [Term::from(note("b.md"))]
    );
}

#[test]
fn body_links_skip_urls_anchors_and_images_and_know_attachments() {
    let body = "# A\n\n[u](https://example.org/b.md) [m](mailto:x@y.z) [[#Sopra]] [s](#sopra)\n\n\
                ![[foto.png]] ![f](foto.png)\n\n[[foto.png]] [su](../b.md#x) [[B|alias]]\n";
    let graph = vault(
        &[("sub/a.md", body), ("b.md", ""), ("foto.png", "x")],
        &EmitOptions::new().unwrap(),
    );
    let photo = iris().file(&["foto.png".to_string()]);
    assert_eq!(
        values(&graph, &note("sub/a.md"), &vocab::LINKS_TO.into_owned()),
        [
            Term::from(photo.clone()),
            note("b.md").into(),
            note("b.md").into()
        ]
    );
    assert_eq!(
        values(&graph, &photo, &rdf::TYPE.into_owned()),
        [Term::from(vocab::ATTACHMENT.into_owned())]
    );
}

#[test]
fn lines_are_those_of_the_file_whatever_blank_lines_surround_the_body() {
    let text = "---\ntitolo: x\nregista:\n  nome: y\n---\n\n\n# Uno\n\ntesto\n\n## Due\n\n\n\n";
    for text in [text.to_string(), text.replace('\n', "\r\n")] {
        let graph = vault(&[("a.md", &text)], &EmitOptions::new().unwrap());
        let a = note("a.md");
        let line = |node: &NamedNode, field: Option<&str>| {
            let field = field.map(|name| iris().field(name));
            graph.sources.locate(node, field.as_ref()).unwrap().line
        };
        assert_eq!(line(&VaultIris::part(&a, 0), None), 8);
        assert_eq!(line(&VaultIris::part(&a, 1), None), 10);
        assert_eq!(line(&VaultIris::part(&a, 2), None), 12);
        assert_eq!(line(&a, Some("titolo")), 2);
        assert_eq!(line(&a, Some("regista.nome")), 3);
        assert_eq!(line(&a, Some("assente")), 1);
    }
}

#[test]
fn a_whole_number_in_a_float_field_is_a_double_like_the_others() {
    let graph = fixture();
    assert_eq!(
        values(&graph, &note("film/Dune.md"), &iris().field("voto")),
        [Term::from(Literal::new_typed_literal("8", xsd::DOUBLE))]
    );
}

#[test]
fn wikilinks_resolve_in_every_form_obsidian_writes() {
    // The file name has its accent decomposed, the link has it composed.
    let body = "| a |\n|---|\n| [[Dune\\|d]] |\n\n[[/film/Dune]] [[../film/Dune]] [[./A]]\n\n\
                [[foto.png]] [[citt\u{e0}]]\n";
    let graph = vault(
        &[
            ("libri/a.md", body),
            ("film/Dune.md", ""),
            ("allegati/foto.png", "x"),
            ("citta\u{300}.md", ""),
        ],
        &EmitOptions::new().unwrap(),
    );
    let dune = Term::from(note("film/Dune.md"));
    assert_eq!(
        values(&graph, &note("libri/a.md"), &vocab::LINKS_TO.into_owned()),
        [
            dune.clone(),
            dune.clone(),
            dune,
            note("libri/a.md").into(),
            iris()
                .file(&["allegati".to_string(), "foto.png".to_string()])
                .into(),
            note("citta\u{300}.md").into(),
        ]
    );
}

#[test]
fn letter_case_decides_only_between_notes_that_differ_by_it() {
    let graph = vault(
        &[
            ("a.md", "[[foo]] [[Foo]] [[FOO]] [f](foo.md) [[A]]"),
            ("Foo.md", ""),
            ("foo.md", ""),
        ],
        &EmitOptions::new().unwrap(),
    );
    assert_eq!(
        values(&graph, &note("a.md"), &vocab::LINKS_TO.into_owned()),
        [
            Term::from(note("foo.md")),
            note("Foo.md").into(),
            iris().name("FOO").into(),
            note("foo.md").into(),
            note("a.md").into(),
        ]
    );
}

#[test]
fn the_same_relative_link_in_two_folders_has_two_targets() {
    let graph = vault(
        &[
            ("a/x.md", "[p](img.png)"),
            ("b/y.md", "[p](img.png)"),
            ("a/img.png", "x"),
        ],
        &EmitOptions::new().unwrap(),
    );
    let kind = |folder: &str| {
        let target = iris().file(&[folder.to_string(), "img.png".to_string()]);
        values(&graph, &target, &rdf::TYPE.into_owned())
    };
    assert_eq!(kind("a"), [Term::from(vocab::ATTACHMENT.into_owned())]);
    assert_eq!(kind("b"), [Term::from(vocab::MISSING_TARGET.into_owned())]);
}

#[test]
fn unreadable_frontmatter_gives_no_sections_and_no_links() {
    let graph = vault(
        &[("a.md", "---\nregista: [ \"[[Nessuno]]\n---\n\n# A\n")],
        &EmitOptions::new().unwrap(),
    );
    let a = note("a.md");
    assert_eq!(
        values(&graph, &a, &vocab::FRONTMATTER_ERROR.into_owned()).len(),
        1
    );
    for property in [vocab::HAS_SECTION, vocab::HAS_BLOCK, vocab::LINKS_TO] {
        assert_eq!(values(&graph, &a, &property.into_owned()), []);
    }
}

#[test]
fn an_empty_object_and_an_empty_link_are_empty_fields() {
    let graph = vault(
        &[(
            "a.md",
            "---\nvuoto: {}\nregista: [\"\", \"[[#qui]]\", \"[[a]]\"]\n---\n",
        )],
        &EmitOptions::new().unwrap(),
    );
    let a = note("a.md");
    let mut empty = values(&graph, &a, &vocab::EMPTY_FIELD.into_owned());
    empty.sort_by_key(ToString::to_string);
    assert_eq!(
        empty,
        [
            Term::from(iris().field("regista")),
            iris().field("vuoto").into()
        ]
    );
    assert_eq!(
        values(&graph, &a, &iris().field("regista")),
        [Term::from(a.clone()), a.into()]
    );
}
