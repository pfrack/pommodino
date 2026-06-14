# Work-block Timer + State Engine Implementation Plan

## Overview

Implement the second foundation (F-02) of the Pomodoro app: a Rust module that owns the 25-minute work-block countdown. Given a start signal, the engine counts down 25 minutes and emits a `"work-block-complete"` Tauri event at the boundary. Cancellation aborts the current timer via a command. The engine is a pure state machine — it does not fire notifications, change tray icons, or count completed blocks (those are S-01/S-02 concerns). Zero new Cargo dependencies.

## Current State Analysis

- F-01 (tray-resident-shell) is complete. The app launches to the system tray with a hidden main window, tray icon with "Quit" menu, and platform-correct behavior.
- `src-tauri/src/lib.rs:1-64` — pure synchronous tray-setup code. `generate_handler![]` is empty. No commands, no state management, no async tasks, no `app.manage()` calls.
- `src-tauri/Cargo.toml:20-22` — `tauri` with `tray-icon` + platform features, `serde`, `serde_json`. No `tokio` direct dependency. `tokio` 1.52.3 is a transitive dep (via `tauri`) but its `time` feature is NOT enabled.
- `src-tauri/src/main.rs:1-6` — just calls `pommodino_lib::run()`.
- `src-tauri/capabilities/default.json:1-9` — `core:default` permission on window `"main"`. Tauri event emission/listening is covered by `core:default`.
- No test infrastructure exists. No `#[cfg(test)]` modules, no `cargo test` history.

### Key Discoveries:

- `std::thread::spawn` + `std::thread::sleep` works with zero new Cargo deps (`src-tauri/Cargo.toml:20-22` already has everything needed).
- Tauri events (`app_handle.emit("event-name", payload)`) work from any thread; the `AppHandle` is `Send + 'static`, so it can be moved into a `std::thread::spawn` closure.
- Tauri 2's `app.manage(state)` is the canonical pattern for shared state (`src-tauri/src/lib.rs:9` — the `setup` closure already has `app` access).
- `serde::Serialize` is a derive macro already available; needed for the `get_timer_status` response struct.
- The cancel-race (restart a timer before the previous thread wakes from sleep) requires a generation counter — `Arc<AtomicU64>` alongside `Arc<AtomicBool>`.

## Desired End State

After F-02 lands:

1. A `src-tauri/src/timer.rs` module containing the `TimerState` struct, its state-machine logic, and three Tauri commands (`start_timer`, `cancel_timer`, `get_timer_status`).
2. `lib.rs` declares `mod timer;`, registers `TimerState` via `app.manage()` in `setup`, and registers the three commands in `generate_handler![]`.
3. Calling `start_timer` spawns a 25-minute countdown thread. Calling `cancel_timer` aborts it. Calling `get_timer_status` returns the current state (`"idle"`, `"running"`, or `"completed"`).
4. At the 25-minute boundary, the engine emits a `"work-block-complete"` Tauri event with an empty payload and transitions to the `completed` state.
5. A cancel-race is impossible: if the user cancels and restarts before the old thread wakes, the old thread's generation counter is stale and it silently exits without emitting.
6. `cargo test` passes a unit-test suite covering all state transitions and edge cases.

### How to verify:

- `cd src-tauri && cargo test` — all unit tests pass
- `cd src-tauri && cargo check` — no warnings
- `cd src-tauri && cargo build` — binary compiled
- `cargo clippy` — no new lints
- Full end-to-end verification (triggering commands and observing the event) is deferred to S-01, which adds the tray menu entries that call these commands.

## What We're NOT Doing

