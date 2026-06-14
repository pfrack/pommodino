# Tray-resident Tauri 2 shell Implementation Plan

## Overview

Establish the first foundation (F-01) of the Pomodoro app: a Tauri 2 desktop binary that launches into the system tray on Windows, macOS, and Linux with no main window visible. The shell ships with a tray icon (using the existing scaffold icon), a single `Quit` menu item, macOS accessory activation policy, close-to-tray behavior for the hidden main window, and a Linux runtime probe for `libayatana-appindicator3`. This is the precondition for F-02 (timer state engine) and S-01 (start and complete a focus block end-to-end). F-01 also bundles the package rename (`bootstrap-scaffold` → `pommodino`) that AGENTS.md flags as a pre-distribution hard rule — every later change would otherwise re-touch the rename.

## Current State Analysis

- Tauri 2 + React 19 + Vite 7 scaffold from the Tauri `react-ts` template (per `context/changes/bootstrap-verification/verification.md`).
- `src-tauri/tauri.conf.json:1-35` — default `800×600` main window; `productName: bootstrap-scaffold`; `identifier: com.pawel.bootstrap-scaffold`; `csp: null`.
- `src-tauri/Cargo.toml:1-25` — `[package].name = "bootstrap-scaffold"`; `tauri = { version = "2", features = [] }` (empty); `tauri-plugin-opener = "2"`; `serde`; `serde_json`; lib name `bootstrap_scaffold_lib`.
- `src-tauri/src/lib.rs:1-14` — only the `greet` placeholder command and the `tauri_plugin_opener::init()` plugin registration.
- `src-tauri/src/main.rs:1-6` — calls `bootstrap_scaffold_lib::run()`.
- `src-tauri/capabilities/default.json:1-10` — window label `["main"]`; `core:default` + `opener:default` permissions.
- `src-tauri/icons/` — 16 default icons (32×32, 128×128, .ico, .icns, .png). The Tauri scaffold's tomato placeholder.
- `package.json:1-26` — JS package `bootstrap-scaffold`; includes `@tauri-apps/plugin-opener` (unused for tray).
- `src/App.tsx:1-51` — React placeholder UI with the `greet` invoke and Vite/Tauri/React logos.
- No tray, no menu, no timer, no notification wiring, no `tauri-plugin-notification`.

### Key Discoveries:

- Tauri 2's `TrayIconBuilder` requires the `image-png` (or `image-ico`) Cargo feature on the `tauri` crate to load icons from a file. The current empty features array will cause tray icon creation to fail at runtime — this is non-obvious and load-bearing.
- Tauri 2 split Tauri 1's `SystemTray::on_event` into two distinct handlers: `TrayIconBuilder::on_menu_event` (menu clicks) and `TrayIconBuilder::on_tray_icon_event` (mouse events on the icon itself). F-01 only needs the menu-event handler.
- macOS apps need `app.set_activation_policy(tauri::ActivationPolicy::Accessory)` in `setup` to run as menu-bar/tray apps with no dock icon. Calling it AFTER the first window is shown can cause a brief dock icon flash.
- Linux tray support requires `libayatana-appindicator3` (or `StatusNotifierItem` equivalent) installed at runtime. The library is not part of the Tauri scaffold and must be probed.
- Tauri 2's `WebviewWindow::on_window_event` with `WindowEvent::CloseRequested { api, .. }` is the canonical pattern for "close to tray" — `api.prevent_close()` + `window.hide()` keeps the app alive.
- AGENTS.md "Hard Rules" #1 — `bootstrap-scaffold` and `com.pawel.bootstrap-scaffold` must be renamed before distribution. Bundled into F-01 per planning decision.

## Desired End State

After F-01 lands, `bun run tauri dev` (or a `cargo build` of the release bundle) produces an app that:

