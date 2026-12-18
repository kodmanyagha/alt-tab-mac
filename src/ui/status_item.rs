// SPDX-License-Identifier: GPL-3.0-or-later

use std::cell::RefCell;

use dispatch2::DispatchQueue;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSStatusBar, NSStatusItem};

use super::main_menu::build_main_menu;
use super::status_icon::status_icon;
use super::status_menu::{MenuTarget, build_menu};

const VARIABLE_LENGTH: f64 = -1.0;

struct StatusItem {
    item: Retained<NSStatusItem>,
    target: Retained<MenuTarget>,
}

thread_local! {
    static STATUS_ITEM: RefCell<Option<StatusItem>> = const { RefCell::new(None) };
}

pub fn install(mtm: MainThreadMarker) {
    let target = MenuTarget::new(mtm);
    let item = NSStatusBar::systemStatusBar().statusItemWithLength(VARIABLE_LENGTH);
    if let Some(button) = item.button(mtm) {
        button.setImage(Some(&status_icon()));
    }
    item.setMenu(Some(&build_menu(mtm, &target)));
    install_main_menu(mtm, &target);
    STATUS_ITEM.set(Some(StatusItem { item, target }));
}

/// Rebuilds the menu with the new texts when the language changes.
pub fn rebuild_menu(mtm: MainThreadMarker) {
    STATUS_ITEM.with_borrow(|s| {
        if let Some(s) = s {
            s.item.setMenu(Some(&build_menu(mtm, &s.target)));
            install_main_menu(mtm, &s.target);
        }
    });
}

/// Rebuilds the menu once the current main-thread work is done, so it reads the settings after they are applied.
pub fn rebuild_menu_later() {
    DispatchQueue::main().exec_async(|| {
        if let Some(mtm) = MainThreadMarker::new() {
            rebuild_menu(mtm);
        }
    });
}

pub fn set_visible(visible: bool) {
    STATUS_ITEM.with_borrow(|s| {
        if let Some(s) = s {
            s.item.setVisible(visible);
        }
    });
}

fn install_main_menu(mtm: MainThreadMarker, target: &MenuTarget) {
    NSApplication::sharedApplication(mtm).setMainMenu(Some(&build_main_menu(mtm, target)));
}
