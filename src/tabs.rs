//! The root: tab groups side by side, each with Obsidian's tab bar, its view header and its view.

use rune::{Cx, El, LineCap, Path, ScrollSpec, Shape, Tx, canvas, col, el, icon, row, text, text_input};

use crate::editor::{WIKI, line_at, preview};
use crate::theme::{FILE_MARGIN, FONT_TEXT, HEADER_HEIGHT, LINE_WIDTH, Palette, TRAFFIC_LIGHTS, grip, icon_button, ui};
use crate::workspace::{Group, Tab, View};
use crate::{App, graph_view, icons, sidebar, sidebar_toggle};

/// The tab groups with a divider between each two, which moves the room between them.
pub fn root(s: &App, cx: &mut Cx<App>, p: &Palette) -> El {
    let total: f32 = s.ws.groups.iter().map(|g| g.share).sum();
    let width = cx.layout_size("root").map_or(800.0, |z| z[0]);
    let mut r = row().key("root").grow(1.0).shrink().h_full().min_h(0.0);
    for (gi, g) in s.ws.groups.iter().enumerate() {
        if gi > 0 {
            r = r.child(grip(p, format!("group-grip-{}", g.id)).on_drag(move |s: &mut App, d: &mut rune::Drag, _: &mut Tx| {
                let groups = &mut s.ws.groups;
                if d.phase == rune::Phase::Down {
                    d.set_data_xy([groups[gi - 1].share, groups[gi].share]);
                }
                let [a, b] = d.data_xy();
                let total: f32 = groups.iter().map(|g| g.share).sum();
                // Points of travel in parts of the shares, each group kept 200 points wide.
                let delta = d.dx / width * total;
                let min = 200.0 / width * total;
                let delta = delta.clamp(min - a, b - min);
                groups[gi - 1].share = a + delta;
                groups[gi].share = b - delta;
            }));
        }
        r = r.child(group(s, cx, p, gi, g).w_frac(g.share / total).shrink());
    }
    r
}

fn group(s: &App, cx: &mut Cx<App>, p: &Palette, gi: usize, g: &Group) -> El {
    let tab = g.current();
    let content = match tab.view {
        View::Note(id) => note_view(s, cx, p, gi, g.id, id),
        View::Graph => graph_view::graph_view(s, cx, p, g.id),
        View::Empty => empty_view(p, gi),
    };
    col()
        .key(format!("group-{}", g.id))
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(p.bg_primary)
        .on_any_press(move |s: &mut App, _: rune::PointerButton, _: rune::PointerEvent, _: &mut Tx| s.ws.focused = gi)
        .child(tab_bar(s, p, gi, g))
        .child(view_header(s, p, gi, g, tab))
        .child(content)
}

/// `.workspace-tab-header-container`: 40 points on the title bar's colour; the tabs start 6
/// points down and their bottom overlaps its border, so the active tab joins the view.
fn tab_bar(s: &App, p: &Palette, gi: usize, g: &Group) -> El {
    let first = gi == 0;
    let last = gi == s.ws.groups.len() - 1;
    // With the sidebar closed, the first tab bar takes over the traffic lights and the window
    // controls beside them.
    let pad_left = if first && !s.ws.left_open { TRAFFIC_LIGHTS } else { 8.0 };
    let tabs = row()
        .grow(1.0)
        .shrink()
        .h(HEADER_HEIGHT - 6.0)
        .mt(6.0)
        .px(9.0)
        .self_start()
        .children(g.tabs.iter().enumerate().map(|(i, t)| tab_header(s, p, gi, g, i, t)))
        .child(
            row().pt(2.0).pl(8.0).pr(4.0).h_full().items_start().child(
                icon_button(p, format!("new-tab-{}", g.id), &icons::PLUS, "New tab", false)
                    .size(24.0, 24.0)
                    .on_press(move |s: &mut App| s.ws.new_tab(gi)),
            ),
        );
    row()
        .w_full()
        .h(HEADER_HEIGHT)
        .pl(pad_left)
        .pr(8.0)
        .fill(p.bg_secondary)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .window_drag()
        .children((first && !s.ws.left_open).then(|| row().h_full().center_y().pr(8.0).child(sidebar::window_controls(s, p))))
        .child(tabs)
        .child(
            row()
                .h_full()
                .center_y()
                .gap(8.0)
                .child(icon_button(p, format!("tab-list-{}", g.id), &icons::CHEVRON_DOWN, "Tab list", false).size(24.0, 24.0))
                .children((last && !s.ws.right_open).then(|| sidebar_toggle(p, false))),
        )
}

