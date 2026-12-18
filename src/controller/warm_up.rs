// SPDX-License-Identifier: GPL-3.0-or-later

//! Draws the panel once, invisibly, as soon as the first window list arrives: the first drawing of icons and text
//! costs tens of milliseconds, and without this the first ⌘Tab after launch would pay for it.

use std::time::Duration;

use dispatch2::{DispatchQueue, DispatchTime};

use super::app_controller::{AppController, with_controller};
use crate::core::geometry::Rect;
use crate::core::model::WindowInfo;
use crate::core::style::Style;
use crate::ui::Look;
use crate::ui::panel::Images;

/// How long the invisible panel stays ordered in, so the window server and Core Animation draw it once.
const HIDE_AFTER: Duration = Duration::from_millis(250);
/// Enough items to load every kind of view and font the panel uses.
const WARM_UP_ITEMS: usize = 12;
/// Far left of every display, so nothing can be seen even for one frame.
const OFF_SCREEN: f64 = -100_000.0;

impl AppController {
    /// Warms the panel up the first time there are windows to show; later calls do nothing.
    pub(super) fn warm_up_panel_once(&mut self) {
        if self.panel_warmed_up || self.panel.is_visible() {
            return;
        }
        let snapshot = self.store.current();
        let Some(screen) = snapshot.screens.first() else { return };
        if snapshot.windows.is_empty() {
            return;
        }
        let windows: Vec<&WindowInfo> = snapshot.windows.iter().take(WARM_UP_ITEMS).collect();
        let style = self.bindings.styles.first().copied().unwrap_or(Style::default());
        let look = Look::new(style, self.config.appearance.clone());
        let images = Images { icons: &self.icons, thumbnails: &self.thumbnails };
        self.panel.warm_up(&windows, &images, &look, &off_screen(screen));
        self.panel_warmed_up = true;
        schedule_end_of_warm_up();
    }
}

fn off_screen(screen: &Rect) -> Rect {
    Rect { x: OFF_SCREEN, y: OFF_SCREEN, width: screen.width, height: screen.height }
}

fn schedule_end_of_warm_up() {
    let Ok(when) = DispatchTime::try_from(HIDE_AFTER) else { return };
    let _ = DispatchQueue::main().after(when, || {
        with_controller(|c| c.panel.end_warm_up());
    });
}
