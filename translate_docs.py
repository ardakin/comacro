import os

readme_tr_path = 'README_TR.md'
readme_new_path = 'README.md'

if os.path.exists(readme_tr_path):
    with open(readme_tr_path, 'r', encoding='utf-8') as f:
        tr_content = f.read()
else:
    tr_content = ""

en_content = """# 🎮 comacro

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
- **PlayStation Support**: Dynamically detects PS4/PS5 controllers and updates the layout labels.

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

### 2. Install Dependencies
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
If successful, `dist\\comacro.exe` will be created.

---

## 📦 Creating an Installer (Setup)

1. Install [Inno Setup 6](https://jrsoftware.org/isdl.php).
2. Build the EXE first using `build.bat`.
3. Double-click `build_installer.bat`.
4. If successful, `installer\\comacro_Setup.exe` will be created.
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
"""

if tr_content:
    with open(readme_new_path, 'w', encoding='utf-8') as f:
        f.write(en_content + '\n\n' + '---' * 15 + '\n# 🇹🇷 TÜRKÇE (TURKISH)\n\n' + tr_content)
    
    if os.path.exists(readme_tr_path):
        os.remove(readme_tr_path)


# Update KURULUM_ADIMLARI.txt
kurulum_path = 'KURULUM_ADIMLARI.txt'
if os.path.exists(kurulum_path):
    with open(kurulum_path, 'r', encoding='utf-8') as f:
        tr_kurulum = f.read()
else:
    tr_kurulum = ""

en_kurulum = """=====================================================================
            🎮 comacro - QUICK INSTALLATION GUIDE 🎮
=====================================================================

This guide explains step-by-step how to install and run the comacro 
application on your computer.

---------------------------------------------------------------------
  A) THE EASIEST & FASTEST WAY: ONE-CLICK SETUP (For Users)
---------------------------------------------------------------------

If you don't have Python installed on your computer and don't want to 
deal with technical details, the easiest way is to use our setup package.

1. Run the "comacro_Setup.exe" file located in the "installer" folder.
2. Follow the installation steps. The setup program will:
   - Install the application on your computer.
   - Automatically install the virtual gamepad driver (ViGEmBus) in the background.
   - Add shortcuts to your desktop.
3. Double-click the "comacro" shortcut on your desktop to open it.

---------------------------------------------------------------------
  B) DEVELOPER INSTALLATION (Running from Source Code)
---------------------------------------------------------------------

If you want to edit the source code or run it directly via python:

1. Install Python 3.8 or a newer version (https://www.python.org/downloads/).
   * Make sure to check the "Add Python to PATH" option during installation!
2. Run the "install_requirements.bat" file in the main project folder.
   * This will automatically install all required Python packages.
3. Install the virtual driver by opening PowerShell with Administrator privileges 
   and running "bootstrap.ps1":
   powershell -ExecutionPolicy Bypass -File bootstrap.ps1
4. Start the application:
   python app.py

---------------------------------------------------------------------
  C) REBUILDING THE PROJECT (Creating EXE and Setup)
---------------------------------------------------------------------

To create a new EXE and Setup after making your own changes:

1. Run "build.bat" -> "dist/comacro.exe" will be created.
2. Install Inno Setup 6 (https://jrsoftware.org/isdl.php).
3. Run "build_installer.bat" -> "installer/comacro_Setup.exe" will be created.

---------------------------------------------------------------------
  ⚠️ IMPORTANT WARNING
---------------------------------------------------------------------
This macro recorder should only be used for testing purposes in offline / 
single-player modes. Using macros in online modes may violate game rules 
and lead to your account being banned. The responsibility lies entirely 
with the user.
=====================================================================

"""
if tr_kurulum:
    with open(kurulum_path, 'w', encoding='utf-8') as f:
        f.write(en_kurulum + '\n\n' + '='*69 + '\n            🇹🇷 TÜRKÇE KURULUM ADIMLARI 🇹🇷\n' + '='*69 + '\n\n' + tr_kurulum)

print("Translation applied.")
