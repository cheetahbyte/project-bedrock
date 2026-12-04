//! The vault: Markdown notes held in memory. v1 has no persistence; the notes are the mock ones
//! below, the same as the Go version's.

/// One Markdown file of the vault, by its path relative to the vault root with `.md`, as
/// Obsidian names them. Its Markdown source lives in the editor's model, which edits it in place.
pub struct Note {
    pub path: String,
    pub edit: rune::TextEdit,
}

impl Note {
    pub fn text(&self) -> &str {
        &self.edit.text
    }

    /// The file name without folder or extension, what `[[links]]` and tabs show.
    pub fn name(&self) -> &str {
        let base = self.path.rsplit('/').next().unwrap_or(&self.path);
        base.strip_suffix(".md").unwrap_or(base)
    }

    /// The folder the note is in, `""` at the root.
    pub fn folder(&self) -> &str {
        self.path.rsplit_once('/').map_or("", |(dir, _)| dir)
    }
}

/// A note's index in [`Vault::notes`], stable while the vault's notes don't change.
pub type NoteId = usize;

pub struct Vault {
    pub name: String,
    pub notes: Vec<Note>, // sorted by path
}

impl Vault {
    pub fn new(name: &str, files: &[(&str, &str)]) -> Vault {
        let mut notes: Vec<Note> = files.iter().map(|(p, t)| Note { path: (*p).into(), edit: rune::TextEdit::new(*t) }).collect();
        notes.sort_by(|a, b| a.path.cmp(&b.path));
        Vault { name: name.into(), notes }
    }

    pub fn mock() -> Vault {
        Vault::new("Bedrock", MOCK_NOTES)
    }

    pub fn by_path(&self, path: &str) -> Option<NoteId> {
        self.notes.iter().position(|n| n.path == path)
    }

    /// Resolves a `[[link]]` target as Obsidian does for unique names: by file name, ignoring
    /// case and folders, or by its path.
    pub fn find(&self, target: &str) -> Option<NoteId> {
        let t = target.trim();
        let t = t.strip_suffix(".md").unwrap_or(t);
        self.notes.iter().position(|n| {
            n.name().eq_ignore_ascii_case(t) || n.path.strip_suffix(".md").is_some_and(|p| p.eq_ignore_ascii_case(t))
        })
    }

    /// The notes linking to `id`.
    pub fn backlinks(&self, id: NoteId) -> Vec<NoteId> {
        (0..self.notes.len())
            .filter(|&i| wikilinks(self.notes[i].text()).iter().any(|l| self.find(&l.target) == Some(id)))
            .collect()
    }
}

/// A `[[target|label]]` in a note's text.
#[derive(Clone, Debug, PartialEq)]
pub struct Wikilink {
    pub target: String,
    pub label: String,
    /// Byte range of the whole `[[…]]` in the text.
    pub range: std::ops::Range<usize>,
}

/// The wikilinks of a text, in order.
pub fn wikilinks(text: &str) -> Vec<Wikilink> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(open) = text[at..].find("[[").map(|i| at + i) {
        let Some(close) = text[open + 2..].find("]]").map(|i| open + 2 + i) else { break };
        let inner = &text[open + 2..close];
        if !inner.is_empty() && !inner.contains('\n') && !inner.contains('[') {
            let (target, label) = inner.split_once('|').unwrap_or((inner, inner));
            out.push(Wikilink { target: target.trim().into(), label: label.into(), range: open..close + 2 });
        }
        at = close + 2;
    }
    out
}

/// The distinct link targets of a text, in order.
pub fn link_targets(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for l in wikilinks(text) {
        if !out.contains(&l.target) {
            out.push(l.target);
        }
    }
    out
}

const MOCK_NOTES: &[(&str, &str)] = &[
    (
        "Welcome.md",
        "This is your new *vault*.

Make a note of something, [[create a link]], or try [the Importer](https://help.obsidian.md/Plugins/Importer)!

When you're ready, delete this note and make the vault your own.

## Where to start

- Read [[Getting started]] for a tour of the shell.
- See how notes connect in [[Linking notes]].
- Open the graph from the sidebar to see the whole vault.
",
    ),
    (
        "Getting started.md",
        "Bedrock is a mock of the Obsidian app shell, drawn natively.

## The workspace

- The **sidebar** on the left holds quick actions, the files of the vault and the outline.
- **Tabs** open notes; split a tab group to see two side by side.
- The **right sidebar** shows backlinks.

## Next

Continue with [[Linking notes]] or jump to [[Ideas/Roadmap|the roadmap]].
",
    ),
    (
        "Linking notes.md",
        "Notes link to each other with double brackets: [[Welcome]].

> Links that point to notes that don't exist yet are still links. Try [[create a link]].

Every link shows up in the **graph view** and in the backlinks of the note it points to.

See also [[Daily/2026-12-04]].
",
    ),
    (
        "Ideas/Roadmap.md",
        "# Roadmap

1. Mock shell that looks like Obsidian
2. Real files on disk
3. Our own features

- [x] Ribbon and sidebars
- [x] Tabs and split panes
- [ ] Persistence

Related: [[Ideas/Native first]], [[Getting started]].
",
    ),
    (
        "Ideas/Native first.md",
        "Everything is drawn by Rune on the GPU: no webview, no JavaScript.

```rust
rune::App::new(AppSpec::new(\"Bedrock\", (1280.0, 800.0), init, view)).run();
```

Back to [[Ideas/Roadmap]].
",
    ),
    ("Daily/2026-12-04.md", "## Log\n\n- Set up the [[Getting started|shell]]\n- Wrote down [[Ideas/Roadmap]]\n"),
    ("Daily/2026-12-03.md", "## Log\n\n- Compared Obsidian's layout with the mock, see [[Welcome]].\n"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wikilinks_parse_targets_and_labels() {
        let l = wikilinks("a [[One]] b [[Ideas/Two|two]] [[]] c");
        assert_eq!(l.len(), 2);
        assert_eq!((l[0].target.as_str(), l[0].label.as_str()), ("One", "One"));
        assert_eq!((l[1].target.as_str(), l[1].label.as_str()), ("Ideas/Two", "two"));
    }

    #[test]
    fn links_resolve_by_name_or_path() {
        let v = Vault::mock();
        assert_eq!(v.find("roadmap"), v.by_path("Ideas/Roadmap.md"));
        assert_eq!(v.find("Ideas/Roadmap"), v.by_path("Ideas/Roadmap.md"));
        assert_eq!(v.find("create a link"), None);
        let welcome = v.by_path("Welcome.md").unwrap();
        assert_eq!(v.backlinks(welcome).len(), 2);
    }
}
