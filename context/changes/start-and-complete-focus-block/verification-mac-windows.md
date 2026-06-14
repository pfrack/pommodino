# S-01 macOS / Windows Manual Verification Checklist

S-01 is verified end-to-end on Linux only (see `verification-linux.md`).
Cross-platform regressions are caught by walking this list on a target
macOS or Windows machine before merging.

## Pre-flight

1. Install `bun` and the Rust toolchain.
2. From the repo root, run `bun install`.
3. Run `POMMODINO_TEST_DURATION_SECS=5 bun run tauri dev` to launch with a 5-second timer (skips the 25-min wait).

## Functional checks

4. **Tray menu shows "Start Focus Block"** in the top-level menu on first launch.
5. **Click "Start Focus Block":** the menu item flips to "Focus Block Running..." (disabled) and the tray icon swaps to the active variant.
6. **Wait 5 seconds:** a system notification appears with title `"pommodino"` and body `"Focus block complete — time to stop."`. The menu and icon revert to idle.
7. **Start a new cycle:** click "Start Focus Block" again; the cycle repeats cleanly.

## macOS-specific

8. **No dock icon** at any point. If a dock icon briefly flashes at launch, the `ActivationPolicy::Accessory` ordering is wrong (check the `#[cfg(target_os = "macos")]` block in `lib.rs`).
9. **Right-click the tray icon while a timer is running** — the timer cancels (icon and menu revert). The menu may briefly appear before the cancel takes effect; this is the Tauri 2 default behavior documented in the plan.
10. **The OS shows its first-run notification permission prompt** the first time a notification is about to fire. No proactive permission request (per the explicit user decision).

## Windows-specific

11. **The app does not appear in the task switcher (Alt+Tab)** when no window is visible. If it does, the hidden main window is being shown somewhere it shouldn't.
12. **Right-click the tray icon while a timer is running** — the timer cancels. Same caveat as macOS: the menu may briefly appear.
13. **Clicking the tray icon opens the menu** (left-click default). Verify the menu still shows "Start Focus Block" and "Quit".
14. **Notification appears in the Action Center** with the correct title and body.

## Linux-specific (if not yet verified locally; see `verification-linux.md`)

15. **libayatana-appindicator probe** doesn't warn on a system that has the library installed. The broadened probe accepts `ayatana-appindicator-0.1`, `ayatana-appindicator3-0.1`, and `ayatana-appindicator-glib`.
16. **The "Cancel Focus Block" submenu** is visible only when a timer is running... wait, no — Tauri 2 doesn't have `Submenu::set_visible()`, so the submenu is always visible. The inner item is greyed out when no timer is running. This is a v1 limitation documented in `verification-linux.md`.

## F-01 / F-02 regressions

17. **`Quit` still exits cleanly** on all platforms.
18. **No main window appears at launch** on any platform.
19. **`cargo test` still passes** — 12 tests, including F-02's 9 + S-01's `test_clear_completed_resets_status` and `test_env_var_overrides_duration`.
20. **`WORK_BLOCK_SECS` defaults to `25 * 60`** when `POMMODINO_TEST_DURATION_SECS` is not set (verified by the env-var test removing the var and re-checking).
