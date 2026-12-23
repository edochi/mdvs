#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["pyyaml>=6.0.2,<7"]
# ///
"""Checks and reports on the project wiki that mdvs cannot express.

mdvs validates types, enum values, patterns and which fields are allowed or
required under each path. It has no conditional rules and does not read git.
This script covers the rest:

  stamp       (pre-commit)  set `updated` to today, and `created` if missing, on
                            every changed wiki page among the given files
  check       (gate, CI)    superseded_by, verified_at and readiness rules, log
                            file names, dates against git, wikilinks
  stale       (wiki-audit)  the pages and chapters to audit: covered code (or
                            sources) changed since verified_at; never-audited
                            pages; with --since, changed files no page covers
  log-needed  (hooks)       wiki pages changed without a log entry for today;
                            logs of earlier days edited
  readiness   (report)      the readiness table, as text or Markdown

The living-page scope is read from wiki/mdvs.toml: it is the `allowed` globs of
the `status` field. There is no second list here to keep in step.

Run from the repository root: `uv run --script scripts/docs-meta.py check`.
CI needs the full history (`fetch-depth: 0`); a shallow clone is an error,
because every date check would compare against a truncated log.
"""

import argparse
import datetime as dt
import os
import re
import subprocess
import sys
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

import yaml

GIT_TIMEOUT_S = 30
SHA_RE = re.compile(r"^[0-9a-f]{7,40}$")
FENCE_RE = re.compile(r"^\s*(```|~~~)")
INLINE_CODE_RE = re.compile(r"`[^`]*`")
LOG_NAME_RE = re.compile(r"^log/(\d{4}-\d{2}-\d{2})(-[A-Za-z0-9_.-]+)?\.md$")
H1_RE = re.compile(r"^#\s+(.+?)\s*$")
H2_RE = re.compile(r"^##\s+(.+?)\s*$")

# Changes to these wiki folders are decisions, and want a log entry the same day.
DECISION_PREFIXES = ("spec/", "readiness/")
# Files that never need a covering page (tooling, the wiki and book themselves).
# How many file names a one-line summary shows before "and N more".
SUMMARY_LIMIT = 3
DEFAULT_UNCOVERED_IGNORE = ("wiki/**", "docs/**", "book/**", ".*", ".*/**")

LEVELS = (
    "unexamined",
    "not-applicable",
    "decided",
    "implemented",
    "verified",
    "operable",
)


# --- git -------------------------------------------------------------------------


def git(*args: str) -> subprocess.CompletedProcess[str]:
    """Run git with the given arguments; never raises on a non-zero exit."""
    return subprocess.run(
        ["git", *args],
        capture_output=True,
        text=True,
        timeout=GIT_TIMEOUT_S,
        check=False,
    )


def git_out(*args: str) -> str:
    """Run git and return its standard output; raise when it fails."""
    proc = git(*args)
    if proc.returncode != 0:
        msg = f"git {' '.join(args)} failed: {proc.stderr.strip()}"
        raise RuntimeError(msg)
    return proc.stdout


def has_head() -> bool:
    """True when the repository has at least one commit."""
    return git("rev-parse", "--verify", "-q", "HEAD").returncode == 0


def in_head(path: str) -> bool:
    """True when `path` exists in the last commit."""
    return has_head() and git("cat-file", "-e", f"HEAD:{path}").returncode == 0


def changed_since_head(path: str) -> bool:
    """True when the working copy differs from HEAD (or the file is not in HEAD)."""
    if not in_head(path):
        return True
    return git("diff", "--quiet", "HEAD", "--", path).returncode != 0


def last_author_date(path: str) -> str | None:
    """The author date (YYYY-MM-DD) of the last commit that touched `path`."""
    out = git_out("log", "-1", "--format=%as", "--", path).strip()
    return out or None


def first_author_date(path: str) -> str | None:
    """The author date (YYYY-MM-DD) of the commit that added `path`, following renames."""
    lines = git_out("log", "--diff-filter=A", "--follow", "--format=%as", "--", path).split()
    return lines[-1] if lines else None


