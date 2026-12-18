<p align="center"><img src="packaging/icon/AppIcon.png" width="128" alt="alt-tab-mac ikonu"></p>

# alt-tab-mac

[English](README.md) | **Türkçe**

macOS için hızlı, **pencere tabanlı** geçiş uygulaması. Rust ile sıfırdan yazıldı.
Ücretsiz ve açık kaynak; her zaman öyle kalacak. Web sitesi: https://kodmanyagha.github.io/alt-tab-mac/

- Uygulamalar arasında değil, **pencereler** arasında geçiş yapar (Windows'taki Alt-Tab
  gibi). Aynı uygulamanın üç penceresi üç ayrı öğedir.
- **Sıfır gecikme:** Pencere listesi arka planda sürekli güncel tutulur. Kısayola
  basıldığında sisteme hiçbir şey sorulmaz; panel hazır listeden çizilir. 50 ms'lik hızlı
  basışlar bile çalışır, yavaş uygulamalar (PhpStorm, Electron…) paneli hiç bekletmez.
- **Hafif:** Boştayken işlemci ≈ %0, bellek ~15 MB.
- Intel ve Apple Silicon tek uygulamada, macOS 11 Big Sur ve sonrası.
- Türkçe, İngilizce, Almanca, İspanyolca ve Portekizce arayüz.

<p align="center"><img src="docs/images/icons.gif" alt="İkon stilinde geçiş paneli, seçim pencereden pencereye geçiyor"></p>

## Ekran görüntüleri

| Uygulama ikonlu önizlemeler | Liste |
|-----------------------------|-------|
| <img src="docs/images/previews.gif" alt="Önizleme stili"> | <img src="docs/images/list.gif" alt="Liste stili"> |

| Dikey yerleşim | İzinler sekmesi |
|----------------|-----------------|
| <img src="docs/images/vertical.gif" alt="Dikey yerleşim"> | <img src="docs/images/permissions.png" alt="Ayarlar penceresinin İzinler sekmesi"> |

## Özellikler

- Birden çok kısayol; her birinin kendi kapsamı ve stili var. Varsayılanlar:

  | Kısayol | Gösterilen pencereler |
  |---------|-----------------------|
  | `⌘ Tab` | Tüm uygulamalar, tüm masaüstleri, tüm ekranlar |
  | `⌘ "` | Mevcut uygulama, tüm masaüstleri, tüm ekranlar |
  | `⌥ Tab` | Tüm uygulamalar, mevcut masaüstü, mevcut ekran |
  | `⌥ "` | Mevcut uygulama, mevcut masaüstü, mevcut ekran |

  `"` Tab'ın üstündeki tuştur (ABD klavyede `` ` ``). Tuşlar fiziksel konumlarına göre
  eşleşir, yani her klavye düzeninde çalışır. `⌘ Tab` ve `⌘ "` uygulama çalışırken
  sistemin kısayollarını devralır, uygulama kapanınca geri verir.
- **Stiller:** ikon, önizleme, köşesinde uygulama ikonu olan önizleme, liste.
- **Kısayol başına kapsam:** tüm uygulamalar ya da mevcut uygulama, tüm ya da mevcut
  masaüstü, tüm ya da mevcut ekran; küçültülmüş pencereler ve gizli uygulamalar
  gösterilebilir, gizlenebilir ya da sona konabilir.
- **Penceresi olmayan uygulamalar** (son penceresi kapatılmış Mail, Safari…) da sistemin
  `⌘ Tab`'ındaki gibi listelenir, varsayılan olarak sonda. Seçilince Dock ikonuna tıklanmış
  gibi açılır. "Mevcut masaüstü" ya da "mevcut ekran" kapsamlarında gösterilmez; Finder,
  Pencereler sekmesinden açılmadıkça listelenmez.
- **Panel:** yatay ya da dikey yerleşim, tema (sistem / açık / koyu), öğe ve ikon boyutu,
  iç boşluk ve aralık, yazı tipi ve boyutu, 1–3 satır başlık, sıralama (son kullanılan,
  uygulama adı, uygulamalara göre gruplu); aktif pencerenin ekranında, farenin olduğu
  ekranda, ana ekranda, seçilen bir ekranda ya da tüm ekranlarda gösterim.
- **Pencere türleri:** standart pencereler, her zaman üstte duran pencereler, diyaloglar
  (ana pencereyi kilitleyenler dahil) ve çerçevesini kendisi çizen uygulamaların
  pencereleri her zaman listelenir. Yüzen paneller (Yazı Tipleri, Renkler…) varsayılan
  olarak listelenir ve gizlenebilir. Pencereye yapışık ekranlar (Kaydet, Yazdır), küçük
  widget'lar ve yarı saydam katmanlar hiçbir zaman ayrı öğe olarak görünmez. Denemek için
  `cargo run --example window_zoo` her türden birer pencere açar.
