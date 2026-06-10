@echo off
REM Double-click this file to rebuild and re-flash the board.
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
cd /d "%~dp0"
echo ============================================
echo  Building and flashing air-monitor...
echo ============================================
cargo flash --release --chip STM32F401RETx
echo.
echo ============================================
echo  Done. You can close this window.
echo ============================================
pause