def local_today() -> str:
    """Today's date in the local time zone, as YYYY-MM-DD."""
    # The local date on purpose: it is what git records as the author date's
    # day, which is what the date checks compare against.
    return dt.datetime.now().astimezone().date().isoformat()


def commit_exists(sha: str) -> bool:
    """True when `sha` names a commit in this repository."""
    return git("cat-file", "-e", f"{sha}^{{commit}}").returncode == 0


def untracked_files() -> list[str]:
    """Files git does not track and does not ignore."""
    return git_out("ls-files", "-o", "--exclude-standard").splitlines()


def changed_files(*, staged: bool) -> list[str]:
    """Files changed against HEAD: the index only, or the working tree."""
    if staged:
        args = ["diff", "--cached", "--name-only"]
        if not has_head():
            return git_out("ls-files", "--cached").splitlines()
        return git_out(*args).splitlines()
    if not has_head():
        return git_out("ls-files", "-co", "--exclude-standard").splitlines()
    return git_out("diff", "--name-only", "HEAD").splitlines() + untracked_files()


def added_files(*, staged: bool) -> set[str]:
    """Files added since the last commit: staged ones, or the whole working tree."""
    if not has_head():
        return set(changed_files(staged=staged))
    if staged:
        return set(git_out("diff", "--cached", "--name-only", "--diff-filter=A").splitlines())
    added = git_out("diff", "--name-only", "--diff-filter=A", "HEAD").splitlines()
    return set(added) | set(untracked_files())


# --- frontmatter -----------------------------------------------------------------


@dataclass
class Page:
    """One wiki page: its paths, text, frontmatter and body."""

    path: Path  # relative to the repository root
    rel: str  # relative to the wiki directory, with forward slashes
    text: str
    meta: dict[str, object] | None
    fm_end: int  # line index of the closing '---', or -1
    body_lines: list[str] = field(default_factory=list)


def read_page(path: Path, root: Path) -> Page:
    """Read a page and split it into frontmatter and body."""
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines()
    rel = path.relative_to(root).as_posix()
    if not lines or lines[0].strip() != "---":
        return Page(path, rel, text, None, -1, lines)
    for i in range(1, len(lines)):
        if lines[i].strip() == "---":
            loaded = yaml.safe_load("\n".join(lines[1:i])) or {}
            meta = loaded if isinstance(loaded, dict) else None
            return Page(path, rel, text, meta, i, lines[i + 1 :])
    return Page(path, rel, text, None, -1, lines)


def body_of(text: str) -> str:
    """The page without its frontmatter."""
    lines = text.splitlines()
    if lines and lines[0].strip() == "---":
        for i in range(1, len(lines)):
            if lines[i].strip() == "---":
                return "\n".join(lines[i + 1 :])
    return text


def body_changed(path: str, sha: str) -> bool:
    """True when a wiki page's body differs between `sha` and the working tree.

    A source page whose frontmatter alone changed (its own verified_at,
    updated or status) has not changed what a chapter built from it says.
    A page missing on either side counts as changed.
    """
    old = git("show", f"{sha}:{path}")
    if old.returncode != 0 or not Path(path).exists():
        return True
    return body_of(old.stdout) != body_of(Path(path).read_text(encoding="utf-8"))


def as_date_str(value: object) -> str | None:
    """A frontmatter date as YYYY-MM-DD, whether YAML parsed it as a date or a string."""
    if isinstance(value, dt.date):
        return value.isoformat()
    if isinstance(value, str):
        return value
    return None


def h1_of(page: Page) -> str:
    """The text of the page's first H1 heading, or an empty string."""
    for line in page.body_lines:
        m = H1_RE.match(line)
        if m:
            return m.group(1)
    return page.path.stem


def section(page: Page, heading: str) -> list[str]:
    """The non-blank lines under `## <heading>`, up to the next H2."""
    out: list[str] = []
    inside = False
    for line in page.body_lines:
        m = H2_RE.match(line)
        if m:
            inside = m.group(1).strip().lower() == heading.lower()
            continue
        if inside and line.strip():
            out.append(line.strip())
    return out