- Hiç gösterilmeyecek uygulamalar için **kara liste**.
- Panel açıkken: `Tab` / `⇧Tab` / ok tuşları ile gezinme, modifier'ı bırakınca ya da
  `Enter` ile geçiş, `Esc` ile iptal, `W` pencereyi kapat, `M` küçült, `Q` uygulamadan
  çık, `H` uygulamayı gizle (tüm tuşlar değiştirilebilir). İsteğe bağlı fareyle seçim.
- Açılışta başlatma, isteğe bağlı menü çubuğu simgesi. Simge gizliyken ayarları açmak
  için uygulamayı tekrar açın (Finder veya Spotlight).
- Kısayollar çalışamıyorsa (Erişilebilirlik izni geri alındı, bir şifre alanı odakta)
  sistemin `⌘ Tab`'ı geçici olarak geri verilir.

## Kurulum

**Homebrew:**
```sh
brew tap kodmanyagha/tap
brew trust kodmanyagha/tap   # yeni Homebrew sürümleri üçüncü taraf tap'ler için onay ister
brew install --cask alt-tab-mac
```

**Elle:** [Releases](../../releases) sayfasından `.dmg` ya da `.zip` indirin, uygulamayı
Uygulamalar klasörüne taşıyın.

Uygulama Apple tarafından onaylanmamıştır (notarize edilmemiş). İlk açılışta macOS
engellerse Finder'da sağ tık → **Aç** deyin ya da şunu çalıştırın:
```sh
xattr -dr com.apple.quarantine /Applications/alt-tab-mac.app
```

### İzinler

Ayarlardaki **İzinler** sekmesi iki izni de anlatır, Sistem Ayarları'nın doğru sayfasını
açar ve her birinin verilip verilmediğini canlı olarak gösterir. İlk açılışta ayarlar bu
sekmede açılır; sonradan menü çubuğu simgesi → **İzinler…** ile ulaşılabilir.

- **Erişilebilirlik** (zorunlu): Sistem Ayarları → Gizlilik ve Güvenlik → Erişilebilirlik.
  İzin verildiği anda uygulama çalışmaya başlar.
- **Ekran Kaydı** (sadece önizleme stilleri için): Sistem Ayarları → Gizlilik ve
  Güvenlik → Ekran ve Sistem Ses Kaydı. İzni verdikten sonra uygulamayı yeniden başlatın
  (İzinler sekmesinde **Uygulamayı yeniden başlat** butonu var).
  İzin yoksa önizleme yerine uygulama ikonu gösterilir.

**Güncellemeden sonra** Erişilebilirlik anahtarı açık göründüğü hâlde kısayollar
çalışmayabilir: uygulama henüz Apple Developer ID ile imzalanmadığı için macOS her yeni
sürümü yeni bir uygulama sayar. İzinler sekmesi bunu fark eder ve **İzni sıfırla** butonunu
gösterir; tıklayın ve listede alt-tab-mac'i yeniden açın.

## Ayarlar

Menü çubuğu simgesi → **Ayarlar…** (`⌘,`). Her değişiklik anında uygulanır ve
`~/Library/Application Support/alt-tab-mac/config.toml` dosyasına kaydedilir. Bu dosya
elle de düzenlenip menüden yeniden yüklenebilir.

**Güncellemeler:** Ayarlar → Genel altındaki "Günde bir kez güncelleme kontrol et" (varsayılan
olarak kapalı) GitHub'dan yalnızca son sürümün numarasını ister; sizinle ilgili hiçbir şey
gönderilmez. "Şimdi kontrol et" bu ayar kapalıyken de çalışır. Yeni sürüm varsa menü çubuğu
menüsünde **Güncelleme var** görünür.

## Çeviriler

Arayüz metinleri `src/i18n/` klasöründe, her dil için bir dosya (`en.rs`, `de.rs`, …). Yeni
bir dil eklemek için `en.rs`'yi kopyalayıp çevirin ve `src/i18n/mod.rs`'nin başındaki kısa
adımları izleyin; eksik kalan her metni derleyici listeler. Pull request'ler memnuniyetle
karşılanır.

## Loglar

Log dosyası `~/Library/Logs/alt-tab-mac.log` konumuna yazılır. Bu, macOS'un uygulama
logları için kullandığı klasördür; Konsol (Console.app) uygulaması da burayı listeler.

- Varsayılan olarak yalnızca **hatalar** yazılır. Seviye istenildiği zaman
  **Ayarlar → Genel → Loglar** bölümünden değiştirilebilir (yalnızca hatalar, uyarılar,
  bilgi, ayrıntılı, çok ayrıntılı); değişiklik yeniden başlatmadan hemen etkili olur.
