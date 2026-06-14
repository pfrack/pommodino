---
change_id: tray-resident-shell
title: Tray-resident Tauri 2 shell
status: implementing
created: 2026-06-14
updated: 2026-06-14
archived_at: null
---

## Notes

F-01 in `context/foundation/roadmap.md`. First foundation: Tauri 2 app launches into the system tray on Windows, macOS, Linux with no main window; tray icon present from startup; shell ready to receive F-02 (timer) + S-01 (start/complete focus block) wiring. PRD refs: FR-001, FR-002. Bundles the AGENTS.md "Hard Rules" #1 package rename (bootstrap-scaffold → pommodino) since every future change would otherwise touch the rename.
