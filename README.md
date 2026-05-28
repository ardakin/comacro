# 🎮 comacro

A gamepad macro recorder and player for general use.
It records physical gamepad inputs with timing information, saves them as a JSON profile, and plays them back in an infinite loop via a virtual Xbox 360 controller.

---

> **⚠️ WARNING — For Offline / Single-Player Use Only**  
> This application is designed for **offline / single-player testing** only.  
> Using macros in online or competitive game modes may **violate the game's Terms of Service** and lead to your account being banned.  
> **All responsibility lies with the user.**

---

## 📋 Table of Contents

- [Features](#features)
- [Requirements](#requirements)
- [Installation](#installation)
- [Building the EXE](#building-the-exe)
- [Creating an Installer (Setup)](#creating-an-installer-setup)
- [Usage](#usage)
- [Axis Mapping Settings](#axis-mapping-settings)
- [Hotkeys](#hotkeys)
- [Troubleshooting](#troubleshooting)

---

## ✨ Features

- **Macro Recording**: Records physical gamepad buttons and axes every 20 ms.
- **Macro Playback**: Replays recorded inputs in an infinite loop using a virtual Xbox 360 controller.
- **Profile Management**: Saves and loads macros in JSON format under the `profiles/` folder.
- **Live Input Display**: Shows real-time button and axis values on the GUI.
- **Global Hotkeys**: Quick control with F8, F9, ESC keys.
- **Modern Interface**: Stylish, dark-themed UI built with customtkinter.
- **Dynamic Controller Layouts**: Fully supports Xbox, PlayStation (PS4/PS5), and generic gamepads. Dynamically adapts the on-screen button labels (e.g., Cross, Circle, X, Y) and layout based on the connected controller type.

---

## 📦 Requirements

| Software | Description |
|---------|----------|
| **Python 3.8+** | [python.org/downloads](https://www.python.org/downloads/) |
| **ViGEmBus** | Virtual gamepad driver — [GitHub Releases](https://github.com/ViGEm/ViGEmBus/releases) |
| **Inno Setup 6** | *(Optional — to create a setup)* — [jrsoftware.org](https://jrsoftware.org/isdl.php) |

Python packages (`requirements.txt`):
- `customtkinter` — Modern GUI
- `pygame-ce` — Physical gamepad input reading
- `vgamepad` — Virtual Xbox 360 controller
- `pynput` — Global keyboard hotkeys
- `pyinstaller` — EXE building

---

## 🔧 Installation

### 1. Install Python
Download and install Python 3.8+ from [python.org](https://www.python.org/downloads/).
Check the **"Add Python to PATH"** option during installation.

### 1. Easiest Way (For Users)
Simply download the latest `comacro_Setup.zip` from the **[Releases](https://github.com/ardakin/comacro/releases)** page and run it. It automatically installs everything needed.

### 2. Install Dependencies (For Developers)
Double-click `install_requirements.bat` in the project folder.
Or in your terminal:
```bash
pip install -r requirements.txt
```

### 3. Install ViGEmBus Driver
Run `bootstrap.ps1` with PowerShell:
```powershell
powershell -ExecutionPolicy Bypass -File bootstrap.ps1
```
Or download and install it manually from [GitHub Releases](https://github.com/ViGEm/ViGEmBus/releases).

### 4. Run the Application
```bash
python app.py
```

---

## 🏗️ Building the EXE

Double-click `build.bat`.
If successful, `dist\comacro.exe` will be created.

---

## 📦 Creating an Installer (Setup)

1. Install [Inno Setup 6](https://jrsoftware.org/isdl.php).
2. Build the EXE first using `build.bat`.
3. Double-click `build_installer.bat`.
4. If successful, `installer\comacro_Setup.zip` will be created.
5. You can share this setup file with other computers — it will also install ViGEmBus automatically.

---

## 🎯 Usage

Step-by-step:

1. **Connect a gamepad** (wired or wireless).
2. **Open the application** (`python app.py` or `comacro.exe`).
3. Press **🔄 Refresh Gamepads** — your gamepad should be detected.
4. Enter a **Profile name** (e.g., `drift_macro`).
5. Press **⏺ Start Recording** (or F8).
6. Perform your desired input sequence on the gamepad (steering, gas, brake, etc.).
7. Press **⏹ Stop Recording** (or F8).
8. Press **💾 Save Profile** — the macro is saved as `profiles/drift_macro.json`.
9. Press **▶ Play Loop** (or F9) — the macro plays in an infinite loop.
10. Press **⏹ Stop Playback** (or F9 / ESC) — playback stops.

> **Tip**: Use the **📂 Load Profile** button to load a previously saved macro.

---

## 🔀 Axis Mapping Settings

Every gamepad might use different axis indices.
Edit the variables at the top of `app.py` according to your controller:

```python
LT_AXIS_INDEX = 4      # Left Trigger
RT_AXIS_INDEX = 5      # Right Trigger
LX_AXIS_INDEX = 0      # Left Stick X
LY_AXIS_INDEX = 1      # Left Stick Y (automatically inverted)
RX_AXIS_INDEX = 2      # Right Stick X
RY_AXIS_INDEX = 3      # Right Stick Y (automatically inverted)
```

### How to find the correct values?

1. Open the application and connect your gamepad.
2. Click **🧪 Test Input**.
3. Move each axis one by one and observe which axis number changes.
4. Write those values into the variables in `app.py`.

---

## ⌨️ Hotkeys

| Key | Function |
|-----|-------|
| **F8** | Start / stop recording (toggle) |
| **F9** | Start / stop playback (toggle) |
| **ESC** | Emergency stop (recording + playback) |

---

## 🔧 Troubleshooting

| Issue | Solution |
|-------|-------|
| Gamepad not detected | Check USB connection, press Refresh Gamepads |
| "ViGEmBus Missing" error | Run `bootstrap.ps1` or download [ViGEmBus](https://github.com/ViGEm/ViGEmBus/releases) |
| Triggers not working properly | Check axis numbers with Test Input, fix mapping in `app.py` |
| EXE doesn't open | Check your antivirus software, PyInstaller outputs might be flagged |
| Profile cannot be loaded | Make sure the JSON file is not corrupted |

---

## 📁 Project Structure

```
comacro/
├── app.py                  # Main application
├── requirements.txt        # Python dependencies
├── install_requirements.bat # Dependency installer
├── build.bat               # EXE builder
├── build_installer.bat     # Setup creator
├── setup.iss               # Inno Setup script
├── bootstrap.ps1           # ViGEmBus installation script
├── README.md               # This file
├── KURULUM_ADIMLARI.txt    # Quick installation guide
├── profiles/               # Saved macro profiles
└── assets/
    └── icon.ico            # App icon (optional)
```

---

*comacro v1.0.0 — For offline testing only.*

<br><br><br>


---------------------------------------------
# 🇹🇷 TÜRKÇE (TURKISH)

# 🎮 comacro

Genel kullanım için gamepad makro kaydedici ve oynatıcı.  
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
- **Modern Arayüz**: customtkinter ile koyu temalı, şık arayüz.\n- **Dinamik Kontrolcü Arayüzü**: Xbox, PlayStation (PS4/PS5) ve genel gamepadleri tam destekler. Bağlanan kontrolcü tipini otomatik algılayıp ekrandaki tuş isimlerini (Örn: X/Y/A/B veya ✖/⭕/■/▲) gerçek zamanlı olarak dönüştürür.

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

### 1. En Kolay Yol (Kullanıcılar İçin)
Doğrudan **[Releases](https://github.com/ardakin/comacro/releases)** sayfasından en güncel `comacro_Setup.zip` dosyasını indirip kurun. Gerekli her şeyi otomatik yükler.

### 2. Bağımlılıkları Kur (Geliştiriciler İçin)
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
Başarılı olursa `dist\comacro.exe` oluşur.

> **Not**: İkon eklemek istiyorsan `assets\icon.ico` dosyasını yerleştir.  
> build.bat otomatik olarak algılayıp kullanır.

---

## 📦 Kurulum Paketi (Setup) Oluşturma

1. [Inno Setup 6](https://jrsoftware.org/isdl.php) kur.
2. Önce `build.bat` ile EXE'yi oluştur.
3. `build_installer.bat` dosyasını çift tıkla.
4. Başarılı olursa `installer\comacro_Setup.zip` oluşur.
5. Bu setup dosyasını başka bilgisayarlara atabilirsin — otomatik olarak ViGEmBus kurulumunu da yapar.

---

## 🎯 Kullanım

Adım adım:

1. **Xbox gamepad'i bağla** (kablolu veya kablosuz).
2. **Uygulamayı aç** (`python app.py` veya `comacro.exe`).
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
comacro/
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

*comacro v1.0.0 — Yalnızca offline test amaçlıdır.*
