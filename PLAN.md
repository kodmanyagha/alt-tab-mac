# alt-tab-mac — Plan

A Windows-style **window** switcher for macOS, written from scratch in Rust.
Main goals: open instantly the moment the shortcut is pressed, use few resources, and
run on Intel and Apple Silicon, on **macOS 11 Big Sur and later**.

---

## 1. Goals

| # | Goal | Criterion |
|---|------|-----------|
| 1 | **Zero latency** | Shortcut → panel on screen: **< 16 ms** (1 frame). The OS is not queried at that moment; everything comes from the cache. |
| 2 | **Never miss a quick press** | Even if the shortcut is pressed and released within 50 ms, it switches to the previous window, even if the panel is never drawn. |
| 3 | **Low resource use** | Idle CPU ≈ 0% (no polling, event driven). RAM < 60 MB (previews included). |
| 4 | **Universal binary** | `x86_64` + `arm64` in a single `.app` (lipo). |
| 5 | **Wide compatibility** | macOS 11 Big Sur → current release. Newer APIs are picked at runtime. |
| 6 | **Free software** | GPL-3.0, every feature available, no paid restrictions. |

Out of scope (for now): window tiling, replacing Mission Control.

---

## 2. License

- **GPL-3.0-or-later.** Anyone who takes the project must also release the source code of
  the derivatives they distribute under the GPL. Nobody can ship a closed-source paid version.
- **Dual licensing:** Someone who wants to use the code in closed source can buy a separate
  commercial license from the project owner. This is only possible if the project owner holds
  the copyright to all of the code. External contributions therefore require a **CLA**
  (Contributor License Agreement): the contributor grants the project owner the right to also
  distribute the contribution under a commercial license. This is automated with a GitHub bot
  such as CLA Assistant (Phase 4).
- AltTab is GPL-3.0 too. Even so, **we do not copy its code.** Copying it would make dual
  licensing impossible, because we do not hold the copyright to that code. Everything is
  written from scratch, starting from the macOS API documentation.
- File headers get an SPDX line: `// SPDX-License-Identifier: GPL-3.0-or-later`

---

## 3. Features

### 3.1 Shortcuts (each configured separately)

Each shortcut consists of a **trigger** (modifier + key) and its own **scope settings**.
Shortcuts can be added and removed in the settings, and each one can be turned on or off
individually.

| Shortcut | Default scope (suggested) |
|----------|---------------------------|
| `⌘ Tab` | All apps · All desktops · All screens |
| `⌘ "` | Current app · All desktops · All screens |
| `⌥ Tab` | All apps · Current desktop · Current screen |
| `⌥ "` | Current app · Current desktop · Current screen |

- **Modifier options:**
  - Main combinations: `⌘`, `⌥`, `⌃`, `⌘⌥`, etc.
  - `⇧` always means "go back".