def has_section(page: Page, heading: str) -> bool:
    """True when the page has an H2 heading with this text (case ignored)."""
    return any(
        (m := H2_RE.match(line)) and m.group(1).strip().lower() == heading.lower()
        for line in page.body_lines
    )


# --- scope -----------------------------------------------------------------------


def glob_to_re(pattern: str) -> re.Pattern[str]:
    """Gitignore-style globs: `*` stays inside one path segment, `**` crosses them.

    mdvs itself matches with globset's defaults, where a lone `*` also crosses
    `/`; wiki/mdvs.toml uses only `dir/**` patterns, on which both agree.
    """
    out = []
    i = 0
    while i < len(pattern):
        if pattern.startswith("**", i):
            out.append(".*")
            i += 2
        elif pattern[i] == "*":
            out.append("[^/]*")
            i += 1
        elif pattern[i] == "?":
            out.append("[^/]")
            i += 1
        else:
            out.append(re.escape(pattern[i]))
            i += 1
    return re.compile("^" + "".join(out) + "$")


def matches_any(rel: str, patterns: list[re.Pattern[str]]) -> bool:
    """True when the wiki-relative path matches one of the patterns."""
    return any(p.match(rel) for p in patterns)


def living_scope(wiki: Path) -> list[re.Pattern[str]]:
    """The living-page globs: the `allowed` globs of the `status` field in mdvs.toml."""
    config = tomllib.loads((wiki / "mdvs.toml").read_text(encoding="utf-8"))
    for f in config.get("fields", {}).get("field", []):
        if f.get("name") == "status":
            return [glob_to_re(g) for g in f.get("allowed", [])]
    msg = f"{wiki}/mdvs.toml has no `status` field; it defines the living-page scope"
    raise RuntimeError(msg)


def md_files(root: Path) -> list[Path]:
    """The Markdown files under `root` that git tracks or would track."""
    if not root.is_dir():
        return []
    out = git_out("ls-files", "-co", "--exclude-standard", "--", str(root))
    return sorted(Path(p) for p in out.splitlines() if p.endswith(".md") and Path(p).exists())


def under(path: str, root: Path) -> str | None:
    """`path` relative to `root`, or None when it is not inside it."""
    prefix = root.as_posix().rstrip("/") + "/"
    return path[len(prefix) :] if path.startswith(prefix) else None


# --- stamp -----------------------------------------------------------------------


def set_field(
    lines: list[str], fm_end: int, key: str, value: str, *, only_if_missing: bool
) -> bool:
    """Set a frontmatter field in place; return True when the lines changed."""
    key_re = re.compile(rf"^{re.escape(key)}:")
    for i in range(1, fm_end):
        if key_re.match(lines[i]):
            if only_if_missing:
                return False
            new = f"{key}: {value}"
            if lines[i] == new:
                return False
            lines[i] = new
            return True
    lines.insert(fm_end, f"{key}: {value}")
    return True


def cmd_stamp(wiki: Path, files: list[str]) -> int:
    """The `stamp` command: set `updated` (and a missing `created`) on changed wiki pages."""
    today = local_today()
    stamped = []
    for name in files:
        path = Path(name)
        if path.suffix != ".md" or not path.exists() or wiki not in path.parents:
            continue
        page = read_page(path, wiki)
        if page.meta is None:
            continue
        # Only pages that really changed: `pre-commit run --all-files` must not
        # restamp the whole wiki.
        if not changed_since_head(path.as_posix()):
            continue
        lines = page.text.splitlines()
        changed = set_field(lines, page.fm_end, "created", today, only_if_missing=True)
        fm_end = page.fm_end + (1 if changed else 0)
        changed |= set_field(lines, fm_end, "updated", today, only_if_missing=False)
        if changed:
            path.write_text("\n".join(lines) + "\n", encoding="utf-8")
            stamped.append(path.as_posix())
    for p in stamped:
        print(f"stamped: {p}")
    return 1 if stamped else 0


