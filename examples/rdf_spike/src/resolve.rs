//! From the text of a link to the file it names.

use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

use ignore::WalkBuilder;
use mdvs::discover::scan::ScannedFiles;
use unicode_normalization::UnicodeNormalization;

use crate::iri::path_segments;

/// What a link points to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Target<'a> {
    /// One note, by its path relative to the vault.
    Note(&'a Path),
    /// A file of the vault that is not a note, by the names along its path.
    Attachment(Vec<String>),
    /// A name that several files have.
    Ambiguous(String),
    /// A name that no file has.
    MissingName(String),
    /// A path that leads to no file, by the names along it.
    MissingPath(Vec<String>),
}

/// The files of a vault, found by name. Letter case is ignored, as in Obsidian,
/// unless it is what tells two files apart.
pub(crate) struct FileIndex<'a> {
    /// Last segment of [`IndexedFile::folded`], to the files that have it.
    by_name: HashMap<String, Vec<IndexedFile<'a>>>,
}

/// Whether a file matches a link, given its names as written and in lower case.
type Reading = fn(&IndexedFile<'_>, &[String], &[String]) -> bool;

struct IndexedFile<'a> {
    /// The names along the path, as they are.
    segments: Vec<String>,
    /// The path as a link may write it.
    exact: Vec<String>,
    /// `exact` in lower case.
    folded: Vec<String>,
    /// The note, or `None` for an attachment.
    note: Option<&'a Path>,
}

impl<'a> IndexedFile<'a> {
    fn new(segments: Vec<String>, note: Option<&'a Path>) -> Self {
        let exact = without_extension(&segments);
        let folded = fold(&exact);
        Self {
            segments,
            exact,
            folded,
            note,
        }
    }

    fn target(&self) -> Target<'a> {
        self.note
            .map_or_else(|| Target::Attachment(self.segments.clone()), Target::Note)
    }
}

impl<'a> FileIndex<'a> {
    /// Index the scanned notes and every other file under `root` that is
    /// neither hidden nor ignored by git.
    pub(crate) fn new(root: &Path, scanned: &'a ScannedFiles) -> Self {
        let mut index = Self {
            by_name: HashMap::new(),
        };
        let notes: HashSet<&Path> = scanned
            .files
            .iter()
            .map(|file| file.path.as_path())
            .collect();
        for file in &scanned.files {
            index.add(IndexedFile::new(
                path_segments(&file.path),
                Some(&file.path),
            ));
        }
        let files = WalkBuilder::new(root)
            .build()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_some_and(|kind| kind.is_file()));
        for entry in files {
            let Ok(path) = entry.path().strip_prefix(root) else {
                continue;
            };
            let segments = path_segments(path);
            // A markdown file the scan left out counts as an attachment too.
            if !notes.contains(path) {
                index.add(IndexedFile::new(segments, None));
            }
        }
        index
    }

    fn add(&mut self, file: IndexedFile<'a>) {
        if let Some(name) = file.folded.last().cloned() {
            self.by_name.entry(name).or_default().push(file);
        }
    }

    /// Resolve the inside of a `[[wikilink]]`, or a plain note name, written in
    /// `source`. The path may be partial: `noir/Laura` matches any note ending
    /// that way, and one that matches from the root of the vault wins.
    pub(crate) fn wikilink(&self, source: &Path, text: &str) -> Target<'a> {
        let name = wikilink_name(text);
        if name.starts_with("./") || name.starts_with("../") {
            return self.path(source, name);
        }
        let exact = without_extension(&split(name));
        let folded = fold(&exact);
        let files = self.same_name(&folded);
        // From the strictest reading to the loosest: the first that matches
        // anything decides.
        let readings: [Reading; 4] = [
            |file, exact, _| file.exact == exact,
            |file, _, folded| file.folded == folded,
            |file, exact, _| file.exact.ends_with(exact),
            |file, _, folded| file.folded.ends_with(folded),
        ];
        for matches in readings {
            let mut found = files.iter().filter(|file| matches(file, &exact, &folded));
            match (found.next(), found.next()) {
                (Some(file), None) => return file.target(),
                (Some(_), Some(_)) => return Target::Ambiguous(name.to_string()),
                (None, _) => {}
            }
        }
        Target::MissingName(name.to_string())
    }

    /// Resolve the destination of a `[text](destination)` link written in
    /// `source`. `None` when it is not a path: a URL, or an anchor in the same
    /// note.
    pub(crate) fn markdown_link(&self, source: &Path, destination: &str) -> Option<Target<'a>> {
        let path = destination.split(['#', '?']).next().unwrap_or_default();
        if path.is_empty() || has_scheme(path) {
            return None;
        }
        let path = percent_encoding::percent_decode_str(path).decode_utf8_lossy();
        Some(self.path(source, &path))
    }

    /// The file at a path relative to the folder of `source`.
    fn path(&self, source: &Path, path: &str) -> Target<'a> {
        let folder = source.parent().unwrap_or(Path::new(""));
        let Some(segments) = join(folder, path) else {
            return Target::MissingName(path.to_string());
        };
        let folded = fold(&without_extension(&segments));
        let files = self.same_name(&folded);
        files
            .iter()
            .find(|file| file.segments == segments)
            .or_else(|| files.iter().find(|file| file.folded == folded))
            .map_or(Target::MissingPath(segments), IndexedFile::target)
    }

    fn same_name(&self, folded: &[String]) -> &[IndexedFile<'a>] {
        folded
            .last()
            .and_then(|name| self.by_name.get(name))
            .map_or(&[], Vec::as_slice)
    }
}

