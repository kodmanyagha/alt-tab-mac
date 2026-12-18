// SPDX-License-Identifier: GPL-3.0-or-later

use super::key::Key::{self, *};
use super::template::Template;

pub fn text(key: Key) -> &'static str {
    match key {
        MenuSettings => "Einstellungen…",
        MenuOpenConfig => "Konfigurationsdatei öffnen",
        MenuReloadConfig => "Konfigurationsdatei neu laden",
        MenuQuit => "Beenden",
        MenuPermissions => "Berechtigungen…",
        MenuEdit => "Bearbeiten",
        MenuCopy => "Kopieren",
        MenuSelectAll => "Alles auswählen",
        MenuWindow => "Fenster",
        MenuMinimize => "Im Dock ablegen",
        MenuClose => "Schließen",
        PermissionsIntro => {
            "Alt Tab Mac braucht eine Berechtigung von macOS, um zu funktionieren. Folge den Schritten unten; der Status aktualisiert sich von selbst."
        }
        AccessibilityTitle => "1. Bedienungshilfen (erforderlich)",
        AccessibilityText => {
            "Wird benötigt, um das Tastenkürzel abzufangen und zwischen Fenstern zu wechseln. Klicke auf die Schaltfläche und schalte Alt Tab Mac in der Liste ein, die sich öffnet."
        }
        ScreenRecordingTitle => "2. Bildschirmaufnahme (optional)",
        ScreenRecordingText => {
            "Nur für Fenstervorschauen nötig; ohne sie wird statt der Vorschau das App-Symbol gezeigt. Starte die App nach dem Erteilen neu."
        }
        PermissionGranted => "✓ Erteilt",
        PermissionMissing => "Nicht erteilt",
        OpenSystemSettings => "Systemeinstellungen öffnen",
        RestartApp => "App neu starten",
        PermissionsReady => "Alles bereit, Alt Tab Mac funktioniert. Drücke ⌘Tab zum Ausprobieren.",
        PermissionsWaiting => "Warte auf die Berechtigung für Bedienungshilfen…",
        PermissionLostAfterUpdate => "Funktioniert nach dem Update nicht",
        PermissionsLostAfterUpdate => {
            "macOS behandelt die aktualisierte App als neue App, daher gilt die alte Berechtigung nicht mehr, obwohl sie noch eingeschaltet aussieht. Klicke auf „Berechtigung zurücksetzen“ und schalte Alt Tab Mac in der Liste, die sich öffnet, wieder ein."
        }
        ResetPermission => "Berechtigung zurücksetzen",

        SettingsTitle => "Alt Tab Mac – Einstellungen",
        TabGeneral => "Allgemein",
        TabShortcuts => "Kurzbefehle",
        TabAppearance => "Darstellung",
        TabWindows => "Fenster",
        TabPermissions => "Berechtigungen",
        TabAbout => "Über",

        Startup => "Start",
        LaunchAtLogin => "Bei der Anmeldung starten",
        ShowStatusItem => "Symbol in der Menüleiste zeigen",
        StatusItemNote => {
            "Ist das Symbol ausgeblendet, öffne die App erneut (Finder oder Spotlight), um die Einstellungen zu zeigen."
        }
        Mouse => "Maus",
        MouseSelection => "Mausauswahl im Panel",
        MouseSelectionNote => {
            "Wenn aktiv, wählt das Darüberfahren ein Element aus und ein Klick wechselt zu diesem Fenster."
        }
        Panel => "Panel",
        ShowDelay => "Panel-Verzögerung",
        Immediately => "Sofort",
        ShowDelayNote => "Wird das Kürzel vor Ablauf der Verzögerung losgelassen, wird ohne Panel gewechselt.",
        PanelScreen => "Panel zeigen auf",
        ScreenFilter => "Filter „Aktueller Bildschirm“",
        ActiveWindowScreen => "Bildschirm des aktiven Fensters",
        CursorScreen => "Bildschirm mit dem Mauszeiger",
        PrimaryScreen => "Hauptbildschirm",
        AllScreens => "Alle Bildschirme",
        Language => "Sprache",
        LanguageSystem => "Systemsprache",
        Logs => "Protokolle",
        LogLevel => "Protokollstufe",
        LogLevelError => "Nur Fehler",
        LogLevelWarn => "Warnungen und Fehler",
        LogLevelInfo => "Info",
        LogLevelDebug => "Ausführlich (Fehlersuche)",
        LogLevelTrace => "Sehr ausführlich",
        LogsNote => {
            "Wenn du ein Problem meldest, stelle die Stufe auf „Ausführlich“, reproduziere das Problem und sende die Protokolldatei. Die Datei behält die neuesten 2000 Zeilen."
        }
        ShowLogFile => "Protokolldatei im Finder zeigen",
        ReportProblemNote => {
            "Um ein Problem zu melden, kopiere die Diagnoseinformationen und füge sie in die Meldung ein. Sie enthalten keine Fenstertitel oder anderen persönlichen Daten."
        }
        CopyDiagnostics => "Diagnoseinformationen kopieren",
        ReportProblem => "Problem auf GitHub melden…",
        Updates => "Updates",
        CheckForUpdates => "Einmal am Tag nach Updates suchen",
        UpdatesNote => "Fragt GitHub nur nach der Nummer der neuesten Version; über dich wird nichts gesendet.",
        CheckNow => "Jetzt prüfen",
        UpToDate => "Du hast die neueste Version.",
        CheckingForUpdates => "Wird geprüft…",
        UpdateCheckFailed => "Netzwerkfehler, Updates konnten nicht geprüft werden.",
        DownloadUpdate => "Laden…",

        Theme => "Design",
        ThemeSystem => "System",
        ThemeLight => "Hell",
        ThemeDark => "Dunkel",
        Orientation => "Ausrichtung",
        OrientationHorizontal => "Horizontal (nebeneinander, Titel darunter)",
        OrientationVertical => "Vertikal (untereinander, Titel rechts)",
        Sort => "Sortierung",
        SortRecent => "Zuletzt benutzt",
        SortAppName => "App-Name",
        SortGrouped => "Nach App gruppiert",
        Items => "Elemente",
        ItemSize => "Elementgröße",
        IconSize => "Symbolgröße",
        SizeSmall => "Klein",
        SizeMedium => "Mittel",
        SizeLarge => "Groß",
        SizeExtraLarge => "Sehr groß",
        ItemPadding => "Innenabstand der Elemente",
        ItemSpacing => "Abstand zwischen Elementen",
        StyleNote => "Der Stil (Symbole / Vorschauen / Liste) wird pro Kurzbefehl im Tab „Kurzbefehle“ gewählt.",
        Text => "Text",
        FontFamily => "Schrift",
        SystemFont => "Systemschrift",
        FontSize => "Schriftgröße",
        TitleLines => "Titelzeilen",
        OneLine => "1 Zeile",
        TwoLines => "2 Zeilen",
        ThreeLines => "3 Zeilen",

        WindowKinds => "Anzuzeigende Fensterarten",
        FloatingPanels => "Schwebende Paletten",
        FloatingPanelsNote => "Schriften, Farben, Werkzeugpaletten.",
        FinderWithoutWindows => "Finder auch ohne Fenster auflisten",
        AlwaysListedNote => {
            "Normale Fenster, immer oben liegende Fenster und Dialoge (auch solche, die ihr Hauptfenster blockieren) werden immer aufgelistet."
        }
        SheetsNote => "An ein Fenster angehängte Sheets (Sichern, Drucken) werden nie als eigene Elemente gezeigt.",
        Blacklist => "Ausschlussliste",
        BlacklistNote => "Fenster dieser Apps werden nie gezeigt.",
        Remove => "Entfernen",
        AddApp => "App hinzufügen",
        ChooseApp => "App auswählen…",

        ShortcutsIntro => {
            "Um die Tasten zu ändern, klicke auf die Schaltfläche „Tasten“ und drücke die neue Kombination."
        }
        Enabled => "Aktiviert",
        Delete => "Löschen",
        Keys => "Tasten",
        Style => "Stil",
        StyleIcons => "Symbole",
        StylePreviews => "Vorschauen",
        StylePreviewsWithIcon => "Vorschauen + Symbol in der Ecke",
        StyleList => "Liste",
        Apps => "Apps",
        AllApps => "Alle Apps",
        CurrentApp => "Aktuelle App",
        Spaces => "Schreibtische",
        AllSpaces => "Alle Schreibtische",
        CurrentSpace => "Aktueller Schreibtisch",
        Screens => "Bildschirme",
        CurrentScreen => "Aktueller Bildschirm",
        MinimizedWindows => "Minimierte Fenster",
        HiddenApps => "Ausgeblendete Apps",
        AppsWithoutWindows => "Apps ohne Fenster",
        NoOpenWindows => "keine offenen Fenster",
        Show => "Zeigen",
        ShowAtEnd => "Am Ende zeigen",
        Hide => "Ausblenden",
        AddShortcut => "+ Kurzbefehl hinzufügen",
        PanelKeys => "Tasten bei geöffnetem Panel",
        CloseWindow => "Fenster schließen",
        Minimize => "Minimieren",
        QuitApp => "App beenden",
        HideApp => "App ausblenden",
        PressKeys => "Tasten drücken… (Esc: abbrechen)",

        Donate => "Spenden",
        DonateNote => {
            "Alt Tab Mac ist kostenlos und wird es immer bleiben. Als Softwareentwickler, den Projekte sehr stören, die als Open Source beginnen und später kostenpflichtig werden, und dass für einfache Dinge Geld verlangt wird, habe ich dieses Projekt für euch alle gebaut. Wenn du mich trotzdem mit einer Spende unterstützen möchtest, kannst du einen beliebigen Betrag an meine Krypto-Adressen unten senden. Das würde mich sehr freuen. Künftig werde ich hier die Spender auflisten. Vielen Dank im Voraus!"
        }
        Copy => "Kopieren",
        Copied => "Kopiert ✓",

        AppDescription => "Ein schneller, fensterbasierter Umschalter für macOS.",
        PanelLatencyUnknown => "Drücke das Kürzel ein paar Mal, um zu sehen, wie schnell sich das Panel öffnet.",
        License => "Lizenz",
        LicenseText => {
            "Freie Software unter der GNU General Public License 3.0 (oder später). Für die Nutzung in Closed-Source-Software ist eine separate kommerzielle Lizenz nötig."
        }
    }
}

pub fn template(template: Template, value: &str) -> String {
    match template {
        Template::ScreenName => format!("Bildschirm: {value}"),
        Template::ShortcutTitle => format!("Kurzbefehl {value}"),
        Template::Version => format!("Version {value}"),
        Template::ConfigFile => format!("Konfigurationsdatei: {value}"),
        Template::UpdateAvailable => format!("Version {value} ist verfügbar."),
        Template::UpdateAvailableMenu => format!("Update verfügbar: {value}…"),
        Template::PanelLatency => {
            format!("Das Panel öffnet sich {value} nach Eingang des Kürzels (Median der letzten Aufrufe).")
        }
    }
}
