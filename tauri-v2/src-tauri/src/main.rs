// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;

#[tauri::command]
fn notify(title: String, body: String) {
  println!("Notification: {} - {}", title, body);
}

fn main() {
  tauri::Builder::default()
    .setup(|app| {
      // Create main webview window pointing to external URL
      tauri::webview::WebviewWindowBuilder::new(
        app,
        "main",
        tauri::WebviewUrl::External("https://www.messenger.com/".parse().unwrap()),
      )
      .title("Messenger")
      .build()?;

      // Inject JavaScript to intercept web notifications
      if let Some(window) = app.get_webview_window("main") {
        let script = r#"
          try {
            const OriginalNotification = window.Notification;
            if (OriginalNotification) {
              function WrappedNotification(title, options) {
                try {
                  const body = (options && options.body) || '';
                  if (window.__TAURI__ && window.__TAURI__.invoke) {
                    window.__TAURI__.invoke('notify', { 
                      title: String(title || ''), 
                      body: String(body || '') 
                    }).catch(()=>{});
                  }
                } catch (e) {}
                return new OriginalNotification(title, options);
              }
              WrappedNotification.requestPermission = OriginalNotification.requestPermission?.bind(OriginalNotification) || (() => Promise.resolve('granted'));
              Object.defineProperty(WrappedNotification, 'permission', { 
                get: () => OriginalNotification.permission || 'granted' 
              });
              window.Notification = WrappedNotification;
            }
          } catch (e) { console.error('notification wrap error', e); }
        "#;
        let _ = window.eval(script);
      }

      Ok(())
    })
    .invoke_handler(tauri::generate_handler![notify])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
