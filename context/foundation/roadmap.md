---
project: Pomodoro
version: 1
status: draft
created: 2026-06-14
updated: 2026-06-14
prd_version: 1
main_goal: learn
top_blocker: time
---

# Roadmap: Pomodoro

> Derived from `context/foundation/prd.md` (v1) + auto-researched codebase baseline.
> Edit-in-place; archive when superseded.
> Slices below are listed in dependency order. The "At a glance" table is the index.

## Vision recap

Pomodoro desktop app whose success criterion is the absence of feature surface: when the builder reaches for a focus block, the app must convert a two-second decision ("start a pomodoro") into a running timer in the background, then stay out of the way for 25 minutes and ask exactly once at the technique boundary. Minimalism is not a design choice — it is the product. Friction at the start of a focus block defeats the technique; feature drift after launch defeats the product.

## North star

**S-01: user can start, run, complete, and cancel a focus block end-to-end** — the smallest end-to-end slice whose successful delivery would prove the core product hypothesis ("the app does nothing for 24:59, then asks once"). The validation milestone for the `main_goal` is the same as the validation milestone for the product: a 25-minute focus block that ends in a system notification and a quiet return to idle, with a hidden-gesture cancel available. Placed as early as Prerequisites allow because everything else only matters if this works.

> Gloss: "north star" here means the smallest end-to-end user-visible flow that, if shipped first, proves the core product hypothesis. "Validation milestone" (used above) is the same thing seen from the `main_goal`'s side — the outcome that confirms sequencing paid off.

## At a glance

| ID    | Change ID                          | Outcome (user can …)                                                                    | Prerequisites | PRD refs                                       | Status   |
| ----- | ---------------------------------- | --------------------------------------------------------------------------------------- | ------------- | ---------------------------------------------- | -------- |
| F-01  | tray-resident-shell                | (foundation) Tauri 2 app runs in system tray on Win/Mac/Linux with no main window       | —             | FR-001, FR-002                                 | ready    |
| F-02  | timer-state-engine                 | (foundation) Rust timer counts down a 25-minute work block and fires the boundary signal | F-01          | FR-003, FR-004                                 | proposed |
| S-01  | start-and-complete-focus-block     | start, run, complete, and cancel a focus block from the system-native entry point       | F-01, F-02    | US-01, FR-001, FR-002, FR-003, FR-004, FR-005  | proposed |
| S-02  | long-break-hint-after-n-blocks     | complete N focus blocks and see a 'long break suggested' hint                           | S-01          | FR-006                                         | proposed |

## Streams

Navigation aid — groups items that share a Prerequisites chain. Canonical ordering still lives in the dependency graph below; this table is the proposed reading order across parallel tracks.

| Stream | Theme                              | Chain                    | Note                                                                                                                                                  |
| ------ | ---------------------------------- | ------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| A      | Shell → Timer → First focus block  | `F-01` → `F-02` → `S-01` | The must-have path. Ties to `main_goal: learn` (front-loads unfamiliar Tauri 2 OS-plumbing) and `top_blocker: time` (must finish inside the 3-week after-hours window). |
| B      | Long break hint                    | `S-02`                   | The only nice-to-have. Sits behind S-01 because the counter only exists after S-01 lands. Lands only if S-01 finishes under budget.                  |

## Baseline

What's already in place in the codebase as of 2026-06-14 (auto-researched + confirmed). Foundations below assume these are present and do NOT re-scaffold them.

- **Frontend:** present — Tauri 2 + React 19 + Vite 7 default scaffold in `src/`, placeholder greet demo in `src/App.tsx`. (At runtime the React shell is unused; the app is tray-resident.)
- **Backend / API:** partial — `src-tauri/src/lib.rs` exists with the placeholder `greet` command; no timer, no tray, no notification wiring.
- **Data:** absent — no DB, no persistence. Per PRD NFR: in-memory only, no network, no telemetry.
- **Auth:** absent — by PRD design (single user, no server).
- **Deploy / infra:** partial — per `context/foundation/tech-stack.md` (`ci_provider: github-actions`); no `.github/workflows/` on disk yet.
- **Observability:** absent — by PRD NFR (no telemetry by design; no logging lib).

## Foundations

### F-01: Tray-resident app shell

