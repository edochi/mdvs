//! Loads a vault into Oxigraph, runs the queries of a folder and prints what
//! each step took.
//!
//! `rdf_spike <vault> <queries> [dump.ttl]`

use std::{
    env, fs,
    fs::File,
    hint::black_box,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use anyhow::Context;
use mdvs::{discover::scan::ScannedFiles, schema::config::MdvsToml};
use oxigraph::{
    io::{RdfFormat, RdfSerializer},
    model::{GraphName, Term, Triple},
    sparql::{QueryResults, SparqlEvaluator},
    store::Store,
};
use rdf_spike::{EmitOptions, SourceMap, VaultGraph};

/// Each step is timed this many times and the median is printed.
const RUNS: usize = 5;

/// Rows printed for one query; the rest is only counted.
const ROWS_SHOWN: usize = 20;

fn main() -> anyhow::Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let (root, queries, dump) = match args.as_slice() {
        [root, queries] => (root, queries, None),
        [root, queries, dump] => (root, queries, Some(dump)),
        _ => anyhow::bail!("usage: rdf_spike <vault> <queries> [dump.ttl]"),
    };

    let options = EmitOptions::new()?;
    let config = MdvsToml::read(&root.join("mdvs.toml"))?;
    let (scanned, scan) = median(|| ScannedFiles::scan(root, &config.scan))?;
    let (graph, emit) = median(|| VaultGraph::from_scan(root, &scanned, &config, &options))?;
    let (store, load) = median(|| load(&graph.data))?;
    println!("notes    {:>9}", scanned.files.len());
    println!(
        "triples  {:>9}  distinct, of {} emitted",
        store.len()?,
        graph.data.len()
    );
    println!("scan     {scan:>9.1?}");
    println!("emit     {emit:>9.1?}");
    println!("load     {load:>9.1?}");
    if let Some(dump) = dump {
        write_turtle(&graph, &options, dump)?;
    }

    for file in query_files(queries)? {
        let query = fs::read_to_string(&file)?;
        let (rows, took) = median(|| select(&store, &query, &options))
            .with_context(|| format!("query {}", file.display()))?;
        println!("\n{} -> {} rows in {took:.1?}", file.display(), rows.len());
        for row in rows.iter().take(ROWS_SHOWN) {
            println!("  {}", render(row, &graph.sources));
        }
    }
    Ok(())
}

/// The files of a folder, by name.
fn query_files(folder: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = fs::read_dir(folder)?
        .map(|entry| Ok(entry?.path()))
        .collect::<anyhow::Result<_>>()?;
    files.sort();
    Ok(files)
}

/// Run a step [`RUNS`] times: its last result and its median duration.
fn median<T>(mut step: impl FnMut() -> anyhow::Result<T>) -> anyhow::Result<(T, Duration)> {
    let mut times = Vec::with_capacity(RUNS);
    let mut last = None;
    for _ in 0..RUNS {
        let start = Instant::now();
        let result = black_box(step()?);
        times.push(start.elapsed());
        last = Some(result);
    }
    times.sort();
    Ok((last.context("no run")?, times[RUNS / 2]))
}

fn load(triples: &[Triple]) -> anyhow::Result<Store> {
    let store = Store::new()?;
    let quads = triples
        .iter()
        .map(|triple| triple.clone().in_graph(GraphName::DefaultGraph));
    let mut loader = store.bulk_loader();
    loader.load_quads(quads)?;
    loader.commit()?;
    Ok(store)
}

type Row = Vec<Term>;

fn select(store: &Store, query: &str, options: &EmitOptions) -> anyhow::Result<Vec<Row>> {
    let mut evaluator = SparqlEvaluator::new()
        .with_base_iri(options.iris.base())?
        .with_prefix("rdfs", "http://www.w3.org/2000/01/rdf-schema#")?;
    for (prefix, iri) in options.iris.prefixes() {
        evaluator = evaluator.with_prefix(prefix, iri)?;
    }
    let results = evaluator.parse_query(query)?.on_store(store).execute()?;
    let QueryResults::Solutions(solutions) = results else {
        anyhow::bail!("only SELECT queries are supported");
    };
    solutions
        .map(|solution| Ok(solution?.iter().map(|(_, term)| term.clone()).collect()))
        .collect()
}

/// A node is shown as `file:line` when it comes from a file. The next column
/// may name the field the row is about, which moves the line to that field.
#[expect(
    clippy::match_wildcard_for_single_variants,
    reason = "`oxrdf` has one more kind of term when its `rdf-12` feature is on"
)]
fn render(row: &Row, sources: &SourceMap) -> String {
    let cells: Vec<String> = row
        .iter()
        .enumerate()
        .map(|(index, term)| match term {
            Term::NamedNode(node) => {
                let field = row.get(index + 1).and_then(|next| match next {
                    Term::NamedNode(next) => Some(next),
                    _ => None,
                });
                sources.locate(node, field).map_or_else(
                    || node.as_str().to_string(),
                    |spot| format!("{}:{}", spot.path.display(), spot.line),
                )
            }
            Term::Literal(literal) => literal.value().to_string(),
            other => other.to_string(),
        })
        .collect();
    cells.join(" | ")
}

fn write_turtle(graph: &VaultGraph, options: &EmitOptions, path: &Path) -> anyhow::Result<()> {
    let mut serializer = RdfSerializer::from_format(RdfFormat::Turtle)
        .with_prefix("owl", "http://www.w3.org/2002/07/owl#")?;
    for (prefix, iri) in options.iris.prefixes() {
        serializer = serializer.with_prefix(prefix, iri)?;
    }
    let mut serializer = serializer.for_writer(File::create(path)?);
    for triple in graph.declarations.iter().chain(&graph.data) {
        serializer.serialize_triple(triple)?;
    }
    serializer.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// First column of the rows each query finds in the fixture vault.
    #[test]
    fn every_query_finds_the_planted_defects_and_nothing_else() {
        let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let options = EmitOptions::new().unwrap();
        let graph = VaultGraph::from_vault(&crate_root.join("vault"), &options).unwrap();
        let store = load(&graph.data).unwrap();
        let found: Vec<Vec<String>> = query_files(&crate_root.join("queries"))
            .unwrap()
            .iter()
            .map(|file| {
                let query = fs::read_to_string(file).unwrap();
                let rows = select(&store, &query, &options).unwrap();
                rows.iter()
                    .map(|row| render(&row[..1].to_vec(), &graph.sources))
                    .collect()
            })
            .collect();
        let expected: [&[&str]; 8] = [
            &[
                "film/Regista ambiguo.md:1",
                "film/Regista inesistente.md:1",
                "film/Regista libro.md:1",
            ],
            &[
                "film/Frontmatter rotto.md:1",
                "film/Regista mancante.md:1",
                "film/Regista nullo.md:1",
            ],
            &["film/Ordine sbagliato.md:1"],
            &["film/Cast senza lista.md:14"],
            &["film/Senza titolo.md:1"],
            &[
                "film/Ciclo A.md:1",
                "film/Ciclo B.md:1",
                "film/Seguito di se stesso.md:1",
            ],
            &["film/Regista ambiguo.md:1", "film/Regista inesistente.md:1"],
            &["Christopher Nolan", "Denis Villeneuve", "Otto Preminger"],
        ];
        assert_eq!(found, expected);
    }
}
