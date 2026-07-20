<!-- IMPL-REVIEW-REPORT -->
# Implementation Review: Long Break Hint After N Completed Work Blocks

- **Plan**: `context/changes/long-break-hint-after-n-blocks/plan.md`
- **Scope**: All phases (1–3)
- **Date**: 2026-07-07
- **Verdict**: NEEDS ATTENTION
- **Findings**: 0 critical, 2 warnings, 3 observations

## Verdicts

| Dimension | Verdict |
|-----------|---------|
| Plan Adherence | PASS |
| Scope Discipline | PASS |
| Safety & Quality | WARNING |
| Architecture | PASS |
| Pattern Consistency | PASS |
| Success Criteria | PASS |

## Findings

### F1 — Non-atomic file write with silent error discard

- **Severity**: ⚠️ WARNING
- **Impact**: 🔎 MEDIUM — real tradeoff; pause to reason through it
- **Dimension**: Safety & Quality
- **Location**: `src-tauri/src/counter.rs:47-55`
- **Detail**: `persist()` uses `fs::write` (non-atomic) and silently discards errors from both `create_dir_all` (line 49) and `fs::write` (line 54) via `let _ =`. A crash mid-write truncates `counter.json` to partial content; disk-full or permission errors cause silent data loss. On next launch, `read_from_disk` defaults to 0 — the user misses their long-break prompt with no indication.
- **Fix**: Write to a temp file then `fs::rename` (atomic on most filesystems). At minimum, log or propagate the `fs::write` error instead of discarding it.
  - Strength: Atomic rename eliminates truncation risk; error propagation lets the caller know persistence failed.
  - Tradeoff: Minor — `fs::rename` can fail across filesystem boundaries (unlikely for app data dir). Logging adds a line but no new dependency.
  - Confidence: HIGH — standard Rust pattern for safe file persistence.
  - Blind spot: Haven't verified whether Tauri's app data dir could be on a different mount point (rename would fail).
- **Decision**: FIXED — atomic write via temp file + rename, errors logged to stderr

### F2 — Tests mutate process-wide env vars unsafely

- **Severity**: ⚠️ WARNING
- **Impact**: 🏃 LOW — quick decision; fix is obvious and narrowly scoped
- **Dimension**: Safety & Quality
- **Location**: `src-tauri/src/counter.rs:117-135`
- **Detail**: Three tests call `env::set_var` / `env::remove_var` on `POMMODINO_LONG_BREAK_AFTER`. In Rust 2024 edition these are `unsafe`; with parallel test execution, these tests race with each other and with `timer.rs`'s env var tests (lines 248-250 use the same pattern). Currently passes because `cargo test` runs test binaries sequentially, but this is fragile.
- **Fix**: Gate with `#[serial]` from the `serial_test` crate, or refactor `long_break_after()` to accept an env-reading function parameter for testability.
- **Decision**: FIXED — added serial_test crate, gated env var tests with #[serial]

### F3 — `unwrap()` on infallible serialization

- **Severity**: ℹ️ OBSERVATION
- **Impact**: 🏃 LOW — quick decision; fix is obvious and narrowly scoped
- **Dimension**: Safety & Quality
- **Location**: `src-tauri/src/counter.rs:54`
- **Detail**: `serde_json::to_string(&data).unwrap()` — `CounterFile` contains only a `u64`, so this won't fail in practice. But the `unwrap()` is inconsistent with the defensive posture elsewhere (corrupt file → default to 0 at line 42). If the struct ever gains a fallible field, this panics.
- **Decision**: FIXED — replaced unwrap() with match, errors logged to stderr

### F4 — `lock().unwrap()` on counter mutex

- **Severity**: ℹ️ OBSERVATION
- **Impact**: 🏃 LOW — quick decision; fix is obvious and narrowly scoped
- **Dimension**: Safety & Quality
- **Location**: `src-tauri/src/lib.rs:260`
- **Detail**: If any code in the `"work-block-complete"` listener panics while holding this lock, the mutex is poisoned and subsequent accesses panic. This is the standard Rust idiom and acceptable for a desktop app. Contrast with `TimerState` which uses lock-free atomics — the two state management approaches differ by design (counter needs exclusive write for persistence).
- **Decision**: FIXED — graceful poisoned mutex recovery via into_inner()

### F5 — `count()` method unused (dead code warning)

- **Severity**: ℹ️ OBSERVATION
- **Impact**: 🏃 LOW — quick decision; fix is obvious and narrowly scoped
- **Dimension**: Plan Adherence
- **Location**: `src-tauri/src/counter.rs:23`
- **Detail**: `cargo check` emits `warning: method count is never used`. The plan specified `count()` in the contract, and `lib.rs` uses the return value of `increment()` instead. The method exists per plan but has no callers — it's dead code.
- **Decision**: FIXED — `#[allow(dead_code)]` already present at line 23; `cargo check` clean

## Automated Verification

| Phase | Criterion | Result |
|-------|-----------|--------|
| 1 | `cargo check` passes | ✅ 0 errors, 1 warning (dead_code) |
| 1 | `cargo test` passes (counter.rs tests) | ✅ 19 passed (3 suites) |
| 2 | `cargo check` passes | ✅ (same run) |
| 2 | `cargo test` passes (long_break_after tests) | ✅ (same run) |
| 3 | `cargo check` passes | ✅ (same run) |
| 3 | `cargo test` passes | ✅ (same run) |

## Manual Verification

| Phase | Criterion | Status |
|-------|-----------|--------|
| 1.3 | Run app, complete focus block, verify counter.json appears | ⬜ PENDING |
| 1.4 | Restart app, verify counter reads from disk | ⬜ PENDING |
| 2.3 | Run with `POMMODINO_LONG_BREAK_AFTER=2`, verify hint after 2 blocks | ⬜ PENDING |
| 3.3 | Complete N blocks → hint notification fires | ⬜ PENDING |
| 3.4 | Counter auto-resets after hint | ⬜ PENDING |
| 3.5 | Counter persists across app restart | ⬜ PENDING |
