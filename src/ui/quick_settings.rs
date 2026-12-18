// SPDX-License-Identifier: GPL-3.0-or-later

//! The quick settings at the top of the menu bar menu: theme, style per shortcut and mouse selection.

use objc2::rc::Retained;
use objc2::{MainThreadMarker, sel};
use objc2_app_kit::{NSControlStateValueOff, NSControlStateValueOn, NSMenu, NSMenuItem};
use objc2_foundation::NSString;

use super::status_menu::{MenuTarget, menu_item};
use crate::config::Config;
use crate::controller::update_config;
use crate::core::appearance::Theme;
use crate::core::style::Style;
use crate::i18n::{Key, Template, t, tf};

const THEMES: [(Theme, Key); 3] =
    [(Theme::System, Key::ThemeSystem), (Theme::Light, Key::ThemeLight), (Theme::Dark, Key::ThemeDark)];
const STYLES: [(Style, Key); 4] = [
    (Style::Icons, Key::StyleIcons),
    (Style::Previews, Key::StylePreviews),
    (Style::PreviewsWithIcon, Key::StylePreviewsWithIcon),
    (Style::List, Key::StyleList),
];

/// A style picked for one shortcut, packed into a menu item's tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StyleChoice {
    shortcut: usize,
    style: usize,
}

impl StyleChoice {
    fn tag(self) -> isize {
        (self.shortcut * STYLES.len() + self.style) as isize
    }

    fn from_tag(tag: isize) -> Option<Self> {
        let tag = usize::try_from(tag).ok()?;
        Some(Self { shortcut: tag / STYLES.len(), style: tag % STYLES.len() })
    }
}

/// Adds the theme menu, one style menu per shortcut and the mouse selection switch.
pub fn add_quick_settings(mtm: MainThreadMarker, menu: &NSMenu, target: &MenuTarget, config: &Config) {
    menu.addItem(&theme_menu(mtm, target, config.appearance.theme));
    for (index, shortcut) in config.shortcuts.iter().enumerate() {
        menu.addItem(&style_menu(mtm, target, index, config.shortcuts.len(), shortcut.style));
    }
    let mouse = menu_item(mtm, t(Key::MouseSelection), "", Some(sel!(toggleMouseSelection:)), Some(target));
    set_checked(&mouse, config.general.mouse_selection);
    menu.addItem(&mouse);
}

/// Applies the theme of a clicked theme item.
pub fn choose_theme(tag: isize) {
    let Some(&(theme, _)) = usize::try_from(tag).ok().and_then(|i| THEMES.get(i)) else { return };
    update_config(|c| c.appearance.theme = theme);
    crate::ui::settings::rebuild();
}

/// Applies the style of a clicked style item to its shortcut.
pub fn choose_style(tag: isize) {
    let Some(choice) = StyleChoice::from_tag(tag) else { return };
    let Some(&(style, _)) = STYLES.get(choice.style) else { return };
    update_config(|c| {
        if let Some(shortcut) = c.shortcuts.get_mut(choice.shortcut) {
            shortcut.style = style;
        }
    });
    crate::ui::settings::rebuild();
}

pub fn toggle_mouse_selection() {
    update_config(|c| c.general.mouse_selection = !c.general.mouse_selection);
    crate::ui::settings::rebuild();
}

fn theme_menu(mtm: MainThreadMarker, target: &MenuTarget, current: Theme) -> Retained<NSMenuItem> {
    let submenu = NSMenu::new(mtm);
    for (index, (theme, key)) in THEMES.iter().enumerate() {
        let item = menu_item(mtm, t(*key), "", Some(sel!(chooseTheme:)), Some(target));
        item.setTag(index as isize);
        set_checked(&item, *theme == current);
        submenu.addItem(&item);
    }
    parent_item(mtm, t(Key::Theme), &submenu)
}

fn style_menu(
    mtm: MainThreadMarker,
    target: &MenuTarget,
    shortcut: usize,
    shortcut_count: usize,
    current: Style,
) -> Retained<NSMenuItem> {
    let submenu = NSMenu::new(mtm);
    for (index, (style, key)) in STYLES.iter().enumerate() {
        let item = menu_item(mtm, t(*key), "", Some(sel!(chooseStyle:)), Some(target));
        item.setTag(StyleChoice { shortcut, style: index }.tag());
        set_checked(&item, *style == current);
        submenu.addItem(&item);
    }
    parent_item(mtm, &style_title(shortcut, shortcut_count), &submenu)
}

/// "Style" with one shortcut, "Style — Shortcut 2" when there are several.
fn style_title(shortcut: usize, shortcut_count: usize) -> String {
    if shortcut_count == 1 {
        return t(Key::Style).to_string();
    }
    format!("{} — {}", t(Key::Style), tf(Template::ShortcutTitle, shortcut + 1))
}

fn parent_item(mtm: MainThreadMarker, title: &str, submenu: &NSMenu) -> Retained<NSMenuItem> {
    let item = menu_item(mtm, title, "", None, None);
    submenu.setTitle(&NSString::from_str(title));
    item.setSubmenu(Some(submenu));
    item
}

fn set_checked(item: &NSMenuItem, checked: bool) {
    item.setState(if checked { NSControlStateValueOn } else { NSControlStateValueOff });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_choice_round_trips_through_the_tag() {
        let choice = StyleChoice { shortcut: 2, style: 3 };
        assert_eq!(StyleChoice::from_tag(choice.tag()), Some(choice));
    }

    #[test]
    fn negative_tag_is_no_style_choice() {
        assert_eq!(StyleChoice::from_tag(-1), None);
    }
}
