//! When the pointer over the text is the I-beam: the modes and states in which a press acts on the text.

use std::path::PathBuf;

use editor::buffer::Buffer;
use editor::editor::{Doc, Keymap, Mode, VisualKind};

use super::App;

fn app(keymap: Keymap) -> App {
    let cfg = toml::from_str("[ipc]\nenabled = false\n").unwrap();
    let mut a = App::new(cfg, PathBuf::from("/project"), false, None);
    a.screen = super::Screen::Editor;
    a.ed.keymap = keymap;
    a.ed.mode = if keymap == Keymap::Vim { Mode::Normal } else { Mode::Insert };
    a.ed.docs.push(Doc::new(Buffer::from_str("one\ntwo\n")));
    a.ed.active = 0;
    a
}

#[test]
fn the_text_takes_presses_in_normal_insert_and_visual_mode() {
    let mut a = app(Keymap::Vim);
    for mode in
        [Mode::Normal, Mode::Insert, Mode::Visual(VisualKind::Char), Mode::Visual(VisualKind::Line), Mode::Visual(VisualKind::Block)]
    {
        a.ed.mode = mode;
        assert!(a.text_takes_presses(), "{mode:?}: the I-beam");
    }
    assert!(app(Keymap::Classic).text_takes_presses(), "the classic keymap: the I-beam");
}

#[test]
fn the_command_line_takes_the_keys_and_the_text_shows_the_arrow() {
    let mut a = app(Keymap::Vim);
    a.ed.mode = Mode::Command;
    assert!(!a.text_takes_presses());
}

#[test]
fn no_file_settings_or_a_mouse_with_no_press_actions_show_the_arrow() {
    let mut a = app(Keymap::Vim);
    a.on_settings = true;
    assert!(!a.text_takes_presses(), "the settings screen");

    let mut a = app(Keymap::Vim);
    a.ed.docs.clear();
    assert!(!a.text_takes_presses(), "no file open");

    let mut a = app(Keymap::Vim);
    a.cfg.mouse.enabled = false;
    assert!(!a.text_takes_presses(), "mouse.enabled off");

    let mut a = app(Keymap::Vim);
    (a.cfg.mouse.click, a.cfg.mouse.drag, a.cfg.mouse.double_click) = (false, false, false);
    assert!(!a.text_takes_presses(), "no click, drag or double-click");
    a.cfg.mouse.drag = true;
    assert!(a.text_takes_presses(), "a drag still selects");
}
