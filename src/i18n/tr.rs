// SPDX-License-Identifier: GPL-3.0-or-later

use super::key::Key::{self, *};
use super::template::Template;

pub fn text(key: Key) -> &'static str {
    match key {
        MenuSettings => "Ayarlar…",
        MenuOpenConfig => "Ayar dosyasını aç",
        MenuReloadConfig => "Ayar dosyasını yeniden yükle",
        MenuQuit => "Çık",
        MenuPermissions => "İzinler…",
        MenuEdit => "Düzen",
        MenuCopy => "Kopyala",
        MenuSelectAll => "Tümünü Seç",
        MenuWindow => "Pencere",
        MenuMinimize => "Küçült",
        MenuClose => "Kapat",
        PermissionsIntro => {
            "Alt Tab Mac'in çalışabilmesi için macOS'un bir izin vermesi gerekiyor. Aşağıdaki adımları izleyin; durumlar kendiliğinden güncellenir."
        }
        AccessibilityTitle => "1. Erişilebilirlik (zorunlu)",
        AccessibilityText => {
            "Kısayolu yakalamak ve pencereler arasında geçmek için gerekir. Butona tıklayın, açılan listede Alt Tab Mac'i açık konuma getirin."
        }
        ScreenRecordingTitle => "2. Ekran Kaydı (isteğe bağlı)",
        ScreenRecordingText => {
            "Yalnızca pencere önizlemeleri için gerekir; izin yoksa önizleme yerine uygulama ikonu gösterilir. İzni verdikten sonra uygulamayı yeniden başlatın."
        }
        PermissionGranted => "✓ İzin verildi",
        PermissionMissing => "İzin verilmedi",
        OpenSystemSettings => "Sistem Ayarları'nı aç",
        RestartApp => "Uygulamayı yeniden başlat",
        PermissionsReady => "Her şey hazır, Alt Tab Mac çalışıyor. Denemek için ⌘Tab'a basın.",
        PermissionsWaiting => "Erişilebilirlik izni bekleniyor…",
        PermissionLostAfterUpdate => "Güncellemeden sonra çalışmıyor",
        PermissionsLostAfterUpdate => {
            "macOS güncellenen uygulamayı yeni bir uygulama sayıyor; bu yüzden eski izin açık görünse de artık geçerli değil. “İzni sıfırla”ya tıklayın, ardından açılan listede Alt Tab Mac’i yeniden açın."
        }
        ResetPermission => "İzni sıfırla",

        SettingsTitle => "Alt Tab Mac Ayarları",
        TabGeneral => "Genel",
        TabShortcuts => "Kısayollar",
        TabAppearance => "Görünüm",
        TabWindows => "Pencereler",
        TabPermissions => "İzinler",
        TabAbout => "Hakkında",

        Startup => "Başlangıç",
        LaunchAtLogin => "Oturum açılışında başlat",
        ShowStatusItem => "Menü çubuğunda simge göster",
        StatusItemNote => "Simge gizliyken ayarları açmak için uygulamayı tekrar açın (Finder veya Spotlight).",
        Mouse => "Fare",
        MouseSelection => "Panelde fareyle seçim",
        MouseSelectionNote => "Açıkken fareyle üzerine gelinen öğe seçilir, tıklanınca o pencereye geçilir.",
        Panel => "Panel",
        ShowDelay => "Panel gecikmesi",
        Immediately => "Hemen",
        ShowDelayNote => "Gecikme dolmadan kısayol bırakılırsa panel hiç görünmeden geçiş yapılır.",
        PanelScreen => "Panelin göründüğü ekran",
        ScreenFilter => "\"Mevcut ekran\" filtresi",
        ActiveWindowScreen => "Aktif pencerenin ekranı",
        CursorScreen => "Farenin olduğu ekran",
        PrimaryScreen => "Ana ekran",
        AllScreens => "Tüm ekranlar",
        Language => "Dil",
        LanguageSystem => "Sistem dili",
        Logs => "Loglar",
        LogLevel => "Log seviyesi",
        LogLevelError => "Yalnızca hatalar",
        LogLevelWarn => "Uyarılar ve hatalar",
        LogLevelInfo => "Bilgi",
        LogLevelDebug => "Ayrıntılı (hata ayıklama)",
        LogLevelTrace => "Çok ayrıntılı",
        LogsNote => {
            "Bir sorunu bildirirken seviyeyi \"Ayrıntılı\" yapın, sorunu tekrarlayın ve log dosyasını gönderin. Dosyada en son 2000 satır tutulur."
        }
        ShowLogFile => "Log dosyasını Finder'da göster",
        ReportProblemNote => {
            "Sorun bildirmek için tanılama bilgisini kopyalayıp bildirime yapıştırın. İçinde pencere başlıkları ya da başka kişisel bilgi yoktur."
        }
        CopyDiagnostics => "Tanılama bilgisini kopyala",
        ReportProblem => "GitHub’da sorun bildir…",
        Updates => "Güncellemeler",
        CheckForUpdates => "Günde bir kez güncelleme kontrol et",
        UpdatesNote => "Yalnızca GitHub’dan son sürümün numarası istenir; sizinle ilgili hiçbir şey gönderilmez.",
        CheckNow => "Şimdi kontrol et",
        UpToDate => "En son sürümü kullanıyorsunuz.",
        CheckingForUpdates => "Kontrol ediliyor…",
        UpdateCheckFailed => "Ağ hatası oluştu, güncelleme kontrol edilemedi.",
        DownloadUpdate => "İndir…",

        Theme => "Tema",
        ThemeSystem => "Sistem",
        ThemeLight => "Açık",
        ThemeDark => "Koyu",
        Orientation => "Yönelim",
        OrientationHorizontal => "Yatay (yan yana, başlık altta)",
        OrientationVertical => "Dikey (alt alta, başlık sağda)",
        Sort => "Sıralama",
        SortRecent => "Son kullanılan",
        SortAppName => "Uygulama adı",
        SortGrouped => "Uygulamalara göre gruplu",
        Items => "Öğeler",
        ItemSize => "Öğe boyutu",
        IconSize => "İkon boyutu",
        SizeSmall => "Küçük",
        SizeMedium => "Orta",
        SizeLarge => "Büyük",
        SizeExtraLarge => "Çok büyük",
        ItemPadding => "Öğe iç boşluğu",
        ItemSpacing => "Öğeler arası boşluk",
        StyleNote => "Görünüm stili (ikon / önizleme / liste) her kısayol için Kısayollar sekmesinden seçilir.",
        Text => "Yazı",
        FontFamily => "Yazı tipi",
        SystemFont => "Sistem yazı tipi",
        FontSize => "Yazı boyutu",
        TitleLines => "Başlık satırları",
        OneLine => "1 satır",
        TwoLines => "2 satır",
        ThreeLines => "3 satır",

        WindowKinds => "Listede gösterilecek pencere türleri",
        FloatingPanels => "Yüzen paneller",
        FloatingPanelsNote => "Yazı Tipleri, Renkler, araç paletleri.",
        FinderWithoutWindows => "Penceresi olmayan Finder'ı da listele",
        AlwaysListedNote => {
            "Standart pencereler, her zaman üstte duran pencereler ve diyaloglar (ana pencereyi kilitleyenler dahil) her zaman listelenir."
        }
        SheetsNote => "Pencereye yapışık ekranlar (Kaydet, Yazdır) hiçbir zaman ayrı öğe olarak görünmez.",
        Blacklist => "Kara liste",
        BlacklistNote => "Bu uygulamaların pencereleri hiç gösterilmez.",
        Remove => "Kaldır",
        AddApp => "Uygulama ekle",
        ChooseApp => "Uygulama seçin…",

        ShortcutsIntro => "Tuşları değiştirmek için \"Tuşlar\" düğmesine tıklayıp yeni kombinasyona basın.",
        Enabled => "Etkin",
        Delete => "Sil",
        Keys => "Tuşlar",
        Style => "Stil",
        StyleIcons => "İkon",
        StylePreviews => "Önizleme",
        StylePreviewsWithIcon => "Önizleme + köşede ikon",
        StyleList => "Liste",
        Apps => "Uygulamalar",
        AllApps => "Tüm uygulamalar",
        CurrentApp => "Mevcut uygulama",
        Spaces => "Masaüstleri",
        AllSpaces => "Tüm masaüstleri",
        CurrentSpace => "Mevcut masaüstü",
        Screens => "Ekranlar",
        CurrentScreen => "Mevcut ekran",
        MinimizedWindows => "Küçültülmüş pencereler",
        HiddenApps => "Gizlenmiş uygulamalar",
        AppsWithoutWindows => "Penceresi olmayan uygulamalar",
        NoOpenWindows => "açık pencere yok",
        Show => "Göster",
        ShowAtEnd => "Sona koy",
        Hide => "Gizle",
        AddShortcut => "+ Kısayol ekle",
        PanelKeys => "Panel açıkken tuşlar",
        CloseWindow => "Pencereyi kapat",
        Minimize => "Küçült",
        QuitApp => "Uygulamadan çık",
        HideApp => "Uygulamayı gizle",
        PressKeys => "Tuşlara basın… (Esc: iptal)",

        Donate => "Bağış",
        DonateNote => {
            "Alt Tab Mac ücretsizdir ve her zaman ücretsiz kalacaktır. Ben açık kaynak ile başlayıp sonradan \
             ücretliye dönüştürülmesinden ve basit işler için ücret talep edilmesinden çok rahatsız olan bir \
             yazılım geliştirici olarak bu projeyi sizler için geliştirdim. Bununla birlikte eğer bağış yapmak ve \
             beni desteklemek isterseniz aşağıdaki kripto adreslerime istediğiniz miktarda bağış yapabilirsiniz. \
             Bundan ayrıca mutluluk duyacağım. İlerleyen zamanlarda bağış yapan kişileri burada göstereceğim. \
             Şimdiden teşekkürler."
        }
        Copy => "Kopyala",
        Copied => "Kopyalandı ✓",

        AppDescription => "macOS için hızlı, pencere tabanlı geçiş uygulaması.",
        PanelLatencyUnknown => "Panelin ne kadar hızlı açıldığını görmek için kısayola birkaç kez basın.",
        License => "Lisans",
        LicenseText => {
            "GNU Genel Kamu Lisansı 3.0 (veya sonrası) ile dağıtılan özgür yazılımdır. \
                        Kapalı kaynak kullanım için ayrı ticari lisans gerekir."
        }
    }
}

pub fn template(template: Template, value: &str) -> String {
    match template {
        Template::ScreenName => format!("Ekran: {value}"),
        Template::ShortcutTitle => format!("Kısayol {value}"),
        Template::Version => format!("Sürüm {value}"),
        Template::ConfigFile => format!("Ayar dosyası: {value}"),
        Template::UpdateAvailable => format!("{value} sürümü çıktı."),
        Template::UpdateAvailableMenu => format!("Güncelleme var: {value}…"),
        Template::PanelLatency => {
            format!("Kısayol geldikten sonra panel {value} içinde açılıyor (son basışların ortancası).")
        }
    }
}
