//! Bedrock: a notes app shell in the spirit of Obsidian, with a macOS source-list sidebar,
//! drawn natively by Rune.
//!
//! `mbx run` opens the window; in debug builds `-- --snap out.png --scene split` renders it
//! headless (see `SCENES`).

mod editor;
mod explorer;
mod graph;
mod graph_view;
mod icons;
mod sidebar;
mod tabs;
mod theme;
mod vault;
mod workspace;

use std::collections::BTreeSet;

use rune::{AppSpec, Chrome, Cx, El, KeyEvent, Tx, WindowOptions, col, el, row, text};

use theme::{HEADER_HEIGHT, Palette, grip, icon_button, palette, ui};
use vault::Vault;
use workspace::{View, Workspace};

pub struct App {
    pub vault: Vault,
    pub ws: Workspace,
    pub graph: graph::Graph,
    /// Folders open in the file tree, by path.
    pub open_folders: BTreeSet<String>,
}

fn init() -> App {
    let mut app = App {
        vault: Vault::mock(),
        ws: Workspace::new(),
        graph: graph::Graph::new(),
        open_folders: BTreeSet::new(),
    };
    // Start as Obsidian does with a vault: a note open.
    let welcome = app.vault.by_path("Welcome.md");
    app.ws.open(welcome.map_or(View::Empty, View::Note), false);
    app
}

/// The window: the translucent sidebar, and the opaque workspace beside it. The root has no
/// fill, so the sidebar's material shows through it.
fn view(s: &App, cx: &mut Cx<App>) -> El {
    let p = palette(cx.system_dark());
    let workspace = row()
        .key("workspace")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h_full()
        .min_h(0.0)
        .fill(p.bg_primary)
        .child(tabs::root(s, cx, &p))
        .children(s.ws.right_open.then(|| {
            grip(&p, "right-grip").on_drag(|s: &mut App, d: &mut rune::Drag, _: &mut Tx| {
                if d.phase == rune::Phase::Down {
                    d.data = s.ws.right_width;
                }
                s.ws.right_width = (d.data - d.dx).clamp(200.0, 600.0);
            })
        }))
        .children(s.ws.right_open.then(|| right_sidebar(s, &p)));
    let body = row()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .children(s.ws.left_open.then(|| sidebar::sidebar(s, &p)))
        .children(s.ws.left_open.then(|| {
            grip(&p, "left-grip").on_drag(|s: &mut App, d: &mut rune::Drag, _: &mut Tx| {
                if d.phase == rune::Phase::Down {
                    d.data = s.ws.left_width;
                }
                s.ws.left_width = (d.data + d.dx).clamp(200.0, 480.0);
            })
        }))
        .child(workspace);
    col().key("window").w_full().h_full().child(body).children(status_bar(s, &p))
}

/// The right sidebar's toggle; the right one is a mirrored panel icon.
pub fn sidebar_toggle(p: &Palette, open: bool) -> El {
    let label = if open { "Hide right sidebar" } else { "Show right sidebar" };
    icon_button(p, "right-toggle", &icons::PANEL_RIGHT, label, false).on_press(|s: &mut App| s.ws.right_open = !s.ws.right_open)
}

/// A sidebar's bar of view tabs: icons, then whatever ends it.
fn sidebar_header(p: &Palette, left_pad: f32, items: Vec<El>, end: El) -> El {
    row()
        .w_full()
        .h(HEADER_HEIGHT)
        .pl(left_pad)
        .pr(8.0)
        .center_y()
        .fill(p.bg_secondary)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .window_drag()
        .children(items)
        .child(el().grow(1.0))
        .child(end)
}

/// The headings of a note: line index, level and title.
pub fn headings(text: &str) -> Vec<(usize, usize, String)> {
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let level = line.bytes().take_while(|&b| b == b'#').count();
            ((1..=6).contains(&level) && line.as_bytes().get(level) == Some(&b' ')).then(|| (i, level, line[level + 1..].to_owned()))
        })
        .collect()
}

fn right_sidebar(s: &App, p: &Palette) -> El {
    let views: [(&'static rune::Icon, &str); 3] = [(&icons::LINK, "Backlinks"), (&icons::OUTLINE, "Outline"), (&icons::TAGS, "Tags")];
    let items = views
        .iter()
        .enumerate()
        .map(|(i, (glyph, label))| {
            icon_button(p, format!("right-view-{label}"), glyph, label, s.ws.right_view == i).on_press(move |s: &mut App| s.ws.right_view = i)
        })
        .collect();
    let body = match (s.ws.right_view, s.ws.active_note()) {
        (_, None) => vec![faint(p, "No active file.")],
        (0, Some(id)) => backlinks(s, p, id),
        (1, Some(id)) => outline(s, p, id),
        _ => vec![faint(p, "No tags found.")],
    };
    col()
        .key("right-sidebar")
        .w(s.ws.right_width)
        .h_full()
        .min_h(0.0)
        .fill(p.bg_secondary)
        .child(sidebar_header(p, 8.0, items, sidebar_toggle(p, true)))
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec::default()).child(
            col().w_full().pt(12.0).px(12.0).pb(32.0).gap(2.0).children(body),
        ))
}

fn outline(s: &App, p: &Palette, id: vault::NoteId) -> Vec<El> {
    let hs = headings(s.vault.notes[id].text());
    // Indent from the note's top level of heading, whichever it is.
    let top = hs.iter().map(|h| h.1).min().unwrap_or(1);
    let rows: Vec<El> = hs.into_iter().map(|(i, level, title)| nav_item(p, format!("heading-{i}"), &title, level - top, false)).collect();
    if rows.is_empty() { vec![faint(p, "No headings found.")] } else { rows }
}

