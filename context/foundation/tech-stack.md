---
starter_id: tauri
package_manager: cargo
project_name: pommodino
hints:
  language_family: rust
  team_size: solo
  deployment_target: self-host
  ci_provider: github-actions
  ci_default_flow: auto-deploy-on-merge
  bootstrapper_confidence: verified
  path_taken: standard
  quality_override: false
  self_check_answers: null
  has_auth: false
  has_payments: false
  has_realtime: false
  has_ai: false
  has_background_jobs: false
---

## Why this stack

Standard path on a desktop-only v1 with Rust hands-on as a real priority and v2 mobile kept open. Tauri is the vetted default for `(desktop, rust)` and clears all four agent-friendly gates: typed (Rust is sound), convention-based (Tauri conventions for the Rust core + the web frontend), popular in training data (80k stars, mature), and well-documented (versioned tauri.app docs). Bootstrapper confidence is `verified` — scaffolding will be smooth. Solo developer on a 3-week after-hours MVP whose discipline is "do nothing for 24:59"; Tauri's lean, fast desktop binary is the right shape for a tray-resident single-purpose timer. Self-host is the card's default deployment. GitHub Actions with auto-build-on-merge is the starter's standard shape. v2 mobile is incremental, not a re-platform: Tauri 2.0 + `tauri android init` adds the Android target against the same Rust crate and JS frontend, so v2 mobile shares 100% of the v1 codebase.
