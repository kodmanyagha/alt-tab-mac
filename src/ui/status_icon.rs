// SPDX-License-Identifier: GPL-3.0-or-later

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2_app_kit::{NSBezierPath, NSColor, NSImage};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

const ICON_WIDTH: f64 = 22.0;
const ICON_HEIGHT: f64 = 16.0;
const SIDE_TILE_RADIUS: f64 = 1.2;
const SELECTED_TILE_RADIUS: f64 = 1.4;

/// Three windows in a row with the middle one selected and drawn larger. As a template image macOS paints it black or
/// white to match the menu bar.
pub fn status_icon() -> Retained<NSImage> {
    let draw = RcBlock::new(|_bounds: NSRect| -> Bool {
        draw_icon();
        Bool::YES
    });
    let image = NSImage::imageWithSize_flipped_drawingHandler(NSSize::new(ICON_WIDTH, ICON_HEIGHT), true, &draw);
    image.setTemplate(true);
    image.setAccessibilityDescription(Some(&NSString::from_str("alt-tab-mac")));
    image
}

fn draw_icon() {
    NSColor::blackColor().set();
    fill(rect(1.0, 5.0, 5.0, 6.0), SIDE_TILE_RADIUS);
    fill(rect(8.0, 3.0, 6.0, 10.0), SELECTED_TILE_RADIUS);
    fill(rect(16.0, 5.0, 5.0, 6.0), SIDE_TILE_RADIUS);
}

fn fill(area: NSRect, radius: f64) {
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(area, radius, radius).fill();
}

fn rect(x: f64, y: f64, width: f64, height: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
}
