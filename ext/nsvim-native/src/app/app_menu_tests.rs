use std::path::PathBuf;

use crate::app::App;
use crate::app::app_menu::Entry;
use crate::app::fx::Tx;

fn app() -> App {
    App::new(crate::config::Config::default(), PathBuf::from("/p"), false, None)
}

fn ids(entries: &[Entry], out: &mut Vec<String>) {
    for e in entries {
        match e {
            Entry::Menu(_, items) => ids(items, out),
            Entry::Item { id, .. } | Entry::Check { id, .. } => out.push(id.clone()),
            Entry::Quit | Entry::Hide(..) | Entry::HideOthers | Entry::ShowAll | Entry::About | Entry::Window(_) | Entry::Separator => {}
        }
    }
}

/// Linux and Windows hide the menu bar, so the palette must run every item of the menu.
#[test]
fn every_menu_item_is_a_palette_command() {
    let app = app();
    for mac in [false, true] {
        let mut all = Vec::new();
        ids(&app.app_menu(&[PathBuf::from("/work/a")], mac), &mut all);
        for id in all {
            if id == "cmd:palette" || id == "none" || id.starts_with("recent:") {
                continue;
            }
            let cmd = id.strip_prefix("cmd:").or_else(|| id.strip_prefix("edit:")).unwrap_or(&id);
            assert!(crate::app::palette::COMMANDS.iter().any(|c| c.id == cmd), "{id} is in the menu but not in the palette");
        }
    }
}

#[test]
fn open_recent_lists_the_recent_projects() {
    let app = app();
    let menus = app.app_menu(&[PathBuf::from("/work/a"), PathBuf::from("/work/b")], false);
    let Some(Entry::Menu(_, file)) = menus.iter().find(|m| matches!(m, Entry::Menu(t, _) if t == "File")) else { panic!() };
    let Some(Entry::Menu(_, recent)) = file.iter().find(|m| matches!(m, Entry::Menu(t, _) if t == "Open Recent")) else { panic!() };
    assert_eq!(
        recent,
        &vec![
            Entry::Item { id: "recent:/work/a".into(), label: "/work/a".into(), key: None, enabled: true },
            Entry::Item { id: "recent:/work/b".into(), label: "/work/b".into(), key: None, enabled: true }
        ]
    );
    let empty = app.app_menu(&[], false);
    let mut all = Vec::new();
    ids(&empty, &mut all);
    assert!(all.contains(&"none".to_string()));
}

#[test]
fn the_palette_item_opens_the_palette() {
    let mut app = app();
    let mut tx = Tx::new();
    app.app_menu_pick("cmd:palette", &mut tx);
    assert!(matches!(&app.overlay, crate::app::Overlay::Pick(p) if p.kind == crate::app::picker::PickKind::Commands));
}

fn close_window(menus: &[Entry]) -> Option<Entry> {
    let Some(Entry::Menu(_, file)) = menus.iter().find(|m| matches!(m, Entry::Menu(t, _) if t == "File")) else { panic!() };
    file.iter().find(|e| matches!(e, Entry::Hide(l, _) if l == "Close Window")).cloned()
}

#[test]
fn on_a_mac_cmd_w_hides_the_app_and_does_not_quit_it() {
    let mut app = app();
    app.ed.keymap = editor::editor::Keymap::Vim;
    assert_eq!(close_window(&app.app_menu(&[], true)), Some(Entry::Hide("Close Window".into(), Some("mod+w".into()))));
    let Some(Entry::Menu(_, first)) = app.app_menu(&[], true).into_iter().next() else { panic!() };
    assert!(first.contains(&Entry::Hide("Hide NsVim".into(), None)) && first.contains(&Entry::Quit));
    // Off a Mac there is no Hide, and Ctrl W stays Vim's window key.
    assert_eq!(close_window(&app.app_menu(&[], false)), None);
}

#[test]
fn close_window_leaves_cmd_w_to_the_classic_keymap_and_settings() {
    let mut app = app();
    app.ed.keymap = editor::editor::Keymap::Classic;
    assert_eq!(app.close_window_key(), "mod+shift+w", "the classic keymap closes the tab with ⌘ W");
    app.ed.keymap = editor::editor::Keymap::Vim;
    assert_eq!(app.close_window_key(), "mod+w");
    app.on_settings = true;
    assert_eq!(app.close_window_key(), "mod+shift+w", "⌘ W closes Settings");
}