# --- check -----------------------------------------------------------------------


@dataclass
class Report:
    """The errors and warnings found by a check, printed at the end."""

    errors: list[str] = field(default_factory=list)
    warnings: list[str] = field(default_factory=list)


def wikilink_lines(page: Page) -> list[int]:
    """The line numbers of `[[wikilinks]]` in the page, outside code fences."""
    hits = []
    in_fence = False
    offset = page.fm_end + 2 if page.meta is not None else 1
    for n, line in enumerate(page.body_lines, start=offset):
        if FENCE_RE.match(line):
            in_fence = not in_fence
            continue
        if not in_fence and "[[" in INLINE_CODE_RE.sub("", line):
            hits.append(n)
    return hits


def days_between(a: str, b: str) -> int:
    """Days from date `b` to date `a` (both YYYY-MM-DD)."""
    return (dt.date.fromisoformat(a) - dt.date.fromisoformat(b)).days


def check_dates(
    page: Page,
    meta: dict[str, object],
    rep: Report,
    tolerance: int,
    *,
    living: bool,
) -> None:
    """`updated` equals git everywhere; `created` equals git on living pages.

    A record may describe an earlier day than the commit that added it (a
    decision written up afterwards, an imported post-mortem), so on records
    `created` only has to be no later than git's date.
    """
    posix = page.path.as_posix()
    changed = changed_since_head(posix)
    today = local_today()
    want_created = today if not in_head(posix) else first_author_date(posix)
    want_updated = today if changed else last_author_date(posix)
    created = as_date_str(meta.get("created"))
    updated = as_date_str(meta.get("updated"))
    if created and want_created:
        delta = days_between(created, want_created)
        if (living and abs(delta) > tolerance) or (not living and delta > tolerance):
            rule = "must be" if living else "must not be later than"
            rep.errors.append(
                f"{posix}: created is {created}; it {rule} the day git added the file ({want_created})"
            )
    if updated and want_updated and abs(days_between(updated, want_updated)) > tolerance:
        where = "today (file changed)" if changed else "git"
        rep.errors.append(f"{posix}: updated is {updated}, {where} says {want_updated}")


def check_sha(posix: str, key: str, sha: object, rep: Report) -> bool:
    """True when `sha` is absent or a quoted SHA of a real commit."""
    if sha is None:
        return True
    if not isinstance(sha, str):
        # YAML reads an all-digit SHA (5345077) as a number; quoted, it is a string.
        rep.errors.append(f'{posix}: {key} must be a quoted string ({key}: "{sha}")')
        return False
    if not (SHA_RE.match(sha) and commit_exists(sha)):
        rep.errors.append(f"{posix}: {key} {sha} is not a commit in this repository")
        return False
    return True


def check_page(page: Page, scope: list[re.Pattern[str]], rep: Report, tolerance: int) -> None:
    """Check one page (superseded_by, verified_at, readiness, log name, dates) into the report."""
    posix = page.path.as_posix()
    meta = page.meta
    if meta is None:
        return
    status = meta.get("status")
    target = meta.get("superseded_by")
    if status == "superseded" and not target:
        rep.errors.append(f"{posix}: status is superseded but superseded_by is missing")
    if isinstance(target, str) and target:
        resolved = (page.path.parent / target.split("#", 1)[0]).resolve()
        if not resolved.exists():
            rep.errors.append(f"{posix}: superseded_by points to {target}, which does not exist")
    sha = meta.get("verified_at")
    check_sha(posix, "verified_at", sha, rep)
    if status == "validated" and not sha:
        rep.errors.append(f"{posix}: status is validated but verified_at is missing")
    if page.rel.startswith("readiness/") and meta.get("level") == "not-applicable":
        if not has_section(page, "Why not applicable"):
            rep.errors.append(
                f'{posix}: level is not-applicable but there is no "## Why not applicable" section'
            )
        if not meta.get("owner"):
            rep.errors.append(f"{posix}: level is not-applicable but owner is missing")
    m = LOG_NAME_RE.match(page.rel)
    if page.rel.startswith("log/") and not m:
        rep.errors.append(
            f"{posix}: a log is named log/YYYY-MM-DD.md or log/YYYY-MM-DD-<handle>.md"
        )
    created = as_date_str(meta.get("created"))
    if m and created and created != m.group(1):
        rep.errors.append(f"{posix}: created is {created}, but the file name says {m.group(1)}")
    check_dates(page, meta, rep, tolerance, living=matches_any(page.rel, scope))


