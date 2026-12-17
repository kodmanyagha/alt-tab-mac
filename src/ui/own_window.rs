// SPDX-License-Identifier: GPL-3.0-or-later

use std::cell::Cell;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSWindow, NSWindowDidBecomeKeyNotification, NSWindowStyleMask,
    NSWindowWillCloseNotification,
};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSNotificationName};

use crate::activator::Command;
use crate::core::actions::WindowAction;
use crate::core::model::{Pid, WindowId, WindowInfo};
use crate::core::window_kind::WindowKind;
use crate::macos::notifications::add_observer;
use crate::macos::{bundle, screens};

thread_local! {
    static OBSERVING: Cell<bool> = const { Cell::new(false) };
}

/// Puts one of our titled windows (the settings window) into the switcher list and the app into the Dock. The tracker never
/// reads our own windows through Accessibility (doing that off the main thread crashes AppKit), so the main thread
/// reports them. From then on the window is reported again whenever it becomes key, and removed when it closes; the
/// app leaves the Dock when its last window closes.
pub fn track(mtm: MainThreadMarker, window: &NSWindow) {
    observe_once();
    on_shown(mtm, window);
}

/// A command for one of our windows from the switcher list (from the activator, on the main thread).
pub fn on_command(command: Command) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let (Command::Focus(id) | Command::Act(id, _)) = command;
    let app = NSApplication::sharedApplication(mtm);
    let Some(window) = app.windowWithWindowNumber(id.0 as isize) else {
        tracing::warn!(window = ?id, "own window from the switcher list not found");
        return;
    };
    match command {
        Command::Focus(_) => focus(&app, &window),
        Command::Act(_, action) => act(&app, &window, action),
    }
}

fn observe_once() {
    if OBSERVING.replace(true) {
        return;
    }
    // SAFETY: Notification name constants are immutable statics exported by AppKit.
    let (became_key, will_close) = unsafe { (NSWindowDidBecomeKeyNotification, NSWindowWillCloseNotification) };
    observe(became_key, on_shown);
    observe(will_close, on_closing);
}

/// Only titled windows count: the switcher panel is borderless and must never list itself.
fn observe(name: &NSNotificationName, on_window: impl Fn(MainThreadMarker, &NSWindow) + 'static) {
    add_observer(&NSNotificationCenter::defaultCenter(), name, move |notification| {
        let Some(mtm) = MainThreadMarker::new() else { return };
        if let Some(window) = titled_window(notification) {
            on_window(mtm, &window);
        }
    });
}

fn titled_window(notification: &NSNotification) -> Option<Retained<NSWindow>> {
    let window = notification.object()?.downcast::<NSWindow>().ok()?;
    window.styleMask().contains(NSWindowStyleMask::Titled).then_some(window)
}

fn on_shown(mtm: MainThreadMarker, window: &NSWindow) {
    show_in_dock(&NSApplication::sharedApplication(mtm));
    crate::controller::report_self_window_shown(describe(mtm, window));
}

fn on_closing(mtm: MainThreadMarker, window: &NSWindow) {
    crate::controller::report_self_window_closed(WindowId(window.windowNumber() as u32));
    let app = NSApplication::sharedApplication(mtm);
    if !has_other_open_window(&app, window) {
        app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    }
}

/// A Dock app also gets a menu bar, ⌘Tab in the system switcher and a working "Quit & Reopen" in System Settings.
fn show_in_dock(app: &NSApplication) {
    if app.activationPolicy() != NSApplicationActivationPolicy::Regular {
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        #[allow(deprecated)]
        app.activateIgnoringOtherApps(true);
    }
}

/// A minimized window still counts, so it can be brought back from the Dock.
fn has_other_open_window(app: &NSApplication, closing: &NSWindow) -> bool {
    app.windows().iter().any(|window| {
        !std::ptr::eq(&*window, closing)
            && window.styleMask().contains(NSWindowStyleMask::Titled)
            && (window.isVisible() || window.isMiniaturized())
    })
}

fn focus(app: &NSApplication, window: &NSWindow) {
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);
    window.makeKeyAndOrderFront(None);
}

fn act(app: &NSApplication, window: &NSWindow, action: WindowAction) {
    match action {
        WindowAction::Close => window.performClose(None),
        WindowAction::Minimize => window.miniaturize(None),
        WindowAction::HideApp => app.hide(None),
        WindowAction::QuitApp => app.terminate(None),
    }
}

fn describe(mtm: MainThreadMarker, window: &NSWindow) -> WindowInfo {
    WindowInfo {
        id: WindowId(window.windowNumber() as u32),
        pid: Pid(std::process::id() as i32),
        app_name: "alt-tab-mac".into(),
        bundle_id: bundle::identifier(),
        title: window.title().to_string(),
        frame: screens::to_cg(&window.frame(), screens::primary_height(mtm)),
        is_minimized: false,
        is_app_hidden: false,
        is_on_active_space: true,
        kind: WindowKind::Standard,
    }
}
