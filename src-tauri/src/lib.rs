mod timer;

use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{Manager, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            timer::start_timer,
            timer::cancel_timer,
            timer::get_timer_status,
        ])
        .setup(|app| {
            app.manage(timer::TimerState::new());

            #[cfg(target_os = "macos")]
            {
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            }

            #[cfg(target_os = "linux")]
            {
                let libindicator_available = std::process::Command::new("pkg-config")
                    .args(["--exists", "ayatana-appindicator-0.1"])
                    .status()
                    .map(|s| s.success())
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
