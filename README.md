# Messenger in Webview

Prosta, wbudowana aplikacja [Messenger](https://messenger.com/) napisana w **Tauri 2** (zamiast Electrona).

## 🎯 Cechy

- ✅ **Lekka** — Tauri 2 zamiast Electrona
- ✅ **Cross-platform** — Windows, macOS, Linux
- ✅ **Powiadomienia** — Przechwytywanie notyfikacji z messenger.com
- ✅ **Native UI** — Materiał natywny dla każdej platformy

## 📦 Pobrania

| Platform | Format |
|----------|--------|
| **Windows** | MSI Installer / Portable EXE |
| **Linux** | .deb / AppImage |
| **macOS** | .dmg / .app |

## 🚀 Szybki start

### Windows
```bash
# Pobierz messenger_in_webview.exe z Releases
# Lub buduj:
.\build-windows.bat release
```

👉 [Pełna instrukcja dla Windows](WINDOWS.md)

### Linux
```bash
./build-linux.sh release
```

Wymagania:
```bash
sudo apt install -y build-essential pkg-config libgtk-3-dev \
  libwebkit2gtk-4.1-dev libsoup2.4-dev libjavascriptcoregtk-4.1-dev
```

### macOS
```bash
xcode-select --install
cd tauri-v2/src-tauri
cargo build --release
```

## 📂 Struktura

```
Messenger-in-Webview/
├── tauri-v2/                    # Główny projekt Tauri 2
│   ├── src-tauri/
│   │   ├── src/main.rs          # Backend (Rust)
│   │   ├── tauri.conf.json      # Konfiguracja Tauri
│   │   └── Cargo.toml           # Zależności Rust
│   ├── icons/                   # Ikony aplikacji
│   └── README.md                # Dokumentacja projektu
├── WINDOWS.md                   # Instrukcja dla Windows
├── build-windows.bat            # Skrypt budowania (Windows)
├── build-linux.sh               # Skrypt budowania (Linux)
└── README.md                    # Ten plik
```

## 🛠️ Budowanie

### Release (zoptymalizowany)
```bash
# Windows
.\build-windows.bat release

# Linux
./build-linux.sh release

# macOS
cd tauri-v2/src-tauri
cargo build --release
```

### Instalator / Pakiet
```bash
# Windows MSI
.\build-windows.bat msi

# Linux .deb
./build-linux.sh deb

# Linux AppImage
./build-linux.sh appimage
```

## 📋 Wymagania

| OS | Minimum |
|----|---------|
| **Windows** | 10 (Build 19041+) |
| **Linux** | Ubuntu 20.04+ |
| **macOS** | 10.13+ |

Do budowania:
- **Rust** — https://rustup.rs/
- **Windows**: Visual Studio Build Tools 2019+
- **Linux**: build-essential, libgtk-3-dev, WebKit dev
- **macOS**: Xcode Command Line Tools

## 🔧 Rozwój

```bash
cd tauri-v2/src-tauri
cargo run                 # Debug
cargo build              # Build debug
cargo build --release    # Build release
```

## 📄 Dokumentacja

- [Tauri v2](https://tauri.app/v2/)
- [Rust](https://doc.rust-lang.org/book/)
- [WebView2](https://docs.microsoft.com/edge/webview2/)

## 📝 Licencja

MIT

## 👤 Autor

GitHub Copilot
