use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{Manager, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            {
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            }

            #[cfg(target_os = "linux")]
            {
                let libindicator_available = std::process::Command::new("ldconfig")
                    .arg("-p")
                    .output()
                    .ok()
                    .and_then(|o| String::from_utf8(o.stdout).ok())
                    .map(|s| {
                        s.contains("libayatana-appindicator3")
                            || s.contains("libappindicator3")
                    })
                    .unwrap_or(false);

                if !libindicator_available {
                    eprintln!(
                        "pommodino: libayatana-appindicator3 not found -- install it \
                         (e.g. 'sudo apt install libayatana-appindicator3-1' on Debian/Ubuntu) \
                         for the tray icon to appear."
                    );
                    return Err(Box::new(std::io::Error::new(
                        std::io::ErrorKind::NotFound,
                        "libayatana-appindicator3 not found",
                    )));
                }
            }

            let quit_item = MenuItemBuilder::with_id("quit", "Quit").build(app)?;
            let menu = MenuBuilder::new(app).items(&[&quit_item]).build()?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .tooltip("pommodino")
                .on_menu_event(|app, event| {
                    if event.id().as_ref() == "quit" {
                        app.exit(0);
                    }
                })
                .build(app)?;

            if let Some(main_window) = app.get_webview_window("main") {
                let main_for_closure = main_window.clone();
                main_window.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = main_for_closure.hide();
                    }
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