- Dosyada yalnızca en son **2000 satır** tutulur; eski satırlar kendiliğinden silinir.
- Satırları arka plandaki bir thread yazar, böylece loglama geçiş panelini hiç yavaşlatmaz.
- **Sorun bildirirken:** **Tanılama bilgisini kopyala**'ya, ardından **GitHub’da sorun
  bildir…**'e tıklayıp bilgiyi hata bildirimine yapıştırın (sürümler, izinler, panel hızı ve
  ayar dosyası; pencere başlıkları yoktur). Zor yakalanan sorunlarda ayrıca seviyeyi
  *Ayrıntılı* yapın, sorunu tekrarlayın, **Log dosyasını Finder'da göster**'e tıklayıp
  dosyayı ekleyin. Ayrıntılar [CONTRIBUTING.md](CONTRIBUTING.md) dosyasında.
- **Panel hızı:** Hakkında sekmesi panelin kısayoldan sonra ne kadar hızlı açıldığını
  gösterir (son basışların ortancası); `alt-tab-mac --diagnose` aynı raporu yazdırır.

## Derleme

```sh
scripts/make-icon.sh          # packaging/icon/AppIcon.svg değişince .icns ve README görselini yeniden üretir
scripts/make-demo-gifs.sh     # docs/images/ altındaki README GIF'lerini ve görüntülerini yeniden üretir
scripts/create-dev-cert.sh    # bir kez: yerel imza sertifikası (izinler her derlemede sıfırlanmasın)
scripts/bundle.sh             # universal .app → target/alt-tab-mac.app
scripts/bundle.sh --native    # sadece bu makinenin mimarisi (daha hızlı)
cargo test                    # birim testleri
```

Hata ayıklama:
- Log: `~/Library/Logs/alt-tab-mac.log`; `ALT_TAB_LOG=error|warn|info|debug|trace` ortam
  değişkeni ayarlardaki seviyeyi geçersiz kılar
- `alt-tab-mac --diagnose`: izinler, masaüstleri, pencere türleri, önizleme yakalama testi
- `alt-tab-mac --render-settings <klasör>` / `--render-panel <klasör>`: ayarlar
  sekmelerini ya da paneli ekranda göstermeden PNG olarak kaydeder (`ALT_TAB_LANG=tr|en`
  dili seçer)
- `alt-tab-mac --render-demo <klasör>`: paneli uydurma pencerelerle, her seçim adımı için
  bir PNG olarak kaydeder (`scripts/make-demo-gifs.sh` bunu kullanır)

## Sürüm yayınlama

1. `Cargo.toml`'daki `version` değerini artırın (ör. `0.2.0`) ve commit'leyin.
2. `git tag v0.2.0 && git push origin v0.2.0`
3. GitHub Actions (`.github/workflows/release.yml`) testleri çalıştırır; universal zip,
   dmg, `SHA256SUMS` ve doldurulmuş Homebrew cask dosyasını (`alt-tab-mac.rb`) yeni bir
   GitHub Release'e ekler.
4. Aynı workflow cask'ı [kodmanyagha/homebrew-tap](https://github.com/kodmanyagha/homebrew-tap)
   deposunun `Casks/` klasörüne gönderir (`scripts/push-tap-cask.sh`). Yalnızca tap'e
   yazabilen bir deploy key kullanır; anahtar `HOMEBREW_TAP_DEPLOY_KEY` secret'ında
   durur. Secret yoksa bu adım atlanır.

Yerelde: `scripts/release.sh` ve `scripts/update-cask.sh <kullanıcı/depo>` → `dist/`.
Her push'ta `.github/workflows/ci.yml` biçim, clippy, test ve universal derleme kontrolü
yapar.

## Lisans

[GPL-3.0-or-later](LICENSE). Kapalı kaynak kullanım için ayrı ticari lisans gerekir;
proje sahibiyle iletişime geçin.

## Bağış

Alt Tab Mac ücretsizdir ve her zaman ücretsiz kalacaktır. Ben açık kaynak ile başlayıp
sonradan ücretliye dönüştürülmesinden ve basit işler için ücret talep edilmesinden çok
rahatsız olan bir yazılım geliştirici olarak bu projeyi sizler için geliştirdim. Bununla
birlikte eğer bağış yapmak ve beni desteklemek isterseniz aşağıdaki kripto adreslerime
istediğiniz miktarda bağış yapabilirsiniz. Bundan ayrıca mutluluk duyacağım. İlerleyen
zamanlarda bağış yapan kişileri burada göstereceğim. Şimdiden teşekkürler.

| Ağ | Adres |
|----|-------|
| Bitcoin (BTC) | `bc1qnac4z5363m5ke937gqlkn69jfhcqqz9uv85drv` |
| Ethereum (ETH, USDT...) | `0xa3Ecccc8A958309519659f0d317A0B5eEEd43a26` |
| Solana (SOL) | `A6Q6aYPihLpvZhBvgXbFhxeXVTVb9T5t5jnciJEJ5RXB` |
| TRON (TRX, USDT...) | `TXt2esaLDc7rebiPCC2SUPaqrbao1NnGab` |

Aynı adresler, kopyalama butonlarıyla birlikte, uygulamada **Ayarlar → Hakkında**
bölümünde de var.

---

<p align="center">❤️ ve 🦀 ile yapıldı — <b>Rust'ı seviyorum!</b> (I love Rust!)</p>
