# Long Break Hint After N Completed Work Blocks — Plan Brief

> Full plan: `context/changes/long-break-hint-after-n-blocks/plan.md`

## What & Why

Implement FR-006: after N completed work blocks (default 4, configurable via `POMMODINO_LONG_BREAK_AFTER` env var), the app fires a "Time for a long break." system notification. The counter persists to disk and auto-resets after the hint fires. No auto-transition — the user decides.

## Starting Point

S-01 (start and complete focus block) is a prerequisite. After S-01 lands, the app already fires a "Focus block complete — time to stop." notification at the 25-minute boundary via a `"work-block-complete"` Tauri event. No counter, no persistence, no long-break logic exists yet.

## Desired End State

A user who completes N focus blocks sees a second notification: "Time for a long break." The counter persists across app restarts. After the hint fires, the counter auto-resets to 0. The env var `POMMODINO_LONG_BREAK_AFTER` controls N.

## Key Decisions Made

| Decision | Choice | Why (1 sentence) | Source |
| --- | --- | --- | --- |
| Config mechanism | Env var `POMMODINO_LONG_BREAK_AFTER` | Same pattern as existing `POMMODINO_TEST_DURATION_SECS`; zero new dependencies | Plan |
| Counter persistence | Persist to disk (JSON file) | Survives restarts; user resumes mid-cycle | User choice |
| Reset behavior | Auto-reset after hint | Next cycle starts clean; no manual action needed | User choice |
| Notification text | "Time for a long break." | Matches minimal, non-nagging tone of existing notification | User choice |
| Storage format | `{"completed_blocks": N}` in `{app_data_dir}/counter.json` | serde_json already in deps; Tauri's path API handles platform dirs | Plan |
| Default N value | 4 | Pomodoro convention; env var overrides | Plan |

## Scope

**In scope:**
- New `counter.rs` module with `BlockCounter` struct (in-memory + disk persistence)
- `long_break_after()` config reader (env var, default 4)
- Hook into `work-block-complete` event listener to increment counter and fire hint
- Unit tests for counter logic

**Out of scope:**
- UI for configuring N (PRD guardrail)
- Visible counter in tray menu (PRD guardrail)
- Auto-transition to long break (PRD: user decides)
- Break-end notification (dropped in shape-notes)
- Cycle history or analytics (PRD guardrails)

## Architecture / Approach

New `counter.rs` module owns a `BlockCounter` struct with `new()`, `increment()`, `reset()`, `count()`. The `work-block-complete` event listener in `lib.rs` calls `counter.increment()` after each completion; if count >= N, fires hint notification and auto-resists. Counter is stored in Tauri's managed state via `app.manage()`.

## Phases at a Glance

| Phase | What it delivers | Key risk |
| --- | --- | --- |
| 1 | Counter state + disk persistence | File I/O error handling (corrupt/missing file) |
| 2 | Config reading from env var | Env var parsing edge cases (0, negative, non-numeric) |
| 3 | Long break hint logic + auto-reset | Counter reset timing (must fire after notification) |

**Prerequisites:** S-01 must be merged. `bun install` and `cd src-tauri && cargo test` must work.
**Estimated effort:** ~1 session per phase, 3 phases total.

## Open Risks & Assumptions

- **Tauri 2's `app.path().app_data_dir()` may return an error** if the path can't be resolved. The plan handles this by creating the directory if it doesn't exist.
- **File I/O failures** (permissions, disk full) are logged but don't crash the app. Counter defaults to 0 on read failure.
- **Parallel `cargo test` may be flaky** if multiple tests write to the same file. Mitigated by using temp dirs in tests.

## Success Criteria (Summary)

- After N focus blocks, user sees "Time for a long break." notification
- Counter persists across app restarts
- Counter auto-resets after hint fires
- All existing S-01 behavior preserved
