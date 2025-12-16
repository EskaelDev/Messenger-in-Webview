# 📦 Dystrybucja Messenger in Webview

## Zawartość

Ten pakiet zawiera kompletną aplikację Tauri 2 "Messenger in Webview" gotową do budowania i dystrybucji na Windows, macOS i Linux.

### Pliki

```
Messenger-in-Webview/
├── tauri-v2/                              # Główny projekt
│   ├── src-tauri/
│   │   ├── src/
│   │   │   └── main.rs                   # Backend (Rust) - otwiera messenger.com
│   │   ├── build.rs                      # Build script
│   │   ├── tauri.conf.json               # Konfiguracja Tauri
│   │   ├── Cargo.toml                    # Zależności Rust
│   │   └── icons/                        # Ikony (RGBA PNG)
│   └── README.md                         # Dokumentacja projektu
├── README.md                             # Główna dokumentacja
├── WINDOWS.md                            # Instrukcja dla Windows
├── DISTRIBUTION.md                       # Ten plik
├── build-windows.bat                     # Helper do budowania na Windows
├── build-linux.sh                        # Helper do budowania na Linux
└── src-tauri/                            # Stary projekt v1 (opcjonalnie)
```

## 🔨 Jak budować

### Na Windows

#### Wymagania wstępne
1. Zainstaluj Rust: https://rustup.rs/
2. Zainstaluj Visual Studio Build Tools 2022 (z C++)

#### Budowanie
```bash
# Debug (szybko)
.\build-windows.bat debug

# Release (zoptymalizowany)
.\build-windows.bat release

# Instalator MSI
.\build-windows.bat msi

# Portable EXE (przenośny)
.\build-windows.bat portable
```

**Output:**
- Debug: `tauri-v2/src-tauri/target/debug/messenger_in_webview.exe`
- Release: `tauri-v2/src-tauri/target/release/messenger_in_webview.exe`
- MSI: `tauri-v2/src-tauri/target/release/bundle/msi/Messenger_*.msi`
- Portable: `tauri-v2/src-tauri/target/release/bundle/msi/Messenger_*-portable.exe`

### Na Linux

#### Wymagania wstępne
```bash
sudo apt update
sudo apt install -y build-essential pkg-config libgtk-3-dev \
  libglib2.0-dev libgdk-pixbuf2.0-dev libwebkit2gtk-4.1-dev \
  libsoup2.4-dev libayatana-appindicator3-dev libsecret-1-dev \
  libjavascriptcoregtk-4.1-dev
```

Zainstaluj Rust: https://rustup.rs/

#### Budowanie
```bash
chmod +x build-linux.sh

# Debug
./build-linux.sh debug

# Release
./build-linux.sh release

# Pakiet .deb
./build-linux.sh deb

# AppImage
./build-linux.sh appimage
```

**Output:**
- Debug: `tauri-v2/src-tauri/target/debug/messenger_in_webview`
- Release: `tauri-v2/src-tauri/target/release/messenger_in_webview`
- .deb: `tauri-v2/src-tauri/target/release/bundle/deb/`
- AppImage: `tauri-v2/src-tauri/target/release/bundle/appimage/`

### Na macOS

#### Wymagania wstępne
```bash
xcode-select --install
```

Zainstaluj Rust: https://rustup.rs/

#### Budowanie
```bash
cd tauri-v2/src-tauri

# Debug
cargo build

# Release
cargo build --release

# .app bundle
cargo tauri build

# .dmg
cargo tauri build --target dmg
```

**Output:**
- Debug: `target/debug/messenger_in_webview`
- Release: `target/release/messenger_in_webview`
- .app: `target/release/bundle/macos/`
- .dmg: `target/release/bundle/dmg/`

## 📋 Przygotowanie do wydania

### 1. Zaktualizuj wersję
Edytuj `tauri-v2/src-tauri/tauri.conf.json`:
```json
{
  "version": "0.2.0",
  ...
}
```

I `tauri-v2/src-tauri/Cargo.toml`:
```toml
[package]
version = "0.2.0"
```

### 2. Zbuduj dla wszystkich platform

**Windows:**
```bash
.\build-windows.bat msi
```

**Linux:**
```bash
./build-linux.sh deb
./build-linux.sh appimage
```

**macOS:**
```bash
cd tauri-v2/src-tauri
cargo tauri build --target dmg
```

### 3. Zbierz pliki do dystrybucji

```
releases/v0.2.0/
├── Windows/
│   ├── Messenger_0.2.0_x64_en-US.msi
│   └── Messenger_0.2.0_x64-portable.exe
├── Linux/
│   ├── messenger-in-webview_0.2.0_amd64.deb
│   └── Messenger_0.2.0_x64.AppImage
└── macOS/
    ├── Messenger_0.2.0_x64.dmg
    └── Messenger_0.2.0_aarch64.dmg
```

### 4. Utwórz Release na GitHub

1. Przejdź do [Releases](../../releases)
2. Kliknij "Create new release"
3. Tag: `v0.2.0`
4. Wgraj binarne pliki
5. Napisz changelog
6. Opublikuj!

## 📝 Customizacja

### Zmiana ikony

1. Przygotuj PNG 1024x1024 (RGBA)
2. Skopiuj do `tauri-v2/src-tauri/icons/`
3. Zmień rozdzielczości:
   - `32x32.png`
   - `128x128.png`
   - `256x256.png`
   - `icon.png` (128x128)

### Zmiana nazwy/identifier

Edytuj `tauri-v2/src-tauri/tauri.conf.json`:
```json
{
  "productName": "Moja Aplikacja",
  "identifier": "com.example.myapp",
  "version": "1.0.0"
}
```

### Zmiana URL

Edytuj `tauri-v2/src-tauri/src/main.rs`:
```rust
WebviewUrl::External("https://example.com/".parse().unwrap()),
```

## 🐛 Troubleshooting

### "cargo not found"
- Zainstaluj Rust: https://rustup.rs/
- Zrestartuj terminal

### "Visual Studio Build Tools not found" (Windows)
- Zainstaluj z https://visualstudio.microsoft.com/downloads/
- Wybierz "Desktop development with C++"

### "GTK not found" (Linux)
- Zainstaluj pakiety (patrz powyżej)

### "Failed to initialize gtk" (dev kontener)
- Normalne — aplikacja będzie działać lokalnie. Brak display server.

## 📚 Dokumentacja

- [Tauri v2 dokumentacja](https://tauri.app/v2/)
- [Rust Book](https://doc.rust-lang.org/book/)
- [WebView2 (Windows)](https://docs.microsoft.com/edge/webview2/)
- [WebKit (Linux/macOS)](https://webkit.org/)

## ✅ Checklist przed wydaniem

- [ ] Zaktualizuj wersję w `tauri.conf.json` i `Cargo.toml`
- [ ] Zaktualizuj CHANGELOG
- [ ] Przetestuj na Windows (debug + release)
- [ ] Przetestuj na Linux (debug + release)
- [ ] Przetestuj na macOS (debug + release)
- [ ] Zbuduj instalatory dla wszystkich platform
- [ ] Podpisz binarne pliki (opcjonalnie)
- [ ] Utwórz release na GitHub
- [ ] Napisz release notes
- [ ] Powiadom użytkowników

## 📄 Licencja

MIT — Swobodnie dystrybuuj i modyfikuj!

---

**Pytania?** Sprawdź [README.md](README.md) lub [WINDOWS.md](WINDOWS.md)