- **Outcome:** (foundation) Tauri 2 app launches into the system tray on Windows, macOS, and Linux with no main window; tray icon is present from startup; the shell is ready to receive timer + notification wiring.
- **Change ID:** tray-resident-shell
- **PRD refs:** FR-001 (≤ 2 clicks from system-native entry point), FR-002 (system-tray presence indicating state)
- **Unlocks:** S-01 (US-01's precondition is "app is running in the system tray / taskbar, idle")
- **Prerequisites:** —
- **Parallel with:** —
- **Blockers:** —
- **Unknowns:** —
- **Risk:** This is the most Tauri-2-specific foundation and the most OS-plumbing-heavy. Tauri 2's tray API has different shapes per platform (Windows tray is more constrained; macOS menu-bar item vs. tray icon; Linux libayatana-appindicator or StatusNotifierItem). Sequencing puts it first because `main_goal: learn` biases toward the unfamiliar tech, and S-01 cannot exist without the shell.
- **Status:** ready

### F-02: Timer + state engine

- **Outcome:** (foundation) A Rust module owns the work-block countdown; given a start signal, it counts down 25 minutes and emits a "work block complete" signal at the boundary. State machine is the minimum needed for S-01's two observable inputs (start, cancel) and one output (boundary signal).
- **Change ID:** timer-state-engine
- **PRD refs:** FR-003 (work block ends → app idles), FR-004 (system notification at boundary)
- **Unlocks:** S-01 (S-01 cannot fire the boundary notification without this)
- **Prerequisites:** F-01 (timer runs inside the tray-resident shell)
- **Parallel with:** —
- **Blockers:** —
- **Unknowns:** —
- **Risk:** Choice of timer backend (Rust `tokio` interval vs. `std::thread::sleep` vs. Tauri 2's `tauri::async_runtime`) is an implementation detail left to `/10x-plan`. Sequencing here is to ensure S-01's FR-004 notification has something to fire from.
- **Status:** proposed

## Slices

### S-01: Start, run, complete, and cancel a focus block

- **Outcome:** user can start a focus block from the system-native entry point (≤ 2 clicks), the work timer runs in the background with the tray presence reflecting the active state, a system notification fires at the 25-minute boundary, the app returns to idle, and the user can cancel mid-block via a hidden gesture (shift+click on the tray icon).
- **Change ID:** start-and-complete-focus-block
- **PRD refs:** US-01; FR-001, FR-002, FR-003, FR-004, FR-005
- **Prerequisites:** F-01, F-02
- **Parallel with:** —
- **Blockers:** —
- **Unknowns:** —
- **Risk:** The hidden cancel gesture (FR-005) is the most product-disciplined requirement — a visible button would be the seed of giving up. The implementation has to wire tray-icon click events with a modifier-key check; getting this right without exposing a visible affordance is a craft call that belongs in the slice, not the foundation.
- **Status:** proposed

### S-02: Long break hint after N completed work blocks

- **Outcome:** user completes N focus blocks (N is user-configurable via a config file — not a UI) and the app surfaces a 'long break suggested' hint. The hint is informational; the user decides whether to act on it. No auto-transition.
- **Change ID:** long-break-hint-after-n-blocks
- **PRD refs:** FR-006
- **Prerequisites:** S-01 (the counter increments only when S-01's boundary signal fires)
- **Parallel with:** —
- **Blockers:** —
- **Unknowns:** —
- **Risk:** Per the shape-notes guardrail (no settings UI for timer durations), N cannot be a UI surface. Implementing N as a config-file read keeps the "no settings UI" discipline. Sequencing this slice last: `main_goal: learn` + `top_blocker: time` + the PRD's own guardrail (minimalism preserved) all argue for cutting S-02 if S-01 is under-burdened by it — it lands only if the 3-week window has slack.
- **Status:** proposed

## Backlog Handoff

| Roadmap ID | Change ID                          | Suggested issue title                            | Ready for `/10x-plan` | Notes                                                            |
| ---------- | ---------------------------------- | ------------------------------------------------ | --------------------- | ---------------------------------------------------------------- |
| F-01       | tray-resident-shell                | Tauri 2 tray-resident shell (no main window)     | yes                   | Run `/10x-plan tray-resident-shell` first.                       |
| F-02       | timer-state-engine                 | Work-block timer + state engine                  | no                    | F-01 must land first.                                            |
| S-01       | start-and-complete-focus-block     | Start and complete a focus block end-to-end       | no                    | F-01 and F-02 must land first.                                   |
| S-02       | long-break-hint-after-n-blocks     | Long break hint after N completed work blocks    | no                    | S-01 must land first. Nice-to-have — may be cut under time.      |

## Open Roadmap Questions

_(none — PRD's `## Open Questions` is explicitly empty ("quality cross-check accepted at close of /10x-shape; no gaps to mirror") and Step 5 surfaced no cross-cutting decisions.)_

## Parked

- **Mobile (Android) v2** — Why parked: per PRD §Non-Goals, desktop-only for v1 (Windows, Mac, Linux); Android deferred to a future version. The Tauri 2 `tauri android init` path keeps v2 incremental.
- **Cycle logic / auto-cycles / break-end notifications** — Why parked: per shape-notes, FR-007 (break-end notification) and the original cycle-logic FRs were dropped at shaping — user re-clicks for each work block, break is optional and user-triggered.
- **Settings UI for timer durations** — Why parked: per PRD §Guardrails ("no settings UI for timer durations, no counter"); any UI that lets the user configure 25/5/15-minute lengths would be the seed of feature drift.
- **Visible cancel button** — Why parked: per FR-005, cancel exists as a hidden gesture (shift+click on tray icon) only; a visible button would invite breaking the technique's contract.
- **Gamification, social, sync, analytics, achievements, streaks, telemetry** — Why parked: per PRD §Guardrails ("minimalism is preserved: no new features leak in").

## Done

(Empty on first generation. `/10x-archive` appends entries here when a change whose `Change ID` matches a roadmap item is archived.)