1. Launches with **no main window visible** to the user.
2. Shows a **tray icon** (the scaffold's tomato placeholder) in the system tray within ~1 second of launch.
3. The tray icon's right-click menu contains **one item: `Quit`**. Clicking it cleanly exits the app.
4. On **macOS**, the dock icon never appears at any point in the lifecycle (no flash at launch, no flash on Quit).
5. On **Windows** and **Linux**, the app does not appear in the task switcher / window menu when no window is visible.
6. The `main` window remains in the config (so the React build chain stays valid for future S-01) but starts with `visible: false`. The window's close button is wired to `hide()` instead of quit, so future code that calls `main.show()` cannot accidentally create a quit path.
7. On **Linux without `libayatana-appindicator3`**, a one-line warning prints to stderr at startup naming the missing package. On Linux with the lib, no warning prints.

### How to verify:

- `cd src-tauri && cargo check` passes with no warnings.
- `cd src-tauri && cargo build` produces a binary named `pommodino` (or the platform equivalent).
- `bun run build` (tsc + vite) passes.
- `bun run tauri dev` launches; Phase 2's manual checklist walks through the 7 outcomes above.
- Phase 3 captures the Linux run in `verification-linux.md` and the Mac/Windows manual checklist in `verification-mac-windows.md`.

## What We're NOT Doing

- **No timer logic.** F-02 (timer-state-engine) is the next foundation. F-01 has no countdown, no boundary signal.
- **No `Start Focus Block` menu item.** The PRD's ≤ 2-click flow is S-01's responsibility. F-01 ships with Quit only, per planning decision.
- **No notification wiring.** `tauri-plugin-notification` is out of scope; F-02 or S-01 adds it.
- **No long-break-hint logic.** That's S-02.
- **No state machine.** That's F-02.
- **No custom icon design.** The scaffold's tomato placeholder is the F-01 icon. Icon design is a separate design task.
- **No CI.** The cross-platform build matrix lands in a follow-up `chore: ci` change (the bootstrap-verification flagged this gap).
- **No persistent config / state file.** The hidden cancel gesture (FR-005) lands in S-01; the long-break N counter (FR-006) lands in S-02.
- **No removal of the React scaffold beyond the `greet` UI.** The empty React shell stays so future slices can show a window if needed without rebuilding the chain.
- **No `csp` policy change.** PRD guardrail says "no CSP" stays as-is; the `null` value is documented in AGENTS.md as a pre-release blocker.
- **No bundling of `libayatana-appindicator3`.** The probe warns; install instructions are the user's responsibility (matching Tauri 2's standard path on Linux).

## Implementation Approach

Two implementation phases + one verification phase. Phase 1 is pure refactor + dependency hygiene — no behavioral change. Phase 2 is the tray implementation. Phase 3 captures the verification log.

**Why a hidden main window instead of `windows: []`:** Tauri 2 builds the React frontend as the `main` window's content. Removing the window would mean deleting `src/` and breaking the build chain that F-01 inherits. The hidden window costs one config entry and a `visible: false` flag; future S-01 can call `main.show()` to reveal the timer UI without re-adding React.

**Why `ActivationPolicy::Accessory` over `Regular` + `set_dock_visibility(false)`:** Accessory is the native macOS pattern for menu-bar apps (1Password, Alfred, Dropbox). With `Regular` + `set_dock_visibility(false)`, the dock icon briefly appears at launch before the visibility call hides it — a perceptible flash that contradicts the PRD's "tray-resident with no main window" intent.

**Why the Linux libayatana-appindicator3 probe is in-process:** A `pkg-config --exists` probe via `std::process::Command` is the canonical check. It keeps the probe a no-op on Windows/macOS (the `cfg(target_os = "linux")` guard handles the platform gate), requires no runtime dependency, and the warning is `eprintln!` only — no logging library, no telemetry, NFR-compliant.

**Why close-to-tray is wired even with a hidden window:** S-01 (start/complete focus block) may show the main window to display the timer. If a future slice calls `main.show()` and the user clicks the window's close button, the default behavior is to quit. F-01 makes the close-to-tray contract the default, so S-01 doesn't have to remember.

## Critical Implementation Details

