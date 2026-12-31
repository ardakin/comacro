# comacro

Gamepad macro recorder and player with stick drift correction. [Türkçe](README.tr.md)

![comacro](docs/images/studio.png)

> **Offline / single-player only.** Macros and virtual controllers can break the terms of online games and get you banned. You are responsible for how you use it.

## Download

From [Releases](https://github.com/ardakin/comacro/releases):

- `comacro_<version>_setup.exe`: installer. It offers to install the ViGEmBus driver if it is missing.
- `comacro_<version>_portable.zip`: no install. Needs [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases) already installed.

Verify downloads against `SHA256SUMS.txt`.

**SmartScreen:** the binaries are not code-signed, so Windows may warn. Choose "More info" then "Run anyway".

**WebView2:** required. Windows 11 has it; the installer downloads it if missing.

## Controller missing in games?

If a controller stays hidden after a crash, start comacro once. Or open "HidHide Configuration Client" and turn off "Enable device hiding".

## Features

- Live controller view for Xbox, PS4, PS5 and generic pads
- Record and replay with repeat count and speed, trim and delete with undo
- Colour-coded input history
- Profiles: rename, duplicate, import, export
- Guided stick calibration and drift correction (center, dead zone, range in every direction) sent to a virtual Xbox 360 pad
- Optional [HidHide](https://github.com/nefarius/HidHide/releases) support so games do not see the input twice
- Dark, midnight and light themes; English and Turkish
- Controller tester: inputs, circularity, triggers, vibration
- Global hotkeys: `F8` record, `F9` play, `Esc` stop (changeable)

## Tested controllers

| Controller | Status |
|---|---|
| DualSense (Bluetooth) | Tested: detection, live view, hiding with HidHide |
| Xbox 360 (virtual) | Tested: live view, recording, history |
| Physical Xbox, DualShock 4, generic pads | Not tested yet. Reports are welcome. |

Windows 10/11 x64. Linux is planned ([#11](https://github.com/ardakin/comacro/issues/11)).

## Build from source

Needs Rust (stable), Node 24, CMake and the Visual Studio C++ build tools.

```powershell
npm ci
```

```powershell
npm run tauri dev
```

Installer and zip (output in `dist-release/`):

```powershell
./scripts/package.ps1
```

If linking fails with `LNK1104`, the path is too long: set `CARGO_TARGET_DIR` to a short folder.

## License

MIT. Third-party artwork and drivers: [THIRD_PARTY.md](THIRD_PARTY.md). Not affiliated with Sony or Microsoft.
