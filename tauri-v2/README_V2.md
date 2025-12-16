# Messenger-in-Webview (Tauri 2)

Prosta aplikacja Tauri 2, która otwiera `https://www.messenger.com/` w natywnym oknie z obsługą system tray i automatycznym przekazywaniem powiadomień.

## Wymagania

- Rust (zainstaluj z https://rustup.rs/)
- Cargo
- Pakiety systemowe dla WebKit (Linux):
  ```bash
  sudo apt update
  sudo apt install -y build-essential pkg-config \
    libgtk-3-dev libglib2.0-dev libgdk-pixbuf2.0-dev \
    libwebkit2gtk-4.1-dev libsoup2.4-dev \
    libayatana-appindicator3-dev libsecret-1-dev
  ```

## Uruchomienie

```bash
cd tauri-v2/src-tauri
cargo run
```

## Funkcjonalności

- ✅ Otwiera `https://www.messenger.com/` w natywnym oknie
- ✅ System tray z pozycjami Show / Hide / Quit
- ✅ Automatyczne przekazywanie powiadomień z messenger.com do powiadomień natywnych
- ✅ Obsługa powiadomień `new Notification(title, options)` z JavaScript

## Build dla dystrybucji

```bash
cd tauri-v2/src-tauri
cargo build --release
```

Wynik (Linux):
- AppImage: `target/release/bundle/appimage/messenger_in_webview_*_amd64.AppImage`
- DEB: `target/release/bundle/deb/messenger-in-webview_*.deb`
