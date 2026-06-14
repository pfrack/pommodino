mod timer;

use tauri::menu::{MenuBuilder, MenuItem, MenuItemBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, WindowEvent};

fn sync_visual_state(
    _app: &AppHandle,
    start_item: &MenuItem<tauri::Wry>,
    state: &timer::TimerState,
) {
    match state.status() {
        timer::TimerStatus::Running | timer::TimerStatus::Completed => {
            let _ = start_item.set_text("Focus Block Running...");
            let _ = start_item.set_enabled(false);
        }
        timer::TimerStatus::Idle => {
            let _ = start_item.set_text("Start Focus Block");
            let _ = start_item.set_enabled(true);
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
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
                let indicator_pkg_names = [
                    "ayatana-appindicator-0.1",
                    "ayatana-appindicator3-0.1",
                    "ayatana-appindicator-glib",
                ];
                let libindicator_available = indicator_pkg_names.iter().any(|name| {
                    std::process::Command::new("pkg-config")
                        .args(["--exists", name])
                        .status()
                        .map(|s| s.success())
                        .unwrap_or(false)
                });

                if !libindicator_available {
                    eprintln!(
                        "pommodino: libayatana-appindicator not found -- install it \
                         (e.g. 'sudo apt install libayatana-appindicator3-1' on Debian/Ubuntu, \
                         or 'sudo pacman -S libayatana-appindicator' on Arch) \
                         for the tray icon to appear."
                    );
                    return Err(Box::new(std::io::Error::new(
                        std::io::ErrorKind::NotFound,
                        "libayatana-appindicator not found",
                    )));
                }
            }

            let start_item = MenuItemBuilder::with_id("start_focus_block", "Start Focus Block")
                .enabled(true)
                .build(app)?;
            let quit_item = MenuItemBuilder::with_id("quit", "Quit").build(app)?;
            let menu = MenuBuilder::new(app)
                .items(&[&start_item, &quit_item])
                .build()?;

            let start_item_for_menu = start_item.clone();
            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .tooltip("pommodino")
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "quit" => app.exit(0),
                    "start_focus_block" => {
                        let state = app.state::<timer::TimerState>();
                        if let Ok(gen) = state.start() {
                            let state_clone = (*state).clone();
                            timer::spawn_countdown(app.clone(), state_clone, gen);
                        }
                        sync_visual_state(app, &start_item_for_menu, &state);
                    }
                    _ => {}
                })
                .build(app)?;

            let initial_state = app.state::<timer::TimerState>();
            sync_visual_state(&app.handle(), &start_item, &initial_state);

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
