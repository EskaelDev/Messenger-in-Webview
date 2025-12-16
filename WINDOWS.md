# Messenger in Webview - Instrukcja dla Windows

## Szybki start

### Opcja 1: Pobranie gotowego binarnego pliku (bez instalacji Rust)

1. Pobierz `messenger_in_webview.exe` z release'ów
2. Umieść w dowolnym folderze na komputerze
3. Kliknij plik — aplikacja się uruchomi

**Wymagania**: Tylko Windows 10+

### Opcja 2: Budowanie z kodu (wymaga Rust)

#### 1. Zainstaluj Rust
```
https://rustup.rs/
```
Pobierz i uruchom instalator, postępuj zgodnie z instrukcjami. Będzie wymagany restart.

#### 2. Zainstaluj Visual Studio Build Tools (WAŻNE!)

Pobierz z: https://visualstudio.microsoft.com/downloads/

Wybierz "Visual Studio Build Tools 2022", podczas instalacji wybierz:
- [x] Desktop development with C++
- [x] Windows 10 SDK

Lub alternatywnie zainstaluj Visual Studio Community (darmowe).

#### 3. Skopiuj projekt

Skopiuj folder `tauri-v2/` z repozytorium na swoją maszynę.

#### 4. Otwórz terminal w folderze `tauri-v2/src-tauri`

```
cd path\to\tauri-v2\src-tauri
```

#### 5. Buduj aplikację

**Debug (szybko, większy plik):**
```
cargo build
```
Plik: `target\debug\messenger_in_webview.exe`

**Release (wolniej, mały plik, zoptymalizowany):**
```
cargo build --release
```
Plik: `target\release\messenger_in_webview.exe`

## Dystrybucja (Windows Installer)

### Tworzenie instalatora MSI

```
cd tauri-v2/src-tauri
cargo tauri build --target msi
```

Output: `src-tauri/target/release/bundle/msi/Messenger_0.1.0_x64_en-US.msi`

Ten plik można dystrybuować użytkownikom — zainstaluje aplikację z startowego menu.

### Tworzenie przenośnego exe

```
cd tauri-v2/src-tauri
cargo tauri build --target portable
```

Output: `src-tauri/target/release/bundle/msi/Messenger_0.1.0_x64-portable.exe`

Plik można uruchomić bez instalacji na dowolnym komputerze Windows 10+.

## Rozwiązywanie problemów

### "cargo command not found"
- Rust nie jest zainstalowany lub PATH nie jest ustawiony
- Uruchom instalator rustup ponownie i wybierz "Repair"
- Lub uruchom PowerShell jako Administrator i wykonaj:
```
Invoke-WebRequest https://sh.rustup.rs -OutFile rustup-init.exe
.\rustup-init.exe
```

### "Visual Studio Build Tools not found"
- Zainstaluj Visual Studio Build Tools 2022 z C++ toolchain (patrz powyżej)

### "Failed to initialize gtk backend!"
- Błąd tylko w kontenerze dev — ignoruj. Na Windowsie nie pojawia się.

### Aplikacja nie startuje
- Upewnij się, że masz przynajmniej Windows 10
- Sprawdź, czy masz połączenie internetowe (aplikacja ładuje messenger.com)
- Spróbuj uruchomić z administratorem (prawy klik → Uruchom jako administrator)

## Wydłużanie podpisu (opcjonalnie)

Jeśli chcesz podpisać aplikację kodem (do zaufania użytkowników), potrzebujesz:
1. Code Signing Certificate (EV lub standard)
2. Aktualizacja `tauri.conf.json` z certyfikatem

(To jest opcjonalne dla użytku prywatnego)

## Wymagania systemowe

- Windows 10 build 19041+
- ~200 MB wolnej przestrzeni
- Połączenie internetowe (aby załadować messenger.com)

## Wsparcie

W razie problemów, odwołaj się do dokumentacji Tauri:
https://tauri.app/v1/guides/getting-started/setup/windows
