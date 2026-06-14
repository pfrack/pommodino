# Work-block Timer + State Engine — Plan Brief

> Full plan: `context/changes/timer-state-engine/plan.md`
> Research: n/a (codebase exploration via sub-agents; no standalone research doc)

## What & Why

Implement the 25-minute work-block countdown engine for the Pomodoro desktop app. This is Foundation F-02 — the second building block after the tray-resident shell (F-01). The engine takes a start signal, counts down 25 minutes with zero CPU activity, and emits a single `"work-block-complete"` Tauri event at the boundary. It also supports cancellation. Without this, S-01 (the first user-visible slice: "start and complete a focus block") cannot fire the system notification that is the product's one and only output.

## Starting Point

F-01 (tray-resident-shell) is shipped: the app launches to the system tray with a "Quit" menu, macOS accessory policy, close-to-tray behavior. `src-tauri/src/lib.rs` has zero commands, zero managed state, and an empty `generate_handler![]`. The `tauri` crate with `tray-icon` + platform features is the only significant dependency; `serde` and `serde_json` are available. No `tokio` time feature available transitively. No test infrastructure exists.

## Desired End State

A `src-tauri/src/timer.rs` module registers three Tauri commands (`start_timer`, `cancel_timer`, `get_timer_status`) and a `TimerState` struct via `app.manage()`. Calling `start_timer` spawns a `std::thread` that parks for 25 minutes, then emits a `"work-block-complete"` event. Cancellation and duplicate-start rejection are both handled. A generation counter prevents the cancel-and-immediately-restart race condition. `cargo test` passes a suite of state-machine unit tests.

## Key Decisions Made

| Decision | Choice | Why (1 sentence) | Source |
|---|---|---|---|
| Timer backend | `std::thread::sleep` | Zero new Cargo deps — the thread parks for 25 min with no CPU cost. | Plan |
| Boundary signal | Tauri event `"work-block-complete"` with empty payload | Decoupled from notifications/tray — S-01 subscribes and acts. | Plan |
| State machine | 3 states: Idle, Running, Completed | Completed persists briefly so S-01 can distinguish "just finished" from "idle, nothing ever ran." | Plan |
| Cancel-race defense | Generation counter (`Arc<AtomicU64>`) | Prevents a stale thread from emitting after cancel+restart. | Plan |
| Module organization | New file `src-tauri/src/timer.rs` | Clean separation from tray shell `lib.rs`. | Plan |
| Counting completions | Out of scope (S-02's job) | F-02 emits one event per completion; S-02 subscribes to count. | Plan |
| System-sleep handling | Accepted as v1 limitation | `thread::sleep` doesn't account for suspend time; fixing requires polling, which contradicts the "do nothing" ethos. | Plan |
| Testing | Rust `#[cfg(test)]` unit tests with short durations | No test runner setup needed — `cargo test` works out of the box. | Plan |

## Scope

**In scope:**
- `TimerState` struct with `running`, `completed`, `generation` atomics
- `start_timer` command — spawns 25-minute countdown thread, rejects duplicate
- `cancel_timer` command — aborts running timer, bumps generation
- `get_timer_status` command — returns `"idle" | "running" | "completed"`
- `cargo test` unit-test suite for all state transitions and the cancel-race
- Registration in `lib.rs` via `mod timer`, `app.manage()`, `generate_handler![]`

**Out of scope:**
- Notifications (S-01)
- Tray icon state changes (S-01)
- Complete-block counting (S-02)
- Long-break hint (S-02)
- Pause/resume (excluded by PRD guardrails)
- System-sleep-aware timing (v1 limitation)
- New Cargo dependencies (zero)
- New Tauri capabilities/permissions (none needed)

## Architecture / Approach

```
Frontend (React/null)                   Rust (src-tauri/src/)
─────────────────────                   ─────────────────────
                                         ┌─────────────────┐
invoke("start_timer")  ──────────────►  │ start_timer cmd  │
                                        │  └─ state.start()│──► std::thread::spawn
invoke("cancel_timer") ──────────────►  │ cancel_timer cmd │      │
                                        │  └─ state.cancel()│     │ sleep(25 min)
invoke("get_timer_status") ──────────►  │ get_timer_status │      │
                                        │  └─ state.status()│     ▼
                                        │                  │  state.complete(gen)?
listen("work-block-complete") ◄─────────│  app.emit()      │◄── true → emit event
                                        └─────────────────┘  false → silent exit
```

All state lives in `TimerState` (managed by Tauri). The background thread holds cloned `Arc` handles to the atomics and an `AppHandle`. The thread is fire-and-forget — no joining, no cleanup needed beyond the atomics check.

## Phases at a Glance

| Phase | What it delivers | Key risk |
|---|---|---|
| 1. Timer module & state | `timer.rs` with `TimerState` struct, compiled and registered | None — pure code addition |
| 2. Tauri commands | `start_timer`, `cancel_timer`, `get_timer_status` wired to `invoke()` | Command signatures must match Tauri's `State` + `AppHandle` injection |
| 3. Unit tests | `cargo test` passing on all state transitions and the cancel-race | Ensuring `complete()` is testable without `AppHandle` |
| 4. Integration verification | Full build chain pass; regression check on F-01 tray shell | None — no behavioral changes |

**Prerequisites:** F-01 (tray-resident-shell) must be merged. `cargo`, `bun`, and the Rust toolchain must be installed.
**Estimated effort:** ~1 session across 4 phases (the timer module is ~100 lines of Rust; tests add ~80 lines).

## Open Risks & Assumptions

- **Assumption:** Tauri events (`app.emit()`) from a `std::thread` work correctly without the tokio runtime context. Tauri 2's `Emitter::emit` is synchronous and documented as `Send`-safe — verified in Tauri 2 source.
- **Assumption:** `AppHandle` can be cloned into a `std::thread::spawn` closure. Tauri 2's `AppHandle` implements `Send` — verified.
- **Risk:** The `completed` flag persists until the next `start_timer`. If S-01 reads `get_timer_status` before subscribing to the event, it may miss the boundary. Mitigation: S-01 subscribes to `"work-block-complete"` before querying status, and uses the event as the primary signal (status query is supplementary).

## Success Criteria (Summary)

- `cargo test` passes all state-machine unit tests
- `cargo check` / `cargo build --release` / `bun run build` all pass
- The cancel-race test proves that cancel→restart→stale-thread-wake does not emit a spurious event
- `lib.rs` remains clean: tray shell code unchanged, timer logic fully in `timer.rs`
