#!/bin/bash
# Messenger in Webview - Build script for Linux
# Usage: ./build-linux.sh [debug|release|deb|appimage]

if [ -z "$1" ]; then
    echo "Usage: ./build-linux.sh [debug|release|deb|appimage]"
    echo ""
    echo "Examples:"
    echo "  ./build-linux.sh debug     - Build debug binary"
    echo "  ./build-linux.sh release   - Build optimized binary"
    echo "  ./build-linux.sh deb       - Build .deb package"
    echo "  ./build-linux.sh appimage  - Build AppImage"
    exit 1
fi

cd src-tauri

case "$1" in
    debug)
        echo "Building debug version..."
        cargo build
        echo "Done! Binary at: target/debug/messenger_in_webview"
        ;;
    release)
        echo "Building optimized release..."
        cargo build --release
        echo "Done! Binary at: target/release/messenger_in_webview"
        ;;
    deb)
        echo "Building .deb package..."
        cargo tauri build --target deb
        echo "Done! Package at: target/release/bundle/deb/"
        ;;
    appimage)
        echo "Building AppImage..."
        cargo tauri build --target appimage
        echo "Done! AppImage at: target/release/bundle/appimage/"
        ;;
    *)
        echo "Unknown option: $1"
        exit 1
        ;;
esac
