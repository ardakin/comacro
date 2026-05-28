# 🎮 Forza Macro Studio

Forza Horizon için gamepad makro kaydedici ve oynatıcı.  
Fiziksel gamepad girişlerini zamanlama bilgisiyle kaydeder, JSON profil olarak saklar ve sanal Xbox 360 kontrolcüsü üzerinden sonsuz döngüde oynatır.

---

> **⚠️ UYARI — Yalnızca Offline / Tek Oyunculu Kullanım İçindir**  
> Bu uygulama **yalnızca offline / tek oyunculu test** amacıyla tasarlanmıştır.  
> Makroların online veya rekabetçi oyun modlarında kullanılması, oyunun **Kullanım Koşullarını ihlal edebilir** ve hesabınızın yasaklanmasına yol açabilir.  
> **Tüm sorumluluk kullanıcıya aittir.**

---

## 📋 İçindekiler

- [Özellikler](#özellikler)
- [Gereksinimler](#gereksinimler)
- [Kurulum](#kurulum)
- [EXE Derleme](#exe-derleme)
- [Kurulum Paketi (Setup) Oluşturma](#kurulum-paketi-setup-oluşturma)
- [Kullanım](#kullanım)
- [Eksen (Axis) Eşleştirme Ayarları](#eksen-axis-eşleştirme-ayarları)
- [Kısayol Tuşları](#kısayol-tuşları)
- [Sorun Giderme](#sorun-giderme)

---

## ✨ Özellikler

- **Makro Kayıt**: Fiziksel gamepad'den buton ve eksen değerlerini 20 ms aralıklarla kaydeder.
- **Makro Oynatma**: Kaydedilen girişleri sanal Xbox 360 kontrolcüsü üzerinden sonsuz döngüde oynatır.
- **Profil Yönetimi**: Makrolar JSON formatında `profiles/` klasörüne kaydedilir/yüklenir.
- **Canlı Girdi Gösterimi**: Anlık buton ve eksen değerlerini GUI üzerinde gösterir.
- **Küresel Kısayollar**: F8, F9, ESC tuşlarıyla hızlı kontrol.
- **Modern Arayüz**: customtkinter ile koyu temalı, şık arayüz.

---

## 📦 Gereksinimler

| Yazılım | Açıklama |
|---------|----------|
| **Python 3.8+** | [python.org/downloads](https://www.python.org/downloads/) |
| **ViGEmBus** | Sanal gamepad sürücüsü — [GitHub Releases](https://github.com/ViGEm/ViGEmBus/releases) |
| **Inno Setup 6** | *(Opsiyonel — setup oluşturmak için)* — [jrsoftware.org](https://jrsoftware.org/isdl.php) |

Python kütüphaneleri (`requirements.txt`):
- `customtkinter` — Modern GUI
- `pygame` — Fiziksel gamepad okuma
- `vgamepad` — Sanal Xbox 360 kontrolcüsü
- `pynput` — Küresel klavye kısayolları
- `pyinstaller` — EXE derleme

---

## 🔧 Kurulum

### 1. Python Kur
[python.org](https://www.python.org/downloads/) adresinden Python 3.8+ indir ve kur.  
Kurulumda **"Add Python to PATH"** seçeneğini işaretle.

### 2. Bağımlılıkları Kur
Proje klasöründe `install_requirements.bat` dosyasını çift tıkla.  
Ya da terminalde:
```bash
pip install -r requirements.txt
```

### 3. ViGEmBus Sürücüsünü Kur
`bootstrap.ps1` dosyasını PowerShell ile çalıştır:
```powershell
powershell -ExecutionPolicy Bypass -File bootstrap.ps1
```
Veya [GitHub Releases](https://github.com/ViGEm/ViGEmBus/releases) sayfasından manuel indir ve kur.

### 4. Uygulamayı Çalıştır
```bash
python app.py
```

---

## 🏗️ EXE Derleme

`build.bat` dosyasını çift tıkla.  
Başarılı olursa `dist\ForzaMacroStudio.exe` oluşur.

> **Not**: İkon eklemek istiyorsan `assets\icon.ico` dosyasını yerleştir.  
> build.bat otomatik olarak algılayıp kullanır.

---

## 📦 Kurulum Paketi (Setup) Oluşturma

1. [Inno Setup 6](https://jrsoftware.org/isdl.php) kur.
2. Önce `build.bat` ile EXE'yi oluştur.
3. `build_installer.bat` dosyasını çift tıkla.
4. Başarılı olursa `installer\ForzaMacroStudio_Setup.exe` oluşur.
5. Bu setup dosyasını başka bilgisayarlara atabilirsin — otomatik olarak ViGEmBus kurulumunu da yapar.

---

## 🎯 Kullanım

Adım adım:

1. **Xbox gamepad'i bağla** (kablolu veya kablosuz).
2. **Uygulamayı aç** (`python app.py` veya `ForzaMacroStudio.exe`).
3. **🔄 Refresh Gamepads** butonuna bas — gamepad algılansın.
4. **Profil adı** gir (örn: `drift_macro`).
5. **⏺ Start Recording** butonuna bas (veya F8).
6. Gamepad üzerinde istediğin giriş dizisini yap (direksiyon, gaz, fren vb.).
7. **⏹ Stop Recording** butonuna bas (veya F8).
8. **💾 Save Profile** butonuna bas — makro `profiles/drift_macro.json` olarak kaydedilir.
9. **▶ Play Loop** butonuna bas (veya F9) — makro sonsuz döngüde oynatılır.
10. **⏹ Stop Playback** butonuna bas (veya F9 / ESC) — oynatma durur.

> **İpucu**: Daha önce kaydedilmiş bir makroyu yüklemek için **📂 Load Profile** butonunu kullan.

---

## 🔀 Eksen (Axis) Eşleştirme Ayarları

Her gamepad farklı eksen numaraları kullanabilir.  
`app.py` dosyasının başındaki değişkenleri kendi kontrolcüne göre düzenle:

```python
LT_AXIS_INDEX = 4      # Sol Tetik (Left Trigger)
RT_AXIS_INDEX = 5      # Sağ Tetik (Right Trigger)
LX_AXIS_INDEX = 0      # Sol Analog X
LY_AXIS_INDEX = 1      # Sol Analog Y (otomatik ters çevrilir)
RX_AXIS_INDEX = 2      # Sağ Analog X
RY_AXIS_INDEX = 3      # Sağ Analog Y (otomatik ters çevrilir)
```

### Doğru değerleri nasıl bulursun?

1. Uygulamayı aç ve gamepad'i bağla.
2. **🧪 Test Input** butonuna bas.
3. Her ekseni tek tek hareket ettir ve hangi eksen numarasının değiştiğini gözlemle.
4. Değerleri `app.py`'deki değişkenlere yaz.

---

## ⌨️ Kısayol Tuşları

| Tuş | İşlev |
|-----|-------|
| **F8** | Kayıt başlat / durdur (toggle) |
| **F9** | Oynatma başlat / durdur (toggle) |
| **ESC** | Acil durdurma (kayıt + oynatma) |

---

## 🔧 Sorun Giderme

| Sorun | Çözüm |
|-------|-------|
| Gamepad algılanmıyor | USB bağlantısını kontrol et, Refresh Gamepads'e bas |
| "ViGEmBus Missing" hatası | `bootstrap.ps1` çalıştır veya [ViGEmBus](https://github.com/ViGEm/ViGEmBus/releases) indir |
| Tetikler yanlış çalışıyor | Test Input ile eksen numaralarını kontrol et, `app.py`'deki mapping'i düzelt |
| EXE açılmıyor | Antivirüs yazılımını kontrol et, PyInstaller çıktıları bazen yanlış algılanabilir |
| Profil yüklenemiyor | JSON dosyasının bozuk olmadığından emin ol |

---

## 📁 Proje Yapısı

```
ForzaMacroStudio/
├── app.py                  # Ana uygulama
├── requirements.txt        # Python bağımlılıkları
├── install_requirements.bat # Bağımlılık kurulumu
├── build.bat               # EXE derleme
├── build_installer.bat     # Setup oluşturma
├── setup.iss               # Inno Setup betiği
├── bootstrap.ps1           # ViGEmBus kurulum betiği
├── README_TR.md            # Bu dosya
├── KURULUM_ADIMLARI.txt    # Kısa kurulum rehberi
├── profiles/               # Kaydedilen makro profilleri
└── assets/
    └── icon.ico            # Uygulama ikonu (opsiyonel)
```

---

*Forza Macro Studio v1.0.0 — Yalnızca offline test amaçlıdır.*