def check_sources_toml(book: Path, rep: Report) -> None:
    """Check that every chapter and source in the book's sources.toml exists, and its SHAs."""
    path = book / "sources.toml"
    if not path.exists():
        return
    chapters = tomllib.loads(path.read_text(encoding="utf-8")).get("chapter", {})
    for chapter, entry in chapters.items():
        where = f"{path.as_posix()} [{chapter}]"
        if not (book / chapter).exists():
            rep.errors.append(f"{where}: the chapter does not exist")
        for src in entry.get("sources", []):
            if not (book / src).exists():
                rep.errors.append(f"{where}: source {src} does not exist")
        check_sha(where, "verified_at", entry.get("verified_at"), rep)


def cmd_check(wiki: Path, book: Path, tolerance: int) -> int:
    """The `check` command: every wiki page, the log names and the book's sources."""
    if git_out("rev-parse", "--is-shallow-repository").strip() == "true":
        print("docs-meta: shallow clone; the date checks need full history (fetch-depth: 0)")
        return 1
    scope = living_scope(wiki)
    rep = Report()
    for path in md_files(wiki):
        page = read_page(path, wiki)
        for n in wikilink_lines(page):
            rep.errors.append(f"{path.as_posix()}:{n}: wikilink; use a relative Markdown link")
        check_page(page, scope, rep, tolerance)
    for path in md_files(book / "src"):
        page = read_page(path, book)
        for n in wikilink_lines(page):
            rep.errors.append(f"{path.as_posix()}:{n}: wikilink; use a relative Markdown link")
    check_sources_toml(book, rep)
    for w in rep.warnings:
        print(f"warning: {w}")
    for e in rep.errors:
        print(f"error: {e}")
    print(f"docs-meta: {len(rep.errors)} error(s), {len(rep.warnings)} warning(s)")
    return 1 if rep.errors else 0


# --- stale -----------------------------------------------------------------------


def diff_names(sha: str, cache: dict[str, list[str]]) -> list[str]:
    """Files that differ between `sha` and the working tree, untracked included."""
    if sha not in cache:
        cache[sha] = git_out("diff", "--name-only", sha).splitlines() + untracked_files()
    return cache[sha]


def summarise(files: list[str]) -> str:
    """A short list of file names for a message, with a count of the rest."""
    more = f" and {len(files) - SUMMARY_LIMIT} more" if len(files) > SUMMARY_LIMIT else ""
    return ", ".join(files[:SUMMARY_LIMIT]) + more