- **Key options:** `Tab`, the key above Tab (`"` / `` ` `` / `§`), or any key pressed in the recorder.
- **Physical key codes are used:** works regardless of the keyboard layout (Turkish Q/F, US, German…).
  - The `"` key on Turkish Q and the `` ` `` key on US are the same physical key.
  - This key has a different code on ISO and ANSI keyboards. The app detects the keyboard type and picks the right code.
- **`⌘ Tab` and `⌘ "` are system shortcuts.** When enabled they replace the system behavior
  (swallowed by the event tap). When disabled, the system behavior comes back.

### 3.2 Scope settings (separate for each shortcut)

| Setting | Options |
|---------|---------|
| **App** | All apps / Only the current (frontmost) app |
| **Desktop (Space)** | All desktops / Only the current desktop |
| **Screen** | All screens / Only the current screen (the one with the cursor or the active window, selectable) |
| **Minimized windows** | Show / Hide / Put at the end |
| **Hidden (⌘H) apps** | Show / Hide / Put at the end |
| **Full-screen windows** | Show / Hide |
| **Running apps without windows** | Show / Hide / Put at the end (default: at the end) |
| **Sort order** | Recently used (MRU) / By app name / Grouped by app |
| **Style** | Preview / Icon only / List (icon + title) |

There is also a global **blacklist**: certain apps are never shown. Finder without windows
is left out unless "List Finder when it has no windows" is turned on (Windows tab).

**Apps without windows** (done): Dock apps (`activationPolicy == .regular`, never our own
app) with no listed window get one item, ID `WindowId::of_app_without_windows(pid)` (bit 31
set, never a real window ID), kind `WindowKind::AppWithoutWindows`. Built from the tracker's
cache when publishing, so the hotkey path stays query-free.
- They are on no desktop and no screen: "current desktop/screen" scopes never show them.
- Choosing one opens the app's bundle (`NSWorkspace openURL`), which sends a running app the
  same "reopen" event as a Dock click, so Mail/Safari open a window. Plain activation would
  only switch the menu bar.
- An app without windows that comes to the front makes its item the focused one, so a
  quick tap goes to the previous window.
- Panel: app icon at half opacity, "App — no open windows" in the secondary label color.
  `Q` and `H` work; `W` and `M` do nothing.
- Known limits: a newly launched app shows as "no open windows" until its first window
  appears; an app whose windows are only on another Space that we fail to find (see Phase
  4) also shows as one.

### 3.3 Switching behavior
- Lists **windows**, not apps (3 windows of the same app = 3 items).
- Default order is **MRU**: the most recently used window comes first, the first Tab selects the previous one (as on Windows).
- Quick press: pressing the shortcut and releasing it right away switches to the previous window without drawing the panel.
- Optional show delay (default 0 ms).
- While the panel is open:
  - `Tab` / `⇧Tab` / arrow keys: navigate
  - Release the modifier or `Enter`: select
  - `Esc`: cancel
  - `W`: close window
  - `M`: minimize
  - `Q`: quit app
  - `H`: hide
  - Mouse click and hover

### 3.4 Appearance
- **Style:** Preview / Icon only / List
- **Theme:** System / Light / Dark, blurred background (NSVisualEffectView)
- Item size, items per row, which screen the panel opens on
- App icon badge, minimized/hidden window indicator (done: SF Symbol badge in the top-right corner
  of the preview or icon; a hidden app wins over minimized)

### 3.5 Other
- Menu bar icon: quick settings, Settings window, Quit
- Launch at login
- Settings are stored in `~/Library/Application Support/alt-tab-mac/config.toml` (can also be edited by hand)

---

## 4. macOS version compatibility (11 Big Sur+)

A single binary runs on every version. Newer frameworks are **weak linked** and picked at
runtime with `respondsToSelector` / version checks / `dlsym`:

| Feature | macOS 11–13 | macOS 14+ |
|---------|-------------|-----------|
| Window preview | `CGWindowListCreateImage` (via dlsym, since it was removed from the newer SDK) | `ScreenCaptureKit` · `SCScreenshotManager` |
| Launch at login | `~/Library/LaunchAgents` plist | `SMAppService` (13+) |
| Window list, AX, event tap | Same APIs | Same APIs |

- Rust targets: `aarch64-apple-darwin` and `x86_64-apple-darwin`, `MACOSX_DEPLOYMENT_TARGET=11.0`
- **Testing constraint:** The development machine runs macOS 27. Support for 11–13 is provided
  at the code level but needs testing on real hardware or a VM (Phase 4: macOS VM with UTM, or
  user testing).

---

## 5. Architecture

```
┌───────────────────────── Main thread (AppKit run loop) ──────────────────────────┐
│                                                                                  │
│  CGEventTap ──► HotkeyEngine ──► Switcher (state machine) ──► Panel (NSPanel)    │
│  (keyboard)      N shortcuts       Idle/Armed/Shown           view pool, layer   │
│                                          │  ▲                                    │
│                                   reads  ▼  │ snapshot (Arc, no copy)            │
│                                    ┌──────────────┐                              │
│                                    │ WindowCache  │◄── AXObserver events         │
│                                    │ (MRU, meta)  │◄── NSWorkspace notifications │
│                                    └──────────────┘                              │
└──────────────────────────────────────────▲───────────────────────────────────────┘
                                           │ updates (channel)
┌─────────────── Background ───────────────┴───────────────────────────────────────┐
│  Reconciler:  full scan on events + rarely on a timer (e.g. every 3 s)           │
│               (CGWindowListCopyWindowInfo + AX), timeouts for slow apps          │
│  Thumbnailer: previews (SCK or CGWindowListCreateImage), ≤ 400 px CGImage        │
│  IconCache:   app icons are rendered once and kept                               │
└──────────────────────────────────────────────────────────────────────────────────┘
```

### 5.1 Why will it be fast?
1. **No OS calls on the hot path.** When the shortcut arrives, the cache's current snapshot
   (`Arc<Vec<WindowInfo>>`) is taken, the shortcut's scope filter is applied (a few µs) and
   the panel is drawn. Slow apps such as PhpStorm only slow down the background thread.
2. **The panel is created in advance.** The NSPanel and item views are created once and kept
   hidden. On open, only the content is updated and `orderFront` is called.
3. **Previews are ready-made CGImages.** They are assigned to a layer's `contents`; drawing
   happens on the GPU.
4. **The CGEventTap callback only runs the state machine** (on the order of µs). If the tap
   times out (`kCGEventTapDisabledByTimeout`), it is re-enabled immediately.
5. **"Current screen / desktop / app" is cached too.** The active Space, the frontmost app
   and the screens are kept up to date through events. Nothing is queried when the shortcut
   is pressed.

### 5.2 How does the window cache stay up to date?
- **NSWorkspace:** app launched / terminated / activated / hidden, Space changed
- **AXObserver (per app):**
  - `kAXWindowCreated`, `kAXUIElementDestroyed`
  - `kAXFocusedWindowChanged`: these determine the MRU order
  - `kAXTitleChanged`, `kAXWindowMiniaturized` / `Deminiaturized`, `kAXWindowMoved` / `Resized`
- **Screen changes:** `NSApplicationDidChangeScreenParametersNotification`
- **Periodic reconciliation:** every ~3 s, missed events are corrected with
  `CGWindowListCopyWindowInfo` (<1 ms). AX calls have a per-app timeout
  (`AXUIElementSetMessagingTimeout`), so a frozen app does not hold up the others.
- **Window id:** the `CGWindowID` is read from the AX element with `_AXUIElementGetWindow`
  (private, but stable for years).

### 5.3 Preview strategy
- When focus leaves a window, a preview of that window is captured.
- Visible windows on the current Space are refreshed at a low rate (e.g. every 10 s), only
  while the panel is closed.
- When the panel opens, the cached image is shown first, then refreshed in the background and
  updated in place.
- Minimized windows and windows on other Spaces cannot be captured; the last known image is
  used. If there is none, the icon is shown.
- Images are scaled to ≤ 400 px wide. 50 windows ≈ 15 MB.
- If no shortcut uses a preview style, the preview system is turned off completely and the
  Screen Recording permission is not requested.

### 5.4 Desktop (Space) and screen support
- SkyLight private APIs are used for the active Space and each window's Space
  (`CGSGetActiveSpace`, `CGSCopySpacesForWindows`, `CGSCopyManagedDisplaySpaces`).
  They are loaded with `dlsym`. If they are missing, the app falls back to "all desktops"
  mode instead of crashing.
- With multiple screens, each screen has its own active Space. The "current desktop" filter
  works accordingly (both states of the "Displays have separate Spaces" setting are supported).
- A window's screen is the screen its frame overlaps the most.
- Switching to a window on another Space activates that window; macOS changes the Space itself.
- **Known difficulty:** some apps do not report their windows on other Spaces through AX.
  These are detected with `CGWindowList`. If needed, another method is investigated in Phase 4.

### 5.5 Switching to a window
1. If minimized, first `kAXMinimizedAttribute = false`
2. `AXUIElementPerformAction(window, kAXRaiseAction)`
3. `NSRunningApplication.activate`

This order makes sure the *right* window of the app comes to the front.

### 5.6 Permissions
- **Accessibility:** required (event tap + AX). Without it, the settings window opens on its
  **Permissions** tab on launch; the tab explains both permissions, opens the right page of
  System Settings and shows the status live. Settings changed before the permission is granted
  are saved, and the services start with them.
- **Screen Recording:** only for the preview styles. Without it, the app icon is shown instead
  of the preview. Requesting it also touches ScreenCaptureKit, because newer macOS versions only
  list an app in System Settings after it has used ScreenCaptureKit. It takes effect after a
  restart (the Permissions tab has a **Restart app** button).
- While one of its windows is open, the app is in the Dock with a main menu, so System Settings'
  "Quit & Reopen" and ⌘Tab in the system switcher work for it; it leaves the Dock when its last
  window closes.

---

## 6. Technology

- **Rust (stable, edition 2024)** + the `objc2` ecosystem: `objc2`, `objc2-foundation`,
  `objc2-app-kit`, `objc2-core-foundation`, `objc2-core-graphics`, `objc2-quartz-core` (only the
  features in use), `block2`, `dispatch2`.
- C APIs (event tap, AX, SkyLight/CGS, Carbon key names) through hand-written `extern "C"` FFI;
  private and newer symbols are loaded with `dlsym`. ScreenCaptureKit is used through the
  Objective-C runtime (no extra crate).
- `serde` + `toml` (settings), `parking_lot` (locks without poisoning).
- Logging with `tracing` + `tracing-subscriber`, written by a background thread
  (`tracing-appender`) to `~/Library/Logs/alt-tab-mac.log`; the level (errors only by default)
  can be changed in the settings at runtime and the file keeps the newest 2000 lines.
- Every dependency is pinned to an exact version (`=x.y.z`).
- Code follows `AGENTS.md` (small functions, no `unwrap`/`expect` outside startup, `// SAFETY:`
  on every `unsafe` block, tests inside the file).
- A single Rust binary; the `.app` bundle is created by a script. Not shown in the Dock
  (`LSUIElement`) except while one of its windows is open.

### Module layout
```
src/
  main.rs, cli.rs      startup; modes: app, --diagnose, --render-settings, --render-panel, --render-demo
  app.rs               starts the services once Accessibility is granted
  config/              settings (TOML): general, appearance, shortcuts, window kinds, blacklist
  core/                ── platform-independent, unit-tested pure logic ──
    model.rs           WindowInfo, WindowId, Pid, SpaceId, Snapshot
    mru.rs, sort.rs    recently-used order and the other sort orders
    filter.rs          scope filters (app/desktop/screen, minimized, hidden, blacklist, window kinds)
    window_kind.rs     window classification from the AX subrole and the window list
    switcher.rs        state machine (Idle → Armed → Shown → Commit/Cancel)
    hotkey.rs, input.rs, keys.rs   shortcut matching (modifier + physical key code), panel keys
    grid_nav.rs, spaces.rs, screens.rs, …
  tracker/             background thread: window cache (AX + CGWindowList), AX observers, MRU,
                       reconcile, our own windows (self_window.rs), snapshot publishing
  controller/          main thread: shortcut sessions, panel, thumbnails, health checks, settings
  activator.rs         thread that focuses windows and runs window actions (W/M/Q/H)
  thumbnails.rs        thread that captures previews
  logging/             tracing setup, background writer, log file trimming, log level
  i18n/                Turkish and English texts (a missing translation is a compile error)
  macos/               platform layer: ax/, capture/ (sck 14+, legacy 11–13), ffi/, login_item/,
                       event_tap, window_list, spaces (SkyLight), focus, permissions,
                       system_settings, system_shortcuts, relaunch, workspace, finder, …
  ui/
    panel.rs, item_view.rs, layout.rs, fit.rs, metrics.rs   the switcher panel
    status_item.rs, status_icon.rs, status_menu.rs, main_menu.rs   menu bar icon and menus
    own_window.rs      our windows in the switcher list and in the Dock
    settings/          settings window: tabs/ (General, Shortcuts, Appearance, Windows,
                       Permissions, About), widgets/, shortcut recorder
    demo/              made-up windows for the README GIFs (--render-demo)
examples/window_zoo/   opens one window of every kind, for checking the window rules
scripts/               bundle.sh, release.sh, update-cask.sh, create-dev-cert.sh,
                       make-icon.sh, make-demo-gifs.sh (+ Swift helpers for SVG and GIF)
packaging/             Info.plist, icon/ (AppIcon.svg → .icns), homebrew/ cask template
docs/images/           README GIFs and screenshots
```

---

## 7. Phases

### Phase 1: Core and the fastest path (MVP)
- [x] Project skeleton, GPL license file, `.app` bundling, universal build (deployment target 11.0)
- [x] Permission check (Accessibility)
- [x] CGEventTap: 4 default shortcuts (`⌘Tab`, `⌘"`, `⌥Tab`, `⌥"`), physical key codes, back with `⇧`, `Esc`, swallowing keys while the panel is open
- [x] WindowCache: initial scan with CGWindowList + AX, NSWorkspace and AXObserver events, MRU
- [x] Scope filters: app (all/current) and screen (all/current)
- [x] Panel: icon + title style, selection, switch on modifier release
- [x] Switch without drawing the panel on a quick press
- [x] Switching to a window (raise + activate, minimized included)
- [x] Shortcut and scope settings via `config.toml` (no UI, from the file)
- [x] Latency measurement: shortcut → panel visible time is logged

> Note: the "current desktop" filter works with a temporary method for now (is the window
> on screen right now?). Accurate desktop information through SkyLight comes in Phase 2.

**Done when:** it can replace `⌘Tab` in daily use.

### Phase 2: Previews and desktops
- [x] Thumbnailer: SCK (14+) and CGWindowListCreateImage (11–13), cache, permission flow
- [x] Preview style, live refresh while the panel is open
- [x] Desktop (Space) support, "current desktop" scope, a separate Space per screen
- [x] In-panel actions (W/M/Q/H), mouse support

### Phase 3: Settings and appearance
- [x] Settings window (AppKit, 6 tabs: General, Shortcuts, Appearance, Windows, Permissions, About)
  - shortcut list (add/remove/enable/disable), shortcut recorder
  - scope and style per shortcut
  - panel action keys (W/M/Q/H) can be changed
  - changes are applied immediately and written to `config.toml`
- [x] Theme (system/light/dark), item size (small/medium/large), list style, sort order
      (recently used / app name / grouped by app)
- [x] **Screen the panel appears on:** the active window's screen, the mouse's screen, the
      main screen, all screens (synchronized panels), a screen chosen by name
- [x] **Window kinds** (3.A): measured with `examples/window_zoo`; dialogs are always listed,
      floating panels can be hidden
- [x] Blacklist (picked from running apps, stored by bundle id)
- [x] Show/hide the menu bar icon; when hidden, opening the app again opens the settings
- [x] Launch at login (13+ `SMAppService`, 11–12 LaunchAgent; the state is read from macOS)
- [x] `--render-settings <dir>`: developer tool that saves the settings tabs as PNG
- [x] `--render-panel <dir>`: developer tool that saves the panel in every style × orientation as PNG
- [x] Styles: Icon (default) / Preview / Preview + icon in the corner / List
- [x] Turn mouse selection in the panel on/off
- [x] Localization: Turkish (listed first) and English; defaults to the system language (`src/i18n/`, a missing translation is a compile error)
- [x] Settings window fieldset layout: labels on top, full-width controls, two columns
- [x] Title lines (1–3, the last line is truncated with "…")
- [x] Vertical orientation: items stacked, image at half size, title on the right
- [x] Orientation (horizontal / vertical), icon size, item padding, item spacing, font family and size
- [ ] ~~Badge on the main window while its blocking dialog is hidden~~: not needed any more,
      blocking dialogs are always listed
- [x] Quick settings in the menu bar menu: theme, style per shortcut, mouse selection
- [x] Panel not fitting on screen with many windows: the items shrink step by step (Phase 4)

#### 3.A Window kinds

**Step 1: Measure.** `--diagnose` also prints the role / subrole / modal / parent of every AX
window. A table is built from real apps (Finder "Get Info", TextEdit Fonts, PhpStorm Settings,
Safari Web Inspector, Xcode, Electron apps). The classification is based on this data, not on
guesses.

**Step 2: Classify (`core/window_kind.rs`, pure, testable).** The rules were checked against
`examples/window_zoo`, which opens one window of every kind; `--diagnose` prints how macOS
reports each window and whether it is listed.

| Kind | Detection | Example | Listed |
|------|-----------|---------|--------|
| Standard window | `AXStandardWindow` | documents, Finder "Get Info" | always |
| Self-drawn window | `AXUnknown`, ≥ 200×100 pt, opaque, not modal | Blackmagic Disk Speed Test | always |
| Dialog | `AXDialog`, `AXSystemDialog` | "About", non-activating panels | always |
| Blocking dialog | `AXDialog` / standard, `AXModal = true` | PhpStorm Settings, app-modal alerts | always |
| Floating panel | `AXFloatingWindow`, `AXSystemFloatingWindow` | Fonts, Colors, HUD panels | by default (can be hidden) |
| Small or transparent frameless window | `AXUnknown`, small or alpha < 0.99 | widgets, screen overlays | never |
| Sheet / background tab | not reported as separate windows | Save / Print, inactive tabs | never |

Window layers (from `CGWindowList`): normal (0), floating (3: floating panels, always-on-top
windows) and modal panel (8: app-modal alerts) are listed. The menu bar (25), pop-up menus (101),
our switcher panel and system overlays are on higher layers and never listed.

Dialogs are always listed because macOS also reports minimized windows as dialogs.

**Step 3: Settings.** A global `[window_kinds]` section with one switch:
```toml
[window_kinds]
floating_panels = true    # Fonts, Colors, tool palettes
```

#### 3.B Settings window technology

**AppKit (objc2)**, not egui:
- winit/egui want their own event loop, which conflicts with our NSApplication loop.
- No GPU drawing or extra dependencies needed; the binary and memory stay small.
- The real macOS look, dark mode and accessibility come for free.
- The cost: more code. This is offset by small, reusable form pieces
  (`ui/settings/widgets/`: checkbox row, pop-up row, shortcut recorder, section header).
- Changes are applied immediately and written to `config.toml` (no "reload" needed).

### Phase 4: Hardening and distribution
- [x] Edge cases:
  - [x] sleep/wake: full reconciliation on wake; the health check re-enables the event tap if it is disabled
  - [x] revoked permission and Secure Input (password field): the system ⌘Tab is given back
        temporarily and taken over again once things recover (once-a-second health check,
        `controller/health.rs`)
  - [x] many windows: if the panel does not fit on screen, the items shrink step by step (`ui/fit.rs`)
  - [x] arrow keys move by row/column in the grid (`core/grid_nav.rs`)
  - [ ] full-screen apps, Electron/Java (PhpStorm): to be observed in real use
- [ ] Another method for missing windows on other Spaces
- [ ] macOS 11–13 tests (VM)
- [x] Resource use: AppKit/CG/QuartzCore bindings with only the features in use;
      CloudKit, CoreData, CoreText, CoreImage, CoreVideo and Metal are no longer linked.
      Measured: idle CPU 0.0%, memory ~15 MB.
- [x] Bundle id: `emirbugra.alttabmac.app` (single source: `packaging/Info.plist`)
- [x] Distribution (without a Developer ID, ad-hoc signed):
  - `scripts/release.sh`: universal zip + dmg + SHA256SUMS
  - Homebrew cask template + `scripts/update-cask.sh`
  - GitHub Actions: `ci.yml` (fmt, clippy -D warnings, test, universal .app), `release.yml` (v* tag → GitHub Release)
- [ ] Later: Developer ID signing + notarization, automatic updates
- [x] README in English and Turkish, with GIFs and screenshots
- [ ] Contribution guide, CLA bot

### Phase 5: Polish and first releases
- [x] Code standards: `AGENTS.md`; the code was brought in line
      (tracing, no `unwrap`, `// SAFETY:` comments, tests inside the files, no globs, …)
- [x] Logging: background writer, level in the settings (errors only by default), "Show log file
      in Finder", file trimmed to the newest 2000 lines; `parking_lot` locks; exact versions
- [x] App icon (`packaging/icon/AppIcon.svg`, `scripts/make-icon.sh`) and a one-color menu bar
      icon drawn in code (three windows in a row, the middle one larger)
- [x] Permissions tab (replaces a separate setup window), opened on first launch without
      Accessibility and from the menu → Permissions…
- [x] The app shows in the Dock with a main menu while one of its windows is open; every own
      window (settings) appears in the switcher list
- [x] README GIFs rendered from made-up windows (`--render-demo`, `scripts/make-demo-gifs.sh`)
- [x] Window rules reworked with `examples/window_zoo` (3.A): self-drawn windows, always-on-top
      windows and floating panels listed, overlays hidden
- [x] Releases: v0.2.0 to v0.2.4 published on GitHub (universal zip, dmg, SHA256SUMS, Homebrew cask);
      v0.1.0 was removed together with the donation details that should not have been public
- [x] All git operations as kodmanyagha (`kodmanyagha@gmail.com`)

### Next
- [x] Running apps without windows in the list (see 3.2)
- [ ] **Developer ID + notarization:** an ad-hoc signed update is a different app for macOS, so
      users have to grant Accessibility again after every update; also removes the
      "unidentified developer" warning
- [x] Quick settings in the menu bar menu (style per shortcut, theme, mouse selection)
- [x] Panel latency measured on every immediate open; the median of the latest 100 is on the About tab
      and in the diagnostic report
- [x] Problem reports: "Copy diagnostic info" and "Report a problem on GitHub…" (General → Logs),
      `--diagnose` prints the same report; issue forms in `.github/ISSUE_TEMPLATE/`, `CONTRIBUTING.md`
- [x] Website in `site/`, deployed to GitHub Pages by `.github/workflows/pages.yml`
- [ ] Close/minimize buttons on hover in the panel
- [x] Homebrew tap repository [`kodmanyagha/homebrew-tap`](https://github.com/kodmanyagha/homebrew-tap)
      with the 0.2.2 cask; `brew style` clean. Recent Homebrew needs `brew trust kodmanyagha/tap`
- [x] Release workflow updates the tap's cask by itself (`scripts/push-tap-cask.sh`, deploy key with
      write access to the tap only, secret `HOMEBREW_TAP_DEPLOY_KEY`)
- [ ] Full-screen games that put their window on the menu bar layer: list menu-bar-layer
      windows that cover a whole screen, after checking a real game with `--diagnose`
- [x] Update check (opt-in, off by default, no telemetry): `curl` reads where GitHub's
      "latest release" page redirects (`src/updates/`); daily when on, "Check now" always;
      menu bar item "Update Available: x.y.z…" and a status line on the General tab
- [x] Minimized / hidden window badges in the panel (see 3.4)
- [x] Accessibility lost after an update: the version that last ran with the permission is kept
      in `accessibility-granted-version` next to the config; if a newer version is not trusted,
      the Permissions tab says why and offers **Reset permission** (`tccutil reset Accessibility
      <bundle id>`, no admin rights needed). Starts working from the first update after 0.2.2
- [x] German, Spanish and Portuguese (Brazilian) interface; how to add a language is at the top of
      `src/i18n/mod.rs` and in the README
- [ ] Integration tests in `tests/`

---

## 8. Testing strategy
- The `core/` module is pure Rust: unit tests for MRU, filters, shortcut matching and the
  state machine (quick press, back with Shift, cancel, switching between shortcuts…).
- macOS side: a manual test list (multiple screens, multiple desktops, minimized, hidden,
  full screen, simulated frozen app, different keyboard layouts).
- Performance: the `shortcut → first frame` time is logged on every open, target < 16 ms.
  A stress test with 100+ windows is also done.

---

## 9. Risks

| Risk | Impact | Mitigation |
|------|--------|------------|
| Private APIs (`_AXUIElementGetWindow`, SkyLight) may change in a new macOS | The desktop filter breaks | Optional loading with `dlsym`, graceful fallback if missing |
| macOS 11–13 cannot be tested on this machine | Bugs may appear on older versions | Weak linking + runtime checks, VM testing in Phase 4 |
| An ad-hoc signed build resets permissions on every build (during development) | Permission must be granted after each build | Sign with a fixed self-signed certificate |
| The Screen Recording permission may show periodic reminders (macOS 15+) | Annoys the user | The icon style works without the permission; documented |
| The event tap cannot receive keys while Secure Input (password fields) is on | The shortcut does not work at that moment | macOS limitation; documented |
| Some apps answer AX slowly or incorrectly | The list may be incomplete or stale | Timeouts, cross-checking with CGWindowList, periodic reconcile |
| `⌘Tab` takeover: if the event tap is disabled, the system switcher comes back | Temporary inconsistency | Tap health is monitored, automatic re-enabling |
| Ad-hoc signed releases are a new app for macOS after every update | Users re-grant Accessibility after each update | Developer ID signing (see "Next") |
| Overlay apps that draw an opaque but empty window | Such a window may appear in the list | Per-app rule once one is found |
| Full-screen games on the menu bar layer or with exclusive display capture | The game is missing from the list | Check a real game with `--diagnose` (see "Next") |

---

## 10. Open questions
1. **App name:** `alt-tab-mac` is a working name. Before publishing, a name that cannot be confused with AltTab would be better.
2. **Default scopes:** is the mapping in the table in 3.1 right?
