@echo off
echo ============================================
echo   comacro - Build EXE
echo ============================================
echo.

REM Install dependencies first
call "%~dp0install_requirements.bat"
echo.

REM Determine icon flag
set ICON_FLAG=
if exist "%~dp0assets\icon.ico" (
    set ICON_FLAG=--icon=assets\icon.ico
)

echo [BUILD] Running PyInstaller...
echo.

"%~dp0.venv\Scripts\python.exe" -m PyInstaller --onefile --windowed ^
    --add-data "assets;assets" ^
    --collect-all pygame ^
    --collect-all customtkinter ^
    --collect-all vgamepad ^
    --hidden-import=pygame ^
    --hidden-import=vgamepad ^
    --hidden-import=pynput ^
    --hidden-import=customtkinter ^
    %ICON_FLAG% ^
    --name comacro ^
    "%~dp0app.py"

echo.
if exist "%~dp0dist\comacro.exe" (
    echo [OK] Build successful!
    echo     EXE location: dist\comacro.exe
)
echo.
