@echo off
echo ============================================
echo   Forza Macro Studio - Install Requirements
echo ============================================
echo.

where python >nul 2>nul
if %errorlevel% neq 0 (
    echo [ERROR] Python bulunamadi / Python is not installed or not in PATH.
    echo         https://www.python.org/downloads/
    echo.
    pause
    exit /b 1
)

echo [1/2] Upgrading pip...
python -m pip install --upgrade pip
echo.

echo [2/2] Installing requirements...
python -m pip install -r "%~dp0requirements.txt"
echo.

echo ============================================
echo   All requirements installed successfully!
echo ============================================
echo.
