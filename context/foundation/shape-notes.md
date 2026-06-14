---
project: Pomodoro
context_type: greenfield
created: 2026-06-14
updated: 2026-06-14
checkpoint:
  current_phase: 8
  phases_completed: [1, 2, 3, 4, 5, 6, 7]
  gray_areas_resolved:
    - topic: biggest friction in existing pomodoro apps
      decision: clutter / feature bloat
    - topic: what 'easy' concretely means
      decision: no setup, no onboarding
    - topic: insight / why this isn't already built
      decision: minimalism must be enforced, not just designed
    - topic: primary persona scope
      decision: just me — the builder
    - topic: auth shape
      decision: local profile — on-device, no server
    - topic: role separation
      decision: flat — single user, no roles
    - topic: cycle logic
      decision: auto-cycles — work, short break, repeat, long break after N
    - topic: session control
      decision: yes — user can stop or cancel mid-session
    - topic: platform priority for v1
      decision: desktop only — Windows / Mac / Linux; Android later
    - topic: timeline fit
      decision: 3 weeks of after-hours work fits
    - topic: secondary nice-to-haves
      decision: session counter (today/week) AND user-configurable durations
    - topic: guardrails
      decision: minimalism preserved — no new features leak in
    - topic: FR-001 — one click requirement
      decision: revised to ≤ 2 clicks after Socrates
    - topic: FR-003 — auto-start break
      decision: revised — break is optional, app idles after work block
    - topic: FR-004 — long break auto-start
      decision: dropped — single break length only
    - topic: FR-005 — cycle logic
      decision: dropped — user re-clicks for each work block
    - topic: FR-006 — work-end notification
      decision: kept
    - topic: FR-007 — break-end notification
      decision: dropped
    - topic: FR-008 — cancel
      decision: revised — keep cancel but hide it (shift+click)
    - topic: FR-009 — longer pause
      decision: dropped
    - topic: FR-010 — counter
      decision: dropped
    - topic: FR-011 — config UI
      decision: dropped
    - topic: FR-012 — N config
      decision: kept — internal N counter + user-visible 'long break suggested' hint, N is user-configurable
    - topic: business logic one-sentence rule
      decision: app applies the pomodoro technique with one boundary signal and otherwise stays out of the user's way
    - topic: non-functional requirements
      decision: only NFR captured — no network calls, zero data leaves the device (user chose to keep NFR surface minimal)
    - topic: product_type
      decision: desktop
    - topic: target_scale
      decision: small — just the builder
    - topic: hard_deadline
      decision: none
    - topic: after_hours_only
      decision: true
    - topic: mvp_weeks
      decision: 3
    - topic: non-goals
      decision: mobile (Android) deferred to v2
  frs_drafted: 5
  quality_check_status: accepted
---

# Shape Notes — Pomodoro

## Vision & Problem Statement
The builder reaches for a pomodoro app, opens it, and is met with onboarding flows, account creation, feature carousels, gamification, achievement walls, sound packs, and configuration rituals for break lengths, cycle counts, and notification preferences — all of which have nothing to do with actually timing a focus block. The cost is the moment itself: the app turns a two-second decision ("start a pomodoro") into a twenty-second one ("dismiss the welcome screen, skip the upsell, find the timer, accept default settings"). When the friction exceeds the perceived value, the technique gets skipped, and the user falls back to willpower or to half-using whatever is already open.

Minimalism in pomodoro apps is usually designed, not enforced — the app ships clean, then accumulates features over time as the team chases engagement, retention, and monetization. The product has to refuse that drift. The discipline of saying no to new features is the product.

## User & Persona
**Primary persona — the builder (Pawel, solo developer).** Uses the pomodoro technique to manage focus during software work. Has a low tolerance for application friction during a working session: if the tool costs attention, it subtracts from the very focus it was meant to protect. Reaches for the pomodoro app the moment a focus block begins — typically several times per workday — and the window between "decide to start a pomodoro" and "timer is running" is the moment the product must serve.

## Success Criteria

### Primary
- The user can start a focus block from the system-native entry point (menu, taskbar, launcher) with up to two clicks and have the timer running in the background, with a system-tray / taskbar presence on the host OS.
- A completed focus block surfaces a system notification telling the user to stop, and the app then idles — the user explicitly starts a break.

### Secondary
- After N completed work blocks (N is user-configurable), the app surfaces a 'long break suggested' hint to the user. The app does not auto-transition; the user decides whether to take a long break.

### Guardrails
- Minimalism is preserved: no new features (no social, no sync, no gamification, no achievements, no streaks, no analytics, no settings UI for timer durations, no counter) leak in. The discipline of saying no is the product.

## User Stories
### US-01: User starts and completes a focus block