- **No notification firing.** F-02 emits a Tauri event only. S-01 subscribes to the event and fires the system notification via `tauri-plugin-notification`.
- **No tray icon changes.** The "active state" tray presence (FR-002) is S-01's responsibility. F-02 provides the state; S-01 reads it.
- **No complete-block counting.** The counter for S-02's long-break hint (FR-006) is out of scope. F-02 fires one event per completion; S-02 subscribes.
- **No long-break hint logic.** That's S-02.
- **No `tauri-plugin-notification` dependency.** Added in S-01.
- **No `tokio` as a direct dependency.** `std::thread::sleep` is the chosen backend. Zero new deps.
- **No system-sleep-aware timing.** If the host suspends during a work block, the timer will complete late (the thread sleep doesn't account for suspend time). This is accepted as a v1 limitation.
- **No pause/resume.** The PRD guardrails explicitly exclude this.
- **No UI.** The React shell stays null. S-01 adds the tray menu and optional timer window.

## Implementation Approach

The engine is a single Rust module (`src-tauri/src/timer.rs`) built entirely on `std` primitives — no external crates beyond the already-present `tauri` and `serde`. Background timer threads use `std::thread::spawn` + `std::thread::sleep`. State is managed via `Arc<AtomicBool>` + `Arc<AtomicU64>` (generation counter) wrapped in a `TimerState` struct, registered with Tauri's `app.manage()`. The generation counter ensures that if a user cancels and immediately restarts, the old thread's generation no longer matches and the thread silently exits without emitting a spurious completion event.

The three commands are:
- `start_timer` — fails if already running; spawns a thread that sleeps 25 min, then checks generation + running flag before emitting.
- `cancel_timer` — sets running to false + bumps generation (invalidates the running thread). Fails if no timer running.
- `get_timer_status` — returns `"idle"`, `"running"`, or `"completed"` based on the atomic flags.

## Critical Implementation Details

- **Generation counter ordering** — The thread MUST capture its generation value at spawn time and compare it against the current value after waking. If the captured `gen != current_generation.load()`, the timer was cancelled or superseded — do nothing (don't emit, don't write `running`). This is the entire cancel-race defense.
- **`AppHandle` is `Send`** — `tauri::AppHandle` implements `Send`, so it can be moved into `std::thread::spawn(move || { ... })` closures. This is how the background thread emits events without holding a reference to the Tauri runtime.
- **`completed` flag persistence** — After the timer fires, the `completed` flag stays `true` even though `running` is `false`. This lets S-01's `get_timer_status` query distinguish "timer just completed" from "idle (no timer has run yet)". `start_timer` clears the `completed` flag before starting a new timer.
- **`seqcst` ordering** — All atomic operations use `Ordering::SeqCst` despite being slightly more expensive than `AcqRel`. The timer runs once per 25 minutes; the cost is irrelevant. Correctness and simplicity matter more than the ~2-cycle difference.

## Phase 1: Timer module and state management

### Overview

Create `src-tauri/src/timer.rs` with the `TimerState` struct, the three-state enum, and the `impl` block containing the state-machine logic (`new`, `status`, `start`, `cancel` methods). Wire the module into `lib.rs` and register `TimerState` in Tauri's `setup` closure via `app.manage()`. End state: `cargo check` passes with the timer module compiled and state registered.

### Changes Required:

#### 1. Create `src-tauri/src/timer.rs`

**File**: `src-tauri/src/timer.rs` (new file)

**Intent**: Define the `TimerState` struct and all state-machine logic. The struct holds three atomics (`running`, `completed`, `generation`) behind `Arc`, making it `Clone + Send + Sync` and suitable for Tauri's `manage()`.

**Contract**:

- `TimerState` struct with fields `running: Arc<AtomicBool>`, `completed: Arc<AtomicBool>`, `generation: Arc<AtomicU64>`. Derive `Clone`.
- `TimerState::new()` — initializes all three atomics to `false`/`0`.
- `TimerState::status()` — returns a `TimerStatus` enum with variants `Idle`, `Running`, `Completed`. This is the internal representation; the command serializes it differently.
- `TimerState::start()` — if `running` is already `true`, returns `Err("Timer already running")`. Otherwise: clears `completed`, sets `running = true`, increments `generation`, and returns the new generation number as `Ok(u64)` (the caller uses this to spawn the thread).
- `TimerState::cancel()` — if `running` is `false`, returns `Err("No timer running")`. Otherwise: sets `running = false`, increments `generation`, returns `Ok(())`.
- `TimerState::complete(generation)` — called by the background thread when it wakes. If `running` is `false` OR the stored `generation` doesn't match the captured `gen`, does nothing. Otherwise: sets `running = false`, sets `completed = true`, emits `"work-block-complete"` via the provided `AppHandle`, returns `Ok(())`.
- `TimerState::is_running()` and `TimerState::is_completed()` — convenience accessors for the `get_timer_status` command.

The `#[derive(Serialize)]` go on the response types (added in Phase 2).

#### 2. Declare `mod timer` and register state in `lib.rs`

**File**: `src-tauri/src/lib.rs:1-8`

**Intent**: Make the timer module visible to the crate root and register `TimerState` in Tauri's managed state so commands can inject it via `State<'_, TimerState>`.

**Contract**: Add `mod timer;` after the existing imports. Inside the `setup` closure, before the tray icon is built, add `app.manage(timer::TimerState::new());` so state is available when commands execute.

### Success Criteria:

#### Automated Verification:

- `cd src-tauri && cargo check` passes with no errors
- `cd src-tauri && cargo check` passes with no warnings (or only pre-existing warnings unrelated to the timer module)

#### Manual Verification:

- Visual inspection: `src-tauri/src/timer.rs` exists with the `TimerState` struct and its `impl` block
- Visual inspection: `src-tauri/src/lib.rs` has `mod timer;` and `app.manage(timer::TimerState::new());`

**Implementation Note**: After completing this phase and all automated verification passes, pause here for manual confirmation before proceeding to Phase 2.

---

## Phase 2: Tauri commands (start, cancel, status)

### Overview

Implement the three `#[tauri::command]` functions that expose the timer engine to the frontend via `invoke()`. Register them in `generate_handler![]`. End state: the frontend can call `start_timer`, `cancel_timer`, and `get_timer_status` through the Tauri IPC bridge, and a running timer will emit `"work-block-complete"` after 25 minutes.

### Changes Required:

#### 1. Implement `start_timer` command

**File**: `src-tauri/src/timer.rs`

**Intent**: Start the 25-minute countdown. The command receives `State<'_, TimerState>` and `AppHandle`, checks the engine state, spawns a background thread, and returns immediately.

**Contract**:

```rust
#[tauri::command]
fn start_timer(
    app: AppHandle,
    state: tauri::State<'_, TimerState>,
) -> Result<(), String>
```

- Calls `state.start()` — if it returns `Err`, propagate.
- On success, captures the returned `gen: u64`.
- Clones the `Arc<AtomicBool>` (running), `Arc<AtomicU64>` (generation), and `AppHandle` into a `std::thread::spawn(move || { ... })` closure.
- Thread body: `std::thread::sleep(Duration::from_secs(25 * 60))`, then checks `running.load(SeqCst) && generation.load(SeqCst) == gen`. If true: `running.store(false, SeqCst)`, `completed.store(true, SeqCst)`, `app.emit("work-block-complete", ())`. If false: does nothing (timer was cancelled or superseded).
- Thread is **not** joined or awaited — fire-and-forget.

The `Duration::from_secs(25 * 60)` constant should be a `const WORK_BLOCK_SECS: u64 = 25 * 60;` at module scope.

#### 2. Implement `cancel_timer` command

**File**: `src-tauri/src/timer.rs`

**Intent**: Cancel the currently running timer. Sets the running flag to false and bumps the generation counter so the sleeping thread silently exits when it wakes.

**Contract**:

```rust
#[tauri::command]
fn cancel_timer(
    state: tauri::State<'_, TimerState>,
) -> Result<(), String>
```

- Calls `state.cancel()` — if it returns `Err`, propagate.
- The running thread will wake up, see the generation mismatch, and do nothing.

#### 3. Implement `get_timer_status` command

**File**: `src-tauri/src/timer.rs`

**Intent**: Return the current timer status to the frontend. Used by S-01 to decide tray icon state and by S-02 to check if a block just completed.

**Contract**:

```rust
#[derive(Serialize)]
struct TimerStatusResponse {
    status: String, // "idle" | "running" | "completed"
}

#[tauri::command]
fn get_timer_status(
    state: tauri::State<'_, TimerState>,
) -> TimerStatusResponse
```

- Reads `running` and `completed` atomics.
- Returns `"running"` if running, `"completed"` if completed (and not running), `"idle"` otherwise.

#### 4. Register commands in `generate_handler![]`

**File**: `src-tauri/src/lib.rs:8`

**Intent**: Wire the three commands into Tauri's IPC handler so the frontend can call them.

**Contract**: Change `generate_handler![]` to `generate_handler![timer::start_timer, timer::cancel_timer, timer::get_timer_status]`.

### Success Criteria:

#### Automated Verification:

- `cd src-tauri && cargo check` passes with no errors or warnings
- `cd src-tauri && cargo build` produces a binary
- `cargo clippy` reports no new lints on the timer module

#### Manual Verification:

- Visual inspection: all three functions have `#[tauri::command]` attribute
- Visual inspection: `generate_handler![]` macro lists all three commands
- Visual inspection: `WORK_BLOCK_SECS` constant is `25 * 60`
- Visual inspection: thread closure captures `gen` and compares after sleep

**Implementation Note**: After completing this phase and all automated verification passes, pause here for manual confirmation before proceeding to Phase 3. Full runtime verification (actually triggering the commands and waiting 25 minutes) is impractical — Phase 3's unit tests cover the logic, and S-01 will provide the end-to-end trigger.

---

## Phase 3: Unit tests

### Overview

Add a `#[cfg(test)] mod tests` block in `timer.rs` with unit tests covering every state transition, all command behaviors, and edge cases. Tests use short durations (`Duration::from_millis(1)`) to make completion tests fast. No test framework configuration needed — `cargo test` works out of the box.

### Changes Required:

#### 1. Add test module to `timer.rs`

**File**: `src-tauri/src/timer.rs` (append at end of file)

**Intent**: Cover the state machine with fast, deterministic unit tests.

**Contract**: A `#[cfg(test)] mod tests { ... }` block containing:

- `test_initial_state_is_idle` — `TimerState::new()` reports Idle, not running, not completed.
- `test_start_sets_running` — after `start()`, `is_running()` is true, `status()` is `Running`.
- `test_start_while_running_fails` — calling `start()` twice returns `Err`.
- `test_cancel_stops_running` — after `start()` then `cancel()`, `is_running()` is false, `status()` is `Idle`.
- `test_cancel_while_idle_fails` — calling `cancel()` on a fresh `TimerState` returns `Err`.
- `test_complete_with_matching_generation` — create a `TimerState`, call `start()` to get `gen`, call `complete(gen, ...)`. Verify `is_completed()` is true, `is_running()` is false, and the event was emitted.
- `test_complete_with_stale_generation_does_nothing` — `start()` (gen=1), `cancel()` (bumps gen to 2), call `complete(1, ...)`. Verify nothing changes (running stays false, completed stays false, no event emitted).
- `test_cancel_and_restart_generation_race` — simulates the full race: `start()` (gen=1), `cancel()` (gen=2), `start()` (gen=3), then `complete(1, ...)` (old thread). Verify state is still Running (gen=3), not Completed, no stale event emitted.
- `test_complete_clears_running_sets_completed` — after completion, `is_running()` is false, `is_completed()` is true.
- `test_start_after_completion_clears_completed` — complete a timer, then call `start()`. Verify `is_completed()` is false and `is_running()` is true.

To verify event emission in tests, the `complete` method should take an `AppHandle` parameter. Since creating a real `AppHandle` in a unit test requires a full Tauri app, the tests either:
- Test the `TimerState` methods that don't emit events (`start`, `cancel`, `status`, `is_running`, `is_completed`) directly, and verify the state transitions are correct. The `complete` method's event emission is verified indirectly: if `complete` transitions state correctly, the event emission (a single `app.emit()` call) is trivially correct.
- OR factor event emission out: `complete` returns a `bool` indicating whether it emitted, and the command wrapper does the actual `app.emit()`.

The factored approach (method returns `bool`, command emits) is cleaner for testing. The `TimerState::complete(generation) -> bool` method:
- Returns `false` if running is false or generation mismatch (no event should fire).
- Returns `true` if the timer legitimately completed (event should fire).
- Sets `running = false` and `completed = true` in both cases? No — only in the `true` case.

Actually, `complete` should only mutate state when it returns `true`. Let me refine:

```rust
pub fn complete(&self, gen: u64) -> bool {
    if !self.running.load(Ordering::SeqCst) || self.generation.load(Ordering::SeqCst) != gen {
        return false;
    }
    self.running.store(false, Ordering::SeqCst);
    self.completed.store(true, Ordering::SeqCst);
    true
}
```

The `start_timer` command then:

```rust
let state_clone = state.inner().clone(); // actually just clone the Arcs
// ... in thread:
if state.complete(gen) {
    let _ = app.emit("work-block-complete", ());
}
```

This makes `complete` pure state-machine logic, testable without `AppHandle`. The tests call `complete(gen)` and check the return value + resulting state.

### Success Criteria:

#### Automated Verification:

- `cd src-tauri && cargo test` — all tests pass
- `cd src-tauri && cargo test -- --nocapture` — tests pass with output visible
- `cd src-tauri && cargo check` — no regressions

#### Manual Verification:

- Visual inspection: test names clearly describe the scenario being tested
- Visual inspection: the cancel-race test verifies the full cancel→restart→stale-completion sequence
- Visual inspection: `TimerState::complete` returns `bool`, not `Result`

**Implementation Note**: After completing this phase and all automated verification passes, pause here for manual confirmation before proceeding to Phase 4.

---

## Phase 4: Integration verification

### Overview

Run the full build chain (`cargo check`, `cargo build`, `cargo clippy`, `bun run build`) to confirm the timer module integrates cleanly with the existing tray shell. Verify that `cargo test` passes one final time. No behavioral changes in this phase — it's a regression gate.

### Changes Required:

#### 1. Full automated verification

**File**: none (commands only)

**Intent**: Confirm F-02 is in a shippable state. No code changes.

**Contract**: Run the following commands and confirm all pass:
- `cd src-tauri && cargo check`
- `cd src-tauri && cargo test`
- `cd src-tauri && cargo build --release`
- `cargo clippy` (if installed)
- `bun run build` (frontend still compiles, even though it's a null component)

#### 2. Manual check: timer module cohesion

**File**: none (inspection only)

**Intent**: Verify the timer module doesn't leak implementation details into `lib.rs`. The tray shell and timer engine should be cleanly separated.

**Contract**: `src-tauri/src/lib.rs` should contain only:
- The `mod timer;` declaration
- `app.manage(timer::TimerState::new());` in `setup`
- The three command names in `generate_handler![]`
- The existing tray-setup code (unchanged from F-01)

No timer logic, no atomics imports, no `std::thread` imports in `lib.rs`.

### Success Criteria:

#### Automated Verification:

- `cd src-tauri && cargo check` passes (final regression)
- `cd src-tauri && cargo test` passes (final regression)
- `cd src-tauri && cargo build --release` succeeds (final regression)
- `bun run build` passes (frontend regression)

#### Manual Verification:

- `src-tauri/src/lib.rs` has no timer logic — only `mod`, `manage`, and command registration
- `src-tauri/src/timer.rs` is self-contained: all state logic, atomics imports, and thread code live here
- The tray shell behavior from F-01 is unchanged (launches to tray, Quit works)

**Implementation Note**: After completing this phase, F-02 is done. The next change is S-01 (`start-and-complete-focus-block`) per the roadmap.

---

## Testing Strategy

### Unit Tests:

- All `TimerState` state transitions: idle→running, running→idle (cancel), running→completed, completed→running (restart), completed→idle (acknowledgment via new start)
- Duplicate start rejection
- Cancel while idle rejection
- Generation-counter race prevention (cancel + restart before old thread wakes)
- `complete()` returns `true` only when generation matches and timer is running

### Integration Tests:

None in F-02. The Tauri event emission is verified manually in S-01 when the tray menu `Start Focus Block` item triggers `start_timer` and the frontend listens for `"work-block-complete"`.

### Manual Testing Steps:

1. `cd src-tauri && cargo test` — all unit tests pass
2. `cargo check && cargo build --release` — binary compiled cleanly
3. `bun run tauri dev` — app launches to tray, tray icon appears, Quit works (F-01 regression)
4. (Deferred to S-01) Right-click tray → Start Focus Block → wait 25 minutes → notification fires
5. (Deferred to S-01) Shift+click tray icon → timer cancels, no notification fires

## Performance Considerations

- One parked OS thread per running timer (at most one at a time since duplicate starts are rejected). A `std::thread::sleep` thread consumes zero CPU — the OS deschedules it.
- Three atomic variables with `SeqCst` ordering. The cost is negligible (the timer is checked at most a few times per 25-minute block).
- No polling, no wakeups, no timer ticks. The engine literally does nothing for 25 minutes — the most efficient possible implementation.

## Migration Notes

None. F-02 is a net-new module; no existing data, state, or API to migrate. The only side effect is `Cargo.lock` may be regenerated if the dependency tree changes (it shouldn't — zero new deps).

## References

- Roadmap (F-02 definition): `context/foundation/roadmap.md:72-83`
- PRD: `context/foundation/prd.md` (FR-003 work block ends → app idles, FR-004 system notification at boundary)
- F-01 plan (tray shell context): `context/changes/tray-resident-shell/plan.md`
- F-01 implementation: `src-tauri/src/lib.rs:1-64`
- Tauri 2 managed state: `https://docs.rs/tauri/2/tauri/trait.Manager.html#method.manage`
- Tauri 2 events: `https://docs.rs/tauri/2/tauri/trait.Emitter.html#method.emit`
- Capabilities: `src-tauri/capabilities/default.json:1-9`

## Progress

> Convention: `- [ ]` pending, `- [x]` done. Append ` — <commit sha>` when a step lands. Do not rename step titles.

### Phase 1: Timer module and state management

#### Automated

- [x] 1.1 `cd src-tauri && cargo check` passes — 2006c7d
- [x] 1.2 `cd src-tauri && cargo check` passes with no new warnings — 2006c7d

#### Manual

- [ ] 1.3 `src-tauri/src/timer.rs` exists with `TimerState` struct and `impl` block
- [ ] 1.4 `src-tauri/src/lib.rs` has `mod timer;` and `app.manage(timer::TimerState::new());`

### Phase 2: Tauri commands

#### Automated

- [x] 2.1 `cd src-tauri && cargo check` passes with no errors or warnings — bc891e1
- [x] 2.2 `cd src-tauri && cargo build` produces a binary — bc891e1
- [x] 2.3 `cargo clippy` reports no new lints — bc891e1

#### Manual

- [ ] 2.4 All three `#[tauri::command]` functions exist in `timer.rs`
- [ ] 2.5 `generate_handler![]` lists all three commands
- [ ] 2.6 `WORK_BLOCK_SECS` is `25 * 60`
- [ ] 2.7 Thread closure captures generation and compares after sleep

### Phase 3: Unit tests

#### Automated

- [x] 3.1 `cd src-tauri && cargo test` — all tests pass — 51db3f6
- [x] 3.2 `cd src-tauri && cargo test -- --nocapture` — tests pass — 51db3f6
- [x] 3.3 `cd src-tauri && cargo check` — no regressions — 51db3f6

#### Manual

- [ ] 3.4 Test names clearly describe the scenario
- [ ] 3.5 Cancel-race test covers full cancel→restart→stale-completion sequence
- [ ] 3.6 `TimerState::complete` returns `bool` (testable without AppHandle)

### Phase 4: Integration verification

#### Automated

- [x] 4.1 `cd src-tauri && cargo check` passes (final regression) — 3b5a685
- [x] 4.2 `cd src-tauri && cargo test` passes (final regression) — 3b5a685
- [x] 4.3 `cd src-tauri && cargo build --release` succeeds (final regression) — 3b5a685
- [x] 4.4 `bun run build` passes (frontend regression) — 3b5a685

#### Manual

- [ ] 4.5 `lib.rs` has no timer logic — only `mod`, `manage`, command registration
- [ ] 4.6 `timer.rs` is self-contained
- [ ] 4.7 Tray shell behavior unchanged from F-01

### p3 review: CAS-based atomic claim for timer completion

**Commit**: `8e13b79`

**What changed and why**: Post-implementation review (Phase 3 unit tests)
identified a TOCTOU window in `TimerState::complete()` — between the
load of `running`/`generation` and the subsequent stores, a concurrent
`cancel()` could set `running=false` and bump `generation`. Fixed by
replacing the load-then-check with a single `compare_exchange` on the
generation counter, atomically claiming the completion right. Applied
consistency improvements to `start()` and `cancel()` (CAS loops instead
of `fetch_add`) and to `start_timer` command (delegates to
`state.complete(gen)` instead of inlining).
