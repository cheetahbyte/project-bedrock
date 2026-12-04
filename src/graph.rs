//! The graph view's model: nodes for notes and unresolved link targets, a force simulation,
//! and the camera. Drawing and input live in `graph_view`.

use crate::vault::{NoteId, Vault, link_targets};

pub struct Node {
    /// The note's path, or the link target as written when unresolved.
    pub key: String,
    pub label: String,
    pub note: Option<NoteId>,
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    pub links: usize,
    pub pinned: bool,
}

impl Node {
    /// Obsidian's node size in world units: 8 to 30 by the links.
    pub fn radius(&self) -> f32 {
        (3.0 * ((self.links + 1) as f32).sqrt()).clamp(8.0, 30.0)
    }
}

pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<(usize, usize)>,
    /// The simulation's heat; it stops below `ALPHA_MIN`.
    pub alpha: f32,
    pub zoom: f32,
    /// The world point at the centre of the view.
    pub pan: [f32; 2],
    pub hover: Option<usize>,
    pub drag: Option<usize>,
    /// The view's last laid-out size, for input that carries none (wheel, pinch).
    pub view_size: [f32; 2],
    signature: String,
    seed: u32,
}

pub const ALPHA_MIN: f32 = 0.002;

impl Graph {
    pub fn new() -> Graph {
        Graph {
            nodes: Vec::new(),
            edges: Vec::new(),
            alpha: 0.0,
            zoom: 0.7,
            pan: [0.0, 0.0],
            hover: None,
            drag: None,
            view_size: [800.0, 600.0],
            signature: String::new(),
            seed: 0x9e37_79b9,
        }
    }

    /// A small deterministic PRNG in [0, 1), so headless snapshots are stable.
    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn running(&self) -> bool {
        self.alpha >= ALPHA_MIN
    }

    /// Rebuilds the nodes and edges when the vault's links change, keeping the positions of
    /// nodes that stay.
    pub fn sync(&mut self, v: &Vault) {
        let mut sig = String::new();
        let mut links = Vec::new();
        for n in &v.notes {
            sig.push_str(&n.path);
            for t in link_targets(n.text()) {
                let to = v.find(&t).map_or(t.clone(), |id| v.notes[id].path.clone());
                sig.push('>');
                sig.push_str(&to);
                links.push((n.path.clone(), to, t));
            }
            sig.push('\n');
        }
        if sig == self.signature {
            return;
        }
        self.signature = sig;

        let mut old: Vec<Node> = std::mem::take(&mut self.nodes);
        let mut take_or_new = |g: &mut Graph, key: &str, label: &str, note| {
            if let Some(i) = old.iter().position(|n| n.key == key) {
                let mut n = old.swap_remove(i);
                (n.label, n.note, n.links) = (label.into(), note, 0);
                return n;
            }
            let a = g.random() * std::f32::consts::TAU;
            let r = 60.0 + g.random() * 60.0;
            Node { key: key.into(), label: label.into(), note, x: r * a.cos(), y: r * a.sin(), vx: 0.0, vy: 0.0, links: 0, pinned: false }
        };
        let mut nodes: Vec<Node> = Vec::new();
        for (id, n) in v.notes.iter().enumerate() {
            let node = take_or_new(self, &n.path, n.name(), Some(id));
            nodes.push(node);
        }
        self.edges.clear();
        for (from, to, label) in links {
            let b = match nodes.iter().position(|n| n.key == to) {
                Some(b) => b,
                None => {
                    let node = take_or_new(self, &to, &label, None);
                    nodes.push(node);
                    nodes.len() - 1
                }
            };
            let a = nodes.iter().position(|n| n.key == from).expect("every note is a node");
            if a != b {
                self.edges.push((a, b));
                nodes[a].links += 1;
                nodes[b].links += 1;
            }
        }
        self.nodes = nodes;
        self.hover = None;
        self.drag = None;
        self.alpha = 1.0;
    }

