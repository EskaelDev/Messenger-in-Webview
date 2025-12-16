#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{CustomMenuItem, Manager, SystemTray, SystemTrayEvent, SystemTrayMenu, SystemTrayMenuItem, WindowUrl};

#[tauri::command]
fn notify(title: String, body: String) {
  // Show a native notification. Ignore errors.
  let _ = tauri::api::notification::Notification::new(&title)
    .title(&title)
    .body(&body)
    .show();
}

fn main() {
  // Tray menu items
  let show = CustomMenuItem::new("show".to_string(), "Show");
  let hide = CustomMenuItem::new("hide".to_string(), "Hide");
  let quit = CustomMenuItem::new("quit".to_string(), "Quit");
  let tray_menu = SystemTrayMenu::new()
    .add_item(show.clone())
    .add_item(hide.clone())
    .add_native_item(SystemTrayMenuItem::Separator)
    .add_item(quit.clone());

  let system_tray = SystemTray::new().with_menu(tray_menu);

  tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![notify])
    .setup(|app| {
      let _window = tauri::WindowBuilder::new(
        app,
        "main",
        WindowUrl::External("https://www.messenger.com/".parse().unwrap()),
      )
      .title("Messenger")
      .build()?;

      Ok(())
    })
    // Inject JS into each page load to intercept web Notification calls
    .on_page_load(|window, _payload| {
      let script = r#"
        try {
          const OriginalNotification = window.Notification;
          function WrappedNotification(title, options) {
            try {
              const body = (options && options.body) || '';
              if (window.__TAURI__ && window.__TAURI__.invoke) {
                window.__TAURI__.invoke('notify', { title: String(title || ''), body: String(body || '') }).catch(()=>{});
              }
            } catch (e) {}
            return new OriginalNotification(title, options);
          }
          WrappedNotification.requestPermission = OriginalNotification.requestPermission.bind(OriginalNotification);
          Object.defineProperty(WrappedNotification, 'permission', { get: () => OriginalNotification.permission });
          window.Notification = WrappedNotification;
        } catch (e) { console.error('notification wrap error', e); }
      "#;

      let _ = window.eval(script);
    })
    .system_tray(system_tray)
    .on_system_tray_event(|app, event| match event {
      SystemTrayEvent::MenuItemClick { id, .. } => {
        match id.as_str() {
          "show" => {
            if let Some(w) = app.get_window("main") { let _ = w.show(); let _ = w.set_focus(); }
          }
          "hide" => {
            if let Some(w) = app.get_window("main") { let _ = w.hide(); }
          }
          "quit" => {
            std::process::exit(0);
          }
          _ => {}
        }
      }
      _ => {}
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
