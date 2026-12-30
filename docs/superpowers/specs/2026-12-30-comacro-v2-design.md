# comacro v2 tasarımı

## Amaç
v1'i temel alıp uygulamayı yeniden yazmak: bağlı kumandanın kendi görseli üzerinde çalışan güzel bir arayüz, güvenilir makro kayıt/oynatma, stick drift düzeltme, düzgün kurulum ve açık kaynak yayını.

## Hedefler
- Xbox, PS4, PS5 ve genel kumanda için ayrı SVG görünümü, canlı girdi gösterimi
- Makro kaydı, döngülü oynatma, profil yönetimi
- Stick drift ölçümü ve düzeltmesi
- Setup ve portable zip, GitHub Releases
- Lisans, İngilizce ve Türkçe README

## Hedef dışı (v2.0.0)
- Linux sürümü (#11, sonraki sürüm)
- Sanal DualShock/DualSense çıkışı. Çıkış yalnızca sanal Xbox 360.
- Gyro, touchpad, titreşim, adaptif tetik
- Klavye/fare makrosu

## İstenmeyenler
- Anti-cheat atlatma ya da tespitten kaçma özelliği
- Hesap, telemetri, ağ bağlantısı
- Oyunun fiziksel ve sanal kumandayı birlikte görmesine sessizce izin vermek

## Yaklaşımlar
| Yaklaşım | Artı | Eksi | Sonuç |
|---|---|---|---|
| Tauri 2 + Rust + Svelte | SVG doğal, küçük paket, Linux'a taşınabilir | Baştan yazım | **Seçildi** |
| C# + Avalonia | Windows API rahat | SVG animasyonu zahmetli | Elendi |
| Python + pywebview | v1 mantığı kalır | Büyük exe, antivirüs alarmı | Elendi |

## Kısıtlar
- Windows 10/11 x64.
- Tauri 2 kararlı sürümü (3.x şu an alpha).
- Sanal kumanda: ViGEmBus 1.22.0. Proje emekli; çıkış katmanı soyut olacak (#2).
- `vigem-client` 0.1.4 son olarak 2022'de güncellenmiş. Sorun çıkarsa çatallanır ya da doğrudan ViGEmClient bağlanır.

## Mimari
```
crates/
  core/       saf Rust: girdi modeli, drift filtresi, makro motoru, profil formatı
  platform/   trait'ler + Windows uygulaması (SDL3, ViGEm, HidHide)
src-tauri/    komutlar, olaylar, ayarlar, kısayollar
src/          Svelte arayüz, SVG'ler, dil dosyaları
```
`core` donanıma dokunmaz, tamamı birim testlidir. Linux için yalnızca `platform` içine yeni uygulama eklenir.

### Veri akışı
SDL3 girdi → drift filtresi → (kayıt | canlı aktarım | oynatma) → sanal kumanda. Arayüz yaklaşık 60 Hz durum olayı alır; motor arayüzden bağımsız iş parçacığında çalışır.

- Uygulama kendi sanal kumandasını girdi listesinden **filtreler**; aksi halde geri besleme döngüsü oluşur.
- Kayıt düzeltilmiş girdiyi 1 ms çözünürlüklü zaman damgasıyla saklar; yalnızca değişen durumlar yazılır.
- Oynatma sırasında fiziksel girdi aktarılmaz.

## Çalışma modları
- **Boşta:** yalnızca görüntüleme.
- **Düzeltme modu:** düzeltilmiş girdi sanal kumandaya canlı aktarılır.
- **Kayıt**, **Oynatma** (sonsuz ya da N kez, hız ayarlı).

## Stick drift
- Ölçüm: stick serbestken birkaç saniye örnekle; merkez kayması ve gürültü yarıçapı.
- Düzeltme: merkez ofseti, dairesel iç ve dış deadzone, yeniden ölçekleme. Ayar kumanda ve stick başına.
- Ham ve düzeltilmiş nokta yan yana gösterilir.
- HidHide isteğe bağlıdır. Yoksa arayüz "oyun çift girdi görebilir" uyarısı verir. Uygulama kendini HidHide izin listesine ekler; kapanırken gizlemeyi geri alır, çökme sonrası açılışta da geri alır.

## Arayüz
```
┌──────────┬─────────────────────────────────┬──────────────┐
│ Profiller│  PS5 · DualSense          ● Bağlı│  Sekmeler:   │
│  drift   │                                  │  Makro       │
│  farm    │        [ canlı kumanda SVG ]     │  Drift       │
│  + yeni  │                                  │  Ayarlar     │
│          ├─────────────────────────────────┤              │
│          │ ⏺ Kayıt  ▶ Oynat  zaman çizelgesi│             │
└──────────┴─────────────────────────────────┴──────────────┘
```
- Kumanda tipi SDL3'ten alınır, elle değiştirilebilir.
- SVG'ler gerçek kumanda çizimleridir (MIT, kaynaklar `THIRD_PARTY.md`), marka logoları kalır; genel kumanda logosuzdur. Her tuş ve eksen ayrı `id` taşır.
- Koyu tema varsayılan, açık tema var. TR ve EN.

## Profiller ve ayarlar
- `%APPDATA%\comacro\` altında, JSON, `version: 2`.
- v1 profilleri içe aktarılır. v1 ham indeks sakladığı için içe aktarma Xbox düzenini varsayar ve kullanıcıya bunu söyler.
- Zaman çizelgesi: baş/son kırpma ve aralık silme. Serbest adım düzenleyici yok.

## Kısayollar
F8 kayıt, F9 oynatma, ESC acil durdurma; değiştirilebilir. ESC yalnızca kayıt/oynatma sırasında yakalanır, diğer zamanlarda oyuna kalır. Durdurma her durumda sanal kumandayı sıfırlar.

## Hatalar
- ViGEmBus yok: kayıt ve görüntüleme çalışır, çıkış özellikleri kapalı, kurulum yönlendirmesi gösterilir.
- Kumanda koparsa: kayıt durur ve korunur, canlı aktarım sıfırlanır.
- Bozuk profil: açılmaz, dosyaya dokunulmaz.

## Kurulum ve yayın
- NSIS setup (Tauri bundler) ve portable zip. ViGEmBus yoksa setup resmi yükleyiciyi çalıştırmayı önerir.
- Sürücü exe'si repodan çıkarılır; release derlemesi resmi kaynaktan indirip SHA256 doğrular. Git geçmişi yeniden yazılmaz.
- GitHub Actions: PR'da test ve derleme (Linux'ta `core` testleri dahil); `v*` tag'inde setup, zip, SHA256.
- İmzasız exe için SmartScreen uyarısı README'de belirtilir.
- Lisans MIT. v2 sürümü `2.0.0`.

## Test
- `core`: drift filtresi, profil dönüşümü, oynatma zamanlaması için birim testleri.
- `platform` sahte uygulamasıyla motor testleri.
- Gerçek kumanda testi elle yapılır (Xbox, PS4, PS5). Donanım olmadan "destekleniyor" denmez.

## Uygulayıcıya bırakılan
Renkler, yazı tipi, Rust modül ayrımı, durum yönetimi, SVG çizim ayrıntıları.

## Uygulama sırası
1. İskelet, `core` ve CI
2. Gamepad algılama ve SVG arayüz
3. Sanal çıkış ve makro motoru
4. Drift düzeltme ve HidHide
5. Kurulum, release, README
