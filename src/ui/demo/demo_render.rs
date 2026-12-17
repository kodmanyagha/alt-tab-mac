// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::Path;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};

use super::demo_content::{DemoContent, demo_content};
use crate::core::appearance::{Appearance, Orientation, Theme};
use crate::core::geometry::Rect;
use crate::core::model::WindowInfo;
use crate::core::style::Style;
use crate::ui::Look;
use crate::ui::panel::{Images, SwitcherPanel};
use crate::ui::png::{pump_run_loop, save_png};

/// A Full HD screen, wide enough for six previews in one row.
const OFFSCREEN: Rect = Rect { x: -20_000.0, y: -20_000.0, width: 1920.0, height: 1080.0 };
/// The panel opens on the previous window, then Tab moves the selection along and wraps around.
const SELECTION_STEPS: [usize; 6] = [1, 2, 3, 4, 5, 0];

struct Scene {
    name: &'static str,
    style: Style,
    orientation: Orientation,
}

const SCENES: [Scene; 4] = [
    Scene { name: "icons", style: Style::Icons, orientation: Orientation::Horizontal },
    Scene { name: "previews", style: Style::PreviewsWithIcon, orientation: Orientation::Horizontal },
    Scene { name: "list", style: Style::List, orientation: Orientation::Horizontal },
    Scene { name: "vertical", style: Style::Icons, orientation: Orientation::Vertical },
];

/// Developer tool: renders the panel with made-up windows, one PNG per selection step, into `dir/<scene>/`.
/// `scripts/make-demo-gifs.sh` turns them into the README GIFs.
pub fn render_all(mtm: MainThreadMarker, dir: &Path) {
    NSApplication::sharedApplication(mtm).setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let content = demo_content();
    let mut panel = SwitcherPanel::new(mtm);
    panel.set_theme(Theme::Dark);
    for scene in &SCENES {
        render_scene(&mut panel, &content, scene, &dir.join(scene.name));
    }
}

fn render_scene(panel: &mut SwitcherPanel, content: &DemoContent, scene: &Scene, dir: &Path) {
    if let Err(error) = fs::create_dir_all(dir) {
        eprintln!("{}: {error}", dir.display());
        return;
    }
    let windows: Vec<&WindowInfo> = content.windows.iter().collect();
    let images = Images { icons: &content.icons, thumbnails: &content.thumbnails };
    let look = Look::new(scene.style, Appearance { orientation: scene.orientation, ..Appearance::default() });
    panel.show(&windows, SELECTION_STEPS[0], &images, &look, &OFFSCREEN);
    for (frame, &selected) in SELECTION_STEPS.iter().enumerate() {
        panel.select(selected);
        save_frame(panel, &dir.join(format!("frame-{frame:02}.png")));
    }
    panel.hide();
}

fn save_frame(panel: &SwitcherPanel, path: &Path) {
    pump_run_loop();
    match panel.content_view().map(|view| save_png(&view, path)) {
        Some(Ok(())) => println!("{}", path.display()),
        Some(Err(error)) => eprintln!("{}: {error}", path.display()),
        None => eprintln!("{}: no content view", path.display()),
    }
}
