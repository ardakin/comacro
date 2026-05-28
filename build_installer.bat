@echo off
echo ============================================
echo   comacro - Build Installer
echo ============================================
echo.

echo [BUILD] Rebuilding EXE before creating installer...
call "%~dp0build.bat"
if errorlevel 1 (
    echo [ERROR] EXE build failed. Installer generation aborted.
    exit /b 1
)

echo.
set ISCC="C:\Program Files (x86)\Inno Setup 6\ISCC.exe"

if not exist %ISCC% (
    echo [ERROR] Inno Setup 6 bulunamadi / not found at:
    echo         C:\Program Files ^(x86^)\Inno Setup 6\ISCC.exe
    echo.
    echo Please install Inno Setup 6 from:
    echo   https://jrsoftware.org/isdl.php
    echo.
    pause
    exit /b 1
)

echo [BUILD] Compiling setup.iss with Inno Setup...
echo.

%ISCC% "%~dp0setup.iss"

echo.
if %errorlevel% equ 0 (
    echo [OK] Installer created successfully!
    echo     Output: installer\comacro_Setup.exe
)
echo.
