# Start, Run, Complete, and Cancel a Focus Block — Plan Brief

> Full plan: `context/changes/start-and-complete-focus-block/plan.md`
> Frame brief: not present
> Research: not present

## What & Why

Wire the tray-resident shell (F-01) to the work-block timer engine (F-02) into a complete end-to-end user flow: start a 25-minute focus block from the system tray in ≤ 2 clicks, see the running state reflected in the tray, get a system notification at the 25-minute boundary, the app idles back to "Start", and a hidden gesture cancels a running block. This is the first end-to-end user-visible slice (S-01) — the smallest slice that, if shipped, proves the core product hypothesis ("the app does nothing for 24:59, then asks once").

## Starting Point

F-01 and F-02 are complete. The app already launches to the system tray with a `Quit` menu item, macOS `ActivationPolicy::Accessory`, Linux `libayatana-appindicator3` probe, and close-to-tray behavior on the hidden main window. The timer engine in `src-tauri/src/timer.rs` is unit-tested and emits a `"work-block-complete"` Tauri event at the 25-minute boundary. What's missing: a "Start Focus Block" menu item, the wiring from menu click to `start_timer`, a system notification at the boundary, a visible active-state indicator, and a hidden cancel gesture. None of the React UI is exercised at runtime (the app is tray-resident); the React shell stays at `function App() { return null; }`.

## Desired End State

After S-01 lands, a user can: right-click the tray icon → click "Start Focus Block" → see the tray icon swap to an "active" variant and the menu flip to "Focus Block Running..." (disabled) → wait 25 minutes → receive a system notification with the body "Focus block complete — time to stop." → see the tray revert to idle and "Start Focus Block" become enabled again. A hidden right-click gesture on the tray icon (Win/macOS) or a contextual submenu (Linux) cancels the running block. The full cycle is exercisable in 5 seconds via `POMMODINO_TEST_DURATION_SECS=5 bun run tauri dev` for local iteration.

## Key Decisions Made

| Decision                         | Choice                                                                                         | Why (1 sentence)                                                                                                       | Source     |
| -------------------------------- | ---------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- | ---------- |
| Active-state indicator           | Two icon variants — idle (scaffold tomato) + active (programmatic overlay on idle)            | Visual distinction at a glance; no new icon design work; honors "no tray animation" PRD guardrail.                     | Plan       |
| Active-icon implementation       | Generate at startup from `app.default_window_icon()`'s RGBA pixels + 6×6 px red overlay         | Honors "icon design out of scope" F-01 decision; no new files; no PNG round-trip.                                     | Plan       |
| Cancel gesture on Win/macOS      | Right-click on tray icon (`MouseButton::Right` in `on_tray_icon_event`)                        | Tauri 2's `TrayIconEvent` has no modifier-key field; right-click is the only available hidden gesture on these OSes.   | Plan       |
| Cancel gesture on Linux          | Contextual "Cancel Focus Block" submenu item (visible only when a timer is running)             | Tauri 2 doesn't emit tray events on Linux at all; submenu is the only Linux-compatible path.                           | Plan       |
| Notification text                | Title `"pommodino"`, body `"Focus block complete — time to stop."`                              | Matches PRD's exact "telling the user to stop" phrasing; unambiguous signal of the technique boundary.                 | Plan       |
| Notification plugin              | `tauri-plugin-notification` 2.x via Rust API (`app.notification().builder()...show()`)         | One Cargo dep; Rust-side firing matches the tray-resident architecture (no React round-trip).                         | Plan       |
| Notification permission          | `notification:default` capability set                                                          | Includes `allow-notify`, `allow-is-permission-granted`, `allow-request-permission` — all we need.                      | Plan       |
| Menu state when running          | "Start Focus Block" item is replaced text-wise by "Focus Block Running..." (disabled)           | Menu accurately reflects state; cancel stays hidden per FR-005 (no menu-level cancel on Win/macOS).                   | Plan       |
| E2E test mode                    | `POMMODINO_TEST_DURATION_SECS` env var overrides `WORK_BLOCK_SECS` for local testing            | 25-min wait per iteration blocks development; env var is a hidden debugging hatch, not a user-facing setting.           | Plan       |
| First-run notification prompt    | Let the OS show its own prompt the first time a notification fires (no proactive request)      | Avoids prompting the user for something they didn't ask for; respects "no nag mechanics" PRD.                          | Plan       |
| F-02 `WORK_BLOCK_SECS` shape      | Replaced constant with a `fn work_block_secs()` that re-reads the env var on each start         | Allows test-mode re-tuning between runs without recompiling; zero per-start cost.                                     | Plan       |

## Scope

**In scope:**
- Adding the `tauri-plugin-notification` 2.x crate as a Rust dep
- Registering the plugin in `tauri::Builder` and the `notification:default` capability
- A new "Start Focus Block" tray menu item that calls F-02's `start()` directly
- A `sync_visual_state` helper that updates menu text/enable + tray icon from the timer's status
- A programmatic active-icon variant generated at startup from the existing icon
- `on_tray_icon_event` for right-click on Win/macOS, wired to `cancel_timer`
- A Linux-only "Cancel Focus Block" submenu as the cancel path
- A `work-block-complete` event listener in `lib.rs` that fires the system notification
- A `POMMODINO_TEST_DURATION_SECS` env var override for local testing
- A `clear_completed()` method on `TimerState` (small F-02 extension) to reset the post-completion state
- A `spawn_countdown` helper extracted from F-02's `start_timer` so the menu-click handler can spawn the timer thread without duplicating logic
- Verification log + cross-platform manual checklist

