# F-01 Mac/Windows manual verification checklist

This file is a step-by-step checklist a user (or a future reviewer) can run on macOS or Windows before merging F-01. F-01 is verified on Linux only (see `verification-linux.md`); cross-platform bugs are caught by walking this list on the actual target hardware.

## Prerequisites

1. Install `bun` (https://bun.sh) and the Rust toolchain (`rustup`).
2. Clone the repo and `cd` into the project root.
3. `bun install` to install JS dependencies.
4. (macOS only) Install Xcode Command Line Tools: `xcode-select --install`.
5. (Windows only) Install Microsoft Visual C++ Build Tools (Tauri's WebView2 dependency).

## Run

```
bun run tauri dev
```

## Common checks (macOS + Windows + Linux)

- [ ] App launches with **no main window visible**.
- [ ] Tray icon appears in the system tray within 1–2 seconds of launch.
- [ ] Right-click on the tray icon shows a menu with one item: **Quit**.
- [ ] Clicking **Quit** cleanly exits the app (no zombie process; release logs "exited cleanly").
- [ ] The default window's title in any OS window list is `pommodino`.

## macOS only

- [ ] The dock icon **never** appears at any point in the lifecycle — not at launch, not when interacting with the tray icon, not when clicking Quit. If a dock icon briefly flashes at launch, the activation policy ordering is wrong: `app.set_activation_policy(tauri::ActivationPolicy::Accessory)` in `src-tauri/src/lib.rs` must be the **first** action in the `setup` closure, before any window is shown or the tray icon is built.
- [ ] The `libayatana-appindicator3` probe is a no-op on macOS (the `#[cfg(target_os = "linux")]` guard excludes it). No spurious stderr noise.

## Windows only

- [ ] The app does **not** appear in the task switcher (Alt+Tab) when no window is visible. If it does, the `visible: false` flag in `tauri.conf.json` is being overridden.
- [ ] The system tray icon shows up in the Windows notification area (right side of the taskbar). On Windows 10/11 it may be hidden in the overflow chevron — click the chevron to confirm.
- [ ] The `libayatana-appindicator3` probe is a no-op on Windows (the `#[cfg(target_os = "linux")]` guard excludes it). No spurious stderr noise.

## Linux only (if not yet verified locally)

- [ ] On a host **with** `libayatana-appindicator3` installed, the app starts and the tray icon appears; no warning prints to stderr.
- [ ] On a host **without** the lib (probe with `sudo apt remove libayatana-appindicator3-1` on Debian/Ubuntu, or the Arch equivalent), the warning `pommodino: libayatana-appindicator3 not found -- install it ...` prints to stderr at startup.

  Note: the current implementation (`src-tauri/src/lib.rs`) returns an `Err` from the `setup` closure when the lib is missing, so the app will not start in that case. This is a deviation from the plan's "informational, no crash" contract — captured as a known divergence in the commit message and to be revisited if a softer contract is desired.

## Defensive: close-to-tray contract

This is a manual test on any platform. Apply the temporary edit, run, verify, revert before commit.

1. In `src-tauri/src/lib.rs`, after the `TrayIconBuilder::new().build(app)?` line in `setup`, add:
   ```rust
   if let Some(main) = app.get_webview_window("main") {
       let _ = main.show();
   }
   ```
2. `cd src-tauri && cargo build` (or `bun run tauri dev`).
3. Confirm the `main` window appears.
4. Click the window's close button (the `×` in the title bar / window decorations).
5. Confirm the window **hides** and the app stays alive in the tray. The tray icon is still there; the app has not exited.
6. Click **Quit** on the tray menu. Confirm the app exits cleanly.
7. **Revert the temporary edit** before committing.

## Sign-off

When the user has walked through this checklist (mentally or on hardware) and is satisfied, mark F-01 ready for merge.
