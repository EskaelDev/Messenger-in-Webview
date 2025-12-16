# Messenger in Webview - Tauri 2

Prosta aplikacja desktopowa która otwiera [messenger.com](https://www.messenger.com/) w natywnym oknie z obsługą powiadomień.

## Wymagania

### Linux
- Rust + Cargo (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)
- Pakiety systemowe:
```bash
sudo apt install -y build-essential pkg-config \
  libgtk-3-dev libglib2.0-dev libgdk-pixbuf2.0-dev \
  libwebkit2gtk-4.1-dev libsoup2.4-dev \
  libayatana-appindicator3-dev libsecret-1-dev \
  libjavascriptcoregtk-4.1-dev
```

### Windows
- Rust + Cargo (z [rustup.rs](https://rustup.rs/))
- Visual Studio Build Tools 2019+ lub mingw-w64

### macOS
- Rust + Cargo
- Xcode Command Line Tools: `xcode-select --install`

## Budowanie

### Linux
```bash
cd src-tauri
cargo build --release
```

Binarny plik: `target/release/messenger_in_webview`

### Windows
```bash
cd src-tauri
cargo build --release
```

Binarny plik: `target/release/messenger_in_webview.exe`

### macOS
```bash
cd src-tauri
cargo build --release
```

Binarny plik: `target/release/messenger_in_webview`

## Uruchamianie

### Linux
```bash
./target/release/messenger_in_webview
```

### Windows
```bash
target\release\messenger_in_webview.exe
```

Lub kliknij plik `messenger_in_webview.exe`

### macOS
```bash
./target/release/messenger_in_webview
```

## Funkcje

- ✅ Otwieranie messenger.com w natywnym oknie aplikacji
- ✅ Przechwytywanie powiadomień web i przekazywanie do konsoli
- ✅ System tray (w przyszłości)
- ✅ Cross-platform (Windows, macOS, Linux)

## Architektura

- **Frontend**: messenger.com (załadowany w WebView)
- **Backend**: Tauri 2 + Rust
- **Notifications**: JavaScript bridge → Rust command

## Konfiguracja

Edytuj `src-tauri/tauri.conf.json` aby zmienić:
- `productName` — nazwa aplikacji
- `version` — wersja
- `identifier` — unikalny identyfikator
- `windows` — rozmiar i ustawienia okna
- `bundle` — ustawienia pakowania

## Problemy

### "Failed to initialize gtk backend" (Linux w kontenerze)
Normalne — potrzebny jest display server. Aplikacja będzie działać lokalnie.

### Brakuje ikon
Aplikacja ma minimalne ikony (32x32, 128x128). Możesz dodać własne w `src-tauri/icons/`.

## Dystrybucja

### Windows MSI Installer
```bash
cd src-tauri
cargo tauri build --target msi
# Output: src-tauri/target/release/bundle/msi/
```

### Linux .deb / AppImage
```bash
cd src-tauri
cargo tauri build
# Output: src-tauri/target/release/bundle/
```

### macOS .app / .dmg
```bash
cd src-tauri
cargo tauri build
# Output: src-tauri/target/release/bundle/
```

## Skopiowanie na inną maszynę

1. Skopiuj folder `tauri-v2/` na docelową maszynę
2. Zainstaluj Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
3. Zainstaluj wymagane pakiety (patrz powyżej)
4. Buduj: `cd src-tauri && cargo build --release`

## Licencja

MIT (lub inna — do decyzji)

## Autor

GitHub Copilot

---

**Uwaga**: Aplikacja ładuje `https://www.messenger.com/` — wymaga połączenia internetowego.
