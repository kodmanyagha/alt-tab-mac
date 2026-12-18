// SPDX-License-Identifier: GPL-3.0-or-later

use super::key::Key::{self, *};
use super::template::Template;

pub fn text(key: Key) -> &'static str {
    match key {
        MenuSettings => "Ajustes…",
        MenuOpenConfig => "Abrir archivo de configuración",
        MenuReloadConfig => "Recargar archivo de configuración",
        MenuQuit => "Salir",
        MenuPermissions => "Permisos…",
        MenuEdit => "Edición",
        MenuCopy => "Copiar",
        MenuSelectAll => "Seleccionar todo",
        MenuWindow => "Ventana",
        MenuMinimize => "Minimizar",
        MenuClose => "Cerrar",
        PermissionsIntro => {
            "Alt Tab Mac necesita un permiso de macOS para funcionar. Sigue los pasos de abajo; el estado se actualiza solo."
        }
        AccessibilityTitle => "1. Accesibilidad (obligatorio)",
        AccessibilityText => {
            "Necesario para detectar el atajo y cambiar entre ventanas. Haz clic en el botón y activa Alt Tab Mac en la lista que se abre."
        }
        ScreenRecordingTitle => "2. Grabación de pantalla (opcional)",
        ScreenRecordingText => {
            "Solo hace falta para las vistas previas de las ventanas; sin él se muestra el icono de la app en su lugar. Reinicia la app después de concederlo."
        }
        PermissionGranted => "✓ Concedido",
        PermissionMissing => "No concedido",
        OpenSystemSettings => "Abrir Ajustes del Sistema",
        RestartApp => "Reiniciar la app",
        PermissionsReady => "Todo listo, Alt Tab Mac funciona. Pulsa ⌘Tab para probarlo.",
        PermissionsWaiting => "Esperando el permiso de Accesibilidad…",
        PermissionLostAfterUpdate => "No funciona tras la actualización",
        PermissionsLostAfterUpdate => {
            "macOS trata la app actualizada como una app nueva, así que el permiso anterior ya no vale aunque siga pareciendo activado. Haz clic en «Restablecer permiso» y vuelve a activar Alt Tab Mac en la lista que se abre."
        }
        ResetPermission => "Restablecer permiso",

        SettingsTitle => "Ajustes de Alt Tab Mac",
        TabGeneral => "General",
        TabShortcuts => "Atajos",
        TabAppearance => "Apariencia",
        TabWindows => "Ventanas",
        TabPermissions => "Permisos",
        TabAbout => "Acerca de",

        Startup => "Inicio",
        LaunchAtLogin => "Abrir al iniciar sesión",
        ShowStatusItem => "Mostrar icono en la barra de menús",
        StatusItemNote => "Si el icono está oculto, vuelve a abrir la app (Finder o Spotlight) para ver los ajustes.",
        Mouse => "Ratón",
        MouseSelection => "Selección con el ratón en el panel",
        MouseSelectionNote => {
            "Si está activado, al pasar el ratón se selecciona un elemento y al hacer clic se cambia a esa ventana."
        }
        Panel => "Panel",
        ShowDelay => "Retardo del panel",
        Immediately => "Inmediatamente",
        ShowDelayNote => "Si sueltas el atajo antes del retardo, se cambia de ventana sin mostrar el panel.",
        PanelScreen => "Mostrar el panel en",
        ScreenFilter => "Filtro «Pantalla actual»",
        ActiveWindowScreen => "Pantalla de la ventana activa",
        CursorScreen => "Pantalla con el puntero",
        PrimaryScreen => "Pantalla principal",
        AllScreens => "Todas las pantallas",
        Language => "Idioma",
        LanguageSystem => "Idioma del sistema",
        Logs => "Registros",
        LogLevel => "Nivel de registro",
        LogLevelError => "Solo errores",
        LogLevelWarn => "Avisos y errores",
        LogLevelInfo => "Información",
        LogLevelDebug => "Detallado (depuración)",
        LogLevelTrace => "Muy detallado",
        LogsNote => {
            "Para informar de un problema, pon el nivel en «Detallado», reproduce el problema y envía el archivo de registro. El archivo guarda las 2000 líneas más recientes."
        }
        ShowLogFile => "Mostrar el registro en el Finder",
        ReportProblemNote => {
            "Para informar de un problema, copia la información de diagnóstico y pégala en el informe. No contiene títulos de ventanas ni otros datos personales."
        }
        CopyDiagnostics => "Copiar información de diagnóstico",
        ReportProblem => "Informar de un problema en GitHub…",
        Updates => "Actualizaciones",
        CheckForUpdates => "Buscar actualizaciones una vez al día",
        UpdatesNote => "Solo pide a GitHub el número de la última versión; no se envía nada sobre ti.",
        CheckNow => "Comprobar ahora",
        UpToDate => "Tienes la última versión.",
        CheckingForUpdates => "Comprobando…",
        UpdateCheckFailed => "Error de red; no se pudo comprobar si hay actualizaciones.",
        DownloadUpdate => "Descargar…",

        Theme => "Tema",
        ThemeSystem => "Sistema",
        ThemeLight => "Claro",
        ThemeDark => "Oscuro",
        Orientation => "Orientación",
        OrientationHorizontal => "Horizontal (uno al lado de otro, título debajo)",
        OrientationVertical => "Vertical (uno encima de otro, título a la derecha)",
        Sort => "Orden",
        SortRecent => "Usadas recientemente",
        SortAppName => "Nombre de la app",
        SortGrouped => "Agrupadas por app",
        Items => "Elementos",
        ItemSize => "Tamaño de los elementos",
        IconSize => "Tamaño de los iconos",
        SizeSmall => "Pequeño",
        SizeMedium => "Mediano",
        SizeLarge => "Grande",
        SizeExtraLarge => "Muy grande",
        ItemPadding => "Margen interior de los elementos",
        ItemSpacing => "Espacio entre elementos",
        StyleNote => "El estilo (iconos / vistas previas / lista) se elige para cada atajo en la pestaña Atajos.",
        Text => "Texto",
        FontFamily => "Tipo de letra",
        SystemFont => "Tipo de letra del sistema",
        FontSize => "Tamaño de letra",
        TitleLines => "Líneas del título",
        OneLine => "1 línea",
        TwoLines => "2 líneas",
        ThreeLines => "3 líneas",

        WindowKinds => "Tipos de ventana que se muestran",
        FloatingPanels => "Paneles flotantes",
        FloatingPanelsNote => "Tipos de letra, Colores, paletas de herramientas.",
        FinderWithoutWindows => "Mostrar el Finder cuando no tiene ventanas",
        AlwaysListedNote => {
            "Las ventanas normales, las que están siempre encima y los diálogos (incluidos los que bloquean su ventana principal) se muestran siempre."
        }
        SheetsNote => "Las hojas unidas a una ventana (Guardar, Imprimir) nunca aparecen como elementos aparte.",
        Blacklist => "Lista de exclusión",
        BlacklistNote => "Las ventanas de estas apps nunca se muestran.",
        Remove => "Quitar",
        AddApp => "Añadir app",
        ChooseApp => "Elige una app…",

        ShortcutsIntro => "Para cambiar las teclas, haz clic en el botón «Teclas» y pulsa la nueva combinación.",
        Enabled => "Activado",
        Delete => "Eliminar",
        Keys => "Teclas",
        Style => "Estilo",
        StyleIcons => "Iconos",
        StylePreviews => "Vistas previas",
        StylePreviewsWithIcon => "Vistas previas + icono en la esquina",
        StyleList => "Lista",
        Apps => "Apps",
        AllApps => "Todas las apps",
        CurrentApp => "App actual",
        Spaces => "Escritorios",
        AllSpaces => "Todos los escritorios",
        CurrentSpace => "Escritorio actual",
        Screens => "Pantallas",
        CurrentScreen => "Pantalla actual",
        MinimizedWindows => "Ventanas minimizadas",
        HiddenApps => "Apps ocultas",
        AppsWithoutWindows => "Apps sin ventanas",
        NoOpenWindows => "sin ventanas abiertas",
        Show => "Mostrar",
        ShowAtEnd => "Mostrar al final",
        Hide => "Ocultar",
        AddShortcut => "+ Añadir atajo",
        PanelKeys => "Teclas con el panel abierto",
        CloseWindow => "Cerrar ventana",
        Minimize => "Minimizar",
        QuitApp => "Salir de la app",
        HideApp => "Ocultar la app",
        PressKeys => "Pulsa las teclas… (Esc: cancelar)",

        Donate => "Donar",
        DonateNote => {
            "Alt Tab Mac es gratis y lo será siempre. Como desarrollador al que le molestan mucho los proyectos que empiezan siendo de código abierto y luego pasan a ser de pago, y que se cobre dinero por cosas sencillas, hice este proyecto para todo el mundo. Aun así, si quieres apoyarme con una donación, puedes enviar la cantidad que quieras a mis direcciones de criptomonedas de abajo. Me haría muy feliz. En el futuro mostraré aquí a quienes hayan donado. ¡Gracias de antemano!"
        }
        Copy => "Copiar",
        Copied => "Copiado ✓",

        AppDescription => "Un selector de ventanas rápido para macOS.",
        PanelLatencyUnknown => "Pulsa el atajo unas cuantas veces para ver lo rápido que se abre el panel.",
        License => "Licencia",
        LicenseText => {
            "Software libre distribuido bajo la GNU General Public License 3.0 (o posterior). El uso en software de código cerrado requiere una licencia comercial aparte."
        }
    }
}

pub fn template(template: Template, value: &str) -> String {
    match template {
        Template::ScreenName => format!("Pantalla: {value}"),
        Template::ShortcutTitle => format!("Atajo {value}"),
        Template::Version => format!("Versión {value}"),
        Template::ConfigFile => format!("Archivo de configuración: {value}"),
        Template::UpdateAvailable => format!("La versión {value} está disponible."),
        Template::UpdateAvailableMenu => format!("Actualización disponible: {value}…"),
        Template::PanelLatency => {
            format!("El panel se abre {value} después de recibir el atajo (mediana de las últimas pulsaciones).")
        }
    }
}