/// The value is one `[[wikilink]]` and nothing else: returns its inside.
pub(crate) fn as_wikilink(value: &str) -> Option<&str> {
    let inside = value.trim().strip_prefix("[[")?.strip_suffix("]]")?;
    (!inside.contains("[[") && !inside.contains("]]")).then_some(inside)
}

/// The note name in the inside of a wikilink, without `#heading` or `|alias`.
/// Empty when the link points into its own note. In a table the `|` is escaped,
/// and the backslash is not part of the name.
pub(crate) fn wikilink_name(text: &str) -> &str {
    text.split(['|', '#'])
        .next()
        .unwrap_or_default()
        .trim_end_matches('\\')
        .trim()
}

/// The names along a path written in a link.
fn split(path: &str) -> Vec<String> {
    path.split('/')
        .filter(|segment| !segment.is_empty())
        .map(str::to_string)
        .collect()
}

/// A path as links write it: no markdown extension, and accents composed, since
/// macOS file names may have them decomposed.
fn without_extension(segments: &[String]) -> Vec<String> {
    let mut names: Vec<String> = segments.iter().map(|name| name.nfc().collect()).collect();
    if let Some(name) = names.last_mut()
        && let Some(stem) = name
            .strip_suffix(".md")
            .or_else(|| name.strip_suffix(".markdown"))
    {
        *name = stem.to_string();
    }
    names
}

fn fold(segments: &[String]) -> Vec<String> {
    segments.iter().map(|name| name.to_lowercase()).collect()
}

/// Whether a link destination starts with a URL scheme, such as `https:`.
fn has_scheme(destination: &str) -> bool {
    destination.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    })
}

/// Join a relative path to a folder and resolve `.` and `..`. A leading `/`
/// means the root of the vault. `None` when the path leaves the vault.
fn join(folder: &Path, path: &str) -> Option<Vec<String>> {
    let mut segments = if path.starts_with('/') {
        Vec::new()
    } else {
        path_segments(folder)
    };
    for name in split(path) {
        match name.as_str() {
            "." => {}
            ".." => {
                segments.pop()?;
            }
            _ => segments.push(name),
        }
    }
    Some(segments)
}
