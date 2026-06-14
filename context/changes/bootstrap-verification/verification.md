---
bootstrapped_at: 2026-06-14T12:56:26Z
starter_id: tauri
starter_name: Tauri
project_name: pommodino
language_family: rust
package_manager: bun
cwd_strategy: subdir-then-move
bootstrapper_confidence: verified
phase_3_status: ok
audit_command: cargo audit
---

## Hand-off

```yaml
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
```

Standard path on a desktop-only v1 with Rust hands-on as a real priority and v2 mobile kept open. Tauri is the vetted default for `(desktop, rust)` and clears all four agent-friendly gates: typed (Rust is sound), convention-based (Tauri conventions for the Rust core + the web frontend), popular in training data (80k stars, mature), and well-documented (versioned tauri.app docs). Bootstrapper confidence is `verified` — scaffolding will be smooth. Solo developer on a 3-week after-hours MVP whose discipline is "do nothing for 24:59"; Tauri's lean, fast desktop binary is the right shape for a tray-resident single-purpose timer. Self-host is the card's default deployment. GitHub Actions with auto-build-on-merge is the starter's standard shape. v2 mobile is incremental, not a re-platform: Tauri 2.0 + `tauri android init` adds the Android target against the same Rust crate and JS frontend, so v2 mobile shares 100% of the v1 codebase.

**Session-local override applied for this run**: `package_manager` was overridden from `cargo` (hand-off value) to `bun` (user choice at the Step 0 "Correct a value" path) so that `create-tauri-app` v4 could drive the `react-ts` frontend template. The hand-off file on disk is unchanged. The Rust backend still uses cargo — Tauri's backend always does — only the frontend scaffold CLI needed a JS manager. A first earlier attempt with the unmodified `package_manager: cargo` failed at Step 2; see prior log history.

## Pre-scaffold verification

| Signal      | Value   | Severity | Notes                                                                |
| ----------- | ------- | -------- | -------------------------------------------------------------------- |
| npm package | not run | n/a      | rust starter; npm package check applies only to `language_family: js` |
| GitHub repo | not run | n/a      | card `docs_url` is `https://tauri.app` (marketing site, not GitHub)   |

No recency signal available for this starter — neither check applies. Proceeded.

## Scaffold log

