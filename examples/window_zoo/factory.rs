// SPDX-License-Identifier: GPL-3.0-or-later

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAutoresizingMaskOptions, NSBackingStoreType, NSColor, NSFont, NSPanel, NSTextAlignment, NSTextField, NSWindow,
    NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

const LABEL_INSET: f64 = 12.0;

/// A window with the given style, kept alive by the returned handle (not released on close).
pub fn window(mtm: MainThreadMarker, frame: NSRect, style: NSWindowStyleMask) -> Retained<NSWindow> {
    // SAFETY: The window is freshly allocated on the main thread with a valid frame and style mask.
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            frame,
            style,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    // SAFETY: The window is owned by a `Retained`, so AppKit must not release it again on close.
    unsafe { window.setReleasedWhenClosed(false) };
    window
}

/// A panel (NSPanel) with the given style; `floating` keeps it above normal windows.
pub fn panel(mtm: MainThreadMarker, frame: NSRect, style: NSWindowStyleMask, floating: bool) -> Retained<NSWindow> {
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        frame,
        style,
        NSBackingStoreType::Buffered,
        false,
    );
    // SAFETY: The panel is owned by a `Retained`, so AppKit must not release it again on close.
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setFloatingPanel(floating);
    panel.setHidesOnDeactivate(false);
    Retained::into_super(panel)
}

/// Writes "#number kind" into the title and, for windows without a title bar, in large text inside the window.
pub fn label(mtm: MainThreadMarker, window: &NSWindow, number: usize, kind: &str) {
    let title = format!("#{number} {kind}");
    window.setTitle(&NSString::from_str(&title));
    window.setBackgroundColor(Some(&background(number)));
    let Some(content) = window.contentView() else { return };
    let bounds = content.bounds();
    let frame = NSRect::new(
        NSPoint::new(LABEL_INSET, LABEL_INSET),
        NSSize::new(bounds.size.width - LABEL_INSET * 2.0, bounds.size.height - LABEL_INSET * 2.0),
    );
    let text = NSTextField::wrappingLabelWithString(&NSString::from_str(&title), mtm);
    text.setFrame(frame);
    text.setAlignment(NSTextAlignment::Center);
    text.setFont(Some(&NSFont::boldSystemFontOfSize(16.0)));
    text.setTextColor(Some(&NSColor::blackColor()));
    text.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    content.addSubview(&text);
}

/// A light color per window, so windows without a frame stand out from the desktop.
fn background(number: usize) -> Retained<NSColor> {
    let hue = (number as f64 * 0.137).fract();
    NSColor::colorWithHue_saturation_brightness_alpha(hue, 0.25, 0.98, 1.0)
}
