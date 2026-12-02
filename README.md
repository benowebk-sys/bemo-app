# Bemo Downloader

Bemo Downloader is a desktop downloader and media toolbox for Windows, macOS and Linux, built with Tauri v2 (Rust) and SvelteKit.

It downloads video, audio, images, documents and course material from supported sites, keeps a history of what you grabbed, and can be extended with plugins from the built-in Store. Bemo AI is the assistant inside the app.

Developer: Belal Mohamed (belalmohamedyousry@gmail.com)

This is a private project for personal use. It is not published or licensed for redistribution.

## Stack

- Tauri v2 (Rust backend)
- SvelteKit with Svelte 5 (frontend)
- Vite, Vitest and svelte-check
- yt-dlp and ffmpeg are used as third-party tools and are not bundled as part of this project's code

## Development

Requirements: Node.js, pnpm, Rust (toolchain pinned in `rust-toolchain.toml`) and the Tauri v2 system prerequisites for your OS.

```bash
pnpm install
pnpm tauri dev
```

Common checks:

```bash
pnpm test              # unit tests
pnpm check             # svelte-check
pnpm check:i18n        # translation keys
pnpm build             # production frontend build
pnpm check:fmt         # rustfmt check
```

## Store

The Store lists plugins from a bundled snapshot (`src-tauri/store/registry.json`). The registry address is set in one constant, `STORE_REGISTRY_URL`, in `src-tauri/src/commands/plugins.rs`.

## Project layout

- `src/` - SvelteKit frontend and translations (`src/lib/i18n`)
- `src-tauri/` - Tauri app, Rust workspace (`bemo-core`, `bemo-plugin-sdk`, `bemo-cli`) and plugins
- `browser-extension/` - Chrome and Firefox helper extensions
- `scripts/` - build, i18n and maintenance scripts
