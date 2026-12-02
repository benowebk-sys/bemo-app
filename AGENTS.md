# Bemo Downloader Agent Instructions

This file is the working reference for AI agents in this repository. Bemo Downloader is a private desktop app by Belal Mohamed (belalmohamedyousry@gmail.com).

---

## 1. Project Architecture

- **Desktop Framework**: Tauri v2 (`src-tauri/`) with the Rust toolchain pinned in `rust-toolchain.toml`.
- **Frontend**: SvelteKit / Svelte 5 (`src/`) powered by Vite.
- **Rust workspace**: `src-tauri/` with `bemo-core`, `bemo-plugin-sdk`, `bemo-cli` and the plugins in `src-tauri/plugins/` (`convert`, `telegram`, `courses`, `grammers-session`).
- **Store**: plugin list bundled locally in `src-tauri/store/registry.json`. The address is one constant, `STORE_REGISTRY_URL`, in `src-tauri/src/commands/plugins.rs`.
- **Companion Browser Extension**: `browser-extension/chrome/` and `browser-extension/firefox/`.

---

## 2. Local Checks

Run these before finishing a change:

- `pnpm test`: Vitest suite (must pass).
- `pnpm check`: svelte-check.
- `pnpm check:i18n`: translation keys must match `en.json`. Run `pnpm generate:i18n-keys` after editing any locale file.
- `pnpm fmt:rs`: formats the Rust workspace (`cargo fmt`). The hooks in `.githooks/` run it automatically.
- `pnpm lint:ui <target>`: required when changing Svelte routes, UI components or stylesheets. See `.agents/skills/ui-lint/SKILL.md`.

---

## 3. Notes

- Keep third-party attributions (tool and library licences, copyright headers in vendored files) as they are.
- Do not add links or credits for other developers or projects to the app UI.
- Version bump: `pnpm version:set <major|minor|patch|X.Y.Z>`.

---

## Agent skills

### Video datasets from the CLI

`bemo-downloader search` + `bemo-downloader archive` build a resumable local video archive (search terms, filters, size cap). See `.agents/skills/video-archive/SKILL.md`.

---

## Local Overrides & Session Protocol

If present, private developer environment overrides, local notes, or personal tool paths are read from `AGENTS.local.md` (git-ignored).
All agents and subagents must strictly adhere to the pre-task retrieval and post-task writeback protocols specified in `AGENTS.local.md` before concluding any task.
