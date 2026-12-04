//! The left sidebar, as a macOS source list (Finder, Mail): the system's translucent sidebar
//! material from the top of the window to the bottom, the window controls on top, actions as
//! rows of an icon and a label, then the vault's files and the note's outline in sections that
//! fold, and Settings at the bottom.

use rune::{El, Icon, ScrollSpec, SystemMaterial, col, el, icon, row, text};

use crate::theme::{HEADER_HEIGHT, Palette, TRAFFIC_LIGHTS, icon_button, ui};
use crate::workspace::View;
use crate::{App, explorer, icons};

/// A row's height and the room between rows.
pub const ROW: f32 = 30.0;

pub fn sidebar(s: &App, p: &Palette) -> El {
    let ws = &s.ws;
    let current = ws.focused().current().view;
    let daily = s.vault.by_path("Daily/2026-12-04.md");

    let actions = vec![
        nav_row(p, "nav-new-tab", &icons::PLUS, "New tab", false).on_press(|s: &mut App| s.ws.new_tab(s.ws.focused)),
        nav_row(p, "nav-graph", &icons::GRAPH, "Graph view", current == View::Graph).on_press(|s: &mut App| {
            let new_tab = s.ws.focused().current().view != View::Empty;
            s.ws.open(View::Graph, new_tab);
        }),
        nav_row(p, "nav-daily", &icons::DAILY, "Today's note", daily.is_some_and(|d| current == View::Note(d))).on_press(
            |s: &mut App| {
                if let Some(id) = s.vault.by_path("Daily/2026-12-04.md") {
                    s.ws.open(View::Note(id), false);
                }
            },
        ),
    ];

    let mut list = col().w_full().px(10.0).pt(4.0).pb(16.0).gap(2.0).children(actions);
    list = list.child(section(p, "section-files", "Files", s.files_open).on_press(|s: &mut App| s.files_open = !s.files_open));
    if s.files_open {
        list = list.children(explorer::file_rows(s, p));
    }
    if let Some(id) = ws.active_note() {
        let headings = crate::headings(s.vault.notes[id].text());
        if !headings.is_empty() {
            list = list.child(section(p, "section-outline", "Outline", s.outline_open).on_press(|s: &mut App| s.outline_open = !s.outline_open));
            if s.outline_open {
                // Indent from the note's top level of heading, whichever it is.
                let top = headings.iter().map(|h| h.1).min().unwrap_or(1);
                list = list.children(headings.into_iter().map(|(i, level, title)| {
                    row()
                        .key(format!("outline-{i}"))
                        .w_full()
                        .h(ROW)
                        .pl(8.0 + 16.0 * (level - top) as f32)
                        .pr(8.0)
                        .radius(8.0)
                        .center_y()
                        .hover_fill(p.hover)
                        .child(text(title).font(ui(13.0, 400.0)).color(p.text_muted).truncate())
                }));
            }
        }
    }

    col()
        .key("left-sidebar")
        .w(ws.left_width)
        .h_full()
        .min_h(0.0)
        // The fill tints the material; where there is none (headless, other platforms) it is
        // the sidebar's colour.
        .fill(p.sidebar_tint)
        .system_material(SystemMaterial::Sidebar)
        .child(row().w_full().h(HEADER_HEIGHT).pl(TRAFFIC_LIGHTS).pr(8.0).center_y().window_drag().child(window_controls(s, p)))
        .child(col().key("sidebar-list").w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).child(list))
        .child(
            col().w_full().px(10.0).py(8.0).border_sides([1.0, 0.0, 0.0, 0.0], p.divider).child(nav_row(
                p,
                "nav-settings",
                &icons::SETTINGS,
                "Settings",
                false,
            )),
        )
}

/// The sidebar toggle and back and forward, next to the traffic lights: on top of the sidebar,
/// or at the start of the first tab bar while the sidebar is closed.
pub fn window_controls(s: &App, p: &Palette) -> El {
    let tab = s.ws.focused().current();
    let label = if s.ws.left_open { "Hide sidebar" } else { "Show sidebar" };
    let toggle = icon_button(p, "left-toggle", &icons::PANEL_LEFT, label, false)
        .on_press(|s: &mut App| s.ws.left_open = !s.ws.left_open);
    let back = icon_button(p, "back", &icons::CHEVRON_LEFT, "Navigate back", false);
    let back = if tab.back.is_empty() { back.opacity(0.4) } else { back.on_press(|s: &mut App| s.ws.go_back()) };
    let fwd = icon_button(p, "forward", &icons::CHEVRON_RIGHT, "Navigate forward", false);
    let fwd = if tab.forward.is_empty() { fwd.opacity(0.4) } else { fwd.on_press(|s: &mut App| s.ws.go_forward()) };
    row().gap(2.0).center_y().child(toggle).child(back).child(fwd)
}

/// A row of an icon and a label, filled while chosen.
pub fn nav_row(p: &Palette, key: &str, glyph: &'static Icon, label: &str, chosen: bool) -> El {
    let r = row()
        .key(key.to_owned())
        .w_full()
        .h(ROW)
        .px(8.0)
        .gap(10.0)
        .radius(8.0)
        .center_y()
        .label(label)
        .hover_fill(p.hover)
        .child(icon(glyph, 16.0).color(p.text_muted))
        .child(text(label.to_owned()).font(ui(13.0, 400.0)).color(p.text).truncate());
    if chosen { r.fill(p.sidebar_selected) } else { r }
}

/// A section's heading: a small muted title and a chevron that turns as it folds.
fn section(p: &Palette, key: &str, title: &str, open: bool) -> El {
    row()
        .key(key.to_owned())
        .w_full()
        .h(26.0)
        .mt(14.0)
        .px(8.0)
        .gap(4.0)
        .radius(6.0)
        .center_y()
        .label(title)
        .hover_group()
        .child(text(title.to_owned()).font(ui(12.0, 500.0)).color(p.text_muted).group_color(p.text))
        .child(
            icon(&icons::CHEVRON_DOWN, 12.0)
                .color(p.text_faint)
                .rotate(if open { 0.0 } else { -std::f32::consts::FRAC_PI_2 })
                .motion(rune::Spring::new(0.1, 0.0)),
        )
        .child(el().grow(1.0))
}
