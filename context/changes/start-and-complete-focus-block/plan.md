# Start, Run, Complete, and Cancel a Focus Block Implementation Plan

## Overview

Wire F-01 (tray-resident shell) and F-02 (work-block timer engine) into a complete end-to-end user flow: a user can start a 25-minute focus block from the system tray in ≤ 2 clicks, the tray presence indicates the running state, a system notification fires at the 25-minute boundary, the app idles back to a "Start" affordance, and a hidden gesture cancels a running block without exposing a visible button. S-01 ships no UI surface beyond the tray menu, no React code, and no persistent state — the only stored fact is whether a timer is currently running (in-memory only, per PRD NFR).

## Current State Analysis

- F-01 (tray-resident-shell) is complete. The app launches to the tray with `visible: false` main window, a `pommodino` tray icon, a `Quit` menu item, macOS `ActivationPolicy::Accessory`, Linux `libayatana-appindicator3` probe, and a `WindowEvent::CloseRequested` → `hide()` close-to-tray hook on the hidden main window. Tray menu has one item: `Quit`.
- F-02 (timer-state-engine) is complete and impl-reviewed. `src-tauri/src/timer.rs:1-222` provides `TimerState` (CAS-protected `start`/`cancel`/`complete` via `AtomicU64` generation counter) and three `#[tauri::command]`s (`start_timer`, `cancel_timer`, `get_timer_status`) registered in `lib.rs:10-14`. The 25-minute countdown uses `std::thread::spawn` + `std::thread::sleep`. At completion, `app.emit("work-block-complete", ())` fires. Unit tests cover all state transitions and the cancel-race.
- `src-tauri/Cargo.toml:21` — `tauri` with `["wry", "tray-icon", "image-png", ...]`. No `tauri-plugin-notification`.
- `src-tauri/capabilities/default.json:1-9` — `core:default` on `["main"]`. No notification permission.
- `src-tauri/src/lib.rs:1-72` — tray setup, macOS activation policy, Linux probe, Quit-only menu, close-to-tray handler, and the `TimerState::new()` registration. No event listener for `"work-block-complete"`, no `on_tray_icon_event`, no dynamic menu, no icon swap.
- `src/App.tsx:1-5` — empty `function App() { return null; }`. S-01 adds zero JS code.
- `src-tauri/icons/32x32.png` (and `128x128.png`, `icon.png`, `icon.ico`, `icon.icns`) — the scaffold's tomato placeholder. Used as both window and tray icon today.
- No `tauri-plugin-notification` dependency, no notification permission in capabilities, no test mode for the 25-min timer.

### Key Discoveries:

