---
id: long-break-hint-after-n-blocks
title: Long break hint after N completed work blocks
status: impl_reviewed
created: 2026-07-07
updated: 2026-07-07
prerequisites:
  - start-and-complete-focus-block
prd_refs:
  - FR-006
roadmap_ref: S-02
---

# Long Break Hint After N Completed Work Blocks

Implement FR-006: track completed work blocks, surface a 'long break suggested' hint after N blocks (default 4, configurable via env var), persist counter to disk, auto-reset after hint fires.
