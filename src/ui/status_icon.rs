// SPDX-License-Identifier: GPL-3.0-or-later

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2_app_kit::{NSBezierPath, NSColor, NSImage};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

const ICON_WIDTH: f64 = 22.0;
const ICON_HEIGHT: f64 = 16.0;
const PANEL_LINE_WIDTH: f64 = 1.4;
const TILE_LINE_WIDTH: f64 = 1.1;

/// The app icon reduced to one color: the switcher panel with three windows, the middle one selected. As a template
/// image macOS paints it black or white to match the menu bar.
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
    stroke(rect(1.0, 3.0, 20.0, 10.0), 2.6, PANEL_LINE_WIDTH);
    stroke(rect(3.6, 5.6, 4.2, 4.8), 1.0, TILE_LINE_WIDTH);
    fill(rect(8.9, 5.2, 4.2, 5.6), 1.0);
    stroke(rect(14.2, 5.6, 4.2, 4.8), 1.0, TILE_LINE_WIDTH);
}

fn stroke(area: NSRect, radius: f64, line_width: f64) {
    let path = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(area, radius, radius);
    path.setLineWidth(line_width);
    path.stroke();
}

fn fill(area: NSRect, radius: f64) {
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(area, radius, radius).fill();
}

fn rect(x: f64, y: f64, width: f64, height: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
}