**Resolved invocation**: `npm create tauri-app@latest .bootstrap-scaffold -- --template react-ts --manager bun --yes`
**Strategy**: subdir-then-move (default — `tauri` is not listed in `bootstrapper-config.yaml`'s per-starter override map)
**Exit code**: 0

**Files moved**: 11

**Top-level entries moved into cwd**:
- `.gitignore`
- `.vscode/`
- `README.md`
- `index.html`
- `package.json`
- `public/`
- `src/`
- `src-tauri/`
- `tsconfig.json`
- `tsconfig.node.json`
- `vite.config.ts`

**Conflicts (`.scaffold` siblings)**: none — cwd contained only `context/` before the move, and the scaffold produces no `context/` path, so the conflict matrix had no overlapping paths to resolve.

**`.gitignore` handling**: moved silently (cwd had no prior `.gitignore`; append-merge was not needed). A second `.gitignore` lives at `src-tauri/.gitignore` for the Rust crate — also moved as-is.

**`.bootstrap-scaffold` cleanup**: deleted (empty after move-up).

**CLI stdout (final hint block)**:

```
Template created! To get started run:
  cd .bootstrap-scaffold
  bun install
  bun run tauri android init

For Desktop development, run:
  bun run tauri dev

For Android development, run:
  bun run tauri android dev
```

The `cd .bootstrap-scaffold` step in the CLI's own hint is **stale** — bootstrapper has already moved the scaffold up into cwd and deleted the temp directory. The user's working directory is now the scaffolded project root; `bun install` etc. should run directly in cwd, no `cd` needed.

## Post-scaffold audit

**Tool**: `cargo audit`
**Status**: failed to run
**Reason**: `cargo-audit` subcommand is not installed in the user's Rust toolchain. Captured stderr from the dispatch attempt:

```
error: no such command: `audit`

help: a command with a similar name exists: `add`

help: view all installed commands with `cargo --list`
help: find a package to install `audit` with `cargo search cargo-audit`
```

**Secondary blocker**: even with `cargo-audit` installed, the audit would need a `Cargo.lock` to operate. The scaffold at `src-tauri/Cargo.toml` did not produce a `Cargo.lock` — `cargo` only generates the lockfile during the first build / check / generate-lockfile invocation. To unblock the audit later, two steps are required (in order):

1. `cargo install cargo-audit` — installs the subcommand globally.
2. `cd src-tauri && cargo generate-lockfile` (or any build invocation: `cargo check`, `cargo build`, etc.) — produces `Cargo.lock` against which `cargo audit` can run.

Then `cd src-tauri && cargo audit` will surface direct + transitive Rust advisories. Bootstrapper does not auto-install or auto-generate either piece — those are user decisions.

The dispatch was attempted from `src-tauri/` (the directory holding `Cargo.toml`), which is where the audit would have run had the tool been available; the failure is the same regardless of cwd.

## Hints recorded but not acted on

| Hint                    | Value                |
| ----------------------- | -------------------- |
| bootstrapper_confidence | verified             |
| quality_override        | false                |
| path_taken              | standard             |
| self_check_answers      | null                 |
| team_size               | solo                 |
| deployment_target       | self-host            |
| ci_provider             | github-actions       |
| ci_default_flow         | auto-deploy-on-merge |
| has_auth                | false                |
| has_payments            | false                |
| has_realtime            | false                |
| has_ai                  | false                |
| has_background_jobs     | false                |

Of note: `deployment_target: self-host` + `ci_provider: github-actions` + `ci_default_flow: auto-deploy-on-merge` are recorded for a future skill (M1L4 or later) to act on. v1 does not scaffold CI workflow files. The Tauri starter does not ship a `.github/workflows/` directory in the `react-ts` template; the user (or a later skill) will create one.

## Next steps

Next: a future skill will set up agent context (`CLAUDE.md`, `AGENTS.md`). For now, your project is scaffolded and verified — happy hacking.

Useful manual steps in the meantime:

1. **Install frontend dependencies**: `bun install` from cwd. The scaffold wired `package.json` for bun.
2. **Generate Rust lockfile**: `cd src-tauri && cargo generate-lockfile` (or run `bun run tauri dev` once, which builds the Rust crate and produces `Cargo.lock` as a side effect).
3. **Install the Rust audit tool** (once, globally): `cargo install cargo-audit`. After that, `cd src-tauri && cargo audit` from the Rust crate root.
4. **Initialise your own git repo**: `git init && git add . && git commit -m "Initial commit from Tauri scaffold"`. Bootstrapper does not run `git init`. The scaffold ships two `.gitignore` files (root for the JS side, `src-tauri/.gitignore` for the Rust side); both already cover the expected build artifacts.
5. **CI**: the hand-off recorded `github-actions / auto-deploy-on-merge / self-host`. The scaffold did not generate a workflow file. A future skill will likely add `.github/workflows/build.yml` with Tauri's matrix-build pattern (`tauri-apps/tauri-action`); in the meantime, the Tauri docs at `https://v2.tauri.app/distribute/pipelines/github/` cover the canonical setup.
6. **v2 mobile**: when ready, `bun run tauri android init` from cwd (per the CLI's own hint block above) adds the Android target. The hand-off's "v2 mobile is incremental, not a re-platform" note still holds — the same `src-tauri/` crate and same `src/` frontend serve both targets.

A separate concern worth flagging upstream (not for this run): the Tauri card's `cmd_template` in `/skills/10x-tech-stack-selector/references/starter-registry.yaml` (`npm create tauri-app@latest {name} -- --template react-ts --manager {pm} --yes`) hard-codes `--template react-ts` while substituting `{pm}` for the manager. The card's default `toolchain.package_manager: cargo` is correct for the Rust backend but invalid as `create-tauri-app`'s `--manager` value when paired with `react-ts`. Consider either (a) decoupling the frontend manager from the backend manager in the card schema, (b) defaulting `toolchain.package_manager` to a JS manager when the template is JS-flavored, or (c) splitting the Tauri card into `tauri-react`, `tauri-vanilla`, etc., each with a coherent manager default. Bootstrapper consumes the registry but does not own it — open an issue against `/10x-tech-stack-selector` if you want this fixed at the source.