fn faint(p: &Palette, s: &str) -> El {
    text(s.to_owned()).font(ui(13.0, 400.0)).color(p.text_faint)
}

/// A row of a sidebar list (`.tree-item-self`): 24 points of left padding at the top level.
pub fn nav_item(p: &Palette, key: String, label: &str, depth: usize, active: bool) -> El {
    let r = row()
        .key(key)
        .w_full()
        .pt(4.0)
        .pb(4.0)
        .pl(24.0 + depth as f32 * 17.0)
        .pr(8.0)
        .mb(2.0)
        .radius(8.0)
        .hover_group()
        .hover_fill(p.hover);
    let r = if active { r.fill(p.hover) } else { r };
    let ink = if active { p.text } else { p.text_muted };
    r.child(text(label.to_owned()).font(ui(13.0, 400.0).lh(17.0)).color(ink).group_color(p.text).truncate())
}

fn backlinks(s: &App, p: &Palette, id: vault::NoteId) -> Vec<El> {
    let refs = s.vault.backlinks(id);
    let mut out = vec![
        row()
            .py(4.0)
            .gap(6.0)
            .center_y()
            .child(text("Linked mentions").font(ui(13.0, 600.0)).color(p.text))
            .child(text(refs.len().to_string()).font(ui(12.0, 400.0)).color(p.text_faint).px(5.0).radius(4.0).fill(p.hover)),
    ];
    if refs.is_empty() {
        out.push(faint(p, "No backlinks found.").py(4.0));
    }
    for r in refs {
        out.push(nav_item(p, format!("backlink-{r}"), s.vault.notes[r].name(), 0, false).on_press(move |s: &mut App| s.ws.open(View::Note(r), false)));
    }
    out
}

/// The status bar floating over the bottom right, as Obsidian's.
fn status_bar(s: &App, p: &Palette) -> Option<El> {
    let id = s.ws.active_note()?;
    let t = s.vault.notes[id].text();
    let item = |s: String| text(s).font(ui(12.0, 400.0).lh(12.0)).color(p.text_muted).py(3.0).px(4.0);
    Some(
        row()
            .key("status-bar")
            .pin(None, None, Some(0.0), Some(0.0))
            .paint_order(15)
            .pt(4.0)
            .pb(4.0)
            .pl(4.0)
            .pr(8.0)
            .gap(4.0)
            .fill(p.bg_secondary)
            .border_sides([1.0, 0.0, 0.0, 1.0], p.divider)
            .corners([8.0, 0.0, 0.0, 0.0])
            .child(item(format!("{} backlinks", s.vault.backlinks(id).len())))
            .child(item(format!("{} words", t.split_whitespace().count())))
            .child(item(format!("{} characters", t.chars().count()))),
    )
}

/// Window-wide shortcuts, before the focused editor sees the keys.
fn on_key_capture(s: &mut App, ev: &KeyEvent, _: &mut Tx) -> bool {
    let ws = &mut s.ws;
    if ev.is_command('t') && !ev.mods.alt {
        ws.new_tab(ws.focused);
    } else if ev.is_command('w') && !ev.mods.alt {
        ws.close_tab(ws.focused, ws.focused().active);
    } else if ev.is_command('g') && !ev.mods.alt {
        ws.open(View::Graph, false);
    } else if ev.mods.cmd && ev.mods.alt && ev.key == rune::Key::Left {
        ws.go_back();
    } else if ev.mods.cmd && ev.mods.alt && ev.key == rune::Key::Right {
        ws.go_forward();
    } else {
        return false;
    }
    true
}

/// Each frame: the graph's simulation steps while it moves and a graph shows.
fn poll(s: &mut App, _: f64, tx: &mut Tx) -> bool {
    let showing = s.ws.groups.iter().any(|g| g.current().view == View::Graph);
    if !showing {
        return false;
    }
    s.graph.sync(&s.vault);
    if !s.graph.running() {
        return false;
    }
    s.graph.step();
    tx.wake_after(std::time::Duration::ZERO);
    true
}

/// Headless scenes, for `--snap … --scene NAME`.
const SCENES: &[(&str, fn(&mut App))] = &[
    ("split", |s| {
        s.ws.split_right(0);
        s.ws.focused_mut().current_mut().show(View::Graph);
        s.ws.right_open = true;
        s.open_folders.insert("Ideas".into());
        s.graph.sync(&s.vault);
        s.graph.settle();
    }),
    ("collapsed", |s| {
        s.ws.left_open = false;
    }),
];

pub fn spec() -> AppSpec<App> {
    AppSpec {
        min_size: Some((640.0, 400.0)),
        scenes: SCENES,
        poll: Some(poll),
        ..AppSpec::new("Bedrock", (1280.0, 800.0), init, view)
    }
}

pub fn app() -> rune::App<App> {
    // A hidden title bar: the view draws it, and the traffic lights sit at the top of the
    // sidebar, centred in its 40 points.
    let chrome = Chrome { full_size_content: true, traffic_lights: Some((14.0, 13.0)), drag_regions: true };
    // Transparent, so the sidebar's material shows the desktop through the window.
    rune::App::new(spec())
        .chrome(chrome)
        .window_options(WindowOptions { transparent: true, ..WindowOptions::default() })
        .on_key_capture(on_key_capture)
}

fn main() {
    app().run();
}

#[cfg(test)]
mod tests;