    /// Advances the simulation one step: nodes repel, links pull, gravity centres.
    pub fn step(&mut self) {
        if !self.running() {
            return;
        }
        const REPEL: f32 = 12000.0;
        const LINK_LEN: f32 = 150.0;
        const LINK_PULL: f32 = 0.06;
        const GRAVITY: f32 = 0.015;
        const FRICTION: f32 = 0.6;
        let alpha = self.alpha;
        let n = self.nodes.len();
        for i in 0..n {
            for j in i + 1..n {
                let (mut dx, mut dy) = (self.nodes[j].x - self.nodes[i].x, self.nodes[j].y - self.nodes[i].y);
                let mut d2 = dx * dx + dy * dy;
                if d2 < 1.0 {
                    (dx, dy, d2) = (self.random() - 0.5, self.random() - 0.5, 1.0);
                }
                let f = REPEL / d2 * alpha;
                let d = d2.sqrt();
                let (fx, fy) = (dx / d * f, dy / d * f);
                self.nodes[i].vx -= fx;
                self.nodes[i].vy -= fy;
                self.nodes[j].vx += fx;
                self.nodes[j].vy += fy;
            }
        }
        for &(a, b) in &self.edges {
            let (dx, dy) = (self.nodes[b].x - self.nodes[a].x, self.nodes[b].y - self.nodes[a].y);
            let d = (dx * dx + dy * dy).sqrt() + 0.01;
            let f = (d - LINK_LEN) * LINK_PULL * alpha;
            let (fx, fy) = (dx / d * f, dy / d * f);
            self.nodes[a].vx += fx;
            self.nodes[a].vy += fy;
            self.nodes[b].vx -= fx;
            self.nodes[b].vy -= fy;
        }
        for node in &mut self.nodes {
            node.vx -= node.x * GRAVITY * alpha;
            node.vy -= node.y * GRAVITY * alpha;
            if node.pinned {
                (node.vx, node.vy) = (0.0, 0.0);
                continue;
            }
            node.vx *= FRICTION;
            node.vy *= FRICTION;
            node.x += node.vx;
            node.y += node.vy;
        }
        self.alpha *= 0.985;
    }

    /// Settles the layout at once, as for a snapshot.
    pub fn settle(&mut self) {
        while self.running() {
            self.step();
        }
    }

    /// A point of the view (relative to its top left, of size `w`×`h`) in world units.
    pub fn to_world(&self, x: f32, y: f32, w: f32, h: f32) -> [f32; 2] {
        [(x - w / 2.0) / self.zoom + self.pan[0], (y - h / 2.0) / self.zoom + self.pan[1]]
    }

    /// A world point in the view.
    pub fn to_view(&self, wx: f32, wy: f32, w: f32, h: f32) -> [f32; 2] {
        [w / 2.0 + (wx - self.pan[0]) * self.zoom, h / 2.0 + (wy - self.pan[1]) * self.zoom]
    }

    /// The node's radius on screen, which grows with the square root of the zoom.
    pub fn screen_radius(&self, i: usize) -> f32 {
        self.nodes[i].radius() * self.zoom.sqrt()
    }

    /// The node under a point of the view.
    pub fn hit(&self, x: f32, y: f32, w: f32, h: f32) -> Option<usize> {
        (0..self.nodes.len()).rev().find(|&i| {
            let [sx, sy] = self.to_view(self.nodes[i].x, self.nodes[i].y, w, h);
            let r = self.screen_radius(i) + 4.0;
            (x - sx).powi(2) + (y - sy).powi(2) <= r * r
        })
    }

    /// Zooms by `factor` around a point of the view, keeping it still.
    pub fn zoom_at(&mut self, factor: f32, x: f32, y: f32, w: f32, h: f32) {
        let [wx, wy] = self.to_world(x, y, w, h);
        self.zoom = (self.zoom * factor).clamp(0.1, 8.0);
        self.pan = [wx - (x - w / 2.0) / self.zoom, wy - (y - h / 2.0) / self.zoom];
    }

    /// Whether node `i` is the hovered one or linked to it (everything is, with no hover).
    pub fn related(&self, i: usize) -> bool {
        match self.hover {
            None => true,
            Some(h) => h == i || self.edges.iter().any(|&(a, b)| (a == h && b == i) || (b == h && a == i)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_has_notes_and_one_unresolved_target() {
        let v = Vault::mock();
        let mut g = Graph::new();
        g.sync(&v);
        let unresolved: Vec<_> = g.nodes.iter().filter(|n| n.note.is_none()).map(|n| n.label.as_str()).collect();
        assert_eq!(unresolved, ["create a link"]);
        assert_eq!(g.nodes.len(), v.notes.len() + 1);
        assert!(!g.edges.is_empty());
        g.settle();
        assert!(!g.running());
    }
}
