// SPDX-License-Identifier: GPL-3.0-or-later

use super::key::Key::{self, *};
use super::template::Template;

pub fn text(key: Key) -> &'static str {
    match key {
        MenuSettings => "Settings…",
        MenuOpenConfig => "Open Config File",
        MenuReloadConfig => "Reload Config File",
        MenuQuit => "Quit",
        MenuPermissions => "Permissions…",
        MenuEdit => "Edit",
        MenuCopy => "Copy",
        MenuSelectAll => "Select All",
        MenuWindow => "Window",
        MenuMinimize => "Minimize",
        MenuClose => "Close",
        PermissionsIntro => {
            "Alt Tab Mac needs a permission from macOS before it can work. Follow the steps below; the status updates by itself."
        }
        AccessibilityTitle => "1. Accessibility (required)",
        AccessibilityText => {
            "Needed to catch the shortcut and switch between windows. Click the button and turn Alt Tab Mac on in the list that opens."
        }
        ScreenRecordingTitle => "2. Screen Recording (optional)",
        ScreenRecordingText => {
            "Only needed for window previews; without it, the app icon is shown instead of the preview. Restart the app after granting it."
        }
        PermissionGranted => "✓ Granted",
        PermissionMissing => "Not granted",
        OpenSystemSettings => "Open System Settings",
        RestartApp => "Restart app",
        PermissionsReady => "All set, Alt Tab Mac is working. Press ⌘Tab to try it.",
        PermissionsWaiting => "Waiting for Accessibility permission…",
        PermissionLostAfterUpdate => "Not working after the update",
        PermissionsLostAfterUpdate => {
            "macOS treats the updated app as a new app, so the old permission no longer applies even though it still looks on. Click “Reset permission”, then turn Alt Tab Mac on again in the list that opens."
        }
        ResetPermission => "Reset permission",

        SettingsTitle => "Alt Tab Mac Settings",
        TabGeneral => "General",
        TabShortcuts => "Shortcuts",
        TabAppearance => "Appearance",
        TabWindows => "Windows",
        TabPermissions => "Permissions",
        TabAbout => "About",

        Startup => "Startup",
        LaunchAtLogin => "Launch at login",
        ShowStatusItem => "Show icon in menu bar",
        StatusItemNote => "When the icon is hidden, open the app again (Finder or Spotlight) to show settings.",
        Mouse => "Mouse",
        MouseSelection => "Mouse selection in panel",
        MouseSelectionNote => "When on, hovering selects an item and clicking switches to that window.",
        Panel => "Panel",
        ShowDelay => "Panel delay",
        Immediately => "Immediately",
        ShowDelayNote => "If the shortcut is released before the delay, it switches without showing the panel.",
        PanelScreen => "Show panel on",
        ScreenFilter => "\"Current screen\" filter",
        ActiveWindowScreen => "Screen of active window",
        CursorScreen => "Screen with mouse pointer",
        PrimaryScreen => "Main screen",
        AllScreens => "All screens",
        Language => "Language",
        LanguageSystem => "System language",
        Logs => "Logs",
        LogLevel => "Log level",
        LogLevelError => "Errors only",
        LogLevelWarn => "Warnings and errors",
        LogLevelInfo => "Info",
        LogLevelDebug => "Detailed (debugging)",
        LogLevelTrace => "Very detailed",
        LogsNote => {
            "When reporting a problem, set the level to \"Detailed\", reproduce the problem and send the log file. The file keeps the newest 2000 lines."
        }
        ShowLogFile => "Show log file in Finder",
        ReportProblemNote => {
            "To report a problem, copy the diagnostic info and paste it into the issue. It holds no window titles or other personal data."
        }
        CopyDiagnostics => "Copy diagnostic info",
        ReportProblem => "Report a problem on GitHub…",
        Updates => "Updates",
        CheckForUpdates => "Check for updates once a day",
        UpdatesNote => "Only asks GitHub for the number of the latest version; nothing is sent about you.",
        CheckNow => "Check now",
        UpToDate => "You have the latest version.",
        CheckingForUpdates => "Checking…",
        UpdateCheckFailed => "A network error occurred; could not check for updates.",
        DownloadUpdate => "Download…",

        Theme => "Theme",
        ThemeSystem => "System",
        ThemeLight => "Light",
        ThemeDark => "Dark",
        Orientation => "Orientation",
        OrientationHorizontal => "Horizontal (side by side, title below)",
        OrientationVertical => "Vertical (stacked, title on the right)",
        Sort => "Sort order",
        SortRecent => "Recently used",
        SortAppName => "App name",
        SortGrouped => "Grouped by app",
        Items => "Items",
        ItemSize => "Item size",
        IconSize => "Icon size",
        SizeSmall => "Small",
        SizeMedium => "Medium",
        SizeLarge => "Large",
        SizeExtraLarge => "Extra large",
        ItemPadding => "Item padding",
        ItemSpacing => "Spacing between items",
        StyleNote => "The style (icons / previews / list) is chosen per shortcut in the Shortcuts tab.",
        Text => "Text",
        FontFamily => "Font",
        SystemFont => "System font",
        FontSize => "Font size",
        TitleLines => "Title lines",
        OneLine => "1 line",
        TwoLines => "2 lines",
        ThreeLines => "3 lines",

        WindowKinds => "Window types to show",
        FloatingPanels => "Floating panels",
        FloatingPanelsNote => "Fonts, Colors, tool palettes.",
        FinderWithoutWindows => "List Finder when it has no windows",
        AlwaysListedNote => {
            "Standard windows, always-on-top windows and dialogs (including the ones that block their main window) are always listed."
        }
        SheetsNote => "Sheets attached to a window (Save, Print) are never shown as separate items.",
        Blacklist => "Blacklist",
        BlacklistNote => "Windows of these apps are never shown.",
        Remove => "Remove",
        AddApp => "Add app",
        ChooseApp => "Choose an app…",

        ShortcutsIntro => "To change keys, click the \"Keys\" button and press the new combination.",
        Enabled => "Enabled",
        Delete => "Delete",
        Keys => "Keys",
        Style => "Style",
        StyleIcons => "Icons",
        StylePreviews => "Previews",
        StylePreviewsWithIcon => "Previews + icon in corner",
        StyleList => "List",
        Apps => "Apps",
        AllApps => "All apps",
        CurrentApp => "Current app",
        Spaces => "Desktops",
        AllSpaces => "All desktops",
        CurrentSpace => "Current desktop",
        Screens => "Screens",
        CurrentScreen => "Current screen",
        MinimizedWindows => "Minimized windows",
        HiddenApps => "Hidden apps",
        AppsWithoutWindows => "Apps without windows",
        NoOpenWindows => "no open windows",
        Show => "Show",
        ShowAtEnd => "Show at end",
        Hide => "Hide",
        AddShortcut => "+ Add shortcut",
        PanelKeys => "Keys while the panel is open",
        CloseWindow => "Close window",
        Minimize => "Minimize",
        QuitApp => "Quit app",
        HideApp => "Hide app",
        PressKeys => "Press keys… (Esc: cancel)",

        Donate => "Donate",
        DonateNote => {
            "Alt Tab Mac is free and will always stay free. As a software developer who is deeply bothered by \
             projects that start as open source and later turn paid, and by charging money for simple things, \
             I built this project for all of you. That said, if you would like to donate and support me, you can \
             send any amount you like to my crypto addresses below. It would make me very happy. In the future, \
             I will list the people who donated here. Thank you in advance!"
        }
        Copy => "Copy",
        Copied => "Copied ✓",

        AppDescription => "A fast, window-based switcher for macOS.",
        PanelLatencyUnknown => "Press the shortcut a few times to see how fast the panel opens.",
        License => "License",
        LicenseText => {
            "Free software distributed under the GNU General Public License 3.0 (or later). \
                        Closed-source use requires a separate commercial license."
        }
    }
}

pub fn template(template: Template, value: &str) -> String {
    match template {
        Template::ScreenName => format!("Screen: {value}"),
        Template::ShortcutTitle => format!("Shortcut {value}"),
        Template::Version => format!("Version {value}"),
        Template::ConfigFile => format!("Config file: {value}"),
        Template::UpdateAvailable => format!("Version {value} is available."),
        Template::UpdateAvailableMenu => format!("Update Available: {value}…"),
        Template::PanelLatency => {
            format!("The panel opens {value} after the shortcut arrives (median of the latest presses).")
        }
    }
}
