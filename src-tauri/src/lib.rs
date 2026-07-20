mod counter;
mod timer;

use tauri::image::Image;
use tauri::menu::{MenuBuilder, MenuItem, MenuItemBuilder, SubmenuBuilder};
use tauri::tray::TrayIconBuilder;
#[cfg(not(target_os = "linux"))]
use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
use tauri::{Listener, Manager, WindowEvent};
use tauri_plugin_notification::NotificationExt;

fn sync_visual_state(
    tray: &tauri::tray::TrayIcon,
    start_item: &MenuItem<tauri::Wry>,
    idle_img: &Image<'_>,
    active_img: &Image<'_>,
    state: &timer::TimerState,
    linux_cancel_item: Option<&MenuItem<tauri::Wry>>,
) {
    match state.status() {
        timer::TimerStatus::Running | timer::TimerStatus::Completed => {
            let _ = start_item.set_text("Focus Block Running...");
            let _ = start_item.set_enabled(false);
            let _ = tray.set_icon(Some(active_img.clone()));
            if let Some(item) = linux_cancel_item {
                let _ = item.set_enabled(true);
            }
        }
        timer::TimerStatus::Idle => {
            let _ = start_item.set_text("Start Focus Block");
            let _ = start_item.set_enabled(true);
            let _ = tray.set_icon(Some(idle_img.clone()));
            if let Some(item) = linux_cancel_item {
                let _ = item.set_enabled(false);
            }
        }
    }
}