**Out of scope:**
- Any UI surface beyond the tray menu (React shell stays at `function App() { return null; }`)
- Cycle logic, auto-cycles, break-end notification (parked per shape-notes)
- Long-break hint after N blocks (S-02)
- Counter, streak, history, settings UI for durations (PRD guardrails)
- Persistent state across restarts (PRD NFR)
- Auto-start at login (explicit user decision)
- Custom icon design (F-01 "no custom icon design" guardrail)
- New Tauri features beyond the existing `Cargo.toml:21` set (only `tauri-plugin-notification` is added)
- New unit tests for S-01 wiring logic (E2E test mode + F-02's existing unit tests cover the surface)

## Architecture / Approach

S-01 is an integration layer between two completed foundations. The wiring is a single helper function `sync_visual_state(app, tray, start_item, idle_img, active_img, state)` that reads `TimerState::status()` and updates the menu text/enable and tray icon in one pass. Every state-changing call site invokes this helper after the state mutation:

```
                       ┌─────────────────────┐
   menu click ──────►  │ state.start()        │──► sync_visual_state
                       │ (Rust → Rust, no IPC)│
                       └─────────────────────┘

   right-click ─────►  │ state.cancel()       │──► sync_visual_state
   (Win/macOS)         │                       │
                       └─────────────────────┘

   Linux submenu ────► │ state.cancel()       │──► sync_visual_state
                       │                       │
                       └─────────────────────┘

   timer thread ─────► │ app.emit("work-block- │
   (25 min later)      │   complete", ())      │
                       └──────────┬────────────┘
                                  │ event listener
                                  ▼
                       ┌─────────────────────┐
                       │ app.notification()   │──► sync_visual_state
                       │ .builder()...show()   │
                       └─────────────────────┘
```

The React shell is untouched; no JS code is added. The state lives in F-02's `TimerState`; the visual representation lives in the tray menu + icon; the helper bridges them. The `POMMODINO_TEST_DURATION_SECS` env var is read inside `work_block_secs()` (a function in `timer.rs`) on every `start()` call, so a developer can change the duration between runs without recompiling.

## Phases at a Glance

| Phase | What it delivers                                                  | Key risk                                                                                       |
| ----- | ----------------------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| 1     | Notification plugin registered; capability added; build green     | Cargo dep resolution (Tauri 2.x compatible version)                                            |
| 2     | "Start Focus Block" menu item wired to `start_timer`; menu flips to "Focus Block Running..." (disabled) when running | Replicating F-02's thread-spawn logic outside the IPC command (extracted to `spawn_countdown`) |
| 3     | Right-click cancel (Win/macOS) + Linux submenu cancel + active-state icon swap | Tauri 2's right-click also opens the menu on Windows; cancel happens alongside menu open (acceptable v1) |
| 4     | `work-block-complete` listener fires system notification; tray reverts to idle on completion | The "completed" status from F-02 needs explicit clearing (`clear_completed()` added to F-02) |
| 5     | `POMMODINO_TEST_DURATION_SECS` env var override; verification log + cross-platform checklist | Env-var tests may be flaky under parallel `cargo test` (accepted v1, follow-up to add `serial_test`) |

**Prerequisites:** F-01 (tray shell) and F-02 (timer engine) must be merged; user has run `bun install` and `cd src-tauri && cargo test` at least once.
**Estimated effort:** ~1 focused session per phase, 5 phases total. Most work is in Phase 3 (cancel + icon) and Phase 4 (event listener + notification).

## Open Risks & Assumptions

- **Tauri 2 right-click on Windows opens the menu by default.** The cancel handler runs synchronously in the `on_tray_icon_event` closure, so the cancel takes effect on the same click; the menu briefly appears and is dismissed by the next click. This is a Tauri 2 API limitation; the alternative (`show_menu_on_left_click(false)`) is macOS-only. Accepted as v1 behavior.
- **Linux has no tray-icon events at all** per Tauri 2 docs. The cancel submenu is the platform-correct fallback, but it means Linux users have a visible "Cancel" affordance that Win/macOS users don't. Documented in the tray icon's tooltip.
- **The active-icon overlay is a programmatic 6×6 px red square** generated at startup. The exact color and position are implementation details to tune; the goal is "visually distinct at a glance," not "professionally designed." A future icon design change can replace the overlay logic.
- **The `POMMODINO_TEST_DURATION_SECS` env var test may be flaky** under parallel `cargo test` execution. Accepted v1; follow-up is `serial_test` if it becomes a problem in CI.
- **macOS notifications require user permission the first time.** The first focus block may take 25 minutes before the OS prompt appears (the prompt shows when the first notification is about to fire). This is per the explicit user decision in Step 1 — no proactive permission request.
- **The "completed" state from F-02 needs explicit clearing** for the visual state to revert after the notification. S-01 adds a small `clear_completed()` method to `TimerState` in F-02. The change is additive and doesn't break F-02's unit tests.

## Success Criteria (Summary)

- A user can start a 25-minute focus block in ≤ 2 clicks (right-click tray → click "Start Focus Block")
- A system notification with the body "Focus block complete — time to stop." fires at the 25-minute boundary
- The tray icon and menu visibly reflect the running/idle state throughout
- A hidden right-click on the tray icon (Win/macOS) or a submenu item (Linux) cancels a running block
- The full cycle is exercisable in 5 seconds via `POMMODINO_TEST_DURATION_SECS=5` for local iteration
- All existing F-01 and F-02 behavior is preserved (no main window, no dock icon, unit tests pass, etc.)
