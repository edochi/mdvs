---
title: "Oxigraph as the graph store under SHACL and OWL"
created: 2026-12-24
updated: 2026-12-24
commit: "a6e12ee"
based_on:
  - ../log/2026-12-24.md#start-the-validation-work-with-an-rdf-spike-on-oxigraph
issue: 89
---

# Oxigraph as the graph store under SHACL and OWL

## Question

As of 2026-12-24, can a vault become an RDF graph that
[Oxigraph](https://github.com/oxigraph/oxigraph) loads and queries, at a cost
mdvs can carry, and can the SHACL and OWL tools under evaluation use the same
triples?

The code is `examples/rdf_spike/`, a throwaway crate with its own workspace and
lockfile. mdvs itself is unchanged.

## Options

| Option                                   | For                                                                         | Against                                                                          |
| ---------------------------------------- | --------------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| Oxigraph 0.5.14, in memory               | SPARQL 1.1, pure Rust without RocksDB, the same `oxrdf` types as the others | its README says that query evaluation is not optimised yet; about 3 MB of binary |
| Oxigraph on disk (the `rocksdb` feature) | the graph survives between runs                                             | compiles a C++ library; not tried                                                |
| Plain `oxrdf` triples, no store          | nothing more to ship; enough for a tool that takes a list of triples        | no SPARQL, so no ad hoc query over the vault                                     |

## Measured

### What it finds

The fixture vault has 24 notes in `film/`, `film/noir/`, `persone/` and
`libri/`, most of the films broken on purpose. Eight queries, in
`examples/rdf_spike/queries/`, find the planted defects they look for and
nothing else; a test pins their results.

| Query                           | Notes found                                       |
| ------------------------------- | ------------------------------------------------- |
| director outside `persone/`     | a book, a missing note, an ambiguous name         |
| film without a director         | field absent, field null, unreadable frontmatter  |
| Cast before Trama               | 1                                                 |
| Cast without a list             | 1                                                 |
| body not starting with an H1    | 1                                                 |
| film that is its own sequel     | the self-link and both halves of a two-film cycle |
| links to no note, or to several | 2                                                 |
| films per director              | a count for each of 3 people                      |

Two more planted defects, a `tipo` that belongs to another folder and an
undeclared section, have no query: they are for the SHACL spike.

A result leads back to its line, a field included:
`film/Regista libro.md:3 | field:director | libri/Dune.md:1`.

### Time and size

Release build, Linux x86_64, 4 cores at 2.1 GHz. Each time is the median of 5
runs in one process. The large vault is the fixture copied 420 times by
`make_vault.py`: real in shape, synthetic in content.

|                           | Fixture, 24 notes | `example_kb`, 46 notes | Large, 10,080 notes |
| ------------------------- | ----------------- | ---------------------- | ------------------- |
| triples                   | 780               | 1,731                  | 328,860             |
| scan (mdvs at `a6e12ee`)  | 1.6 ms            | 2.1 ms                 | 0.2 s               |
| emit the triples          | 1.8 ms            | 2.5 ms                 | 0.5 to 0.6 s        |
| load them in Oxigraph     | 1.1 ms            | 1.8 ms                 | 0.8 s               |
| each of the eight queries | under 0.4 ms      | not run                | 10 to 200 ms        |
| peak memory               | not measured      | not measured           | 470 MB              |

The peak is the maximum resident size of the whole process, which holds the
notes, the list of triples and the store at once.

**The way a query is written can matter a hundredfold.** Two of the eight were
first written with `FILTER NOT EXISTS` over a path. On the large vault they took
2.5 s and 12.8 s; with `MINUS` they return the same rows in 0.04 s and 0.12 s.
The times suggest that the inner pattern is evaluated in full for each outer
row. On the fixture the difference does not show.

| Binary, stripped           | Without  | With     | Difference |
| -------------------------- | -------- | -------- | ---------- |
| `mdvs`, `release` profile  | 228.7 MB | 231.6 MB | +3.0 MB    |
| an otherwise empty program | 0.3 MB   | 5.2 MB   | +4.8 MB    |

The `mdvs` in the "with" row is a copy of `main.rs` that also loads Turtle and
runs one query, linked against the unchanged library; the emitter is not in it.
Both rows were built outside the repository, with the same versions as the
spike.

**Windows:** Oxigraph without RocksDB cross-compiles for
`x86_64-pc-windows-gnu`. The program was not run, and neither the MSVC target
nor mdvs as a whole was built for Windows.

**Licences and advisories:** `cargo deny check` with the root `deny.toml` passes
on the spike's lockfile.

### The same triples in the other tools

One dependency tree with `shacl` 0.3.50 (rudof), `reasonable` 0.4.4, `rustdl`
0.8.1 and `oxigraph` 0.5.14 resolves to a single `oxrdf` 0.3.6. That makes the
versions compatible; how far the hand-over was tried differs. Each row is a
small program built outside the repository:

| Together with Oxigraph | Compiles? | Tried further                                                                                  |
| ---------------------- | --------- | ---------------------------------------------------------------------------------------------- |
| rudof and rustdl       | yes       | no call to either                                                                              |
| reasonable             | yes       | took two handwritten `oxrdf` triples and inferred that a note of class `film/noir` is a `film` |
| rudof and reasonable   | **no**    | also fails with `reasonable` 0.5.0-a2                                                          |

rustdl does need a conversion: its parser, `horned-owl`, reads serialised RDF
rather than `oxrdf` triples (read in its source). The spike can write its graph
as Turtle.

rudof turns on the `rdf-12` feature of `oxrdf`, which adds a variant to the
`Term` enum. Cargo shares one build of `oxrdf` in a program, and `reasonable`
matches on `Term` without that variant, so it stops compiling (error E0004).
Running OWL RL and then SHACL in one binary therefore needs a fix in
`reasonable` (one more match arm), a fork, or another RL engine.

## The graph

What the emitter does, each point open to change with the decision:

1. **Input.** It takes the notes as mdvs scans them, so there is no second
   parser to disagree with it. The cost is that whoever uses the emitter
   compiles mdvs, LanceDB included. Values are the ones in the file, before the
   `preprocess` steps that `check` applies.
2. **Names.** `vault:///note/film/Dune.md`, `vault:///class/film`,
   `vault:///field/director`, with the base configurable. Fixed terms are under
   `https://edochi.github.io/mdvs/ns#`. Sections and blocks are numbered in
   document order (`…Dune.md#p3`), so an edit renumbers what follows it, and
   updating a graph after an edit removes triples as well as adding them.
3. **Folders are classes.** A note has the class of its own folder, and
   `class:film/noir` is a subclass of `class:film`.
4. **Fields are properties**, by the dotted name mdvs uses. A list becomes one
   triple per item: its order and its duplicates are lost. An explicit null and
   an empty list are recorded apart (`mdvs:nullField`, `mdvs:emptyField`), and a
   rule that counts values sees both as missing. Where `mdvs.toml` declares a
   Float, a whole number is a double too.
5. **One kind per field.** If one note writes `[[…]]` in a field, or the caller
   lists it, every value of that field is a link, in every note. OWL DL needs
   this: a property holds nodes or literals, not both. It also means that one
   stray `[[…]]` changes the field for the whole vault, which a declaration in
   `mdvs.toml` would avoid. The `is_reference` attribute in issue 89 does not
   exist in mdvs: it was only planned.
6. **Links** resolve by path or by name, ignoring case. One that leads to no
   note, or to several, points to a node that says so and keeps the text. The
   `#heading` of a link is dropped. An embed (`![[…]]`) is not a link, and
   unquoted `[[…]]` in YAML is a nested list, so it is not one either.
7. **Body.** Sections nest by heading level and hold typed blocks. Sections and
   blocks share one numbering under each parent, so "starts with an H1" can be
   checked. A note with unreadable frontmatter has no body in the graph: the
   scan returns the whole file as its body.
8. **Lines** are kept beside the graph, not in it. The line of a field is found
   by searching the frontmatter text, because the scan does not keep it; a
   nested field gets the line of its outermost key.

The emitter also returns, apart from the data, the OWL declarations of every
class and property: `horned-owl`, the parser under rustdl, skips the triples of
a property it cannot classify (read in its source, not run).

**Values stay literals.** `generi: [noir]` is a string, not a node. An OWL class
such as "films with the genre noir", in the rustdl spike, needs either a literal
in its definition or a list of fields whose values become nodes.

**Validate before reasoning.** If OWL derives that whatever a `director` link
points to is a person, a missing note becomes a person too, and a SHACL rule
that wanted one passes. This follows from the rules of the two languages; the
spikes on them should confirm it.

## Decision

Pending: the go / no-go is the maintainer's.

The proposal is **go** for Oxigraph 0.5 in memory, without RocksDB. It finds
what it should, costs about 3 MB and about a second and a half on 10,000 notes,
scan included, and shares its triple type with rudof and `reasonable`. It does
not depend on the conflict between rudof and `reasonable`, which the spikes on
those two have to settle first.

## Carried into

Nothing yet: no living page changes before the decision.

## How to run it

The first build compiles LanceDB. From the repository root:

```bash
spike="--release --manifest-path examples/rdf_spike/Cargo.toml"
guard=.claude/hooks/memguard.sh
$guard cargo test $spike
$guard cargo run $spike -- examples/rdf_spike/vault examples/rdf_spike/queries
python3 examples/rdf_spike/make_vault.py examples/rdf_spike/vault /tmp/large 420
$guard cargo run $spike -- /tmp/large examples/rdf_spike/queries
```

A third argument writes the graph as Turtle.

## Related documents

- [Architecture](../spec/architecture.md)
- [Inference](../spec/components/inference.md)
