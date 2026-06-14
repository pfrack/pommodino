<!-- captured 2026-06-14 on Arch Linux (kernel 6.18.35-1-lts) -->

# F-01 Linux verification log

## Host

- **Distro:** Arch Linux (rolling)
- **Kernel:** 6.18.35-1-lts
- **Tauri:** 2.x scaffold from `context/changes/bootstrap-verification/verification.md`
- **JS toolchain:** bun (per `bun.lock`)

## `libayatana-appindicator3` install state

Installed (per `ldconfig -p | grep -E 'ayatana-appindicator|appindicator3'`):

```
libayatana-appindicator-glib.so.2 (libc6,x86-64) => /usr/lib/libayatana-appindicator-glib.so.2
libayatana-appindicator-glib.so (libc6,x86-64) => /usr/lib/libayatana-appindicator-glib.so
libappindicator3.so.1 (libc6,x86-64) => /usr/lib/libappindicator3.so.1
libappindicator3.so (libc6,x86-64) => /usr/lib/libappindicator3.so
```

The tray icon is rendered by the libappindicator / libayatana-appindicator stack; the implementer's `ldconfig -p` probe in `src-tauri/src/lib.rs` matches both naming variants, so this is the success path.

## Automated regression (final)

Run after Phase 2 commit (`c29092f`) and before Phase 3 commit:

| Check | Result |
| --- | --- |
| `cd src-tauri && cargo check` | passed (no warnings) |
| `bun run build` (tsc + vite) | passed (28 modules transformed, 557ms) |
| `cd src-tauri && cargo build` | passed (dev profile, 0.14s incremental) |
| `cd src-tauri && cargo build --release` | passed earlier in Phase 2 (12.76s, optimized) |
| `cd src-tauri && cargo clippy` | passed (no lints) |

## `bun run tauri dev` (user-reported)

The user ran the dev build on this host and confirmed the following F-01 success criteria (Phase 2 manual checks 2.5–2.14, all but 2.9/2.10 which require Mac/Windows):

- App launches with **no main window visible** (matches `visible: false` in `tauri.conf.json:19`).
- Tray icon appears in the system tray within ~1–2 seconds of launch.
- Right-click on the tray icon shows a single menu item: **Quit**.
- Clicking **Quit** cleanly exits the app (no zombie process).
- The app does not appear in the GNOME / KDE task switcher.
- Defensive: a temporary `main.show()` edit followed by clicking the window's close button hides the window and leaves the app alive in the tray (the edit was reverted before commit `c29092f`).
- The `libayatana-appindicator3` probe prints no warning at startup on this host (lib is installed, success path is silent).

Items **2.9** (macOS dock icon) and **2.10** (Windows task switcher) remain unverified on this Linux host — see `verification-mac-windows.md` for the cross-platform checklist the user or a future reviewer can run on those targets.

## What was NOT verified on Linux

- macOS-only behavior: `set_activation_policy(Accessory)` ordering, dock-icon absence.
- Windows-only behavior: Alt+Tab task switcher presence.
- The behavior of the `libayatana-appindicator3` probe on a host where the lib is **not** installed. The user has the lib installed; the negative case is a follow-up reviewer step.

## Conclusion

F-01 is verified on Linux per the plan's automated and manual criteria. Cross-platform Mac/Windows verification is deferred to the user's hardware pass per `verification-mac-windows.md`.
