@echo off
REM Messenger in Webview - Build script for Windows
REM Usage: build-windows.bat [debug|release|msi|portable]

setlocal enabledelayedexpansion

if "%1"=="" (
    echo Usage: build-windows.bat [debug^|release^|msi^|portable]
    echo.
    echo Examples:
    echo   build-windows.bat debug     - Build debug binary
    echo   build-windows.bat release   - Build optimized binary
    echo   build-windows.bat msi       - Build MSI installer
    echo   build-windows.bat portable  - Build portable executable
    exit /b 1
)

cd src-tauri

if "%1"=="debug" (
    echo Building debug version...
    cargo build
    echo Done! Binary at: target\debug\messenger_in_webview.exe
) else if "%1"=="release" (
    echo Building optimized release...
    cargo build --release
    echo Done! Binary at: target\release\messenger_in_webview.exe
) else if "%1"=="msi" (
    echo Building MSI installer...
    cargo tauri build --target msi
    echo Done! Installer at: target\release\bundle\msi\
) else if "%1"=="portable" (
    echo Building portable executable...
    cargo tauri build --target portable
    echo Done! Portable at: target\release\bundle\msi\
) else (
    echo Unknown option: %1
    exit /b 1
)
