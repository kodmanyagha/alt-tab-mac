// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::PathBuf;

use objc2::rc::Retained;
use objc2_app_kit::{NSImage, NSWorkspace};
use objc2_foundation::NSString;

use super::mock_preview::{Accent, mock_preview};
use crate::core::geometry::Rect;
use crate::core::model::{Pid, WindowId, WindowInfo};
use crate::core::window_kind::WindowKind;
use crate::ui::icons::IconCache;
use crate::ui::thumbnails::ThumbnailCache;

/// Fake pids start here so they never match a real process.
const FIRST_DEMO_PID: i32 = 900_000;

struct DemoApp {
    name: &'static str,
    path: &'static str,
    title: &'static str,
    accent: Accent,
}

/// Apps that ship with macOS, so their icons exist on every machine that runs the tool.
const DEMO_APPS: [DemoApp; 6] = [
    DemoApp {
        name: "Finder",
        path: "/System/Library/CoreServices/Finder.app",
        title: "Downloads",
        accent: Accent { red: 0.20, green: 0.55, blue: 0.95 },
    },
    DemoApp {
        name: "Safari",
        path: "/Applications/Safari.app",
        title: "GitHub — alt-tab-mac",
        accent: Accent { red: 0.10, green: 0.70, blue: 0.90 },
    },
    DemoApp {
        name: "Mail",
        path: "/System/Applications/Mail.app",
        title: "Inbox — 3 unread",
        accent: Accent { red: 0.25, green: 0.45, blue: 0.95 },
    },
    DemoApp {
        name: "Notes",
        path: "/System/Applications/Notes.app",
        title: "Shopping list",
        accent: Accent { red: 0.98, green: 0.78, blue: 0.20 },
    },
    DemoApp {
        name: "Calendar",
        path: "/System/Applications/Calendar.app",
        title: "December",
        accent: Accent { red: 0.95, green: 0.30, blue: 0.30 },
    },
    DemoApp {
        name: "Terminal",
        path: "/System/Applications/Utilities/Terminal.app",
        title: "cargo build — zsh",
        accent: Accent { red: 0.30, green: 0.30, blue: 0.32 },
    },
];

/// Windows, icons and previews for the demo panel.
pub struct DemoContent {
    pub windows: Vec<WindowInfo>,
    pub icons: IconCache,
    pub thumbnails: ThumbnailCache,
}

pub fn demo_content() -> DemoContent {
    let mut content =
        DemoContent { windows: Vec::new(), icons: IconCache::default(), thumbnails: ThumbnailCache::default() };
    for (index, app) in DEMO_APPS.iter().enumerate() {
        let window = demo_window(index, app);
        content.icons.insert(window.pid, app_icon(app.path));
        content.thumbnails.insert_image(window.id, mock_preview(app.accent));
        content.windows.push(window);
    }
    content
}

/// Symlinked apps (Safari) would get an alias arrow on their icon, so the real path is used.
fn app_icon(path: &str) -> Retained<NSImage> {
    let real_path = fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
    NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(&real_path.to_string_lossy()))
}

fn demo_window(index: usize, app: &DemoApp) -> WindowInfo {
    WindowInfo {
        id: WindowId(index as u32 + 1),
        pid: Pid(FIRST_DEMO_PID + index as i32),
        app_name: app.name.into(),
        bundle_id: String::new(),
        title: app.title.into(),
        frame: Rect::default(),
        is_minimized: false,
        is_app_hidden: false,
        is_on_active_space: true,
        kind: WindowKind::Standard,
    }
}
