//! The graph view: the vault's links drawn as a force-directed graph. Drag a node to move it,
//! drag the background to pan, scroll or pinch to zoom, click a node to open its note.

use rune::{Cx, El, LineCap, Phase, Shape, Tx, canvas, col, text};

use crate::theme::{Palette, icon_button, ui};
use crate::workspace::View;
use crate::{App, icons};

pub fn graph_view(s: &App, cx: &mut Cx<App>, p: &Palette, gid: u64) -> El {
    let g = &s.graph;
    let key = format!("graph-{gid}");
    let [w, h] = cx.layout_size(&key).unwrap_or([800.0, 600.0]);
    let active = s.ws.active_note();

    let mut shape = Shape::new();
    for &(a, b) in &g.edges {
        let pa = g.to_view(g.nodes[a].x, g.nodes[a].y, w, h);
        let pb = g.to_view(g.nodes[b].x, g.nodes[b].y, w, h);
        let ink = match g.hover {
            Some(hv) if hv == a || hv == b => p.accent,
            Some(_) => p.graph_line.alpha(0.2),
            None => p.graph_line,
        };
        shape = shape.line(pa, pb, 1.0, LineCap::Butt, ink);
    }
    // Labels fade in with the zoom, as Obsidian's do.
    let text_alpha = (g.zoom.log2() + 1.0).clamp(0.0, 1.0);
    let mut labels = Vec::new();
    for (i, n) in g.nodes.iter().enumerate() {
        let [x, y] = g.to_view(n.x, n.y, w, h);
        let r = g.screen_radius(i);
        let dim = !g.related(i);
        let mut ink = if n.note.is_none() { p.graph_unresolved.alpha(0.5) } else { p.graph_node };
        if dim {
            ink = ink.alpha(ink.a * 0.3);
        }
        if g.hover == Some(i) || (n.note.is_some() && n.note == active) {
            ink = p.graph_focused;
        }
        shape = shape.rounded_rect([x - r, y - r, 2.0 * r, 2.0 * r], r, ink);
        if text_alpha > 0.0 {
            let size = (14.0 + n.radius() / 4.0) * g.zoom.min(1.2);
            let alpha = if dim { text_alpha * 0.3 } else { text_alpha };
            // Centred under the node: a box as wide as the view, its text centred in it.
            labels.push(
                col()
                    .absolute(x - 150.0, y + r + 4.0)
                    .w(300.0)
                    .items_center()
                    .child(text(n.label.clone()).font(ui(size, 400.0)).color(p.text.alpha(alpha))),
            );
        }
    }

    col()
        .key(key)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .clip_soft(0.0)
        .fill(p.bg_primary)
        .on_layout(|s: &mut App, r: [f32; 4]| s.graph.view_size = [r[2], r[3]])
        .child(canvas(shape).absolute(0.0, 0.0).size(w, h))
        .children(labels)
        .child(
            // The closed controls panel: its buttons in the top right.
            col()
                .pin(None, Some(12.0), Some(12.0), None)
                .padding(6.0)
                .gap(4.0)
                .radius(8.0)
                .fill(p.bg_primary)
                .child(icon_button(p, "graph-settings", &icons::SETTINGS, "Open graph settings", false))
                .child(icon_button(p, "graph-animate", &icons::WAND, "Animate", false).on_press(|s: &mut App| s.graph.alpha = 1.0)),
        )
        .on_pointer_move_local(|s: &mut App, e: rune::PointerEvent, tx: &mut Tx| {
            if s.graph.drag.is_none() {
                let hover = s.graph.hit(e.x, e.y, e.w, e.h);
                if hover != s.graph.hover {
                    s.graph.hover = hover;
                    tx.request_poll();
                }
            }
        })
        .on_hover_change(|s: &mut App, inside: bool, _: &mut Tx| {
            if !inside {
                s.graph.hover = None;
            }
        })
        .on_drag(move |s: &mut App, d: &mut rune::Drag, tx: &mut Tx| {
            let g = &mut s.graph;
            match d.phase {
                Phase::Down => {
                    g.drag = g.hit(d.x, d.y, d.w, d.h);
                    match g.drag {
                        Some(i) => g.nodes[i].pinned = true,
                        None => d.set_data_xy(g.pan),
                    }
                }
                Phase::Move => match g.drag {
                    Some(i) => {
                        [g.nodes[i].x, g.nodes[i].y] = g.to_world(d.x, d.y, d.w, d.h);
                        g.alpha = g.alpha.max(0.3);
                        tx.request_poll();
                    }
                    None => {
                        let [px, py] = d.data_xy();
                        g.pan = [px - d.dx / g.zoom, py - d.dy / g.zoom];
                    }
                },
                Phase::Up => {
                    if let Some(i) = g.drag.take() {
                        g.nodes[i].pinned = false;
                        let still = d.dx.abs() < 3.0 && d.dy.abs() < 3.0;
                        if still && !d.cancelled() {
                            if let Some(note) = g.nodes[i].note {
                                s.ws.open(View::Note(note), false);
                            }
                        }
                    }
                }
            }
        })
        .on_wheel(|s: &mut App, e: rune::WheelEvent, _: &mut Tx| {
            let [w, h] = s.graph_size();
            s.graph.zoom_at((-e.dy / 300.0).exp(), e.x, e.y, w, h);
            true
        })
        .on_magnify(|s: &mut App, e: rune::MagnifyEvent, _: &mut Tx| {
            let [w, h] = s.graph_size();
            s.graph.zoom_at(1.0 + e.delta, e.x, e.y, w, h);
            true
        })
}

impl App {
    /// The graph view's last laid-out size, for input that carries no element size.
    fn graph_size(&self) -> [f32; 2] {
        self.graph.view_size
    }
}
