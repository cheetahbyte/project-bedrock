//! The layout of the window as data: the sidebars and the tab groups side by side in the root,
//! like Obsidian's workspace. No UI code here.

use crate::vault::NoteId;

/// What a tab shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// "New tab".
    Empty,
    Note(NoteId),
    Graph,
}

/// One tab of a group, with its own history for back and forward.
#[derive(Clone, Debug)]
pub struct Tab {
    pub id: u64,
    pub view: View,
    pub back: Vec<View>,
    pub forward: Vec<View>,
}

impl Tab {
    /// Navigates the tab, keeping what it showed in its history.
    pub fn show(&mut self, view: View) {
        if self.view != view {
            self.back.push(self.view);
            self.forward.clear();
            self.view = view;
        }
    }

    pub fn go_back(&mut self) {
        if let Some(v) = self.back.pop() {
            self.forward.push(self.view);
            self.view = v;
        }
    }

    pub fn go_forward(&mut self) {
        if let Some(v) = self.forward.pop() {
            self.back.push(self.view);
            self.view = v;
        }
    }
}

/// A tab group: a pane of the root with its own tab bar.
#[derive(Clone, Debug)]
pub struct Group {
    pub id: u64,
    pub tabs: Vec<Tab>,
    pub active: usize,
    /// Share of the root's width, in parts of the sum of all groups' shares.
    pub share: f32,
}

impl Group {
    pub fn current(&self) -> &Tab {
        &self.tabs[self.active]
    }
    pub fn current_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }
}

pub struct Workspace {
    pub groups: Vec<Group>,
    pub focused: usize,
    pub left_open: bool,
    pub right_open: bool,
    pub left_width: f32,
    pub right_width: f32,
    pub right_view: usize,
    /// The note last shown in the focused group, which the sidebars and status bar follow while
    /// the graph has the focus.
    pub last_note: Option<NoteId>,
    next_id: u64,
}

pub const SIDEBAR_DEFAULT: f32 = 300.0;
/// The left sidebar is a narrower source list, as in Finder and Mail.
pub const LEFT_SIDEBAR_DEFAULT: f32 = 260.0;

impl Workspace {
    pub fn new() -> Workspace {
        let mut w = Workspace {
            groups: Vec::new(),
            focused: 0,
            left_open: true,
            right_open: false,
            left_width: LEFT_SIDEBAR_DEFAULT,
            right_width: SIDEBAR_DEFAULT,
            right_view: 0,
            last_note: None,
            next_id: 1,
        };
        let tab = w.tab(View::Empty);
        let id = w.id();
        w.groups.push(Group { id, tabs: vec![tab], active: 0, share: 1.0 });
        w
    }

    fn id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    fn tab(&mut self, view: View) -> Tab {
        Tab { id: self.id(), view, back: Vec::new(), forward: Vec::new() }
    }

    pub fn focused(&self) -> &Group {
        &self.groups[self.focused]
    }

    pub fn focused_mut(&mut self) -> &mut Group {
        &mut self.groups[self.focused]
    }

    /// Shows a view in the focused tab, or in a new tab after it.
    pub fn open(&mut self, view: View, new_tab: bool) {
        if new_tab {
            let tab = self.tab(view);
            let g = self.focused_mut();
            g.tabs.insert(g.active + 1, tab);
            g.active += 1;
        } else {
            self.focused_mut().current_mut().show(view);
        }
        self.note_shown();
    }

    pub fn new_tab(&mut self, group: usize) {
        self.focused = group;
        self.open(View::Empty, true);
    }

    pub fn activate(&mut self, group: usize, tab: usize) {
        self.focused = group;
        self.groups[group].active = tab;
        self.note_shown();
    }

    /// Closes a tab. A group whose last tab closes goes away, unless it is the only one, which
    /// keeps an empty tab.
    pub fn close_tab(&mut self, group: usize, tab: usize) {
        let g = &mut self.groups[group];
        g.tabs.remove(tab);
        if g.tabs.is_empty() {
            if self.groups.len() == 1 {
                let t = self.tab(View::Empty);
                let g = &mut self.groups[0];
                g.tabs.push(t);
                g.active = 0;
                return;
            }
            self.groups.remove(group);
            if self.focused >= group && self.focused > 0 {
                self.focused -= 1;
            }
            return;
        }
        if g.active >= tab && g.active > 0 {
            g.active -= 1;
        }
    }

    /// Closes every tab of a group but one.
    pub fn close_others(&mut self, group: usize, keep: usize) {
        let g = &mut self.groups[group];
        let t = g.tabs.swap_remove(keep);
        g.tabs = vec![t];
        g.active = 0;
    }

    /// Opens the group's current view in a new group to its right, as "Split right" does, and
    /// gives every group the same width.
    pub fn split_right(&mut self, group: usize) {
        let view = self.groups[group].current().view;
        let tab = self.tab(view);
        let id = self.id();
        self.groups.insert(group + 1, Group { id, tabs: vec![tab], active: 0, share: 1.0 });
        for g in &mut self.groups {
            g.share = 1.0;
        }
        self.focused = group + 1;
    }

    pub fn go_back(&mut self) {
        self.focused_mut().current_mut().go_back();
        self.note_shown();
    }

    pub fn go_forward(&mut self) {
        self.focused_mut().current_mut().go_forward();
        self.note_shown();
    }

    /// Remembers the note the focused tab shows, if it shows one.
    fn note_shown(&mut self) {
        if let View::Note(id) = self.focused().current().view {
            self.last_note = Some(id);
        }
    }

    /// The note the sidebars and the status bar follow.
    pub fn active_note(&self) -> Option<NoteId> {
        match self.focused().current().view {
            View::Note(id) => Some(id),
            _ => self.last_note,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_open_close_and_keep_history() {
        let mut w = Workspace::new();
        w.open(View::Note(1), false);
        w.open(View::Note(2), false);
        w.go_back();
        assert_eq!(w.focused().current().view, View::Note(1));
        w.go_forward();
        assert_eq!(w.focused().current().view, View::Note(2));
        w.new_tab(0);
        assert_eq!((w.focused().tabs.len(), w.focused().active), (2, 1));
        w.close_tab(0, 1);
        assert_eq!(w.focused().tabs.len(), 1);
        w.close_tab(0, 0);
        assert_eq!(w.focused().current().view, View::Empty, "the last group keeps an empty tab");
    }

    #[test]
    fn split_groups_close_when_empty() {
        let mut w = Workspace::new();
        w.open(View::Note(3), false);
        w.split_right(0);
        assert_eq!((w.groups.len(), w.focused), (2, 1));
        assert_eq!(w.focused().current().view, View::Note(3));
        w.close_tab(1, 0);
        assert_eq!((w.groups.len(), w.focused), (1, 0));
        assert_eq!(w.active_note(), Some(3));
    }
}