fn tab_header(s: &App, p: &Palette, gi: usize, g: &Group, i: usize, t: &Tab) -> El {
    let active = i == g.active;
    let focused = gi == s.ws.focused;
    let ink = match (active, focused) {
        (false, _) => p.tab_text,
        (true, false) => p.text_muted,
        (true, true) => p.text,
    };
    let title = match t.view {
        View::Note(id) => s.vault.notes[id].name().to_owned(),
        View::Graph => "Graph view".into(),
        View::Empty => "New tab".into(),
    };
    let close = el()
        .key(format!("close-{}", t.id))
        .size(18.0, 18.0)
        .radius(8.0)
        .center()
        .label("Close")
        .hover_fill(p.hover)
        .group_opacity(if active { 1.0 } else { 0.0 }, 1.0)
        .child(icon(&icons::CLOSE, 14.0).color(p.text_muted))
        .on_press(move |s: &mut App| s.ws.close_tab(gi, i));
    let inner = row()
        .grow(1.0)
        .shrink()
        .h_full()
        .px(6.0)
        .gap(2.0)
        .radius(8.0)
        .center_y()
        .child(text(title).font(ui(13.0, 400.0)).color(ink).truncate().grow(1.0))
        .child(close);
    let inner = if active { inner } else { inner.hover_fill(p.hover) };
    let mut outer = row()
        .key(format!("tab-{}", t.id))
        .w(200.0)
        .max_w(320.0)
        .shrink()
        .min_w(0.0)
        .h_full()
        .pt(1.0)
        .px(4.0)
        .pb(4.0)
        .hover_group()
        .child(inner)
        .on_press(move |s: &mut App| s.ws.activate(gi, i))
        .on_secondary_press(move |_: &mut App, at: rune::PointerPress, tx: &mut Tx| {
            let menu = rune::PopupMenu::new()
                .item(rune::PopupItem::new("close", "Close"))
                .item(rune::PopupItem::new("others", "Close others"))
                .separator()
                .item(rune::PopupItem::new("split", "Split right"));
            tx.popup_menu(menu, at, move |s: &mut App, picked, _| match picked {
                Some("close") => s.ws.close_tab(gi, i),
                Some("others") => s.ws.close_others(gi, i),
                Some("split") => {
                    s.ws.activate(gi, i);
                    s.ws.split_right(gi);
                }
                _ => {}
            });
        });
    if active {
        // Joined to the view: its colour, an outline but at the bottom, and concave shoulders.
        // The outline's sides stop 10 points short of the bottom, where the shoulders' curves
        // take over from them, so the side and the curve are one line.
        outer = outer
            .fill(p.bg_primary)
            .corners([10.0, 10.0, 0.0, 0.0])
            .paint_order(1)
            .child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(10.0))
                    .corners([10.0, 10.0, 0.0, 0.0])
                    .border_sides([1.0, 1.0, 0.0, 1.0], p.border),
            )
            // Each shoulder's curve starts at its inner edge less half a point: the centre of the
            // tab's 1 point side.
            .child(shoulder(p, false).absolute(-9.0, HEADER_HEIGHT - 6.0 - 10.0))
            .child(shoulder(p, true).pin(None, Some(HEADER_HEIGHT - 6.0 - 10.0), Some(-9.0), None));
    } else if g.active != i + 1 && i + 1 < g.tabs.len() {
        // The divider between two inactive tabs.
        outer = outer.child(el().w(1.0).h(13.0).fill(p.tab_divider).pin(None, Some(9.0), Some(0.0), None));
    }
    outer
}

/// A 10 point concave fillet joining the active tab's bottom corner to the bar's border.
fn shoulder(p: &Palette, right: bool) -> El {
    const K: f32 = 5.523; // a quarter circle of 10 as a cubic
    let (fill, line) = if right {
        (
            Path::new().move_to([10.0, 10.0]).line_to([0.0, 10.0]).line_to([0.0, 0.0]).cubic_to([0.0, K], [10.0 - K, 10.0], [10.0, 10.0]).close(),
            Path::new().move_to([0.5, 0.0]).cubic_to([0.5, K], [10.0 - K, 9.5], [10.0, 9.5]),
        )
    } else {
        (
            Path::new().move_to([0.0, 10.0]).line_to([10.0, 10.0]).line_to([10.0, 0.0]).cubic_to([10.0, K], [K, 10.0], [0.0, 10.0]).close(),
            Path::new().move_to([9.5, 0.0]).cubic_to([9.5, K], [K, 9.5], [0.0, 9.5]),
        )
    };
    canvas(Shape::new().fill_path(&fill, p.bg_primary).stroke_path(&line, 1.0, LineCap::Butt, p.border)).size(10.0, 10.0)
}

/// `.view-header`: back and forward, the title, and the view's actions.
/// The view's title bar: where the note is, as a breadcrumb, and the view's actions. Back and
/// forward live next to the traffic lights.
fn view_header(s: &App, p: &Palette, gi: usize, g: &Group, t: &Tab) -> El {
    let more = format!("more-{}", g.id);
    row()
        .w_full()
        .h(HEADER_HEIGHT)
        .pl(16.0)
        .pr(12.0)
        .gap(8.0)
        .center_y()
        .fill(p.bg_primary)
        .child(row().grow(1.0).shrink().gap(2.0).center_y().children(crumbs(s, p, t)))
        .children(matches!(t.view, View::Note(_)).then(|| icon_button(p, format!("reading-{}", g.id), &icons::READING, "Current view: editing", false)))
        .child(icon_button(p, more.clone(), &icons::MORE, "More options", false).on_secondary_press(
            move |_: &mut App, at: rune::PointerPress, tx: &mut Tx| more_menu(gi, at, tx),
        ).on_press_tx(move |_: &mut App, tx: &mut Tx| more_menu(gi, more.clone(), tx)))
}

