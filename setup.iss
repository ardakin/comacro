; ============================================================
;  comacro — Inno Setup Script
;  Compile:  "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" setup.iss
; ============================================================

[Setup]
AppName=comacro
AppVersion=1.0.0
AppPublisher=comacro
AppContact=
DefaultDirName={autopf}\comacro
DefaultGroupName=comacro
OutputDir=installer
OutputBaseFilename=comacro_Setup
Compression=lzma2
SolidCompression=yes
ArchitecturesInstallIn64BitMode=x64compatible
WizardStyle=modern
DisableProgramGroupPage=yes
PrivilegesRequired=admin
UninstallDisplayName=comacro

[Files]
; Main executable (built by PyInstaller)
Source: "dist\comacro.exe"; DestDir: "{app}"; Flags: ignoreversion

; Source files for dev mode
Source: "app.py"; DestDir: "{app}"; Flags: ignoreversion
Source: "requirements.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs

; ViGEmBus installer
Source: "ViGEmBus_1.22.0_x64_x86_arm64.exe"; DestDir: "{app}"; Flags: ignoreversion

[Dirs]
; Create the profiles folder inside the install directory
Name: "{app}\profiles"

[InstallDelete]
; Clean up any old, stale shortcuts left on the desktop (common or user desktops)
Type: files; Name: "{autodesktop}\comacro.lnk"
Type: files; Name: "{autodesktop}\comacro Setup.lnk"
Type: files; Name: "{autodesktop}\Forza Macro Studio.lnk"
Type: files; Name: "{autodesktop}\Forza Macro Studio Setup.lnk"
Type: files; Name: "{autodesktop}\Forza Macro Studio Launcher.lnk"
Type: files; Name: "{autodesktop}\Civata Macro Studio Setup.lnk"
Type: files; Name: "{userdesktop}\comacro.lnk"
Type: files; Name: "{userdesktop}\comacro Setup.lnk"
Type: files; Name: "{userdesktop}\Forza Macro Studio.lnk"
Type: files; Name: "{userdesktop}\Forza Macro Studio Setup.lnk"
Type: files; Name: "{userdesktop}\Forza Macro Studio Launcher.lnk"
Type: files; Name: "{userdesktop}\Civata Macro Studio Setup.lnk"
Type: files; Name: "{commondesktop}\comacro.lnk"
Type: files; Name: "{commondesktop}\comacro Setup.lnk"
Type: files; Name: "{commondesktop}\Forza Macro Studio.lnk"
Type: files; Name: "{commondesktop}\Forza Macro Studio Setup.lnk"
Type: files; Name: "{commondesktop}\Forza Macro Studio Launcher.lnk"
Type: files; Name: "{commondesktop}\Civata Macro Studio Setup.lnk"

[Icons]
; Desktop shortcut (ONLY for the app, no setup shortcut!)
Name: "{autodesktop}\comacro"; Filename: "{app}\comacro.exe"; \
    Comment: "comacro - Gamepad Macro Recorder"

; Start-menu group
Name: "{group}\comacro"; Filename: "{app}\comacro.exe"
Name: "{group}\Uninstall comacro"; Filename: "{uninstallexe}"

[Run]
; Run the ViGEmBus installer at the end of setup
Filename: "{app}\ViGEmBus_1.22.0_x64_x86_arm64.exe"; \
    Description: "Install ViGEmBus virtual controller driver (Required)"; \
    Flags: postinstall waituntilterminated; \
    StatusMsg: "Launching ViGEmBus driver installation..."

; Optionally launch the application when setup finishes
Filename: "{app}\comacro.exe"; \
    Description: "Launch comacro"; \
    Flags: postinstall nowait skipifsilent unchecked