/// The check marks of View follow the state, however it changed.
#[test]
fn view_checks_the_items_that_are_on() {
    let mut app = app();
    let checks = |app: &App| {
        let menus = app.app_menu(&[], false);
        let Some(Entry::Menu(_, view)) = menus.iter().find(|m| matches!(m, Entry::Menu(t, _) if t == "View")) else { panic!() };
        view.iter()
            .filter_map(|e| match e {
                Entry::Check { label, on, .. } => Some((label.clone(), *on)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    app.tree.show = false;
    app.cfg.editor.wrap = false;
    app.blame = false;
    assert_eq!(checks(&app), vec![("File Tree".into(), false), ("Soft Wrap".into(), false), ("Line Blame".into(), false)]);
    let before = app.app_menu_state();
    let mut tx = Tx::new();
    app.app_menu_pick("cmd:tree", &mut tx);
    app.run_command("wrap", &mut tx);
    app.run_command("git-blame", &mut tx);
    assert_eq!(checks(&app), vec![("File Tree".into(), true), ("Soft Wrap".into(), true), ("Line Blame".into(), true)]);
    assert_ne!(app.app_menu_state(), before, "the menu bar is made again");
}

/// Every item and its shortcut, menu by menu.
fn items(menus: &[Entry]) -> Vec<(String, Option<&'static str>, bool)> {
    let mut out = Vec::new();
    for m in menus {
        match m {
            Entry::Menu(_, items) => out.extend(self::items(items)),
            Entry::Item { label, key, enabled, .. } => out.push((label.clone(), *key, *enabled)),
            Entry::Check { label, key, .. } => out.push((label.clone(), *key, true)),
            _ => {}
        }
    }
    out
}

fn key_of(menus: &[Entry], label: &str) -> Option<&'static str> {
    items(menus).into_iter().find(|i| i.0 == label).unwrap_or_else(|| panic!("no item {label}")).1
}

/// Each shortcut is one the platform's menus take, and no two items share one.
#[test]
fn the_shortcuts_parse_and_differ() {
    let mut app = app();
    for keymap in [editor::editor::Keymap::Vim, editor::editor::Keymap::Classic] {
        app.ed.keymap = keymap;
        for mac in [false, true] {
            let mut seen = Vec::new();
            for (label, key, _) in items(&app.app_menu(&[], mac)) {
                let Some(key) = key else { continue };
                let parsed = nsh_core::desktop::Shortcut::parse(key, mac).unwrap_or_else(|e| panic!("{label}: {key}: {e:?}"));
                assert!(!seen.contains(&parsed), "{label} shares {key} ({keymap:?}, mac {mac})");
                seen.push(parsed);
            }
        }
    }
}

/// The menu shows the keys of the active keymap: the Neovim keymap takes the `⌘` shortcuts on
/// macOS, and keeps Control for Vim elsewhere.
#[test]
fn the_shortcuts_follow_the_keymap_and_the_platform() {
    let mut app = app();
    app.ed.keymap = editor::editor::Keymap::Classic;
    let classic_mac = app.app_menu(&[], true);
    let classic = app.app_menu(&[], false);
    assert_eq!(key_of(&classic_mac, "Save"), Some("mod+s"));
    assert_eq!(key_of(&classic_mac, "Close Tab"), Some("mod+w"));
    assert_eq!(key_of(&classic_mac, "Go to Line…"), Some("mod+l"));
    assert_eq!(key_of(&classic, "Go to Line…"), Some("ctrl+g"));
    assert_eq!(key_of(&classic, "Back"), Some("ctrl+alt+-"));
    assert_eq!(key_of(&classic_mac, "Settings…"), Some("mod+,"));
    app.ed.keymap = editor::editor::Keymap::Vim;
    let vim_mac = app.app_menu(&[], true);
    let vim = app.app_menu(&[], false);
    assert_eq!(key_of(&vim_mac, "Save"), Some("mod+s"));
    assert_eq!(key_of(&vim_mac, "Close Tab"), None, "⌘ W is Close Window in the Neovim keymap");
    assert_eq!(key_of(&vim, "Save"), None, "Ctrl S stays Vim's");
    assert_eq!(key_of(&vim, "Command Palette…"), Some("mod+shift+p"));
    assert_eq!(key_of(&vim, "Keyboard Shortcuts…"), Some("f1"));
    assert_eq!(crate::exports::shortcut_label(key_of(&classic, "Find in Project…")), "Ctrl+Shift+F");
}

/// An item that acts on a file is disabled with no file open, and enabled with one.
#[test]
fn file_items_are_disabled_with_no_file() {
    let app = app();
    assert!(!app.ed.has_doc());
    let all = items(&app.app_menu(&[], true));
    let enabled = |label: &str| all.iter().find(|i| i.0 == label).unwrap().2;
    for label in ["Save", "Undo", "Copy", "Toggle Comment", "Find…", "Go to Line…", "Format Document", "Close Tab"] {
        assert!(!enabled(label), "{label} is enabled with no file");
    }
    for label in ["New File", "Open Project…", "Find File…", "Settings…", "Command Palette…", "Keyboard Shortcuts…"] {
        assert!(enabled(label), "{label} is disabled with no file");
    }
}

/// The Mac's menu bar has About, Enter Full Screen and a Window menu before Help.
#[test]
fn the_mac_menu_bar_has_the_standard_menus() {
    use nsh_core::desktop::MenuRole;
    let app = app();
    let menus = app.app_menu(&[], true);
    let names: Vec<_> = menus.iter().filter_map(|m| if let Entry::Menu(n, _) = m { Some(n.as_str()) } else { None }).collect();
    assert_eq!(names, ["NsVim", "File", "Edit", "View", "Go", "Window", "Help"]);
    let Entry::Menu(_, first) = &menus[0] else { panic!() };
    assert_eq!(first[0], Entry::About);
    let Entry::Menu(_, view) = &menus[3] else { panic!() };
    assert_eq!(view.last(), Some(&Entry::Window(MenuRole::ToggleFullScreen)));
    let Entry::Menu(_, window) = &menus[5] else { panic!() };
    assert_eq!(window, &vec![Entry::Window(MenuRole::Minimize), Entry::Window(MenuRole::Zoom)]);
    let names: Vec<_> =
        app.app_menu(&[], false).iter().filter_map(|m| if let Entry::Menu(n, _) = m { Some(n.clone()) } else { None }).collect();
    assert_eq!(names, crate::app::app_menu::MENUS);
}

/// Help opens the web site and the issue tracker in the browser.
#[test]
fn help_opens_the_website_and_the_issues() {
    let mut app = app();
    let mut tx = Tx::new();
    app.app_menu_pick("cmd:website", &mut tx);
    app.app_menu_pick("cmd:report-issue", &mut tx);
    let urls: Vec<_> =
        tx.effects.iter().filter_map(|e| if let crate::app::fx::Effect::OpenUrl(u) = e { Some(u.as_str()) } else { None }).collect();
    assert_eq!(urls, [crate::app::app_menu::WEBSITE, crate::app::app_menu::ISSUES]);
}

/// The editor view captures `⌘ W`, so the key hides the app itself, as Close Window does.
#[cfg(target_os = "macos")]
#[test]
fn the_close_window_key_hides_the_app() {
    use editor::editor::{KeyCode, KeyInput};
    let cmd_w = |shift| KeyInput { code: KeyCode::Char('w'), ctrl: false, alt: false, shift, cmd: true };
    let hides = |app: &mut App, k| {
        let mut tx = Tx::new();
        app.key(k, &mut tx);
        tx.effects.iter().any(|e| matches!(e, crate::app::fx::Effect::HideApp))
    };
    let mut app = app();
    app.ed.keymap = editor::editor::Keymap::Vim;
    assert!(hides(&mut app, cmd_w(false)));
    assert!(!hides(&mut app, cmd_w(true)));
    app.ed.keymap = editor::editor::Keymap::Classic;
    assert!(!hides(&mut app, cmd_w(false)), "the classic keymap closes the tab with ⌘ W");
    assert!(hides(&mut app, cmd_w(true)));
}
