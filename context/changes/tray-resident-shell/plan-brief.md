# Tray-resident Tauri 2 shell — Plan Brief

> Full plan: `context/changes/tray-resident-shell/plan.md`

## What & Why

F-01 in the Pomodoro roadmap: a Tauri 2 desktop binary that launches into the system tray on Windows, macOS, and Linux with **no main window visible**. The shell is the foundation that F-02 (timer state engine) and S-01 (start and complete a focus block) build on — without it, "start a pomodoro" cannot happen in two clicks. F-01 also bundles the AGENTS.md "Hard Rules" #1 package rename (`bootstrap-scaffold` → `pommodino`) so every later change doesn't keep touching the rename.

## Starting Point

A fresh Tauri 2 + React 19 + Vite 7 scaffold from `create-tauri-app`'s `react-ts` template, verified in `context/changes/bootstrap-verification/verification.md`. The scaffold ships with: a default 800×600 `main` window, a placeholder `greet` command + React UI, `tauri-plugin-opener` (unused), and the scaffolder's placeholder product name + identifier. No tray, no menu, no timer, no notification wiring — the app is a Tauri-shaped blank canvas. **No git repo yet** (per AGENTS.md Hard Rules #4); F-01 is the right place to init one as a side effect of the first commit.

## Desired End State

After F-01 lands, `bun run tauri dev` (or the release bundle) launches an app that shows a tray icon and **no main window**. Right-clicking the tray icon shows a single `Quit` menu item that exits the app. On macOS, the dock icon never appears. On Windows/Linux, the app does not appear in the task switcher. The `main` window stays in the config (hidden) so future S-01 can show a timer UI without rebuilding the React chain. On Linux, missing `libayatana-appindicator3` produces a one-line stderr warning.

## Key Decisions Made

| Decision                       | Choice                                                                                  | Why (1 sentence)                                                                       | Source     |
| ------------------------------ | --------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- | ---------- |
| Package rename scope           | Bundle into F-01 (Cargo + tauri.conf.json + main.rs + package.json)                     | Single coherent commit; avoids half-renamed state between F-01 and S-01.               | Plan       |
| Main window fate               | Keep `main` window with `visible: false`                                                | Preserves the React build chain we paid for; future S-01 can show the window if needed. | Plan       |
| Menu items at F-01 close       | Single `Quit` item only                                                                 | Matches PRD's "icon can be static / non-interactive"; clean seam for S-01.            | Plan       |
| macOS activation policy        | `ActivationPolicy::Accessory` in `setup` (before tray build)                            | Native macOS pattern for menu-bar apps; avoids dock icon flash from late policy call. | Plan       |
| Close-to-tray on `main` window | Hook `CloseRequested` → `prevent_close()` + `hide()` in `setup`                         | Defensive — covers future S-01 windows; tray remains the only persistent UI surface.   | Plan       |
| Linux `libayatana-appindicator3` | Startup probe (`pkg-config --exists`) + `eprintln!` warning on miss                    | Friendlier than silent fail; `eprintln!` keeps it NFR-compliant (no logging lib, no telemetry). | Plan       |
| Cross-platform verification    | Verify on Linux only; document Mac/Win manual checklist in the change folder           | Matches solo-dev after-hours constraint; cross-platform surface in F-01 is minimal.    | Plan       |
| Cargo feature flags            | Add `image-png`; remove `tauri-plugin-opener` (Rust + JS + capability) + `greet` + React UI | Tauri 2 tray needs `image-png`; cleanup matches PRD minimalism guardrail.              | Plan       |
| Tray icon asset                | Use the existing scaffold icons (tomato placeholder) as-is                              | F-01 establishes the shell, not the brand; icon design is a separate task.            | Plan       |

## Scope

**In scope:**
- Rename `bootstrap-scaffold` → `pommodino` across Cargo, tauri.conf.json, main.rs, package.json
- Remove `tauri-plugin-opener` (Rust + JS), `greet` command, React placeholder UI
- Add `image-png` Cargo feature to `tauri` dep
- Configure `main` window with `visible: false` in `tauri.conf.json`
- Implement tray icon + `Quit` menu in `lib.rs` `setup`
- Set `ActivationPolicy::Accessory` on macOS
- Hook `CloseRequested` on `main` → hide instead of quit
- Linux `pkg-config` probe for `libayatana-appindicator3` with stderr warning
- Verification log (Linux) + Mac/Windows manual checklist in the change folder

**Out of scope:**
- Timer logic, state machine, "Start Focus Block" action (F-02 / S-01)
- Notification wiring (`tauri-plugin-notification` not added)
- Long-break-hint counter (S-02)
- Hidden cancel gesture (FR-005) (S-01)
- Custom tray icon design
- CI / cross-platform build matrix (follow-up `chore: ci`)
- Test runner setup (per AGENTS.md: "pick a runner and wire it in a dedicated change")
- CSP policy (still `null`; pre-release blocker per AGENTS.md)
- Removing the React scaffold beyond the `greet` UI (kept for future window use)

## Architecture / Approach

Two implementation phases + one verification phase. Phase 1 is pure refactor + dep hygiene (no behavioral change). Phase 2 is the tray implementation in `lib.rs`'s `setup` closure, structured so the macOS activation policy runs first, then the tray icon is built, then the close-to-tray handler and Linux probe attach. The `main` window is hidden via `visible: false` in config so the React build chain stays valid; the close-to-tray hook makes any future `main.show()` call safe. Phase 3 is the verification log + Mac/Windows checklist.

```
tauri.conf.json: windows: [{ label: "main", visible: false }]
                                          ↓
lib.rs run() → tauri::Builder::default()
                       ↓
              .setup(|app| {
                  #[cfg(macos)] app.set_activation_policy(Accessory)   ← first, no flash
                  let quit = MenuItemBuilder::with_id("quit", "Quit")...
                  let menu = MenuBuilder::new(app).items(&[&quit]).build()?
                  let _tray = TrayIconBuilder::new()
                      .icon(app.default_window_icon().unwrap())
                      .menu(&menu)
                      .tooltip("pommodino")
                      .on_menu_event(|app, event| match event.id().as_ref() {
                          "quit" => app.exit(0),
                          _ => (),
                      })
                      .build(app)?
                  if let Some(main) = app.get_webview_window("main") {
                      let main = main.clone();
                      main.on_window_event(move |event| {
                          if let WindowEvent::CloseRequested { api, .. } = event {
                              api.prevent_close();
                              let _ = main.hide();
                          }
                      });
                  }
                  #[cfg(linux)] /* pkg-config probe + eprintln! warning */
                  Ok(())
              })
```

## Phases at a Glance

| Phase                    | What it delivers                                                                         | Key risk                                                                                  |
| ------------------------ | ---------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| 1. Foundation cleanup   | Project on real identity (`pommodino`); no scaffold cruft; `image-png` feature enabled   | Forgetting one of the 6 rename/cruft touch points (Cargo, conf, main, package.json, capabilities, lib.rs) |
| 2. Tray-only shell       | App with no main window, tray icon + Quit menu, macOS accessory, close-to-tray, Linux probe | macOS activation policy ordering (must run before tray build) — if wrong, dock icon flashes |
| 3. Cross-platform verification | Linux log + Mac/Win manual checklist in the change folder                            | Reviewer skips the Mac/Win checklist; platform bugs land without being caught              |

**Prerequisites:** None (F-01 is the first foundation in the chain). `bun` and the Rust toolchain are already installed (per `bootstrap-verification`). The `libayatana-appindicator3` package must be installed on the Linux host for the tray icon to actually appear (probe warns if missing).
**Estimated effort:** ~2-3 focused sessions, 1-2 hours each. Phase 1 is mechanical (rename + delete); Phase 2 is the only phase that needs real Tauri 2 API care.

## Open Risks & Assumptions

- **macOS activation policy flash** — if the policy call is moved out of `setup` (e.g. into a lazy path), a brief dock icon flash appears. The plan puts the call as the first line of `setup`; the implementer must preserve that ordering. Catch: manual test on macOS.
- **Linux tray silent fail** — even with the probe, some Linux DEs (e.g. older GNOME without the appindicator extension) may not surface the tray icon. The probe checks for the lib, not for the DE. The warning is the best we can do without probing specific DEs.
- **`main` window in config but never shown** — Tauri 2 builds the React frontend into the `main` window's content. If a future slice removes the window from config, the React build chain breaks. The plan keeps the window in config (with `visible: false`) precisely to avoid this. The implementer must NOT delete the `windows` array entry in any later slice.
- **Cargo.lock regeneration** — adding `image-png` and removing `tauri-plugin-opener` will modify `Cargo.lock`. The implementer commits the regenerated `Cargo.lock` as part of F-01's diff.
- **No git repo yet** — per AGENTS.md Hard Rules #4. F-01 is the natural place to `git init` as a side effect of the first commit; not part of the plan body.

## Success Criteria (Summary)

- `bun run tauri dev` launches an app with **no main window visible** and **a tray icon** with a working `Quit` menu.
- On macOS, the **dock icon never appears** at any point in the lifecycle.
- On Windows/Linux, the app does not appear in the task switcher when no window is visible.
- On Linux without `libayatana-appindicator3`, a stderr warning prints at startup.
- `cd src-tauri && cargo check`, `bun run build`, and `cd src-tauri && cargo build` all pass; the produced binary is named `pommodino`.
