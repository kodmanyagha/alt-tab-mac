// SPDX-License-Identifier: GPL-3.0-or-later

use objc2::rc::Retained;
use objc2::runtime::Sel;
use objc2::{MainThreadMarker, sel};
use objc2_app_kit::{NSMenu, NSMenuItem};
use objc2_foundation::NSString;

use super::status_menu::{MenuTarget, menu_item};
use crate::i18n::{Key, t};

/// The menu bar menus shown while the app is in the Dock (a settings or setup window is open). Copy, close and
/// minimize go to the focused window through the responder chain, so they have no target.
pub fn build_main_menu(mtm: MainThreadMarker, target: &MenuTarget) -> Retained<NSMenu> {
    let bar = NSMenu::new(mtm);
    bar.addItem(&top_level(mtm, "Alt Tab Mac", &app_menu(mtm, target)));
    bar.addItem(&top_level(mtm, t(Key::MenuEdit), &edit_menu(mtm)));
    bar.addItem(&top_level(mtm, t(Key::MenuWindow), &window_menu(mtm)));
    bar
}

fn app_menu(mtm: MainThreadMarker, target: &MenuTarget) -> Retained<NSMenu> {
    let menu = NSMenu::new(mtm);
    menu.addItem(&menu_item(mtm, t(Key::MenuSettings), ",", Some(sel!(openSettings:)), Some(target)));
    menu.addItem(&menu_item(mtm, t(Key::MenuPermissions), "", Some(sel!(openPermissions:)), Some(target)));
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    menu.addItem(&menu_item(mtm, t(Key::MenuQuit), "q", Some(sel!(terminate:)), None));
    menu
}

fn edit_menu(mtm: MainThreadMarker) -> Retained<NSMenu> {
    responder_menu(
        mtm,
        t(Key::MenuEdit),
        &[(Key::MenuCopy, "c", sel!(copy:)), (Key::MenuSelectAll, "a", sel!(selectAll:))],
    )
}

fn window_menu(mtm: MainThreadMarker) -> Retained<NSMenu> {
    let items = [(Key::MenuMinimize, "m", sel!(performMiniaturize:)), (Key::MenuClose, "w", sel!(performClose:))];
    responder_menu(mtm, t(Key::MenuWindow), &items)
}

fn responder_menu(mtm: MainThreadMarker, title: &str, items: &[(Key, &str, Sel)]) -> Retained<NSMenu> {
    use objc2::MainThreadOnly;

    let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(title));
    for &(key, shortcut, action) in items {
        menu.addItem(&menu_item(mtm, t(key), shortcut, Some(action), None));
    }
    menu
}

fn top_level(mtm: MainThreadMarker, title: &str, submenu: &NSMenu) -> Retained<NSMenuItem> {
    let item = menu_item(mtm, title, "", None, None);
    item.setSubmenu(Some(submenu));
    item
}
