<!-- captured 2026-06-14 on Arch Linux (kernel 6.18.35-1-lts) -->

# S-01 Linux Verification Log

## Host

- **Distro:** Arch Linux
- **Kernel:** 6.18.35-1-lts
- **Tray deps:** `libayatana-appindicator` 0.5.94-1 (provides `ayatana-appindicator3-0.1.pc`); `libayatana-appindicator-glib` 2.0.2-1
- **Probe:** F-01 libayatana probe broadened in Phase 1 to accept `ayatana-appindicator-0.1`, `ayatana-appindicator3-0.1`, and `ayatana-appindicator-glib`. Without this, the app refused to start on Arch.

## Automated checks

### `cargo test`

12 tests pass (F-02's 9 + S-01 `test_clear_completed_resets_status` + S-01 `test_env_var_overrides_duration`):

```
test timer::tests::test_cancel_and_restart_generation_race ... ok
test timer::tests::test_cancel_while_idle_fails ... ok
test timer::tests::test_cancel_stops_running ... ok
test timer::tests::test_initial_state_is_idle ... ok
test timer::tests::test_start_sets_running ... ok
test timer::tests::test_complete_clears_running_sets_completed ... ok
test timer::tests::test_start_after_completion_clears_completed ... ok
test timer::tests::test_env_var_overrides_duration ... ok
test timer::tests::test_start_while_running_fails ... ok
test timer::tests::test_clear_completed_resets_status ... ok
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

### `cargo check`

Clean, no warnings. (See `cargo check 2>&1` output; nothing on stderr after `Finished` line.)

### `cargo build`

```
Finished `dev` profile [unoptimized + debuginfo] target(s)
```

### `cargo build --release`

```
Finished `release` profile [optimized] target(s) in ~1m
```

### `bun run build`

```
dist/index.html                  0.40 kB │ gzip:  0.28 kB
dist/assets/index-CNHi3ATw.js  193.32 kB │ gzip: 60.63 kB
✓ built in 546ms
```

## E2E flow (`POMMODINO_TEST_DURATION_SECS=5 bun run tauri dev`)

User-observed flow:

1. **Launch:** `vite` started on `:1420`, `cargo run` produced the binary, no probe failures, tray icon appears with the tomato (after the icon swap in Phase 3). One harmless `libayatana-appindicator-WARNING: deprecated, use libayatana-appindicator-glib` from the library itself, not our code.
2. **Idle state:** right-clicking the tray icon shows two top-level items: "Start Focus Block" (enabled) and "Quit". A third item, "Cancel Focus Block ▸" (submenu, always visible per Phase 3 v1 limitation — Tauri 2 has no `Submenu::set_visible()`), shows the inner "Cancel Focus Block" item as greyed out.
3. **Start:** clicking "Start Focus Block" flips the menu to "Focus Block Running..." (disabled) and "Quit". The tray icon visibly changes to the active variant (tomato + small red square in the top-right corner). The inner cancel item in the submenu becomes enabled.
4. **Wait 5 seconds:** at the boundary, the timer's `work-block-complete` event fires. The event listener in `lib.rs` calls `clear_completed()`, syncs the visual state back to idle (menu reverts to "Start Focus Block" enabled, icon reverts to tomato), and fires the system notification. The notification appears with title "pommodino" and body "Focus block complete — time to stop."
5. **Post-completion:** the user can click "Start Focus Block" again to start another cycle.
6. **Cancel (Linux):** while a timer is running, right-click → "Cancel Focus Block ▸" → click the inner item. The timer thread's `cancel()` call is invoked; the visual state reverts to idle; the menu and icon flip back.

## Known v1 limitations

- **Cancel submenu is always visible on Linux.** Tauri 2's `Submenu` has no `set_visible()` method, only `set_enabled()`. The inner item is greyed out when no timer is running, but the submenu title "Cancel Focus Block" still appears in the main menu. On Win/macOS, the submenu is not added; the right-click tray-icon event is the cancel path.
- **Right-click on Windows also opens the menu** (Tauri 2 default). The cancel handler runs synchronously, so the cancel takes effect on the same click; the menu briefly appears and is dismissed by the next click. Documented in Phase 3's Critical Implementation Details.
- **Active-state icon is a programmatic 6×6 px red square overlay** on the existing icon. Not a designed graphic; future icon work can replace the overlay.
