//! The section tree of a note body.

use pulldown_cmark::{Event, LinkType, Options, Parser, Tag};

/// A link found in the body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BodyLink {
    /// The inside of a `[[wikilink]]`.
    Wiki(String),
    /// The destination of a `[text](destination)` link.
    Markdown(String),
}

/// The kinds of top-level block that are told apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BlockKind {
    Paragraph,
    List,
    Table,
    Code,
    Quote,
    Html,
    Rule,
    Footnote,
}

/// What a part of the body is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PartKind {
    /// A heading and what follows it, down to the next heading of the same or a
    /// higher level.
    Section { level: u8, heading: String },
    /// A block outside any other block.
    Block(BlockKind),
}

impl PartKind {
    /// The part a tag opens when it is outside any other block.
    fn from_tag(tag: &Tag<'_>) -> Option<Self> {
        let block = match tag {
            Tag::Heading { level, .. } => {
                return Some(Self::Section {
                    level: *level as u8,
                    heading: String::new(),
                });
            }
            Tag::Paragraph => BlockKind::Paragraph,
            Tag::List(_) => BlockKind::List,
            Tag::Table(_) => BlockKind::Table,
            Tag::CodeBlock(_) => BlockKind::Code,
            Tag::BlockQuote(_) => BlockKind::Quote,
            Tag::HtmlBlock => BlockKind::Html,
            Tag::FootnoteDefinition(_) => BlockKind::Footnote,
            // Inside another block, or only parsed with options left off.
            _ => return None,
        };
        Some(Self::Block(block))
    }
}

/// A section or a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Part {
    pub(crate) kind: PartKind,
    /// Index of the enclosing section in the list of parts; `None` at the top.
    pub(crate) parent: Option<usize>,
    /// 1-based place among the parts with the same parent.
    pub(crate) position: usize,
    /// 0-based line in the body.
    pub(crate) line: usize,
    /// Links written in the heading or in the block.
    pub(crate) links: Vec<BodyLink>,
}

/// The parts of a body, in document order.
#[derive(Debug, Default)]
pub(crate) struct Body {
    pub(crate) parts: Vec<Part>,
}

impl Body {
    pub(crate) fn parse(text: &str) -> Self {
        let options = Options::ENABLE_TABLES
            | Options::ENABLE_FOOTNOTES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_TASKLISTS
            | Options::ENABLE_WIKILINKS;
        let mut lines = LineCounter::new(text);
        let mut body = Self::default();
        // Indices of the sections still open, outermost first.
        let mut open: Vec<usize> = Vec::new();
        let mut depth = 0_usize;
        for (event, range) in Parser::new_ext(text, options).into_offset_iter() {
            match event {
                Event::Start(tag) => {
                    if depth == 0
                        && let Some(kind) = PartKind::from_tag(&tag)
                    {
                        body.push(kind, &mut open, lines.line_at(range.start));
                    }
                    if let (Some(link), Some(part)) = (body_link(&tag), body.parts.last_mut()) {
                        part.links.push(link);
                    }
                    depth += 1;
                }
                Event::End(_) => depth -= 1,
                Event::Rule if depth == 0 => {
                    let line = lines.line_at(range.start);
                    body.push(PartKind::Block(BlockKind::Rule), &mut open, line);
                }
                Event::Text(text) | Event::Code(text) => body.extend_heading(&text),
                Event::SoftBreak | Event::HardBreak => body.extend_heading(" "),
                Event::Rule
                | Event::Html(_)
                | Event::InlineHtml(_)
                | Event::InlineMath(_)
                | Event::DisplayMath(_)
                | Event::FootnoteReference(_)
                | Event::TaskListMarker(_) => {}
            }
        }
        body
    }

    fn push(&mut self, kind: PartKind, open: &mut Vec<usize>, line: usize) {
        if let PartKind::Section { level, .. } = kind {
            open.retain(|&index| match self.parts[index].kind {
                PartKind::Section { level: outer, .. } => outer < level,
                PartKind::Block(_) => false,
            });
        }
        let parent = open.last().copied();
        let position = 1 + self
            .parts
            .iter()
            .filter(|part| part.parent == parent)
            .count();
        if matches!(kind, PartKind::Section { .. }) {
            open.push(self.parts.len());
        }
        self.parts.push(Part {
            kind,
            parent,
            position,
            line,
            links: Vec::new(),
        });
    }

    /// Add to the heading being read. The last part is a section only until its
    /// first block starts, so the text of a block never reaches here as one.
    fn extend_heading(&mut self, text: &str) {
        if let Some(Part {
            kind: PartKind::Section { heading, .. },
            ..
        }) = self.parts.last_mut()
        {
            heading.push_str(text);
        }
    }
}

fn body_link(tag: &Tag<'_>) -> Option<BodyLink> {
    match tag {
        Tag::Link {
            link_type: LinkType::WikiLink { .. },
            dest_url,
            ..
        } => Some(BodyLink::Wiki(dest_url.to_string())),
        Tag::Link {
            link_type: LinkType::Email | LinkType::Autolink,
            ..
        } => None,
        Tag::Link { dest_url, .. } => Some(BodyLink::Markdown(dest_url.to_string())),
        _ => None,
    }
}

/// Turns increasing byte offsets into line numbers in one pass.
struct LineCounter<'a> {
    text: &'a str,
    offset: usize,
    line: usize,
}

impl<'a> LineCounter<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            offset: 0,
            line: 0,
        }
    }

    fn line_at(&mut self, offset: usize) -> usize {
        self.line += self.text[self.offset..offset].matches('\n').count();
        self.offset = offset;
        self.line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `(level or 0 for a block, parent, position, line)` of each part.
    fn shape(text: &str) -> Vec<(u8, Option<usize>, usize, usize)> {
        Body::parse(text)
            .parts
            .iter()
            .map(|part| {
                let level = match part.kind {
                    PartKind::Section { level, .. } => level,
                    PartKind::Block(_) => 0,
                };
                (level, part.parent, part.position, part.line)
            })
            .collect()
    }

    #[test]
    fn sections_nest_by_level_and_a_skipped_level_does_not_break_the_tree() {
        let text = "# A\n\ntesto\n\n### B\n\n- x\n\n## C\n\n# D";
        assert_eq!(
            shape(text),
            [
                (1, None, 1, 0),
                (0, Some(0), 1, 2),
                (3, Some(0), 2, 4),
                (0, Some(2), 1, 6),
                (2, Some(0), 3, 8),
                (1, None, 2, 10),
            ]
        );
    }

    #[test]
    fn a_block_before_the_first_heading_takes_the_first_position() {
        assert_eq!(shape("intro\n\n# A"), [(0, None, 1, 0), (1, None, 2, 2)]);
    }

    #[test]
    fn a_heading_keeps_its_inline_code_and_nested_blocks_are_not_parts() {
        let body = Body::parse("## Uso di `mdvs`\n\n> citazione\n>\n> - punto\n");
        assert_eq!(
            body.parts[0].kind,
            PartKind::Section {
                level: 2,
                heading: "Uso di mdvs".into()
            }
        );
        assert_eq!(body.parts.len(), 2);
        assert_eq!(body.parts[1].kind, PartKind::Block(BlockKind::Quote));
    }

    #[test]
    fn links_belong_to_the_part_they_are_written_in() {
        let body = Body::parse("# A\n\n- [[B|b]] e [c](../c.md)\n\n![[foto.png]]\n");
        assert_eq!(
            body.parts[1].links,
            [
                BodyLink::Wiki("B".into()),
                BodyLink::Markdown("../c.md".into())
            ]
        );
        assert_eq!(body.parts[2].links, []);
    }
}
