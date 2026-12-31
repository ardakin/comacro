# comacro

Stick drift düzeltmeli gamepad makro kaydedici ve oynatıcı. [English](README.md)

![comacro](docs/images/studio.png)

> **Yalnızca çevrimdışı / tek oyunculu kullanım.** Makro ve sanal kumanda, online oyunların kurallarını ihlal edip hesabını yasaklatabilir. Sorumluluk kullanıcıdadır.

## İndirme

[Releases](https://github.com/ardakin/comacro/releases) sayfasından:

- `comacro_<sürüm>_setup.exe`: kurulum. ViGEmBus sürücüsü yoksa kurmayı önerir.
- `comacro_<sürüm>_portable.zip`: kurulumsuz. [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases) kurulu olmalı.

İndirilenleri `SHA256SUMS.txt` ile doğrulayabilirsin.

**SmartScreen:** dosyalar imzasız olduğu için Windows uyarabilir. "Ek bilgi" ve ardından "Yine de çalıştır".

**WebView2:** gerekli. Windows 11'de hazır gelir; yoksa kurulum indirir.

## Kumanda oyunda görünmüyor mu?

Çökme sonrası kumanda gizli kaldıysa comacro'yu bir kez aç. Ya da "HidHide Configuration Client" uygulamasında "Enable device hiding" seçeneğini kapat.

## Özellikler

- Xbox, PS4, PS5 ve genel kumandalar için canlı görünüm
- Kayıt ve oynatma: tekrar sayısı, hız, geri alınabilir kırpma ve silme
- Renkli girdi geçmişi
- Profiller: yeniden adlandırma, kopyalama, içe/dışa aktarma
- Anlatımlı stick kalibrasyonu ve drift düzeltme (merkez, ölü bölge, her yönde menzil), sanal Xbox 360 kumandasına aktarılır
- İsteğe bağlı [HidHide](https://github.com/nefarius/HidHide/releases) desteği: oyun girdiyi iki kez görmez
- Koyu, gece ve açık tema; Türkçe ve İngilizce
- Kumanda testi: girdiler, dairesellik, tetikler, titreşim
- Genel kısayollar: `F8` kayıt, `F9` oynatma, `Esc` durdurma (değiştirilebilir)

## Denenen kumandalar

| Kumanda | Durum |
|---|---|
| DualSense (Bluetooth) | Denendi: algılama, canlı görünüm, HidHide ile gizleme |
| Xbox 360 (sanal) | Denendi: canlı görünüm, kayıt, geçmiş |
| Fiziksel Xbox, DualShock 4, genel kumandalar | Henüz denenmedi. Geri bildirim beklenir. |

Windows 10/11 x64. Linux planlanıyor ([#11](https://github.com/ardakin/comacro/issues/11)).

## Kaynaktan derleme

Rust (stable), Node 24, CMake ve Visual Studio C++ derleme araçları gerekir.

```powershell
npm ci
```

```powershell
npm run tauri dev
```

Kurulum ve zip (`dist-release/` klasörüne):

```powershell
./scripts/package.ps1
```

`LNK1104` hatası yol uzunluğundandır: `CARGO_TARGET_DIR` değişkenini kısa bir klasöre ayarla.

## Lisans

MIT. Üçüncü taraf çizimler ve sürücüler: [THIRD_PARTY.md](THIRD_PARTY.md). Sony ya da Microsoft ile bağlantısı yoktur.
