//! The note editor, as Obsidian's live preview: the text stays Markdown source, drawn styled,
//! with its markup (`#`, `**`, `[[`, …) hidden except on the line the caret is on.

use std::ops::Range;

use rune::{Mark, MarkRange, Span};

use crate::theme::{FONT_TEXT, Palette};
use crate::vault::wikilinks;

/// Links in the editor carry this scheme before a wikilink's target.
pub const WIKI: &str = "wiki:";

/// How a note's source draws: styled spans, hidden markup, markup drawn as something else
/// (a list's `-` as a bullet), and the link marks that make links clickable.
#[derive(Default)]
pub struct Preview {
    pub spans: Vec<Span>,
    pub conceal: Vec<Range<usize>>,
    pub replace: Vec<(Range<usize>, String)>,
    pub links: Vec<MarkRange>,
}

/// Obsidian's headings, in ems of the text: sizes and weights of h1 to h6.
const HEADINGS: [(f32, f32); 6] = [(1.618, 700.0), (1.462, 600.0), (1.318, 600.0), (1.188, 600.0), (1.076, 600.0), (1.0, 600.0)];

/// Styles `text` for display. `active` is the byte range of the caret's line, whose markup
/// shows, as it does in Obsidian while the caret is in it; `None` when the editor isn't focused.
pub fn preview(text: &str, active: Option<Range<usize>>, p: &Palette) -> Preview {
    let mut out = Preview::default();
    let mut in_code = false;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let start = at;
        at += line.len();
        let body = line.trim_end_matches('\n');
        let end = start + body.len();
        let shown = active.as_ref().is_some_and(|a| a.start <= end && start <= a.end);

        if body.trim_start().starts_with("```") {
            in_code = !in_code;
            out.spans.push(Span::new(start, end).mono().color(p.text_faint));
            continue;
        }
        if in_code {
            out.spans.push(Span::new(start, end).mono().bg(p.code_bg, 2.0));
            continue;
        }

        let mut content = start; // where the line's inline text starts
        let hashes = body.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hashes) && body.as_bytes().get(hashes) == Some(&b' ') {
            let (size, weight) = HEADINGS[hashes - 1];
            out.spans.push(Span::new(start, end).size(FONT_TEXT * size).weight(weight));
            mark_up(&mut out, start..start + hashes + 1, shown, p);
            content = start + hashes + 1;
        } else if let Some(rest) = body.strip_prefix("> ") {
            let _ = rest;
            out.replace_or_show(start..start + 2, "▍ ", shown, p.accent);
            content = start + 2;
        } else {
            let indent = body.len() - body.trim_start().len();
            let item = &body[indent..];
            let marker = ["- ", "* ", "+ "].iter().find(|m| item.starts_with(**m));
            if marker.is_some() {
                let m = start + indent;
                if let Some(task) = ["[ ] ", "[x] ", "[X] "].iter().find(|t| item[2..].starts_with(**t)) {
                    let done = task.as_bytes()[1] != b' ';
                    out.replace_or_show(m..m + 6, if done { "☑ " } else { "☐ " }, shown, p.accent);
                    if done {
                        out.spans.push(Span::new(m + 6, end).color(p.text_faint));
                    }
                    content = m + 6;
                } else {
                    out.replace_or_show(m..m + 2, "•  ", shown, p.text_faint);
                    content = m + 2;
                }
            }
        }
        inline(&mut out, text, content..end, shown, p);
    }
    out
}

impl Preview {
    /// Draws `range` as `with` in `color`, or leaves it as typed (faint) on the active line.
    fn replace_or_show(&mut self, range: Range<usize>, with: &str, shown: bool, color: rune::Color) {
        if shown {
            self.spans.push(Span::new(range.start, range.end).color(color));
        } else {
            self.replace.push((range, with.into()));
        }
    }
}

/// Markup bytes: hidden, or faint on the active line.
fn mark_up(out: &mut Preview, range: Range<usize>, shown: bool, p: &Palette) {
    if range.is_empty() {
        return;
    }
    if shown {
        out.spans.push(Span::new(range.start, range.end).color(p.text_faint));
    } else {
        out.conceal.push(range);
    }
}