- **Given** the app is running in the system tray / taskbar, idle, with no active timer
- **When** the user invokes the system-native entry point and clicks to start a focus block
- **Then** the work timer begins counting down, the system-tray / taskbar presence reflects the active state, and the timer runs in the background without stealing focus

#### Acceptance Criteria
- From invocation to running timer, the user makes ≤ 2 clicks (FR-001)
- The work timer runs to completion unless the user cancels via a hidden gesture (FR-005)
- At completion, a system notification fires (FR-004) and the app idles — no auto-break, no auto-cycle (FR-003)
- The system-tray / taskbar presence reflects the active state during the timer (FR-002)

## Functional Requirements

### Timer & cycles
- FR-001: User can start a focus block with up to two clicks from a system-native entry point. Priority: must-have
  > Socrates: Counter-argument considered: "one click requires deep OS plumbing on all three desktops; two clicks saves a lot of platform-specific code." Resolution: revised to ≤ 2 clicks; one click is aspirational but the cost of plumbing the OS shell on three platforms doesn't justify it for v1.
- FR-002: App runs the work timer in the background with a system-tray / taskbar presence indicating state. Priority: must-have
  > Socrates: Counter-argument considered: "tray presence is itself UI surface area; a global hotkey + system notification is enough." Resolution: kept — tray presence is part of the system-native entry point and gives the user an at-a-glance view of timer state. The icon can be static / non-interactive to keep the surface minimal.
- FR-003: When a work block ends, the app surfaces a system notification and idles. The user explicitly starts a break. Priority: must-have
  > Socrates: Counter-argument considered: "auto-starting the break is enforcement; some users want to start it themselves." Resolution: revised — break is now user-triggered. The app idles at the end of a work block; the user decides whether and when to start a break.

### Notifications
- FR-004: App surfaces a system notification at the end of a work block telling the user to stop. Priority: must-have
  > Socrates: Counter-argument considered: "a notification telling the user to stop is a behavioral nudge that conflicts with 'no nag mechanics'." Resolution: kept — the notification IS the technique's contract; the user opts in to the boundary by starting the timer. A single notification at the technique boundary is the one non-negotiable signal.

### User control
- FR-005: User can cancel a running work block via a hidden gesture (e.g. shift+click on the tray icon), not a visible button. Priority: must-have
  > Socrates: Counter-argument considered: "a visible cancel button is the seed of giving up — it tempts the user to break the contract." Resolution: revised — keep cancel, but hide it. A visible button is feature surface; a hidden gesture preserves the option without inviting it.

### Tracking & configuration
- FR-006: App tracks the count of completed work blocks in the current cycle and surfaces a 'long break suggested' hint to the user after N work blocks. N is user-configurable. Priority: nice-to-have
  > Socrates: Counter-argument considered: "no long break distinction; one break length is more minimal." Resolution: kept with compromise — app does not auto-transition to a long break, but tracks N internally and surfaces a user-visible hint. The user decides whether to act on the hint. Preserves the technique's N=4 convention without enforcement.

## Non-Functional Requirements
- After install, the app makes no network requests. No telemetry, no analytics, no crash reports. The user's session data never leaves the device.

## Business Logic
The app applies the pomodoro technique (a fixed-duration work block with a single boundary signal) without imposing additional interruption, gamification, or workflow on the user — the timer is the technique, the user keeps the discipline.

The rule consumes two user-facing inputs: an invocation (the user wants to start a focus block) and an optional hidden cancel (the user wants to abort the current block). It produces a single observable output: a system notification at the technique boundary (25 minutes from invocation). Between invocation and that single signal, the app is invisible — no tray animation, no progress chrome, no badges, no sounds. The user encounters the rule in its purest form: a quiet, persistent tray presence that does nothing for 25 minutes, then asks once.

What the rule refuses to do is the load-bearing decision. It does not auto-transition to a break (the user decides). It does not track or count (the discipline is the user's, not the app's). It does not enforce a long-break cycle (FR-006 surfaces a hint at N work blocks; the user acts on it or doesn't). The domain decision is the act of doing nothing for 24 minutes and 59 seconds.

## Access Control
Single user, no account, no sign-in, no server. The pomodoro app is invoked on a device and is immediately ready to start a session. All settings, history, and state live on the device the app runs on. There is no concept of roles — flat single-user model.

## Non-Goals
- **No mobile (Android) in v1.** The pomodoro app is desktop only for v1 — Windows, Mac, Linux. Android is deferred to a future version. The desktop-only constraint simplifies the tray-presence and notification-surface problem and keeps v1 scope tight.

## Open Questions
_(running list — populated as uncertainty surfaces)_

## Quality cross-check
All six greenfield quality elements present at close. No gaps. Quality check status: **accepted**.