- **Tauri 2 `TrayIconEvent` has no modifier-key field** and **Linux does not emit tray events at all** (per the [Tauri 2 docs](https://docs.rs/tauri/2.11.2/tauri/tray/enum.TrayIconEvent.html#platform-specific) and the underlying `tray-icon` 0.23 crate). This rules out the PRD's example gesture of `shift+click`. The plan picks a per-platform alternative: `MouseButton::Right` on the icon for Windows/macOS, and a small contextual submenu for Linux.
- **`MenuItem::set_text()` and `MenuItem::set_enabled()` are cross-platform** (Tauri 2.11.2 docs), enabling the "Start Focus Block" ↔ "Focus Block Running..." swap without rebuilding the menu.
- **Linux tray menus can be mutated, not replaced** — the `tray-icon` crate notes "once a menu is set, it cannot be removed or replaced but you can change its content." Phase 2's dynamic text/enable pattern is the only Tauri-native way.
- **`tauri-plugin-notification` 2.3.3** uses `app.notification().builder().title(...).body(...).show()`. The Rust API needs the `NotificationExt` trait imported. The default permission set is `notification:default`.
- **`Image::new_owned(rgba, w, h)`** is the Tauri 2 way to create an in-memory RGBA image for programmatic icon variants — no `image` crate dep needed, no PNG round-trip. We can render the active-variant icon as a small color overlay over the existing icon's pixels (loaded once at startup from `app.default_window_icon()`).
- **Default `show_menu_on_left_click` is `true`** (cross-platform default per Tauri 2 docs). On Windows, the menu opens on both left and right click. Phase 3's right-click cancel happens in parallel with the menu opening — the cancel handler runs synchronously and the menu is dismissed by the next click; the user-perceived effect is "right-click cancels the timer."

## Desired End State

After S-01 lands:

1. Right-clicking the tray icon shows a menu with **two items: "Start Focus Block" (or "Focus Block Running..." when a timer is active) and "Quit"**. Clicking "Start Focus Block" starts a 25-minute countdown. The icon swaps to an "active" variant while the timer runs.
2. At the 25-minute boundary, a system notification fires: title `"pommodino"`, body `"Focus block complete — time to stop."`. The tray icon reverts to the idle variant and the menu reverts to "Start Focus Block".
3. Cancelling a running block via right-click on the tray icon (Win/macOS) or a submenu item (Linux) reverts the icon and menu to idle. No visible "Cancel" button appears in the main menu.
4. A `POMMODINO_TEST_DURATION_SECS` environment variable, when set, overrides the 25-minute duration for local testing. The default is unchanged.
5. All existing F-01 behavior is preserved: no main window on launch, `Quit` exits cleanly, macOS dock icon never appears, Linux `libayatana-appindicator3` probe still warns-and-fails when the lib is missing.
6. `cargo test` still passes (F-02's unit tests are untouched). `cargo build` produces a binary. `bun run build` still passes (no JS changes).

### How to verify:

- `cd src-tauri && cargo check` — no warnings
- `cd src-tauri && cargo test` — F-02's 9 unit tests still pass
- `cd src-tauri && cargo build` — binary produced
- `cd src-tauri && cargo build --release` — release binary
- `bun run build` — frontend regression (no changes expected)
- `POMMODINO_TEST_DURATION_SECS=5 bun run tauri dev` — full E2E in 5 seconds: tray menu shows "Start Focus Block" → click → menu shows "Focus Block Running...", icon swaps → 5-second timer fires → system notification appears, icon reverts, menu reverts
- Phase 5 captures the Linux verification log and the cross-platform manual checklist

## What We're NOT Doing

- **No UI window for the timer.** The PRD's "app is invisible for 24:59" discipline means the React shell stays at `function App() { return null; }`. Tray presence is the only visible UI.
- **No cycle logic / auto-cycles / break-end notification.** These are parked per the roadmap (shape-notes FR-007 dropped). User re-clicks for each work block.
- **No long-break hint after N blocks.** That's S-02.
- **No counter / streak / history.** Per PRD guardrails: "no counter" is a hard rule.
- **No settings UI for timer durations.** The 25-minute value is hard-coded; only `POMMODINO_TEST_DURATION_SECS` overrides it for testing (and that override is not advertised).
- **No auto-start at login.** Per the explicit user decision in Step 1.
- **No custom icon design.** The active icon is generated programmatically from the existing scaffold icon (Phase 3 details this).
- **No persistent state across restarts.** Per PRD NFR: in-memory only, no network, no telemetry. The timer's `running`/`completed` state is lost on app quit.
- **No new Tauri features beyond what's already in `Cargo.toml:21`.** Phase 1 adds only the `tauri-plugin-notification` crate; no `image` crate, no `notify-rust`, no `tray-icon` direct dep.
- **No Linux cancel via tray-icon-event.** Linux doesn't emit tray events per Tauri 2 docs; the cancel submenu is the platform-correct fallback.
- **No new tests for S-01 logic.** Phase 5's test mode covers E2E; F-02's unit tests cover the state machine. S-01 is wiring, not new state. If a future S-01 extension adds new state, it lands with its own tests.
- **No notification on app launch.** The first-run OS permission prompt fires when the first notification actually goes out (i.e., 25 minutes after the first start), per the explicit user decision.

## Implementation Approach

S-01 adds three things to the existing F-01 + F-02 system: a state-aware tray menu, an active-state tray icon, and a notification fired on completion. The implementation is structured around a single helper function `sync_visual_state(app, state)` that reads the timer's current status and updates the menu text/enabled and tray icon in one pass. Every state-changing call site invokes this helper after the state mutation.

The state-change call sites are:
1. **App startup** — initial sync to "idle" (Start Focus Block, idle icon).
2. **Menu click on "Start Focus Block"** — call `start_timer` directly (Rust → Rust, not via frontend invoke), then sync to "running".
3. **`on_tray_icon_event` for right-click on Win/macOS** — call `cancel_timer` directly, then sync to "idle" (or "completed" → which behaves identically for the visual state).
4. **Linux cancel submenu click** — call `cancel_timer`, sync to "idle".
5. **`work-block-complete` event listener in `lib.rs`** — fire notification via `tauri-plugin-notification`, sync to "idle".

The Rust-side helper approach avoids a frontend round-trip: the React shell is empty, and there is no JS-side state. The state lives in `TimerState` (F-02); the visual representation lives in tray menu items and the tray icon; the helper bridges them.

## Critical Implementation Details

- **Right-click on Windows ALSO opens the menu by default** (Tauri 2 default behavior). The cancel handler runs synchronously in the `on_tray_icon_event` closure; the user sees the menu open then the next click dismisses it. The cancel is functionally effective on the first click, but the menu does appear. This is a Tauri 2 limitation; the alternative (`show_menu_on_left_click(false)`) is macOS-only per the docs and would break the start flow. Documented and accepted as v1 behavior.
- **Linux has no tray-icon events at all.** The right-click cancel gesture works on Win/macOS only. On Linux, a separate submenu item is the cancel path. This is a per-platform UX split that's documented in the tray icon's tooltip text ("right-click to cancel" on Win/macOS; "use the menu" on Linux).
- **The active icon is generated at startup from `app.default_window_icon()`**, not from a file. We read the existing icon's RGBA pixels via `Image::rgba()`, overlay a small filled rectangle in a contrasting color (e.g., a 6×6 px red dot in the top-right), and store the resulting `Vec<u8>` as the active variant. Both icons live as `Image<'static>` values held in the `setup` closure's scope; the swap is `tray.set_icon(active.clone())` or `tray.set_icon(idle.clone())`. No file I/O, no PNG decoding at swap time.
- **The `work-block-complete` event listener must outlive the `setup` closure** — Tauri's event system requires the listener to be `'static`. We clone the `AppHandle`, `tray`, `menu_item`, `idle_image`, `active_image`, and `TimerState` handle into the listener's closure. The `TimerState` is already wrapped in `Arc<...>` internals (F-02), so cloning its `State<'_, TimerState>` requires `.inner().clone()`.
- **The cancel submenu on Linux must be added at menu-construction time** and hidden when no timer is running. Tauri 2's `Submenu` has `set_visible()` (not documented in the menu module page I fetched, but standard in the underlying `muda` crate). If `set_visible()` is missing, fall back to setting the submenu's first child item's `enabled` to false — the user sees the submenu but its only item is greyed out.

## Phase 1: Notification infrastructure

### Overview

Add the `tauri-plugin-notification` 2.x crate as a dependency, register the plugin in `tauri::Builder`, and add the `notification:default` permission to the capabilities. This is a pure plumbing phase — no behavior change, just the foundation for Phase 4 to fire a system notification. End state: `cargo check` and `cargo build` pass with the new dep, and `cargo test` is unaffected.

> **Scope expansion (logged during implementation):** the F-01 Linux libayatana probe in `src-tauri/src/lib.rs` was Debian/Ubuntu-specific (checks `ayatana-appindicator-0.1` only). On Arch the equivalent package provides `ayatana-appindicator3-0.1.pc`, so the app refuses to start. This is a latent F-01 bug surfaced by S-01's manual verification. Phase 1 also broadens the probe to accept any of the three known pkg-config names (`ayatana-appindicator-0.1`, `ayatana-appindicator3-0.1`, `ayatana-appindicator-glib`) so the app starts on Debian, Ubuntu, Arch, and any distro that ships a recognized name. The probe still warns-and-fails when no known name is present. The Phase 1 commit includes this fix because Phase 1's manual verification is blocked otherwise on non-Debian distros.

### Changes Required:

#### 1. Add `tauri-plugin-notification` to `Cargo.toml`
**File**: `src-tauri/Cargo.toml:20-23`

**Intent**: Pull in the Tauri 2 notification plugin. Pin to a 2.x version that's compatible with the existing `tauri = "2"` dep.

**Contract**: Add `tauri-plugin-notification = "2"` as a new line under `[dependencies]`, after the existing `serde` and `serde_json` lines. No other Cargo changes.

#### 2. Register the plugin in `lib.rs`

**File**: `src-tauri/src/lib.rs:9-14`

**Intent**: Add the notification plugin to the Tauri builder chain so its commands are available to Rust callers and (eventually) the frontend.

**Contract**: Add `.plugin(tauri_plugin_notification::init())` as a new line in the `tauri::Builder::default()` chain, placed before the existing `.setup(|app| { ... })` call. The exact placement doesn't matter for correctness but conventionally sits right after the default builder.

#### 3. Add `notification:default` capability permission

**File**: `src-tauri/capabilities/default.json:6-8`

**Intent**: Allow the `main` window to call any notification plugin command. The default permission set includes `allow-notify`, `allow-is-permission-granted`, `allow-request-permission`, etc. — everything we need for Phase 4.

**Contract**: Add `"notification:default"` as a new line in the `permissions` array. Keep `core:default` and the `windows: ["main"]` field unchanged.

### Success Criteria:

#### Automated Verification:

- `cd src-tauri && cargo check` passes with no errors
- `cd src-tauri && cargo check` passes with no new warnings
- `cd src-tauri && cargo build` produces a binary
- `cd src-tauri && cargo test` still passes (F-02's 9 tests untouched)
- `grep -c 'tauri-plugin-notification' src-tauri/Cargo.toml` returns `1`
- `grep -c 'notification:default' src-tauri/capabilities/default.json` returns `1`

#### Manual Verification:

- Visual inspection: `tauri-plugin-notification = "2"` is in `Cargo.toml`
- Visual inspection: `.plugin(tauri_plugin_notification::init())` is in `lib.rs`
- Visual inspection: `"notification:default"` is in `capabilities/default.json`
- `bun run tauri dev` launches the app with no errors in the console (regression check from F-01)

**Implementation Note**: After completing this phase and all automated verification passes, pause here for manual confirmation that the F-01 behavior is preserved before proceeding to Phase 2.

---

## Phase 2: State-aware tray menu with the start flow

### Overview

Add a "Start Focus Block" menu item to the existing tray menu (currently Quit-only). The item's text and enabled state change based on the timer's status: when idle, the item reads "Start Focus Block" and is enabled; when running, it reads "Focus Block Running..." and is disabled (greyed out). Clicking the enabled item calls the F-02 `start_timer` function directly (Rust → Rust, no frontend invoke). The dynamic update is driven by a `sync_visual_state` helper that runs at startup, after the start click, and after every state-changing event. End state: clicking the menu item starts a 25-minute focus block, and the menu visibly reflects the running state.

### Changes Required:

#### 1. Build the state-aware menu in `lib.rs`

**File**: `src-tauri/src/lib.rs:44-45` (the existing menu construction)

**Intent**: Replace the single `Quit` menu with a two-item menu whose first item is dynamic. Construct both items once at startup; mutate the first item's text/enabled at runtime.

**Contract**: Replace the existing `let quit_item = MenuItemBuilder::with_id("quit", "Quit").build(app)?;` and `let menu = MenuBuilder::new(app).items(&[&quit_item]).build()?;` lines with a setup that creates two items and includes both. The new "Start Focus Block" item is created with id `"start_focus_block"`, text `"Start Focus Block"`, and `enabled: true` (Tauri 2 `MenuItemBuilder::with_id(id, text, enabled, accelerator)` — the third arg is the initial enabled state, and the item is added to the menu in the same order: start first, quit second). The handler for the `"start_focus_block"` id, in the existing `on_menu_event` closure, calls the F-02 state machine's `start()` method via `app.state::<TimerState>()` and then calls `sync_visual_state` (defined in Phase 3's contract; Phase 2 includes a minimal stub that just updates the menu). Phase 3 expands the helper to also swap the icon.

The `"quit"` id handler is unchanged. Order matters: the menu items are added in the order they're passed to `MenuBuilder::new(app).items(&[&start_item, &quit_item])`.

#### 2. Add the `sync_visual_state` helper function (menu-only stub for Phase 2)

**File**: `src-tauri/src/lib.rs` (new helper function, defined above `pub fn run()`)

**Intent**: A single function that reads the timer's status and updates the menu item's text/enabled. Phase 2 only handles the menu; Phase 3 expands it to also swap the tray icon. Keeping the helper in `lib.rs` (not a new module) is fine for the size.

**Contract**: `fn sync_visual_state(app: &AppHandle, tray_menu_item: &MenuItem<tauri::Wry>, state: &TimerState)`. The helper:
- Reads `state.status()` (F-02 method).
- If `Running` or `Completed`: `tray_menu_item.set_text("Focus Block Running...").ok(); tray_menu_item.set_enabled(false).ok();`
- Otherwise (Idle): `tray_menu_item.set_text("Start Focus Block").ok(); tray_menu_item.set_enabled(true).ok();`

The `.ok()` calls discard the `tauri::Error` results — if a set call fails the menu is already in a stale state and re-syncing at the next event will fix it.

The helper is called once at the end of `setup` (after both items are created) to set the initial idle state. Phase 3's `on_tray_icon_event` cancel handler also calls it; Phase 4's `work-block-complete` listener also calls it.

#### 3. Wire the start click to `TimerState::start()`

**File**: `src-tauri/src/lib.rs` (the `on_menu_event` closure)

**Intent**: The `"start_focus_block"` menu item click should start the timer. The click is handled inside the existing `on_menu_event` closure on the `TrayIconBuilder`.

**Contract**: Extend the existing `match event.id().as_ref() { "quit" => app.exit(0), _ => () }` body with a `"start_focus_block" =>` arm that:
- Gets the `TimerState` from the app handle: `let state = app.state::<TimerState>();`
- Calls `state.start()`. This returns `Result<u64, String>` — the `u64` is the generation number (discarded here; the F-02 `start_timer` command uses it to spawn the timer thread, but since we're calling the underlying `start()` method directly we have to spawn the thread ourselves — see "Critical" below).
- On success, spawns a 25-minute countdown thread (the same logic as F-02's `start_timer` command body, lines 81-100 of `timer.rs`, minus the IPC wrapper).
- Calls `sync_visual_state(&app, &start_menu_item, &state)` to flip the menu to "Focus Block Running...".
- On error (timer already running), does nothing — the menu is already showing "Focus Block Running..." if the timer is running.

**Critical**: Calling `state.start()` directly bypasses the `start_timer` IPC command, so the thread-spawn logic must be replicated. The cleanest approach is to keep using the `start_timer` command via `app_handle.emit` or by extracting the thread-spawn logic into a helper in `timer.rs` (e.g., a `pub fn spawn_countdown(app: AppHandle, state: TimerState, gen: u64)`). The plan calls for the latter: add a small helper to `timer.rs` so both the IPC command and the menu handler share the same spawn logic. Add `pub fn spawn_countdown(app: AppHandle, state: TimerState, gen: u64)` to `timer.rs` that contains the `std::thread::spawn` block from `start_timer` (lines 88-97 of the existing F-02 code). The `start_timer` command then calls this helper instead of inlining the thread body.

### Success Criteria:

#### Automated Verification:

- `cd src-tauri && cargo check` passes with no errors
- `cd src-tauri && cargo check` passes with no new warnings
- `cd src-tauri && cargo test` passes (F-02's 9 tests still pass; the new `spawn_countdown` helper is exercised by them indirectly through `start_timer`)
- `cd src-tauri && cargo build` produces a binary

#### Manual Verification:

- `bun run tauri dev` launches; right-clicking the tray icon shows two menu items: "Start Focus Block" and "Quit"
- Clicking "Start Focus Block" immediately changes the menu to show "Focus Block Running..." (disabled/grayed) and "Quit"
- Right-clicking the tray icon now only shows the disabled "Focus Block Running..." and "Quit"
- Clicking the disabled "Focus Block Running..." does nothing
- The icon does NOT swap in Phase 2 — that's Phase 3's deliverable. The icon stays the scaffold's tomato throughout.
- (F-01 regression) `Quit` still exits cleanly
- (F-02 regression) The countdown thread is running (verify via `ps` to see the process; full timer validation deferred to Phase 5 with the test-mode env var)

**Implementation Note**: After completing this phase and all automated verification passes, pause here for manual confirmation before proceeding to Phase 3.

---

## Phase 3: Cancel gesture + active-state tray icon

### Overview

Wire the hidden cancel gesture (right-click on the tray icon for Windows/macOS, a cancel submenu for Linux) and add the active-state tray icon variant (generated programmatically from the scaffold's existing icon). The icon swap and menu update both go through the `sync_visual_state` helper expanded in this phase. The right-click event handler runs alongside the default menu-opening behavior on Windows — the cancel takes effect on the same click, and the menu is dismissed by the next user interaction. End state: a right-click on the tray icon while a timer is running cancels it; the menu and icon revert to idle. The tray icon visibly changes between idle and running states.

### Changes Required:

#### 1. Load the scaffold icon and generate the active variant

**File**: `src-tauri/src/lib.rs` (inside `setup`, after the existing macOS activation policy block)

**Intent**: Read the existing tray icon's pixels and produce a second variant that visually distinguishes the running state. The active variant overlays a small filled rectangle in a contrasting color (e.g., a 6×6 px red square in the top-right corner). The "running" visual signal respects the PRD's "no tray animation, no progress chrome" — a static visual difference only.

**Contract**: At the top of the `setup` closure, after the `app.manage(timer::TimerState::new())` call:
- Get the default window icon: `let base_image = app.default_window_icon().unwrap().clone();`
- Read its dimensions and RGBA pixels: `let (w, h) = (base_image.width(), base_image.height()); let mut rgba = base_image.rgba().to_vec();`
- Overlay a 6×6 px red square at the top-right corner: a nested loop that sets `rgba[(y * w + x) * 4 + 0..4]` to `[255, 64, 64, 255]` for `x in (w - 8)..(w - 2)` and `y in 2..8`. (Adjust the constants so the dot is visible against the tomato; the values are placeholders that the implementer tunes.)
- Build the active `Image<'static>`: `let active_image = tauri::image::Image::new_owned(rgba, w, h);`
- Both `base_image` and `active_image` are moved into the `TrayIconBuilder` via `.icon(base_image.clone())` (the existing F-01 call). The `active_image` is held alongside for the `set_icon` swap; if `set_icon` requires a `&Image` borrow, clone it inside the swap closure.

The exact pixel values for the overlay are an implementation detail — pick a color that contrasts with the tomato placeholder icon. If the implementer prefers a more subtle visual, a desaturated full-image overlay (multiply each pixel by 0.7) is also acceptable; the goal is "visually distinct at a glance," not "professionally designed."

#### 2. Add `on_tray_icon_event` for the right-click cancel gesture (Win/macOS only)

**File**: `src-tauri/src/lib.rs` (the `TrayIconBuilder` chain, alongside `on_menu_event`)

**Intent**: Intercept right-clicks on the tray icon and call `cancel_timer` if a timer is running. On Linux this handler never fires (Tauri 2 docs: "Linux: Unsupported"), so the cancel path on Linux is the submenu added in step 3.

**Contract**: Add `.on_tray_icon_event(|tray, event| { ... })` to the `TrayIconBuilder` chain. The closure body:
- Matches `TrayIconEvent::Click { button: MouseButton::Right, button_state: MouseButtonState::Up, .. }`.
- Inside the match arm: `let app = tray.app_handle(); let state = app.state::<TimerState>(); let _ = state.cancel(); sync_visual_state(&app, &start_menu_item_handle, &state);`
- All other events (`_ => {}`) are ignored.

The `start_menu_item_handle` is the same `MenuItem` handle from Phase 2 — it must be cloned into this closure (the handle is `Clone`). The `MouseButton` and `MouseButtonState` types come from `tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent}`.

The `cancel()` call may fail (no timer running). The error is ignored: clicking the right-click gesture when no timer is running is a no-op, which is the correct UX (the gesture is hidden — the user wouldn't know to do it; if they do, nothing happens).

**Note on Windows UX**: per the Critical Implementation Details, right-click on Windows also opens the menu by default. The cancel handler runs synchronously, so the timer is cancelled on the first click; the menu the user briefly sees will show the cancelled state on the next render. The user sees: "I right-clicked, the menu showed, my next click dismissed it, and the tray icon reverted to idle." This is the closest the Tauri 2 tray-icon API can get to a "right-click cancels" gesture without dropping the menu behavior on left-click.

#### 3. Add the Linux cancel submenu

**File**: `src-tauri/src/lib.rs` (the menu construction, inside a `#[cfg(target_os = "linux")]` block)

**Intent**: On Linux, the tray-icon-event approach is unavailable, so a cancel submenu is the cancel path. The submenu has one item ("Cancel Focus Block") that is hidden when no timer is running and shown when a timer is running.

**Contract**: Inside a `#[cfg(target_os = "linux")]` block in `setup`, after the existing menu construction:
- Build a `Submenu` with id `"cancel_submenu"`, label `"Cancel Focus Block"`, containing one `MenuItem` with id `"cancel_focus_block"`, label `"Cancel Focus Block"`, enabled `true`.
- The submenu is added to the main menu as the second item (between "Start Focus Block" and "Quit") via `MenuBuilder::new(app).items(&[&start_item, &cancel_submenu, &quit_item])`.

For Windows/macOS, the submenu is NOT added — the right-click gesture is the cancel path, and a visible "Cancel" menu item would violate FR-005's hidden-gesture discipline.

The `sync_visual_state` helper is expanded (see step 4) to also toggle the Linux submenu's visibility (or its first item's enabled state, depending on which `Submenu` API is available at implementation time — see the Critical Implementation Details section).

#### 4. Expand `sync_visual_state` to swap the tray icon and toggle the Linux submenu

**File**: `src-tauri/src/lib.rs` (the helper function from Phase 2)

**Intent**: Make the helper the single point of state→visual sync. It now also swaps the tray icon and toggles the Linux cancel submenu.

**Contract**: The helper signature becomes `fn sync_visual_state(app: &AppHandle, tray: &TrayIcon, start_item: &MenuItem<tauri::Wry>, idle_img: &Image<'static>, active_img: &Image<'static>, state: &TimerState)`. The `linux_cancel_item: Option<&MenuItem<...>>` is a sixth parameter that's `None` on non-Linux. Inside:
- Existing menu text/enable logic (Phase 2).
- New: `if matches!(state.status(), TimerStatus::Running | TimerStatus::Completed) { let _ = tray.set_icon(Some(active_img.clone())); } else { let _ = tray.set_icon(Some(idle_img.clone())); }`
- New: if `linux_cancel_item.is_some()`, set its enabled state to match the running state.

The `tray` handle is the `TrayIcon` returned from `TrayIconBuilder::build(app)?` in the existing F-01 setup. It must be cloned into the helper call sites (the `on_tray_icon_event` closure, the menu-click closure, the event listener in Phase 4).

The `set_icon` signature on `TrayIcon` accepts `Option<Image<'_>>` — passing `Some(...)` swaps the icon, passing `None` may remove it; we always pass `Some(...)`.

### Success Criteria:

#### Automated Verification:

- `cd src-tauri && cargo check` passes with no errors
- `cd src-tauri && cargo check` passes with no new warnings (especially no unused-variable warnings on the `Image` handles)
- `cd src-tauri && cargo test` still passes
- `cd src-tauri && cargo build` produces a binary
- `cargo clippy` reports no new lints

#### Manual Verification:

- **Idle state** (no timer running): tray icon is the scaffold's tomato; right-click menu shows "Start Focus Block" (enabled) and "Quit"
- **Start** (click "Start Focus Block"): the tray icon visibly changes to the active variant (red dot or similar overlay) within ~1 second; right-click menu shows "Focus Block Running..." (disabled) and "Quit"
- **Cancel on Windows** (right-click tray icon while running): the timer thread stops (no `ps` zombie), the menu and icon revert to idle on the next interaction
- **Cancel on macOS** (right-click tray icon while running): same as Windows; verify by visually confirming the icon and menu revert
- **Cancel on Linux** (right-click tray icon while running opens the menu; navigate to the "Cancel Focus Block" submenu and click it): the timer thread stops, the menu and icon revert to idle
- **F-01 regression** (Quit still works, no main window on launch, macOS no dock icon, Linux no warning)
- **F-02 regression** (`cargo test` still passes; the timer's `WORK_BLOCK_SECS` is still `25 * 60`)

**Implementation Note**: After completing this phase and all automated verification passes, pause here for manual confirmation before proceeding to Phase 4.

---

## Phase 4: Notification firing + state reset on completion

### Overview

Subscribe to the timer's `"work-block-complete"` Tauri event from `lib.rs` and fire a system notification when it fires. After the notification, the visual state reverts to idle (the timer engine has already transitioned `running → completed`, which Phase 3's `sync_visual_state` already maps to "Focus Block Running..." disabled; this phase calls `sync_visual_state` again to clear the completed state — see note on `start()`'s `completed`-clearing behavior in F-02). End state: a 25-minute focus block ends in a system notification, the tray reverts to idle, and the user can immediately start a new block by clicking "Start Focus Block" again.

### Changes Required:

#### 1. Subscribe to `"work-block-complete"` in `lib.rs`

**File**: `src-tauri/src/lib.rs` (inside `setup`, after the tray icon and menu are built)

**Intent**: Listen for the event F-02's `start_timer` emits at the 25-minute boundary. When it fires, send a system notification and reset the visual state to idle.

**Contract**: Inside the `setup` closure, after the `tray.set_icon(...)` initial state setup and the `sync_visual_state` call, register an event listener:
- Clone the `AppHandle`, the `TrayIcon` handle, the `start_menu_item` handle, the `idle_image` and `active_image`, and a `TimerState` handle (`app.state::<TimerState>().inner().clone()`) into the closure.
- Use `app.listen("work-block-complete", move |_event| { ... })`. The closure body:
  - Calls `sync_visual_state(...)` to flip the menu and icon back to idle.
  - Builds and shows the notification: `use tauri_plugin_notification::NotificationExt; let result = app.notification().builder().title("pommodino").body("Focus block complete — time to stop.").show();`
  - Logs any notification error via `eprintln!` (the OS may have denied the permission; we don't surface this to the user per the "let the OS show its own first-run prompt" decision).

The `app.listen` returns a `EventId` we discard (`let _ = app.listen(...);`). The listener is owned by the AppHandle and lives for the lifetime of the app.

The "completed" state from F-02 (`running → completed` transition) needs special handling: after the event fires, `TimerState::status()` returns `Completed`. Phase 3's `sync_visual_state` currently maps `Running | Completed` to the same "Focus Block Running..." disabled state — that's the wrong state for the moment after the event fires (the user has just been notified; the menu should show "Start Focus Block" enabled). The fix: in this phase, the event listener calls a small `transition_to_idle` helper (or a `sync_visual_state` variant that always maps to idle) that ignores the status and just sets the menu to "Start Focus Block" enabled and the icon to idle. The next call to `sync_visual_state` from another path (e.g., the start click) re-reads the status and behaves correctly.

Alternatively, the F-02 state machine could be extended with a `acknowledge_completion()` method that clears the `completed` flag without starting a new timer. This is cleaner; the plan calls for the simpler "force-idle" call from the event listener.

**Recommended approach**: add a `pub fn clear_completed(&self)` method to `TimerState` in `timer.rs` that sets `completed = false` (no generation bump, no `running` change). The event listener calls `state.clear_completed()` before `sync_visual_state`. Now `status()` returns `Idle`, the menu and icon revert correctly, and the next `start()` call works as expected (it would have worked anyway, but `clear_completed` makes the intent explicit and avoids any edge cases where a new `start` arrives between the event fire and the next status read).

#### 2. Verify the F-02 emit still works

**File**: `src-tauri/src/timer.rs:80-100` (existing `start_timer` command, no changes)

**Intent**: Confirm the event name in the listener matches the event name in the emit. F-02's `start_timer` emits `"work-block-complete"` with payload `()` (line 92). The listener in step 1 subscribes to the same name.

**Contract**: No code change. The verification is reading both call sites and confirming the string match. If a refactor of F-02 ever changes the event name, S-01's listener must be updated in lockstep.

### Success Criteria:

#### Automated Verification:

- `cd src-tauri && cargo check` passes with no errors
- `cd src-tauri && cargo check` passes with no new warnings
- `cd src-tauri && cargo test` still passes (F-02's 9 tests + any new tests for `clear_completed`)
- `cd src-tauri && cargo build` produces a binary
- `cargo clippy` reports no new lints

#### Manual Verification:

- `bun run tauri dev` launches; tray icon and menu show idle state
- Click "Start Focus Block" — menu and icon update to running
- Wait 25 minutes — at the boundary, a system notification appears with title "pommodino" and body "Focus block complete — time to stop."
- After the notification fires, the tray icon reverts to idle and the menu shows "Start Focus Block" (enabled)
- Clicking "Start Focus Block" again starts a new 25-minute block cleanly
- The OS shows its permission prompt the first time a notification is about to fire (macOS: visible prompt; Windows: Action Center "allow notifications?"; Linux desktop: depends on the DE)

**Implementation Note**: After completing this phase and all automated verification passes, pause here for manual confirmation that the full 25-minute flow works (or skip the wait and proceed to Phase 5's test mode for the verification). Phase 5's test mode is the practical way to verify the boundary behavior without waiting 25 minutes per iteration.

---

## Phase 5: Test mode + cross-platform verification

### Overview

Add a `POMMODINO_TEST_DURATION_SECS` environment variable that overrides the 25-minute duration in `timer.rs` for local testing. The default is unchanged. The variable is read once at process start, not at every timer start, so a single run uses one duration. End state: a developer can run `POMMODINO_TEST_DURATION_SECS=5 bun run tauri dev` and exercise the full start→running→complete→notification→idle cycle in 5 seconds, enabling fast iteration on Phase 4's notification wiring and the visual state transitions. The verification log captures the local run; cross-platform manual steps are documented for Mac/Windows.

### Changes Required:

#### 1. Read the env var in `timer.rs` and override `WORK_BLOCK_SECS`

**File**: `src-tauri/src/timer.rs:7` (the `WORK_BLOCK_SECS` constant)

**Intent**: Allow the duration to be overridden by an env var for testing. The default (`25 * 60`) is preserved when the env var is unset, empty, or unparseable.

**Contract**: Replace the `const WORK_BLOCK_SECS: u64 = 25 * 60;` line with a function call: `fn work_block_secs() -> u64 { std::env::var("POMMODINO_TEST_DURATION_SECS").ok().and_then(|s| s.parse::<u64>().ok()).filter(|&n| n > 0).unwrap_or(25 * 60) }`. The thread-spawn in `start_timer` and `spawn_countdown` calls `work_block_secs()` instead of reading the constant.

Tradeoff: a `fn` call per timer start has zero meaningful cost (the timer runs once per 25 minutes). The advantage is that the override is re-read each timer start, so a developer can change the env var between runs without recompiling.

**Alternative considered**: make `WORK_BLOCK_SECS` a `static` initialized via `OnceLock`. Rejected because the `fn` call is simpler and the cost is identical.

#### 2. Add a unit test that the env var override works

**File**: `src-tauri/src/timer.rs` (in the existing `#[cfg(test)] mod tests`)

**Intent**: Lock the test-mode contract so future F-02 refactors don't silently break it.

**Contract**: Add a `#[test] fn test_env_var_overrides_duration() { std::env::set_var("POMMODINO_TEST_DURATION_SECS", "7"); assert_eq!(work_block_secs(), 7); std::env::remove_var("POMMODINO_TEST_DURATION_SECS"); assert_eq!(work_block_secs(), 25 * 60); }` test. The test is hermetic — it sets the env var, asserts, removes it, asserts again.

**Warning**: env var tests can interfere with other tests running in parallel. `cargo test` runs tests in parallel by default; this test must be the only one touching `POMMODINO_TEST_DURATION_SECS` in any given run. The `set_var`/`remove_var` calls are not `unsafe` in recent Rust (since 1.74 or so), but they are still global state. If parallel test execution causes flakiness, mark the test with `#[serial]` from the `serial_test` crate, or accept the flakiness and document it.

**Recommended approach**: skip the `#[serial]` dep and accept the parallel-test flakiness for v1; the test exists primarily as documentation of the contract, not as a hard guarantee. If it becomes flaky in CI, the follow-up is to add `serial_test`.

#### 3. Capture the Linux verification log

**File**: `context/changes/start-and-complete-focus-block/verification-linux.md` (new file)

**Intent**: Record the exact commands run + their results on Linux so a future agent or reviewer can confirm what was tested.

**Contract**: The file is a dated log (header `<!-- captured YYYY-MM-DD on <distro> -->`) containing:
- The host distro and kernel version
- The output of `cd src-tauri && cargo test` (all F-02 + S-01 tests pass)
- The output of `cd src-tauri && cargo check` (no warnings)
- The output of `POMMODINO_TEST_DURATION_SECS=5 bun run tauri dev` (full E2E in 5 seconds):
  - Tray menu shows "Start Focus Block" → click → menu shows "Focus Block Running...", icon swaps to active variant
  - Wait 5 seconds → system notification appears (title "pommodino", body "Focus block complete — time to stop.")
  - Menu reverts to "Start Focus Block", icon reverts to idle
- A one-line textual description of what the user saw. A screenshot is optional but appreciated.

#### 4. Document Mac/Windows manual verification

**File**: `context/changes/start-and-complete-focus-block/verification-mac-windows.md` (new file)

**Intent**: Provide a step-by-step checklist the user (or a future reviewer) can run on macOS or Windows before merging S-01. S-01 is verified on Linux only; cross-platform bugs are caught by the reviewer walking this list.

**Contract**: The file contains a numbered checklist:
1. Install `bun` and the Rust toolchain.
2. Run `bun install`.
3. Run `POMMODINO_TEST_DURATION_SECS=5 bun run tauri dev`.
4. Verify: tray menu shows "Start Focus Block"; click it; menu shows "Focus Block Running...", icon swaps to active variant.
5. Wait 5 seconds; verify: system notification appears with the correct title and body; menu and icon revert to idle.
6. macOS only: confirm no dock icon appears at any point. If a dock icon briefly flashes at launch, the activation policy ordering is wrong.
7. macOS only: confirm right-clicking the tray icon while a timer is running cancels the timer (icon and menu revert). The menu may briefly appear before the cancel takes effect — this is the Tauri 2 default behavior documented in Critical Implementation Details.
8. Windows only: confirm the app does not appear in the task switcher (Alt+Tab) when no window is visible.
9. Windows only: confirm right-clicking the tray icon while a timer is running cancels the timer.
10. Linux only (if not yet verified locally): confirm the libayatana-appindicator3 probe behaves correctly.
11. Linux only: confirm the "Cancel Focus Block" submenu item is visible only when a timer is running and clicking it cancels the timer.

### Success Criteria:

#### Automated Verification:

- `cd src-tauri && cargo test` passes (F-02's 9 tests + the new env-var test)
- `cd src-tauri && cargo check` passes (final regression)
- `cd src-tauri && cargo build` succeeds (final regression)
- `cd src-tauri && cargo build --release` succeeds (final regression)
- `bun run build` passes (frontend regression)
- `ls context/changes/start-and-complete-focus-block/verification-linux.md` and `verification-mac-windows.md` both exist

#### Manual Verification:

- `POMMODINO_TEST_DURATION_SECS=5 bun run tauri dev` exercises the full cycle (start → running → complete → notification → idle) in 5 seconds without any manual intervention beyond the initial "Start Focus Block" click
- The user (or reviewer) has walked through the Mac/Windows checklist mentally or on a target machine
- The Linux verification log is present and matches what the user observed locally
- The user is ready to commit S-01 and move to S-02

**Implementation Note**: After completing this phase, S-01 is done. The next change to pick up is S-02 (`long-break-hint-after-n-blocks`) per the roadmap.

---

## Testing Strategy

### Unit Tests:

- All existing F-02 unit tests continue to pass (9 tests in `timer.rs:118-221`).
- New: `test_env_var_overrides_duration` in `timer.rs` (Phase 5) — asserts that `POMMODINO_TEST_DURATION_SECS=7` causes `work_block_secs()` to return `7`, and that removing the var returns to the default `25 * 60`.
- Optional: `test_clear_completed_resets_status` if `clear_completed` is added to F-02 in Phase 4 (recommended; 1-line test).

### Integration Tests:

None in S-01. The end-to-end wiring (menu → state machine → event → notification → visual reset) is verified manually in Phase 5 with the test-mode env var. The state machine itself is unit-tested in F-02; S-01 is wiring, not new state.

### Manual Testing Steps:

1. `cd /home/pawel/code/pommodino && bun install` (only if deps changed since last install)
2. `cd src-tauri && cargo test` — confirm F-02 + S-01 tests pass
3. `cd src-tauri && cargo check && cargo build` — confirm clean build
4. `POMMODINO_TEST_DURATION_SECS=5 bun run tauri dev` — full E2E
5. Confirm: tray menu shows "Start Focus Block"
6. Click "Start Focus Block"; confirm: menu shows "Focus Block Running..." (disabled), tray icon swaps to active variant
7. Wait 5 seconds; confirm: system notification appears with correct title/body, menu and icon revert to idle
8. Click "Start Focus Block" again; confirm: a second cycle starts cleanly
9. (F-01 regression) Confirm: no main window visible at any point, `Quit` exits cleanly, macOS has no dock icon, Linux has no `libayatana-appindicator3` warning
10. (F-02 regression) Confirm: `cargo test` still passes; the timer's `WORK_BLOCK_SECS` defaults to `25 * 60` when no env var is set

## Performance Considerations

- One background thread per running timer (at most one at a time — F-02's `start()` rejects duplicate starts). The thread is descheduled during `std::thread::sleep`; zero CPU cost during the 25 minutes.
- Three atomic operations on every state read (`sync_visual_state` is called on every state change, ~5 times per focus block). The cost is negligible.
- One RGBA pixel scan at startup to generate the active icon variant (32×32 = 1024 pixels, 64 iterations of the overlay loop). Sub-millisecond.
- The notification plugin uses `notify-rust` (Linux), `win7-notifications` (Windows), and the macOS native API. Each is a one-shot call with no polling.
- The `app.listen(...)` call in Phase 4 registers a callback that Tauri invokes synchronously when the event fires. No polling, no timer thread on the listener side.

## Migration Notes

None. S-01 is additive — it adds a new plugin, a new permission, new menu items, a new icon variant, and a new event listener. No existing data, state, or API is changed. F-01 and F-02 behavior is preserved (with one micro-change: F-02's `WORK_BLOCK_SECS` is now a function call, but the default value is identical).

The only "migration" side effect is a regenerated `Cargo.lock` from the new `tauri-plugin-notification` dep. The implementer commits the regenerated `Cargo.lock` as part of S-01's diff.

## References

- Roadmap (S-01 definition): `context/foundation/roadmap.md:87-97`
- PRD: `context/foundation/prd.md` (US-01 acceptance criteria, FR-001..FR-005)
- F-01 plan (tray shell context): `context/changes/tray-resident-shell/plan.md`
- F-02 plan (timer engine context): `context/changes/timer-state-engine/plan.md`
- F-02 implementation: `src-tauri/src/timer.rs:1-222`, `src-tauri/src/lib.rs:1-72`
- Tauri 2 notifications plugin: https://v2.tauri.app/plugin/notification/ (Rust API: `app.notification().builder()...show()`)
- Tauri 2 tray events: https://docs.rs/tauri/2.11.2/tauri/tray/enum.TrayIconEvent.html (note Linux unsupported, no modifier-key field)
- Tauri 2 menu items: https://docs.rs/tauri/2.11.2/tauri/menu/struct.MenuItem.html (set_text, set_enabled cross-platform)
- Tauri 2 Image: https://docs.rs/tauri/2.11.2/tauri/image/struct.Image.html (new_owned for in-memory RGBA)
- AGENTS.md: `AGENTS.md` (Hard Rules: no second JS lockfile, frontend ↔ Rust only via invoke — note: S-01 calls Rust functions directly, bypassing invoke, which is consistent with the "tray-resident with no main window" architecture)

## Progress

> Convention: `- [ ]` pending, `- [x]` done. Append ` — <commit sha>` when a step lands. Do not rename step titles. See `references/progress-format.md`.

### Phase 1: Notification infrastructure

#### Automated

- [x] 1.1 `cd src-tauri && cargo check` passes with no errors — a635ff4
- [x] 1.2 `cd src-tauri && cargo check` passes with no new warnings — a635ff4
- [x] 1.3 `cd src-tauri && cargo build` produces a binary — a635ff4
- [x] 1.4 `cd src-tauri && cargo test` passes (F-02's 9 tests untouched) — a635ff4
- [x] 1.5 `grep -c 'tauri-plugin-notification' src-tauri/Cargo.toml` returns `1` — a635ff4
- [x] 1.6 `grep -c 'notification:default' src-tauri/capabilities/default.json` returns `1` — a635ff4

#### Manual

- [ ] 1.7 `tauri-plugin-notification = "2"` is in `Cargo.toml`
- [ ] 1.8 `.plugin(tauri_plugin_notification::init())` is in `lib.rs`
- [ ] 1.9 `"notification:default"` is in `capabilities/default.json`
- [ ] 1.10 `bun run tauri dev` launches with no console errors (F-01 regression)

### Phase 2: State-aware tray menu with the start flow

#### Automated

- [x] 2.1 `cd src-tauri && cargo check` passes with no errors — 05acca6
- [x] 2.2 `cd src-tauri && cargo check` passes with no new warnings — 05acca6
- [x] 2.3 `cd src-tauri && cargo test` passes (F-02's 9 tests still pass) — 05acca6
- [x] 2.4 `cd src-tauri && cargo build` produces a binary — 05acca6

#### Manual

- [ ] 2.5 Right-clicking the tray icon shows "Start Focus Block" (enabled) and "Quit"
- [ ] 2.6 Clicking "Start Focus Block" flips the menu to "Focus Block Running..." (disabled)
- [ ] 2.7 The disabled "Focus Block Running..." does nothing on click
- [ ] 2.8 (F-01 regression) `Quit` still exits cleanly
- [ ] 2.9 (F-02 regression) The countdown thread runs after clicking "Start Focus Block" (verify via `ps`)

### Phase 3: Cancel gesture + active-state tray icon

#### Automated

- [x] 3.1 `cd src-tauri && cargo check` passes with no errors — 61fe064
- [x] 3.2 `cd src-tauri && cargo check` passes with no new warnings (no unused-variable warnings on `Image` handles) — 61fe064
- [x] 3.3 `cd src-tauri && cargo test` passes — 61fe064
- [x] 3.4 `cd src-tauri && cargo build` produces a binary — 61fe064
- [x] 3.5 `cargo clippy` reports no new lints — 61fe064

#### Manual

- [ ] 3.6 Idle state: tray icon is the scaffold's tomato
- [ ] 3.7 After clicking "Start Focus Block", the tray icon visibly changes to the active variant within ~1 second
- [ ] 3.8 Cancel on Windows (right-click tray icon while running): timer stops, menu and icon revert to idle
- [ ] 3.9 Cancel on macOS (right-click tray icon while running): same as Windows
- [ ] 3.10 Cancel on Linux (right-click → navigate to "Cancel Focus Block" submenu → click): timer stops, menu and icon revert to idle
- [ ] 3.11 (F-01 regression) Quit still works, no main window on launch, macOS no dock icon, Linux no warning
- [ ] 3.12 (F-02 regression) `WORK_BLOCK_SECS` is still `25 * 60` when no env var is set; `cargo test` passes

### Phase 4: Notification firing + state reset on completion

#### Automated

- [x] 4.1 `cd src-tauri && cargo check` passes with no errors — 7e51c26
- [x] 4.2 `cd src-tauri && cargo check` passes with no new warnings — 7e51c26
- [x] 4.3 `cd src-tauri && cargo test` passes (F-02's 9 tests + optional new `clear_completed` test) — 7e51c26
- [x] 4.4 `cd src-tauri && cargo build` produces a binary — 7e51c26
- [x] 4.5 `cargo clippy` reports no new lints — 7e51c26
- [x] 4.6 `grep -c '"work-block-complete"' src-tauri/src/timer.rs src-tauri/src/lib.rs` returns `2` (one emit, one listen) — 7e51c26

#### Manual

- [ ] 4.7 (With `POMMODINO_TEST_DURATION_SECS=5`) Click "Start Focus Block", wait 5 seconds, system notification appears with correct title/body
- [ ] 4.8 After notification, tray icon reverts to idle and menu shows "Start Focus Block" (enabled)
- [ ] 4.9 Clicking "Start Focus Block" again starts a new block cleanly
- [ ] 4.10 The OS shows its permission prompt the first time a notification is about to fire

### Phase 5: Test mode + cross-platform verification

#### Automated

- [x] 5.1 `cd src-tauri && cargo test` passes (F-02's 9 tests + new env-var test) — a4ea5e4
- [x] 5.2 `cd src-tauri && cargo check` passes (final regression) — a4ea5e4
- [x] 5.3 `cd src-tauri && cargo build` succeeds (final regression) — a4ea5e4
- [x] 5.4 `cd src-tauri && cargo build --release` succeeds (final regression) — a4ea5e4
- [x] 5.5 `bun run build` passes (frontend regression) — a4ea5e4
- [x] 5.6 `ls context/changes/start-and-complete-focus-block/verification-linux.md` exists — a4ea5e4
- [x] 5.7 `ls context/changes/start-and-complete-focus-block/verification-mac-windows.md` exists — a4ea5e4

#### Manual

- [ ] 5.8 `POMMODINO_TEST_DURATION_SECS=5 bun run tauri dev` exercises the full start → running → complete → notification → idle cycle in 5 seconds
- [ ] 5.9 The user has mentally walked through the Mac/Windows checklist
- [ ] 5.10 The Linux verification log matches the user's local observation
- [ ] 5.11 The user is ready to commit S-01 and pick up S-02