/// Inline Markdown in `range`: code, wikilinks, links, bold and italic.
fn inline(out: &mut Preview, text: &str, range: Range<usize>, shown: bool, p: &Palette) {
    let s = &text[range.clone()];
    let base = range.start;
    // Code spans first: nothing inside them is Markdown.
    let mut code: Vec<Range<usize>> = Vec::new();
    let mut i = 0;
    while let Some(open) = s[i..].find('`').map(|o| i + o) {
        let Some(close) = s[open + 1..].find('`').map(|c| open + 1 + c) else { break };
        code.push(open..close + 1);
        out.spans.push(Span::new(base + open + 1, base + close).mono().bg(p.code_bg, 2.0));
        mark_up(out, base + open..base + open + 1, shown, p);
        mark_up(out, base + close..base + close + 1, shown, p);
        i = close + 1;
    }
    let in_code = |at: usize| code.iter().any(|r| r.contains(&at));

    for l in wikilinks(s).into_iter().filter(|l| !in_code(l.range.start)) {
        let r = base + l.range.start..base + l.range.end;
        let inner = r.start + 2..r.end - 2;
        // [[target|label]] shows the label; [[target]] the target.
        let label_start = s[l.range.clone()].find('|').map_or(inner.start, |bar| r.start + bar + 1);
        mark_up(out, r.start..label_start, shown, p);
        mark_up(out, inner.end..r.end, shown, p);
        out.spans.push(Span::new(label_start, inner.end).color(p.text_accent));
        out.links.push(MarkRange::new(label_start..inner.end, Mark::Link(format!("{WIKI}{}", l.target))));
    }

    // [label](url), but not inside a wikilink.
    let mut i = 0;
    while let Some(open) = s[i..].find('[').map(|o| i + o) {
        i = open + 1;
        if in_code(open) || s[open..].starts_with("[[") || (open > 0 && s.as_bytes()[open - 1] == b'[') {
            continue;
        }
        let Some(mid) = s[open..].find("](").map(|m| open + m) else { continue };
        let Some(close) = s[mid..].find(')').map(|c| mid + c) else { continue };
        let url = &s[mid + 2..close];
        mark_up(out, base + open..base + open + 1, shown, p);
        mark_up(out, base + mid..base + close + 1, shown, p);
        out.spans.push(Span::new(base + open + 1, base + mid).color(p.text_accent).underline(p.text_accent));
        out.links.push(MarkRange::new(base + open + 1..base + mid, Mark::Link(url.into())));
        i = close + 1;
    }

    // **bold**, then *italic* / _italic_ outside it.
    let mut bold: Vec<Range<usize>> = Vec::new();
    let mut i = 0;
    while let Some(open) = s[i..].find("**").map(|o| i + o) {
        let Some(close) = s[open + 2..].find("**").map(|c| open + 2 + c) else { break };
        if !in_code(open) && close > open + 2 {
            out.spans.push(Span::new(base + open + 2, base + close).bold());
            mark_up(out, base + open..base + open + 2, shown, p);
            mark_up(out, base + close..base + close + 2, shown, p);
            bold.push(open..close + 2);
        }
        i = close + 2;
    }
    for delim in ['*', '_'] {
        let mut i = 0;
        while let Some(open) = s[i..].find(delim).map(|o| i + o) {
            i = open + 1;
            if in_code(open) || bold.iter().any(|b| b.contains(&open)) {
                continue;
            }
            // Not an underscore inside a word, as in snake_case.
            if delim == '_' && open > 0 && s.as_bytes()[open - 1].is_ascii_alphanumeric() {
                continue;
            }
            let Some(close) = s[open + 1..].find(delim).map(|c| open + 1 + c) else { break };
            if close == open + 1 {
                continue;
            }
            out.spans.push(Span::new(base + open + 1, base + close).italic());
            mark_up(out, base + open..base + open + 1, shown, p);
            mark_up(out, base + close..base + close + 1, shown, p);
            i = close + 1;
        }
    }
}

/// The byte range of the line holding `at`.
pub fn line_at(text: &str, at: usize) -> Range<usize> {
    let at = at.min(text.len());
    let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let end = text[at..].find('\n').map_or(text.len(), |i| at + i);
    start..end
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::palette;

    #[test]
    fn markup_hides_off_the_active_line_and_links_are_marked() {
        let p = palette(true);
        let text = "## Title\nSee [[Ideas/Roadmap|the roadmap]] and **bold**.\n- item\n";
        let pv = preview(text, None, &p);
        let hidden: Vec<&str> = pv.conceal.iter().map(|r| &text[r.clone()]).collect();
        assert_eq!(hidden, ["## ", "[[Ideas/Roadmap|", "]]", "**", "**"]);
        assert_eq!(pv.links.len(), 1);
        assert_eq!(&text[pv.links[0].range()], "the roadmap");
        assert_eq!(pv.links[0].mark, Mark::Link("wiki:Ideas/Roadmap".into()));
        assert_eq!(pv.replace.len(), 1, "the list's dash draws as a bullet");

        let shown = preview(text, Some(line_at(text, 12)), &p);
        assert_eq!(shown.conceal.len(), 1, "only the heading's markup stays hidden");
    }
}