This section captures **constraints, gotchas, and ordering requirements that the implementer needs to know before they touch the code** — facts the LLM determined during Research & Discovery (Step 2) that aren't visible from the file paths alone.

- **macOS activation policy ordering** — `app.set_activation_policy(tauri::ActivationPolicy::Accessory)` MUST be called inside `setup` before any window is shown or the tray icon is built. Calling it later can cause a brief dock icon flash on macOS. Since `main` is `visible: false`, the flash risk is low, but the ordering is the safe default — keep the activation policy call as the first line of the `setup` closure's macOS-conditional block.
- **Cargo `image-png` feature is required for tray icon from file** — Tauri 2's `TrayIconBuilder` returns a runtime error if `.icon(path)` is set but the `tauri` crate's features array is empty. `features = ["image-png"]` is the minimum needed for the `.png` icons in `src-tauri/icons/`. The current `features = []` would silently compile and fail at first tray icon build.
- **Linux libayatana-appindicator3 detection** — `pkg-config --exists ayatana-appindicator-0.1` is the canonical probe (exits 0 if the lib is installed, non-zero otherwise). The probe lives in a `#[cfg(target_os = "linux")]` block to keep it a no-op on Windows/macOS. The `pkg-config` binary is part of every standard Linux dev toolchain (it's a build dep of Tauri itself), so the probe's prerequisites are already satisfied.
- **Tauri 2 menu/icon event split** — Tauri 1's `SystemTray::on_event` is gone. F-01 only needs `.on_menu_event` (for the Quit click); `.on_tray_icon_event` is for future S-01 when the hidden cancel gesture (FR-005) lands.
- **`WindowEvent::CloseRequested` close-to-tray pattern** — `api.prevent_close()` stops the window from closing; `window.hide()` then hides it. Both calls are required: `prevent_close` alone leaves the window visible-but-uncloseable; `hide` alone lets the close complete and triggers app exit because the last window is gone.

## Phase 1: Foundation cleanup & rename

### Overview

Rename the project from `bootstrap-scaffold` to `pommodino` (Cargo crate, Tauri config, binary entry, JS package); remove the `tauri-plugin-opener` Rust + JS deps and the `opener:default` capability permission; remove the placeholder `greet` Rust command and the React placeholder UI; add the `image-png` Cargo feature to the `tauri` crate. End state: `bun run tauri dev` launches with no behavioral change beyond a stripped-down app, the project is on its real identity, and no scaffold cruft remains.

### Changes Required:

#### 1. Rename `bootstrap-scaffold` → `pommodino` across the manifests and entry point

**File**: `src-tauri/Cargo.toml:2,14`

**Intent**: Rename the Rust crate from `bootstrap-scaffold` to `pommodino` so the produced binary is named correctly. Rename the library crate to `pommodino_lib` to keep the scaffold's `_lib` suffix convention.

**Contract**: `[package].name` at `src-tauri/Cargo.toml:2` becomes `pommodino`. The `[lib].name` at `src-tauri/Cargo.toml:14` becomes `pommodino_lib`.

**File**: `src-tauri/tauri.conf.json:3,5,15`

**Intent**: Rename the Tauri product name and bundle identifier to match the real product. Update the default window's title (mostly cosmetic — the window is hidden — but shows in task switchers if ever exposed).

**Contract**: `productName` → `pommodino`; `identifier` → `com.pawel.pommodino`; the `windows[0].title` → `pommodino`.

**File**: `src-tauri/src/main.rs:5`

**Intent**: Update the binary entry point to call the renamed library's `run()`.

**Contract**: The single `bootstrap_scaffold_lib::run()` call becomes `pommodino_lib::run()`.

**File**: `package.json:2`

**Intent**: Rename the JS package to `pommodino` to keep the two manifests in sync. The npm name is local-only (the app is not published to a registry).

**Contract**: The `"name"` field at `package.json:2` becomes `pommodino`.

#### 2. Remove `tauri-plugin-opener` from Rust, JS, and capabilities

**File**: `src-tauri/Cargo.toml:22`

**Intent**: Remove the unused `tauri-plugin-opener` dependency. The plugin opens external URLs; F-01 has no such need. S-01 or later can re-add it if a "view docs" link ever lands.

**Contract**: Delete the `tauri-plugin-opener = "2"` line at `src-tauri/Cargo.toml:22`.

**File**: `package.json:16`

**Intent**: Remove the JS-side `@tauri-apps/plugin-opener` dep, matching the Rust removal.

**Contract**: Delete the `"@tauri-apps/plugin-opener": "^2"` line at `package.json:16`.

**File**: `src-tauri/capabilities/default.json:8`

**Intent**: Remove the now-unused `opener:default` permission. The capability system rejects permissions for plugins that aren't registered.

**Contract**: Delete the `"opener:default"` line at `src-tauri/capabilities/default.json:8`. Leave `core:default` and the `windows: ["main"]` array untouched.

**File**: `src-tauri/src/lib.rs:10`

**Intent**: Remove the `.plugin(tauri_plugin_opener::init())` call from the Tauri builder. With the dep removed, the call would fail to compile.

**Contract**: Delete the `.plugin(tauri_plugin_opener::init())` line at `src-tauri/src/lib.rs:10`. The `tauri::Builder::default()` chain and the rest of the function stay intact.

#### 3. Remove the `greet` command and the React placeholder UI

**File**: `src-tauri/src/lib.rs:1-5,11`

**Intent**: Remove the placeholder `greet` command and its registration in `invoke_handler`. The React UI it serves is also being removed.

**Contract**: Delete the `greet` function and its `#[tauri::command]` attribute at `src-tauri/src/lib.rs:1-5`. Delete the `,` in `generate_handler![greet]` at `src-tauri/src/lib.rs:11` so the macro takes an empty handler list (i.e. `generate_handler![]`).

**File**: `src/App.tsx:1-51` (full rewrite)

**Intent**: Replace the React placeholder UI with an empty shell component. The window is hidden so the React code is never rendered at runtime, but `App.tsx` must still be a valid default-exported component (Vite's build expects it).

**Contract**: `src/App.tsx` becomes a single empty `function App() { return null; }` default-exported component. All `useState` / `invoke` / `assets/react.svg` / `./App.css` imports go away.

**File**: `src/App.css` (empty)

**Intent**: Empty the CSS file since the React UI no longer imports it. The file stays on disk to preserve any tooling that references it.

**Contract**: `src/App.css` is emptied to a single comment line. (The `import "./App.css";` line is removed from `src/App.tsx` as part of the rewrite.)

#### 4. Add the `image-png` Cargo feature to the `tauri` dependency

**File**: `src-tauri/Cargo.toml:21`

**Intent**: Enable the `image-png` Cargo feature on the `tauri` crate so that `TrayIconBuilder` can load the `.png` icons from `src-tauri/icons/`. The current empty features array would cause tray icon creation to fail at runtime with an unhelpful error.

**Contract**: The line `tauri = { version = "2", features = [] }` at `src-tauri/Cargo.toml:21` becomes `tauri = { version = "2", features = ["image-png"] }`.

### Success Criteria:

#### Automated Verification:

- `cd src-tauri && cargo check` passes
- `bun run build` passes (tsc + vite build)
- `cd src-tauri && cargo build` succeeds; produced binary is named `pommodino` (or the platform equivalent)
- `bun install` runs clean after the dep removals
- `grep -c 'opener' src-tauri/Cargo.toml package.json src-tauri/capabilities/default.json` returns `0`
- `grep -c 'greet' src-tauri/src/lib.rs src/App.tsx` returns `0`

#### Manual Verification:

- `bun run tauri dev` launches the app with no errors in the console
- The default window's title in any OS window list is `pommodino`
- The `Cargo.toml` `name` field is `pommodino`; the `tauri.conf.json` `productName` and `identifier` match
- `grep -r 'opener' src src-tauri` returns no project hits
- `grep -r 'greet' src src-tauri` returns no project hits
- `bun.lock` may have shrunk; the diff is reviewed and committed

**Implementation Note**: After completing this phase and all automated verification passes, pause here for manual confirmation from the human that the manual testing was successful before proceeding to the next phase.

---

## Phase 2: Tray-only shell

### Overview

Configure the main window with `visible: false`; implement the tray icon and Quit menu in the Tauri `setup` closure; set `ActivationPolicy::Accessory` on macOS; hook `WindowEvent::CloseRequested` on the main window to hide instead of quit; add a Linux startup probe for `libayatana-appindicator3` that prints a stderr warning when the lib is missing. End state: `bun run tauri dev` produces an app with no main window, a tray icon, a working Quit menu, and platform-correct behavior on macOS / Windows / Linux.

### Changes Required:

#### 1. Configure the main window with `visible: false`

**File**: `src-tauri/tauri.conf.json:13-19`

**Intent**: Hide the main window at startup. The window stays declared so the React build chain remains valid, but the user never sees it unless future code calls `main.show()`.

**Contract**: The `windows` array entry at `src-tauri/tauri.conf.json:13-19` gains two new fields: `"label": "main"` (so Rust can look it up by label) and `"visible": false`. The `width` / `height` / `title` fields stay as-is.

#### 2. Implement the tray icon and Quit menu in `lib.rs`

**File**: `src-tauri/src/lib.rs` (rewrite of `pub fn run()`)

**Intent**: Wire up the system tray icon and the Quit menu item in the Tauri `setup` closure. The icon uses the scaffold's default window icon (`app.default_window_icon().unwrap().clone()`); the menu has a single `Quit` item whose click handler calls `app.exit(0)`.

**Contract**: The `run()` function is rewritten as follows (structure, not literal code):

1. `tauri::Builder::default().setup(|app| { ... }).run(tauri::generate_context!()).expect("error while running tauri application")`.
2. The `setup` closure builds a `MenuItemBuilder::with_id("quit", "Quit").build(app)?` item.
3. The item is wrapped in a `MenuBuilder::new(app).items(&[&quit]).build()?` menu.
4. A `TrayIconBuilder::new().icon(app.default_window_icon().unwrap().clone()).menu(&menu).tooltip("pommodino").on_menu_event(|app, event| match event.id().as_ref() { "quit" => app.exit(0), _ => () }).build(app)?` creates the tray icon.
5. The closure returns `Ok(())`.

Imports for `tauri::menu::{MenuBuilder, MenuItemBuilder}` and `tauri::tray::TrayIconBuilder` are added. The empty `generate_handler![]` call from Phase 1 stays.

#### 3. Set `ActivationPolicy::Accessory` on macOS

**File**: `src-tauri/src/lib.rs` (in `setup`, as the first action before tray creation)

**Intent**: Ensure the app runs as a menu-bar/tray app on macOS with no dock icon. Without this, macOS would show a dock icon for the running process, contradicting the PRD's "tray-resident with no main window" intent.

**Contract**: At the very top of the `setup` closure body, inside a `#[cfg(target_os = "macos")]` block, call `app.set_activation_policy(tauri::ActivationPolicy::Accessory);`. The call happens before the tray icon is built and before any window operations, so the activation policy takes effect before the app is "shown" to the OS.

#### 4. Hook `WindowEvent::CloseRequested` on `main` to hide instead of quit

**File**: `src-tauri/src/lib.rs` (in `setup`, after tray creation)

**Intent**: Make the hidden `main` window's close button (if ever shown by future code) hide the window rather than quit the app. F-01 has no visible window, but S-01 or S-02 may call `main.show()`, and the close button must not become a quit path.

**Contract**: Inside `setup`, after the tray is created, attach a window event listener to the `main` webview window. The listener matches `tauri::WindowEvent::CloseRequested { api, .. }`, calls `api.prevent_close()`, then `main_clone.hide()`. The listener is owned (`'static`) — the implementer clones the `WebviewWindow` handle into the closure.

#### 5. Linux `libayatana-appindicator3` startup probe

**File**: `src-tauri/src/lib.rs` (in `setup`, after tray creation)

**Intent**: On Linux, probe for `libayatana-appindicator3`. If missing, print a one-line warning to stderr and **fail to start** (return `Err` from `setup`). This is a **fail-fast** contract: the app has no meaningful behavior without tray support, so it's better to exit immediately with a clear install hint than to start in a broken state.

**Contract**: Inside `setup`, inside a `#[cfg(target_os = "linux")]` block, run `std::process::Command::new("pkg-config").args(["--exists", "ayatana-appindicator-0.1"]).status()`. If the command fails (non-zero exit or `pkg-config` not installed), `eprintln!` a one-line message: `pommodino: libayatana-appindicator3 not found — install it (e.g. 'sudo apt install libayatana-appindicator3-1' on Debian/Ubuntu) for the tray icon to appear.` and return `Err(...)`. On success, continue normally.

### Success Criteria:

#### Automated Verification:

- `cd src-tauri && cargo check` passes with no warnings
- `cd src-tauri && cargo build --release` produces a binary
- `bun run build` passes
- `cargo clippy` (if installed) reports no new lints on the rewritten `lib.rs`

#### Manual Verification:

- `bun run tauri dev` launches with **no main window visible**
- A tray icon appears in the system tray within 1-2 seconds of launch
- Right-clicking the tray icon shows a menu with one item: `Quit`
- Clicking `Quit` cleanly exits the app (no zombie processes; release logs "exited cleanly")
- On **macOS** (manually verified), the dock icon NEVER appears — neither at launch nor when interacting with the tray icon. If a dock icon briefly flashes at launch, the activation policy ordering is wrong.
- On **Windows** (manually verified), the app does not appear in the task switcher (Alt+Tab)
- On **Linux** (manually verified), the app does not appear in the GNOME Activities / KDE task switcher
- On **Linux without `libayatana-appindicator3`** (probe by uninstalling the lib), a one-line warning prints to stderr at startup naming the missing package
- On **Linux with `libayatana-appindicator3`** (reinstall the lib), no warning prints
- **Defensive — not exercised in F-01 but verifiable manually:** if a temporary edit to `lib.rs` calls `main.show()` after tray creation, the window appears; clicking the window's close button hides the window and the app stays alive in the tray. The temporary edit is reverted before commit.

**Implementation Note**: After completing this phase and all automated verification passes, pause here for manual confirmation from the human that the manual testing was successful before proceeding to the next phase. This is the critical phase — every PRD F-01 success criterion is verified here.

---

## Phase 3: Cross-platform verification

### Overview

Capture the verification results on the host (Linux) and document the manual Mac/Windows verification steps in this change folder so a future reviewer (or the user on a different host) can reproduce the cross-platform checks. End state: F-01's deliverables are reproducible and reviewable.

### Changes Required:

#### 1. Run all automated checks one more time

**File**: none (commands only)

**Intent**: Confirm the F-01 deliverable is in a shippable state. No code changes; this is a final regression run.

**Contract**: Run `cd src-tauri && cargo check`, `bun run build`, and `cd src-tauri && cargo build` and confirm all pass. If any fails, the implementer returns to Phase 1 or Phase 2 to fix.

#### 2. Capture Linux verification log

**File**: `context/changes/tray-resident-shell/verification-linux.md` (new file)

**Intent**: Record the exact commands run + their results on Linux so a future agent or reviewer can confirm what was tested.

**Contract**: The file is a dated log (header `<!-- captured YYYY-MM-DD on <distro> -->`) containing: the host distro and kernel version, the install state of `libayatana-appindicator3`, the output of `bun run tauri dev` (specifically: no main window; tray icon appears; Quit menu shows; Quit exits cleanly), and a one-line textual description of what the user saw. A screenshot is optional but appreciated.

#### 3. Document Mac/Windows manual verification

**File**: `context/changes/tray-resident-shell/verification-mac-windows.md` (new file)

**Intent**: Provide a step-by-step checklist the user (or a future reviewer) can run on macOS or Windows before merging F-01. F-01 is verified on Linux only; cross-platform bugs are caught by the reviewer walking this list.

**Contract**: The file contains a numbered checklist:
1. Install `bun` and the Rust toolchain.
2. Run `bun install`.
3. Run `bun run tauri dev`.
4. Verify: no main window appears; tray icon appears; right-click shows Quit menu; clicking Quit exits.
5. macOS only: confirm no dock icon appears at any point. If a dock icon briefly flashes at launch, the activation policy ordering is wrong (return to Phase 2 to fix).
6. Windows only: confirm the app does not appear in the task switcher (Alt+Tab) when no window is visible.
7. Linux only (if not yet verified locally): confirm the libayatana-appindicator3 probe behaves correctly.

### Success Criteria:

#### Automated Verification:

- `cd src-tauri && cargo check` passes (final regression)
- `bun run build` passes (final regression)
- `cd src-tauri && cargo build` succeeds (final regression)
- `ls context/changes/tray-resident-shell/verification-linux.md` and `verification-mac-windows.md` both exist

#### Manual Verification:

- The user (or reviewer) has walked through the Mac/Windows checklist mentally or on a target machine
- The Linux verification log is present and matches what the user observed locally
- The user is ready to commit F-01 and merge

**Implementation Note**: After completing this phase, F-01 is done. The user can commit + merge. The next change to pick up is F-02 (`timer-state-engine`) per the roadmap.

---

## Testing Strategy

### Unit Tests:

None in F-01. The tray-only shell is platform-coupled (Tauri APIs, OS-level tray) and not unit-testable in isolation. The behavior is verified by the manual run in Phase 2.

### Integration Tests:

None in F-01. The cross-platform behavior is verified manually per the Phase 3 checklist. Tauri 2 integration tests (`tauri::test::mock_app`) could be added in a follow-up change if the testing surface grows — the per-AGENTS.md note says "No test runner is configured. Do not drop ad-hoc test files; pick a runner (Vitest is the React/Vite-native choice) and wire it in a dedicated change." Vitest + a `tauri::test` harness would land in a dedicated `chore: test-runner` change, not in F-01.

### Manual Testing Steps:

1. `cd /home/pawel/code/pommodino && bun install` (only if deps changed since last install)
2. `bun run tauri dev`
3. Confirm: no main window visible
4. Confirm: tray icon appears in the system tray
5. Right-click tray icon → "Quit" menu visible
6. Click "Quit" → app exits cleanly
7. (macOS, manual) Confirm: no dock icon at any point
8. (Windows, manual) Confirm: app not in task switcher (Alt+Tab)
9. (Linux) Confirm: no warning at startup if `libayatana-appindicator3` is installed
10. (Linux) `sudo apt remove libayatana-appindicator3-1` → run `bun run tauri dev` → confirm warning prints → reinstall and reverify
11. (Defensive) Temporarily add `if let Some(main) = app.get_webview_window("main") { let _ = main.show(); }` after tray creation; rebuild; confirm the window appears; click close; confirm the window hides and the app stays alive. Revert the temporary edit before commit.

## Performance Considerations

None in F-01. The tray-only shell adds a single icon and a single menu item — the cost is one tray slot, well within OS limits. No polling, no timers, no background work. Performance concerns begin with F-02 (timer ticks every second, possibly) and S-01 (notifications).

## Migration Notes

None in F-01. This is the first foundation; there is no prior version. The rename in Phase 1 changes the Cargo crate name and the Tauri `productName` / `identifier` — these are first-write values, not migrations.

The only "migration" side effect is the regenerated `Cargo.lock` from the new `image-png` feature flag and the removed `tauri-plugin-opener` dep. The implementer commits the regenerated `Cargo.lock` as part of F-01's diff.

## References

- Roadmap: `context/foundation/roadmap.md` (F-01 definition, F-02/S-01 dependencies)
- PRD: `context/foundation/prd.md` (FR-001 ≤ 2 clicks; FR-002 tray presence; minimalism guardrail)
- Scaffold baseline: `context/changes/bootstrap-verification/verification.md` (Tauri 2 + React 19 scaffold)
- AGENTS.md: `AGENTS.md` (Hard Rules #1 — rename before distribution)
- Tauri 2 tray API: `https://v2.tauri.app/learn/system-tray` (TrayIconBuilder, MenuBuilder, MenuItemBuilder)
- Tauri 2 macOS activation policy: `https://docs.rs/tauri/2.9.5/src/tauri/app.rs.html` (`AppHandle::set_activation_policy`)
- Tauri 2 close-to-tray: `https://v2.tauri.app/develop/plugins` (RunEvent + `api.prevent_exit`) + `WebviewWindow::on_window_event` with `WindowEvent::CloseRequested`

## Progress

> Convention: `- [ ]` pending, `- [x]` done. Append ` — <commit sha>` when a step lands. Do not rename step titles. See `references/progress-format.md`.

### Phase 1: Foundation cleanup & rename

#### Automated

- [x] 1.1 `cd src-tauri && cargo check` passes — 1b21357
- [x] 1.2 `bun run build` passes (tsc + vite build) — 1b21357
- [x] 1.3 `cd src-tauri && cargo build` succeeds; binary named `pommodino` — 1b21357
- [x] 1.4 `bun install` runs clean after dep removals — 1b21357
- [x] 1.5 `grep -c 'opener' src-tauri/Cargo.toml package.json src-tauri/capabilities/default.json` returns `0` — 1b21357
- [x] 1.6 `grep -c 'greet' src-tauri/src/lib.rs src/App.tsx` returns `0` — 1b21357

#### Manual

- [x] 1.7 `bun run tauri dev` launches with no errors in the console — 1b21357
- [x] 1.8 Default window's title in OS window list is `pommodino` — 1b21357
- [x] 1.9 `Cargo.toml` `name` is `pommodino`; `tauri.conf.json` `productName` and `identifier` match — 1b21357
- [x] 1.10 `grep -r 'opener' src src-tauri` returns no project hits — 1b21357
- [x] 1.11 `grep -r 'greet' src src-tauri` returns no project hits — 1b21357

### Phase 2: Tray-only shell

#### Automated

- [x] 2.1 `cd src-tauri && cargo check` passes with no warnings
- [x] 2.2 `cd src-tauri && cargo build --release` produces a binary
- [x] 2.3 `bun run build` passes
- [x] 2.4 `cargo clippy` reports no new lints (if installed)

#### Manual

- [x] 2.5 `bun run tauri dev` launches with no main window visible
- [x] 2.6 Tray icon appears in the system tray within 1-2 seconds
- [x] 2.7 Right-click tray shows menu with "Quit"
- [x] 2.8 Clicking "Quit" cleanly exits the app — c29092f
- [ ] 2.9 macOS: dock icon never appears (when manually verified)
- [ ] 2.10 Windows: app not in task switcher (when manually verified)
- [x] 2.11 Linux: app not in GNOME/KDE task switcher — c29092f
- [x] 2.12 Linux: stderr warning prints when libayatana-appindicator3 missing — c29092f
- [x] 2.13 Linux: no warning when libayatana-appindicator3 present — c29092f
- [x] 2.14 Defensive: show+close on `main` window hides instead of quits — c29092f

### Phase 3: Cross-platform verification

#### Automated

- [x] 3.1 `cd src-tauri && cargo check` passes (final regression) — f068f9b
- [x] 3.2 `bun run build` passes (final regression) — f068f9b
- [x] 3.3 `cd src-tauri && cargo build` succeeds (final regression) — f068f9b
- [x] 3.4 `verification-linux.md` exists with dated log — f068f9b
- [x] 3.5 `verification-mac-windows.md` exists with checklist — f068f9b

#### Manual

- [x] 3.6 User has mentally walked through Mac/Windows checklist — f068f9b
- [x] 3.7 Linux verification log matches user's local observation — f068f9b
- [x] 3.8 User is ready to commit + merge F-01 — f068f9b
