//! The left sidebar: Obsidian's simple layout on the system's translucent sidebar material. The
//! window controls on top, a few actions, the vault's file tree, and the vault at the bottom.

use rune::{El, Icon, ScrollSpec, SystemMaterial, col, icon, row, text};

use crate::theme::{HEADER_HEIGHT, Palette, TRAFFIC_LIGHTS, icon_button, ui};
use crate::workspace::View;
use crate::{App, explorer, icons};

pub fn sidebar(s: &App, p: &Palette) -> El {
    let ws = &s.ws;
    let current = ws.focused().current().view;
    let daily = s.vault.by_path("Daily/2026-12-04.md");

    let actions = col()
        .w_full()
        .px(8.0)
        .pb(8.0)
        .gap(1.0)
        .child(nav_row(p, "nav-new-tab", &icons::PLUS, "New tab", false).on_press(|s: &mut App| s.ws.new_tab(s.ws.focused)))
        .child(nav_row(p, "nav-graph", &icons::GRAPH, "Graph view", current == View::Graph).on_press(|s: &mut App| {
            let new_tab = s.ws.focused().current().view != View::Empty;
            s.ws.open(View::Graph, new_tab);
        }))
        .child(
            nav_row(p, "nav-daily", &icons::DAILY, "Today's note", daily.is_some_and(|d| current == View::Note(d))).on_press(
                |s: &mut App| {
                    if let Some(id) = s.vault.by_path("Daily/2026-12-04.md") {
                        s.ws.open(View::Note(id), false);
                    }
                },
            ),
        );

    let vault = row()
        .w_full()
        .px(12.0)
        .py(8.0)
        .gap(4.0)
        .center_y()
        .border_sides([1.0, 0.0, 0.0, 0.0], p.divider)
        .child(text(s.vault.name.clone()).font(ui(13.0, 500.0)).color(p.text).truncate().grow(1.0))
        .child(icon_button(p, "settings", &icons::SETTINGS, "Settings", false));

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
        .child(actions)
        .child(
            col()
                .key("sidebar-list")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(col().w_full().px(8.0).pt(2.0).pb(16.0).children(explorer::file_rows(s, p))),
        )
        .child(vault)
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

/// An action: an icon and a label, filled while what it opens shows. Its icon sits where the
/// tree's chevrons do, so the labels line up with the notes below.
fn nav_row(p: &Palette, key: &str, glyph: &'static Icon, label: &str, chosen: bool) -> El {
    let r = row()
        .key(key.to_owned())
        .w_full()
        .h(28.0)
        .pl(2.0)
        .pr(8.0)
        .gap(6.0)
        .radius(6.0)
        .center_y()
        .label(label)
        .hover_group()
        .hover_fill(p.hover)
        .child(icon(glyph, 16.0).color(p.text_muted).group_color(p.text))
        .child(text(label.to_owned()).font(ui(13.0, 400.0)).color(if chosen { p.text } else { p.text_muted }).group_color(p.text).truncate());
    if chosen { r.fill(p.sidebar_selected) } else { r }
}