const TRAY_ID: &str = "pommodino-main";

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

            let app_data_dir = app.path().app_data_dir().expect("app data dir must be available");
            let block_counter = counter::BlockCounter::new(&app_data_dir);
            app.manage(std::sync::Mutex::new(block_counter));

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
                    log::error!(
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

            let base_image = app
                .default_window_icon()
                .expect("default window icon must be set by tauri.conf.json bundle.icon");
            let (w, h) = (base_image.width(), base_image.height());
            let idle_image = Image::<'static>::new_owned(base_image.rgba().to_vec(), w, h);
            let mut rgba = idle_image.rgba().to_vec();
            for y in 2u32..8 {
                for x in w.saturating_sub(8)..w.saturating_sub(2) {
                    let idx = ((y * w + x) * 4) as usize;
                    rgba[idx] = 255;
                    rgba[idx + 1] = 64;
                    rgba[idx + 2] = 64;
                    rgba[idx + 3] = 255;
                }
            }
            let active_image = Image::<'static>::new_owned(rgba, w, h);

            let start_item = MenuItemBuilder::with_id("start_focus_block", "Start Focus Block")
                .enabled(true)
                .build(app)?;
            let quit_item = MenuItemBuilder::with_id("quit", "Quit").build(app)?;

            let menu: tauri::menu::Menu<tauri::Wry>;
            let linux_cancel_item: Option<MenuItem<tauri::Wry>>;

            #[cfg(target_os = "linux")]
            {
                let cancel_inner =
                    MenuItemBuilder::with_id("cancel_focus_block", "Cancel Focus Block")
                        .enabled(false)
                        .build(app)?;
                let cancel_submenu = SubmenuBuilder::with_id(
                    app,
                    "cancel_submenu",
                    "Cancel Focus Block",
                )
                .item(&cancel_inner)
                .build()?;
                menu = MenuBuilder::new(app)
                    .items(&[&start_item, &cancel_submenu, &quit_item])
                    .build()?;
                linux_cancel_item = Some(cancel_inner);
            }
            #[cfg(not(target_os = "linux"))]
            {
                menu = MenuBuilder::new(app).items(&[&start_item, &quit_item]).build()?;
                linux_cancel_item = None;
            }

            let start_item_for_menu = start_item.clone();
            let idle_image_for_menu = idle_image.clone();
            let active_image_for_menu = active_image.clone();
            let linux_cancel_item_for_menu = linux_cancel_item.clone();

            let tray_builder = TrayIconBuilder::with_id(TRAY_ID)
                .icon(idle_image.clone())
                .menu(&menu)
                .tooltip("pommodino")
                .on_menu_event(move |app, event| {
                    // on_menu_event receives AppHandle, not TrayIcon, so we
                    // resolve the tray by id at click time. The sibling
                    // on_tray_icon_event handler receives tray directly.
                    let tray = match app.tray_by_id(TRAY_ID) {
                        Some(t) => t,
                        None => return,
                    };
                    match event.id().as_ref() {
                        "quit" => app.exit(0),
                        "start_focus_block" => {
                            let state = app.state::<timer::TimerState>();
                            if let Ok(gen) = state.start() {
                                let state_clone = (*state).clone();
                                timer::spawn_countdown(app.clone(), state_clone, gen);
                            }
                            sync_visual_state(
                                &tray,
                                &start_item_for_menu,
                                &idle_image_for_menu,
                                &active_image_for_menu,
                                state.inner(),
                                linux_cancel_item_for_menu.as_ref(),
                            );
                        }
                        "cancel_focus_block" => {
                            let state = app.state::<timer::TimerState>();
                            let _ = state.cancel();
                            sync_visual_state(
                                &tray,
                                &start_item_for_menu,
                                &idle_image_for_menu,
                                &active_image_for_menu,
                                state.inner(),
                                linux_cancel_item_for_menu.as_ref(),
                            );
                        }
                        _ => {}
                    }
                });

            #[cfg(not(target_os = "linux"))]
            let tray_builder = {
                let start_item_for_tray_event = start_item.clone();
                let idle_image_for_tray_event = idle_image.clone();
                let active_image_for_tray_event = active_image.clone();
                let linux_cancel_item_for_tray_event = linux_cancel_item.clone();
                tray_builder.on_tray_icon_event(move |tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Right,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        let state = app.state::<timer::TimerState>();
                        let _ = state.cancel();
                        sync_visual_state(
                            tray,
                            &start_item_for_tray_event,
                            &idle_image_for_tray_event,
                            &active_image_for_tray_event,
                            state.inner(),
                            linux_cancel_item_for_tray_event.as_ref(),
                        );
                    }
                })
            };

            let tray = tray_builder.build(app)?;

            let initial_state = app.state::<timer::TimerState>();
            sync_visual_state(
                &tray,
                &start_item,
                &idle_image,
                &active_image,
                initial_state.inner(),
                linux_cancel_item.as_ref(),
            );

            let completion_app = app.handle().clone();
            let completion_start_item = start_item.clone();
            let completion_idle_image = idle_image.clone();
            let completion_active_image = active_image.clone();
            let completion_linux_cancel_item = linux_cancel_item.clone();
            let completion_state = (*initial_state).clone();
            let _ = app.listen("work-block-complete", move |_event| {
                completion_state.clear_completed();
                if let Some(tray) = completion_app.tray_by_id(TRAY_ID) {
                    sync_visual_state(
                        &tray,
                        &completion_start_item,
                        &completion_idle_image,
                        &completion_active_image,
                        &completion_state,
                        completion_linux_cancel_item.as_ref(),
                    );
                }
                if let Err(e) = completion_app
                    .notification()
                    .builder()
                    .title("pommodino")
                    .body("Focus block complete — time to stop.")
                    .show()
                {
                    log::error!("pommodino: notification failed: {:?}", e);
                }

                let counter_state = completion_app.state::<std::sync::Mutex<counter::BlockCounter>>();
                let mut counter = match counter_state.lock() {
                    Ok(guard) => guard,
                    Err(poisoned) => poisoned.into_inner(),
                };
                let new_count = counter.increment();
                let threshold = counter::long_break_after();
                if new_count >= threshold {
                    counter.reset();
                    if let Err(e) = completion_app
                        .notification()
                        .builder()
                        .title("pommodino")
                        .body("Time for a long break.")
                        .show()
                    {
                        log::error!("pommodino: long break notification failed: {:?}", e);
                    }
                }
            });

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
