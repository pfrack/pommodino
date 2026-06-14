# Repository Guidelines

Pomodoro desktop app scaffolded with Tauri 2 + React 19 + TypeScript 5.8. JS toolchain is `bun` (see `bun.lock`); Rust toolchain is `cargo`.

## Hard Rules

- **Internal names are placeholders.** `package.json:2` (`bootstrap-scaffold`), `src-tauri/Cargo.toml:2`, and `src-tauri/tauri.conf.json` (`productName`, `identifier: com.pawel.bootstrap-scaffold`, window title) still carry scaffolder defaults. Rename before distribution.
- **Vite dev port is fixed at 1420.** `tauri.conf.json:8` (`devUrl`) and `vite.config.ts:17` (`strictPort: true`) are coupled; changing one without the other breaks `tauri dev`.
- **Tauri CSP is `null` (`tauri.conf.json:21`).** Add a real policy before any release build.
- **The repo is not initialized as git yet.** Initialize it before opening a PR.
- **Do not introduce a second JS lockfile** (`package-lock.json`, `pnpm-lock.yaml`, `yarn.lock`). `Cargo.lock` is required.
- **Frontend → Rust talks only via `invoke()`.** New commands go in `src-tauri/src/lib.rs`; new plugin-level capabilities go in `src-tauri/capabilities/default.json`.

## Project Structure

- `src/` — React + TS frontend. `src/main.tsx` mounts `App` from `src/App.tsx`. Styles co-locate (`App.tsx` ↔ `App.css`); static assets in `src/assets/`.
- `src-tauri/` — Rust backend. Commands in `src-tauri/src/lib.rs`; window permissions in `src-tauri/capabilities/default.json`.
- `context/foundation/` — 10x artifacts: `prd.md`, `shape-notes.md`, `tech-stack.md`. Source of truth for product scope (over `README.md`, which is the default Tauri template).
- `context/changes/<id>/` — per-change plans, research, and implementation logs. Non-trivial work starts here.

## Build, Test, and Development Commands

- `bun install` — install JS deps.
- `bun run tauri dev` — full app with HMR (Vite + Rust shell).
- `bun run dev` — Vite only, on `http://localhost:1420`.
- `bun run build` — `tsc` then Vite bundle to `dist/`.
- `bun run tauri build` — platform installer.
- `cd src-tauri && cargo check` — fast Rust type-check.

## Coding Style & Naming Conventions

TypeScript is `strict` with `noUnusedLocals`, `noUnusedParameters`, `noFallthroughCasesInSwitch` (`tsconfig.json:18-21`). React components are default-exported `PascalCase` functions (`src/App.tsx:6`). No ESLint/Prettier/Biome config exists — add one in a follow-up change.

## Testing Guidelines

No test runner is configured. Do not drop ad-hoc test files; pick a runner (Vitest is the React/Vite-native choice) and wire it in a dedicated change.

## Commit & Pull Request Guidelines

No history yet — convention to be defined on first commit. Prefer Conventional Commits (`feat:`, `fix:`, `chore:`); each non-trivial change gets a `context/changes/<id>/` folder with a `plan.md`.

## Security & Configuration Tips

- No `.env` files are checked in. Add new secrets to `.env.local` (gitignored) and read via `import.meta.env`.
- The `opener:default` capability (`src-tauri/capabilities/default.json:8`) lets the app open external URLs — review before adding more.
