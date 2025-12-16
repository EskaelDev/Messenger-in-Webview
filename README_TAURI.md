# Messenger-in-Webview (Tauri)

Ten plik opisuje, jak uruchomić minimalną aplikację Tauri, która otwiera `https://www.messenger.com/` w natywnym oknie.

Wymagania:
- Rust i Cargo (szczególnie toolchain dla Twojego systemu)

Uruchomienie:

```
cd src-tauri
cargo run
```

Co zrobiła ta minimalna wersja:
- Otwiera natywne okno z zawartością ładowaną bezpośrednio z https://www.messenger.com/
- Dołączona jest podstawowa zależność `tauri` z możliwością użycia powiadomień natywnych z poziomu Rust

Wersja rozszerzona (dodano):
- System tray z pozycjami Show / Hide / Quit
- Automatyczne przekazywanie wywołań `new Notification(title, options)` z `https://www.messenger.com/` do natywnych powiadomień (skrypt jest wstrzykiwany przy załadowaniu strony)

Ograniczenia:
- Powiadomienia wysyłane z Service Worker (push) mogą nie zawsze przechodzić przez `window.Notification` i wymagać dodatkowego podejścia (np. przekazywania z service worker do okna lub użycia proxy dla powiadomień push).

Jeśli chcesz, mogę:
- Dodać przekazywanie powiadomień z Service Worker
- Zaimplementować dodatkowe opcje tray (np. ikona, licznik nieprzeczytanych)
- Zapakować aplikację (build/bundle)
