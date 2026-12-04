//! Headless tests of the shell: the real view, layout and input, without a window.

use rune::{Env, Key, KeyEvent, Mods, Runtime};

use crate::App;
use crate::workspace::View;

fn runtime() -> Runtime<App> {
    let mut rt = crate::app().headless_runtime((1280.0, 800.0), Env { system_dark: true, scale: 2.0 });
    rt.frame(0.0);
    rt
}

fn click(rt: &mut Runtime<App>, key: &str) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element {key}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    // The press applies on the next frame; then land the layout's springs.
    rt.frame(1.0 / 60.0);
    rt.settle_all();
    rt.frame(1.0 / 60.0);
}

fn cmd(c: char) -> KeyEvent {
    KeyEvent { key: Key::Command(c), mods: Mods { cmd: true, ..Mods::default() } }
}

#[test]
fn explorer_opens_notes_and_back_returns() {
    let mut rt = runtime();
    click(&mut rt, "folder-Ideas");
    click(&mut rt, "file-Ideas/Roadmap.md");
    let roadmap = rt.state.vault.by_path("Ideas/Roadmap.md").unwrap();
    assert_eq!(rt.state.ws.focused().current().view, View::Note(roadmap));
    click(&mut rt, "back");
    assert_eq!(rt.state.ws.focused().current().view, View::Note(rt.state.vault.by_path("Welcome.md").unwrap()));
}

#[test]
fn shortcuts_open_and_close_tabs() {
    let mut rt = runtime();
    rt.key(cmd('t'));
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.ws.focused().tabs.len(), 2);
    rt.key(cmd('w'));
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.ws.focused().tabs.len(), 1);
}

#[test]
fn sidebar_toggles() {
    let mut rt = runtime();
    click(&mut rt, "left-toggle");
    assert!(!rt.state.ws.left_open);
    click(&mut rt, "left-toggle");
    assert!(rt.state.ws.left_open);
}

#[test]
fn typing_edits_the_note_and_return_breaks_the_line() {
    let mut rt = runtime();
    let gid = rt.state.ws.focused().id;
    click(&mut rt, &format!("editor-{gid}"));
    rt.key(KeyEvent { key: Key::Text("Hi".into()), mods: Mods::default() });
    rt.key(KeyEvent { key: Key::Enter, mods: Mods::default() });
    rt.frame(1.0 / 60.0);
    let welcome = rt.state.vault.by_path("Welcome.md").unwrap();
    let text = rt.state.vault.notes[welcome].text();
    assert!(text.contains("Hi\n"), "typed text lands in the note's Markdown: {text:?}");
}
