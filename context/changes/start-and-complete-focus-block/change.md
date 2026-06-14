---
change_id: start-and-complete-focus-block
title: Start, run, complete, and cancel a focus block
status: implementing
created: 2026-06-14
updated: 2026-06-14
prd_refs: US-01, FR-001, FR-002, FR-003, FR-004, FR-005
roadmap_ref: S-01
prerequisites: tray-resident-shell, timer-state-engine
unlocks: long-break-hint-after-n-blocks (S-02)
---

## Notes

S-01 in `context/foundation/roadmap.md`. The first user-visible end-to-end slice. Wires the tray-resident shell (F-01) to the work-block timer engine (F-02) so a user can start a focus block from the system tray, see the active state in the tray, get a system notification at the 25-minute boundary, and cancel mid-block via a hidden gesture. The validation milestone for the whole product: a quiet app that does nothing for 24 minutes and 59 seconds, then asks once.