fn more_menu(gi: usize, at: impl Into<rune::PopupAnchor>, tx: &mut Tx) {
    let menu = rune::PopupMenu::new().item(rune::PopupItem::new("split", "Split right")).item(rune::PopupItem::new("close", "Close"));
    tx.popup_menu(menu, at, move |s: &mut App, picked, _| match picked {
        Some("split") => s.ws.split_right(gi),
        Some("close") => s.ws.close_tab(gi, s.ws.groups[gi].active),
        _ => {}
    });
}

/// The breadcrumb title: a note's folder, then its name.
fn crumbs(s: &App, p: &Palette, t: &Tab) -> Vec<El> {
    let crumb = |s: &str| text(s.to_owned()).font(ui(13.0, 400.0)).color(p.text_muted).py(2.0).px(4.0).radius(4.0).hover_fill(p.hover).truncate();
    match t.view {
        View::Graph => vec![crumb("Graph view")],
        View::Empty => vec![crumb("New tab")],
        View::Note(id) => {
            let note = &s.vault.notes[id];
            let mut out = Vec::new();
            if !note.folder().is_empty() {
                out.push(crumb(note.folder()));
                out.push(icon(&icons::CHEVRON_RIGHT, 12.0).color(p.text_faint));
            }
            // The note itself in the text's colour, its folder muted, as a path bar shows them.
            out.push(crumb(note.name()).font(ui(13.0, 500.0)).color(p.text));
            out
        }
    }
}

/// The "New tab" page.
fn empty_view(p: &Palette, gi: usize) -> El {
    let link = |key: &str, label: &str| {
        text(label.to_owned()).key(key.to_owned()).font(ui(FONT_TEXT, 400.0)).color(p.text_accent).py(4.0).cursor(rune::Cursor::Pointer)
    };
    col().w_full().grow(1.0).min_h(0.0).center().child(
        col()
            .gap(4.0)
            .mb(40.0)
            .child(link("create", "Create new note (⌘ N)"))
            .child(link("goto", "Go to file (⌘ O)"))
            .child(link("recent", "See recent files (⌘ O)"))
            .child(link("open-graph", "Open graph view (⌘ G)").on_press(move |s: &mut App| {
                s.ws.focused = gi;
                s.ws.open(View::Graph, false);
            }))
            .child(link("close", "Close (⌘ W)").on_press(move |s: &mut App| s.ws.close_tab(gi, s.ws.groups[gi].active))),
    )
}

/// The note: its inline title and the live-preview editor, in a column of the readable line
/// width centred in the pane, which scrolls.
fn note_view(s: &App, cx: &mut Cx<App>, p: &Palette, gi: usize, gid: u64, id: crate::vault::NoteId) -> El {
    let note = &s.vault.notes[id];
    let key = format!("note-{gid}");
    let width = cx.layout_size(&key).map_or(800.0, |z| z[0]);
    let pad = ((width - LINE_WIDTH) / 2.0).max(FILE_MARGIN);

    let active = note.edit.focused.then(|| line_at(&note.edit.text, note.edit.focus));
    let pv = preview(note.text(), active, p);
    let mut edit = note.edit.clone();
    edit.set_marks(pv.links);
    let editor = text_input(&edit, ui(FONT_TEXT, 400.0).lh(24.0))
        .key(format!("editor-{gid}"))
        .label(note.name().to_owned())
        .w_full()
        .color(p.text)
        .caret(p.text, p.accent.alpha(0.33))
        .on_edit(move |s: &mut App| &mut s.vault.notes[id].edit)
        .on_submit(move |s: &mut App, _: &mut Tx| s.vault.notes[id].edit.insert("\n"))
        .spans(pv.spans)
        .conceal(pv.conceal)
        .replace_ranges(pv.replace)
        .on_link(move |s: &mut App, link: &str, tx: &mut Tx| match link.strip_prefix(WIKI) {
            Some(target) => {
                if let Some(to) = s.vault.find(target) {
                    s.ws.focused = gi;
                    s.ws.open(View::Note(to), false);
                }
            }
            None => {
                let _ = tx.open_url(link);
            }
        });
    col()
        .key(key)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .pl(pad)
                .pr(pad)
                .pt(FILE_MARGIN)
                .pb(FILE_MARGIN + 48.0)
                .child(
                    text(note.name().to_owned())
                        .font(ui(FONT_TEXT * 1.618, 700.0).lh(FONT_TEXT * 1.618 * 1.2).tracking(-0.015 * FONT_TEXT * 1.618))
                        .color(p.text)
                        .wrap()
                        .mb(FONT_TEXT * 0.8),
                )
                .child(editor),
        )
}
