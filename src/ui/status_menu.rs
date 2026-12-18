// SPDX-License-Identifier: GPL-3.0-or-later

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{NSMenu, NSMenuItem, NSWorkspace};
use objc2_foundation::{NSObject, NSString, NSURL};

use crate::config;
use crate::i18n::{Key, Template, t, tf};
use crate::ui::quick_settings;
use crate::updates;

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "AltTabMacMenuTarget"]
    pub struct MenuTarget;

    impl MenuTarget {
        #[unsafe(method(openSettings:))]
        fn open_settings(&self, _sender: Option<&AnyObject>) {
            crate::ui::settings::open(self.mtm());
        }

        #[unsafe(method(openPermissions:))]
        fn open_permissions(&self, _sender: Option<&AnyObject>) {
            crate::ui::settings::open_permissions(self.mtm());
        }

        #[unsafe(method(openConfig:))]
        fn open_config(&self, _sender: Option<&AnyObject>) {
            let path = config::config_path();
            let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
            NSWorkspace::sharedWorkspace().openURL(&url);
        }

        #[unsafe(method(openDownloadPage:))]
        fn open_download_page(&self, _sender: Option<&AnyObject>) {
            updates::open_download_page();
        }

        #[unsafe(method(chooseTheme:))]
        fn choose_theme(&self, sender: Option<&NSMenuItem>) {
            if let Some(item) = sender {
                quick_settings::choose_theme(item.tag());
            }
        }

        #[unsafe(method(chooseStyle:))]
        fn choose_style(&self, sender: Option<&NSMenuItem>) {
            if let Some(item) = sender {
                quick_settings::choose_style(item.tag());
            }
        }

        #[unsafe(method(toggleMouseSelection:))]
        fn toggle_mouse_selection(&self, _sender: Option<&AnyObject>) {
            quick_settings::toggle_mouse_selection();
        }

        #[unsafe(method(reloadConfig:))]
        fn reload_config(&self, _sender: Option<&AnyObject>) {
            crate::controller::reload_config();
        }
    }
);

impl MenuTarget {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        // SAFETY: `this` is a freshly allocated `MenuTarget` and `init` is the NSObject designated initializer.
        unsafe { msg_send![super(this), init] }
    }
}

pub fn build_menu(mtm: MainThreadMarker, target: &MenuTarget) -> Retained<NSMenu> {
    let menu = NSMenu::new(mtm);
    if let Some(version) = updates::available_update() {
        let title = tf(Template::UpdateAvailableMenu, version);
        menu.addItem(&menu_item(mtm, &title, "", Some(sel!(openDownloadPage:)), Some(target)));
        menu.addItem(&NSMenuItem::separatorItem(mtm));
    }
    quick_settings::add_quick_settings(mtm, &menu, target, &crate::controller::current_config());
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    menu.addItem(&menu_item(mtm, t(Key::MenuSettings), ",", Some(sel!(openSettings:)), Some(target)));
    menu.addItem(&menu_item(mtm, t(Key::MenuPermissions), "", Some(sel!(openPermissions:)), Some(target)));
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    menu.addItem(&menu_item(mtm, t(Key::MenuOpenConfig), "", Some(sel!(openConfig:)), Some(target)));
    menu.addItem(&menu_item(mtm, t(Key::MenuReloadConfig), "", Some(sel!(reloadConfig:)), Some(target)));
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    menu.addItem(&menu_item(mtm, t(Key::MenuQuit), "q", Some(sel!(terminate:)), None));
    menu
}

pub(super) fn menu_item(
    mtm: MainThreadMarker,
    title: &str,
    key: &str,
    action: Option<Sel>,
    target: Option<&MenuTarget>,
) -> Retained<NSMenuItem> {
    // SAFETY: The item is freshly allocated on the main thread; a nil action is allowed.
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str(title),
            action,
            &NSString::from_str(key),
        )
    };
    if let Some(target) = target {
        // SAFETY: Menu items keep a weak target; `MenuTarget` is stored next to the status item for the app's lifetime.
        unsafe { item.setTarget(Some(target)) };
    }
    item
}
