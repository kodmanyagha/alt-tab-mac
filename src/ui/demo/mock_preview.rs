// SPDX-License-Identifier: GPL-3.0-or-later

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2_app_kit::{NSBezierPath, NSColor, NSImage};
use objc2_foundation::{NSPoint, NSRect, NSSize};

const PREVIEW_WIDTH: f64 = 400.0;
const PREVIEW_HEIGHT: f64 = 260.0;
const TITLE_BAR_HEIGHT: f64 = 28.0;
const SIDEBAR_WIDTH: f64 = 96.0;
const TRAFFIC_LIGHTS: [(f64, f64, f64); 3] = [(1.0, 0.37, 0.34), (1.0, 0.74, 0.18), (0.16, 0.78, 0.25)];

/// The app's main color, used for the sidebar and the highlighted line of its fake window.
#[derive(Clone, Copy, Debug)]
pub struct Accent {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
}

/// A drawn stand-in for a window screenshot, so the demo never shows real windows.
pub fn mock_preview(accent: Accent) -> Retained<NSImage> {
    let draw = RcBlock::new(move |_bounds: NSRect| -> Bool {
        draw_window(accent);
        Bool::YES
    });
    NSImage::imageWithSize_flipped_drawingHandler(NSSize::new(PREVIEW_WIDTH, PREVIEW_HEIGHT), true, &draw)
}

fn draw_window(accent: Accent) {
    fill(rect(0.0, 0.0, PREVIEW_WIDTH, PREVIEW_HEIGHT), &gray(0.98), 12.0);
    fill(rect(0.0, 0.0, PREVIEW_WIDTH, TITLE_BAR_HEIGHT), &gray(0.90), 12.0);
    draw_traffic_lights();
    fill(rect(0.0, TITLE_BAR_HEIGHT, SIDEBAR_WIDTH, PREVIEW_HEIGHT - TITLE_BAR_HEIGHT), &tint(accent, 0.18), 0.0);
    draw_text_lines(accent);
}

fn draw_traffic_lights() {
    for (index, (red, green, blue)) in TRAFFIC_LIGHTS.into_iter().enumerate() {
        let x = 12.0 + index as f64 * 18.0;
        fill(rect(x, 8.0, 12.0, 12.0), &NSColor::colorWithSRGBRed_green_blue_alpha(red, green, blue, 1.0), 6.0);
    }
}

fn draw_text_lines(accent: Accent) {
    let left = SIDEBAR_WIDTH + 20.0;
    fill(rect(left, 48.0, 180.0, 16.0), &tint(accent, 1.0), 8.0);
    for (row, width) in [240.0, 200.0, 250.0, 160.0, 220.0, 190.0].into_iter().enumerate() {
        fill(rect(left, 82.0 + row as f64 * 26.0, width, 10.0), &gray(0.82), 5.0);
    }
}

fn fill(area: NSRect, color: &NSColor, radius: f64) {
    color.setFill();
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(area, radius, radius).fill();
}

fn rect(x: f64, y: f64, width: f64, height: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
}

fn gray(white: f64) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(white, white, white, 1.0)
}

fn tint(accent: Accent, alpha: f64) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(accent.red, accent.green, accent.blue, alpha)
}