def cmd_stale(wiki: Path, book: Path, since: str | None, ignore: list[str]) -> int:
    """The work list of the wiki-audit skill. A report: always exits 0."""
    scope = living_scope(wiki)
    cache: dict[str, list[str]] = {}
    since_files = diff_names(since, cache) if since else []
    all_covers: list[re.Pattern[str]] = []
    lines: list[str] = []
    for path in md_files(wiki):
        page = read_page(path, wiki)
        meta = page.meta
        if meta is None or not matches_any(page.rel, scope):
            continue
        covers = meta.get("covers")
        if not isinstance(covers, list) or not covers:
            continue
        patterns = [glob_to_re(str(c)) for c in covers]
        all_covers += patterns
        posix = path.as_posix()
        if since:
            hit = [f for f in since_files if matches_any(f, patterns)]
            if hit:
                lines.append(f"audit: {posix} (in this change: {summarise(hit)})")
            continue
        sha = meta.get("verified_at")
        if not isinstance(sha, str) or not sha:
            lines.append(f"never-audited: {posix}")
            continue
        hit = [f for f in diff_names(sha, cache) if matches_any(f, patterns)]
        if hit:
            lines.append(f"audit: {posix} (changed since {sha}: {summarise(hit)})")
    sources = book / "sources.toml"
    if sources.exists():
        chapters = tomllib.loads(sources.read_text(encoding="utf-8")).get("chapter", {})
        for chapter, entry in chapters.items():
            posix = (book / chapter).as_posix()
            srcs = [os.path.normpath((book / s).as_posix()) for s in entry.get("sources", [])]
            if since:
                hit = [s for s in srcs if s in since_files]
                if hit:
                    lines.append(f"chapter: {posix} (in this change: {summarise(hit)})")
                continue
            sha = entry.get("verified_at")
            if not isinstance(sha, str) or not sha:
                lines.append(f"never-audited: {posix}")
                continue
            hit = [s for s in srcs if body_changed(s, sha)]
            if hit:
                lines.append(f"chapter: {posix} (sources changed since {sha}: {summarise(hit)})")
    if since:
        skip = [glob_to_re(g) for g in (*DEFAULT_UNCOVERED_IGNORE, *ignore)]
        for f in since_files:
            if not matches_any(f, skip) and not matches_any(f, all_covers):
                lines.append(f"uncovered: {f}")
    for line in lines:
        print(line)
    if not lines:
        print("docs-meta stale: nothing to audit")
    return 0


# --- log-needed ------------------------------------------------------------------


def cmd_log_needed(wiki: Path, *, staged: bool, warn_only: bool) -> int:
    """Exit 1 when wiki decisions changed without a log entry for today.

    Decisions: a changed `spec/` or `readiness/` page, or a new assessment.
    Today's log is any log/<today>.md or log/<today>-<handle>.md that changed.
    Also warns about logs of earlier days that were already committed and are
    now edited (allowed, but it should be a choice).
    """
    today = local_today()
    changed = changed_files(staged=staged)
    added = added_files(staged=staged)
    decisions: list[str] = []
    logged = False
    for f in changed:
        rel = under(f, wiki)
        if rel is None or not rel.endswith(".md"):
            continue
        m = LOG_NAME_RE.match(rel)
        if m:
            if m.group(1) == today:
                logged = True
            elif in_head(f):
                print(
                    f"warning: {f} is the log of {m.group(1)}; edit an earlier day only on purpose (a changed decision is a new entry today)"
                )
            continue
        if rel.startswith(DECISION_PREFIXES) or (rel.startswith("assessments/") and f in added):
            decisions.append(f)
    if not decisions or logged:
        return 0
    print(
        f"No log entry for {today}, but these wiki pages changed: {summarise(decisions)}. "
        f"Write the decisions behind them to {wiki.as_posix()}/log/{today}.md "
        "(the `log` skill), or say why there is none."
    )
    return 0 if warn_only else 1


# --- readiness -------------------------------------------------------------------


@dataclass
class Aspect:
    """One readiness aspect, as read from its page in wiki/readiness/."""

    path: str
    title: str
    level: str
    critical: bool
    owner: str
    accepted: list[str]


def read_aspects(wiki: Path) -> list[Aspect]:
    """Every readiness aspect, read from wiki/readiness/."""
    out = []
    for path in md_files(wiki / "readiness"):
        page = read_page(path, wiki)
        meta = page.meta or {}
        out.append(
            Aspect(
                path=path.as_posix(),
                title=h1_of(page),
                level=str(meta.get("level", "unexamined")),
                critical=meta.get("critical") is True,
                owner=str(meta.get("owner") or ""),
                accepted=section(page, "Accepted risks"),
            )
        )
    return out


