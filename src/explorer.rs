//! The file tree of the left sidebar: the vault's folders and notes.

use rune::{El, Tx, col, icon, row, text};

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

/// The rows of the vault's tree, as Obsidian's file explorer: folders first, a chevron before
/// each folder, and a guide line along the notes of an open folder.
pub fn file_rows(s: &App, p: &Palette) -> Vec<El> {
    children(s, p, &tree(&s.vault))
}

fn children(s: &App, p: &Palette, f: &Folder) -> Vec<El> {
    let mut out: Vec<El> = Vec::new();
    for sub in &f.folders {
        out.extend(folder_item(s, p, sub));
    }
    for &id in &f.notes {
        out.push(file_item(s, p, id));
    }
    out
}

/// `.tree-item-self`: 24 points of left padding, where a folder's chevron sits.
fn tree_row(p: &Palette, key: String, chosen: bool) -> El {
    let r = row().key(key).w_full().h(26.0).pl(24.0).pr(8.0).mb(1.0).radius(6.0).center_y().hover_group().hover_fill(p.hover);
    if chosen { r.fill(p.sidebar_selected) } else { r }
}

fn label(p: &Palette, s: &str, chosen: bool) -> El {
    let ink = if chosen { p.text } else { p.text_muted };
    text(s.to_owned()).font(ui(13.0, 400.0)).color(ink).group_color(p.text).truncate()
}

fn folder_item(s: &App, p: &Palette, f: &Folder) -> Vec<El> {
    let open = s.open_folders.contains(&f.path);
    let path = f.path.clone();
    let chevron = icon(&icons::CHEVRON_RIGHT, 12.0)
        .color(p.text_faint)
        .absolute(7.0, 7.0)
        .rotate(if open { std::f32::consts::FRAC_PI_2 } else { 0.0 })
        .motion(rune::Spring::new(0.1, 0.0));
    let r = tree_row(p, format!("folder-{}", f.path), false)
        .label(f.name.clone())
        .child(chevron)
        .child(label(p, &f.name, false))
        .on_press(move |s: &mut App| {
            if !s.open_folders.remove(&path) {
                s.open_folders.insert(path.clone());
            }
        });
    let mut out = vec![r];
    if open {
        out.push(
            col()
                .key(format!("children-{}", f.path))
                .ml(12.0)
                .pl(4.0)
                .border_sides([0.0, 0.0, 0.0, 1.0], p.indent_guide)
                .children(children(s, p, f)),
        );
    }
    out
}

fn file_item(s: &App, p: &Palette, id: NoteId) -> El {
    let chosen = s.ws.active_note() == Some(id);
    let name = s.vault.notes[id].name();
    tree_row(p, format!("file-{}", s.vault.notes[id].path), chosen)
        .label(name)
        .child(label(p, name, chosen))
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
