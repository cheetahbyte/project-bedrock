//! The file tree of the left sidebar: the vault's folders and notes.

use rune::{El, Tx, icon, row, text};

use crate::sidebar::ROW;
use crate::theme::{Palette, ui};
use crate::vault::{NoteId, Vault};
use crate::workspace::View;
use crate::{App, icons};

/// A folder of the tree, built from the notes' paths.
#[derive(Default)]
pub struct Folder {
    pub path: String,
    pub name: String,
    pub folders: Vec<Folder>,
    pub notes: Vec<NoteId>,
}

pub fn tree(v: &Vault) -> Folder {
    let mut root = Folder::default();
    for (id, n) in v.notes.iter().enumerate() {
        let parts: Vec<&str> = n.path.split('/').collect();
        let mut dir = &mut root;
        for (i, part) in parts[..parts.len() - 1].iter().enumerate() {
            let at = match dir.folders.iter().position(|f| f.name == *part) {
                Some(at) => at,
                None => {
                    dir.folders.push(Folder { path: parts[..=i].join("/"), name: (*part).into(), ..Folder::default() });
                    dir.folders.len() - 1
                }
            };
            dir = &mut dir.folders[at];
        }
        dir.notes.push(id);
    }
    fn sort(f: &mut Folder, v: &Vault) {
        f.folders.sort_by_key(|f| f.name.to_lowercase());
        f.notes.sort_by_key(|&id| v.notes[id].name().to_lowercase());
        f.folders.iter_mut().for_each(|sub| sort(sub, v));
    }
    sort(&mut root, v);
    root
}

/// The rows of the vault's tree, folders first, each level indented under its folder's name.
pub fn file_rows(s: &App, p: &Palette) -> Vec<El> {
    children(s, p, &tree(&s.vault), 0)
}

fn children(s: &App, p: &Palette, f: &Folder, depth: usize) -> Vec<El> {
    let mut out: Vec<El> = Vec::new();
    for sub in &f.folders {
        out.extend(folder_item(s, p, sub, depth));
    }
    for &id in &f.notes {
        out.push(file_item(s, p, id, depth));
    }
    out
}

/// One step of indentation: an icon and the gap after it, so a folder's notes line up with
/// its name.
const INDENT: f32 = 24.0;

fn tree_row(p: &Palette, key: String, depth: usize, chosen: bool) -> El {
    let r = row()
        .key(key)
        .w_full()
        .h(ROW)
        .pl(8.0 + INDENT * depth as f32)
        .pr(8.0)
        .gap(8.0)
        .radius(8.0)
        .center_y()
        .hover_fill(p.hover);
    if chosen { r.fill(p.sidebar_selected) } else { r }
}

fn folder_item(s: &App, p: &Palette, f: &Folder, depth: usize) -> Vec<El> {
    let open = s.open_folders.contains(&f.path);
    let path = f.path.clone();
    let r = tree_row(p, format!("folder-{}", f.path), depth, false)
        .label(f.name.clone())
        .child(icon(&icons::FOLDER, 16.0).color(p.text_muted))
        .child(text(f.name.clone()).font(ui(13.0, 400.0)).color(p.text).truncate().grow(1.0))
        .child(
            icon(&icons::CHEVRON_RIGHT, 12.0)
                .color(p.text_faint)
                .rotate(if open { std::f32::consts::FRAC_PI_2 } else { 0.0 })
                .motion(rune::Spring::new(0.1, 0.0)),
        )
        .on_press(move |s: &mut App| {
            if !s.open_folders.remove(&path) {
                s.open_folders.insert(path.clone());
            }
        });
    let mut out = vec![r];
    if open {
        out.extend(children(s, p, f, depth + 1));
    }
    out
}

fn file_item(s: &App, p: &Palette, id: NoteId, depth: usize) -> El {
    let chosen = s.ws.active_note() == Some(id);
    let name = s.vault.notes[id].name();
    tree_row(p, format!("file-{}", s.vault.notes[id].path), depth, chosen)
        .label(name)
        .child(text(name.to_owned()).font(ui(13.0, 400.0)).color(p.text).truncate())
        .on_press(move |s: &mut App| s.ws.open(View::Note(id), false))
        .on_secondary_press(move |_: &mut App, at: rune::PointerPress, tx: &mut Tx| {
            let menu = rune::PopupMenu::new()
                .item(rune::PopupItem::new("new-tab", "Open in new tab"))
                .item(rune::PopupItem::new("right", "Open to the right"));
            tx.popup_menu(menu, at, move |s: &mut App, picked, _| match picked {
                Some("new-tab") => s.ws.open(View::Note(id), true),
                Some("right") => {
                    s.ws.split_right(s.ws.focused);
                    s.ws.open(View::Note(id), false);
                }
                _ => {}
            });
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_groups_notes_by_folder_sorted() {
        let v = Vault::mock();
        let t = tree(&v);
        let folders: Vec<&str> = t.folders.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(folders, ["Daily", "Ideas"]);
        let root: Vec<&str> = t.notes.iter().map(|&id| v.notes[id].name()).collect();
        assert_eq!(root, ["Getting started", "Linking notes", "Welcome"]);
    }
}