def cmd_readiness(wiki: Path, *, markdown: bool) -> int:
    """The readiness table. A report for the agent's verdict: always exits 0."""
    aspects = read_aspects(wiki)
    counts = {lvl: sum(a.level == lvl for a in aspects) for lvl in LEVELS}
    unexamined = [a for a in aspects if a.level == "unexamined"]
    weak_critical = [
        a for a in aspects if a.critical and a.level not in ("operable", "not-applicable")
    ]
    accepted = [a for a in aspects if a.accepted]
    if markdown:
        print("# Production readiness\n")
        print(f"Generated from `{wiki.as_posix()}/readiness/` on {local_today()}.\n")
        print("| Aspect | Level | Critical | Owner |")
        print("| --- | --- | --- | --- |")
        for a in aspects:
            print(f"| {a.title} | {a.level} | {'yes' if a.critical else ''} | {a.owner} |")
        print("\n## Summary\n")
        print(", ".join(f"{lvl}: {n}" for lvl, n in counts.items()) + "\n")
        if unexamined:
            print("Not yet examined: " + ", ".join(a.title for a in unexamined) + "\n")
        if weak_critical:
            print(
                "Critical, below operable: "
                + ", ".join(f"{a.title} ({a.level})" for a in weak_critical)
                + "\n"
            )
        for a in accepted:
            print(f"Accepted risks, {a.title}:\n")
            for line in a.accepted:
                print(line if line.startswith("-") else f"- {line}")
            print()
        return 0
    width = max((len(a.title) for a in aspects), default=6)
    for a in aspects:
        flag = " critical" if a.critical else ""
        print(f"{a.title:<{width}}  {a.level:<14}{flag}")
    print()
    print(" ".join(f"{lvl}={n}" for lvl, n in counts.items()))
    if unexamined:
        print(f"not yet examined: {len(unexamined)}")
    for a in weak_critical:
        print(f"critical below operable: {a.title} ({a.level})")
    for a in accepted:
        print(f"accepted risks: {a.title} ({len(a.accepted)})")
    return 0


# --- main ------------------------------------------------------------------------


def main() -> int:
    """Parse the command line and run the chosen command; return the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--wiki", default="wiki", help="the wiki directory (default: wiki)")
    parser.add_argument("--book", default="book", help="the documentation book (default: book)")
    sub = parser.add_subparsers(dest="cmd", required=True)
    p_stamp = sub.add_parser("stamp", help="set created/updated on changed wiki pages")
    p_stamp.add_argument("files", nargs="*")
    p_check = sub.add_parser("check", help="run every check")
    # Squash merges give the merged commit a later author date than the
    # branch's commits; allow that many days of difference if the project
    # squashes. Exact by default.
    p_check.add_argument("--tolerance-days", type=int, default=0)
    p_stale = sub.add_parser("stale", help="list the pages and chapters to audit")
    p_stale.add_argument(
        "--since", help="only what changed since this revision, plus uncovered files"
    )
    p_stale.add_argument(
        "--ignore",
        action="append",
        default=[],
        help="a glob of files that need no covering page (repeatable)",
    )
    p_log = sub.add_parser("log-needed", help="wiki decisions changed without today's log")
    p_log.add_argument(
        "--staged", action="store_true", help="look at the index, not the working tree"
    )
    p_log.add_argument("--warn", action="store_true", help="print, but always exit 0")
    p_ready = sub.add_parser("readiness", help="print the readiness table")
    p_ready.add_argument("--markdown", action="store_true")
    args = parser.parse_args()
    wiki, book = Path(args.wiki), Path(args.book)
    if args.cmd == "stamp":
        return cmd_stamp(wiki, args.files)
    if args.cmd == "check":
        return cmd_check(wiki, book, args.tolerance_days)
    if args.cmd == "stale":
        return cmd_stale(wiki, book, args.since, args.ignore)
    if args.cmd == "log-needed":
        return cmd_log_needed(wiki, staged=args.staged, warn_only=args.warn)
    return cmd_readiness(wiki, markdown=args.markdown)


if __name__ == "__main__":
    sys.exit(main())
