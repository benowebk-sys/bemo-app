# Bemo Downloader

Bemo Downloader is a Windows desktop downloader and media toolbox, built with Tauri v2 (Rust) and SvelteKit.

It downloads video, audio, images, documents and course material from supported sites, keeps a history of what you grabbed, and can be extended with plugins from the built-in Store. Bemo AI is the assistant inside the app.

Developer: Belal Mohamed

License: GPL-3.0. See [LICENSE](LICENSE). Third-party components and their licenses are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Bemo Downloader is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License version 3, as published by the Free Software Foundation. It comes with no warranty. See the LICENSE file for the full text.

## Credits

- Bemo Downloader is developed by Belal Mohamed.
- Bemo Downloader is derived from LibreGet (https://github.com/OpenSelena/libreget), an independent fork of OmniGet (https://github.com/tonhowtf/omniget) by Antonio Leandro. LibreGet is maintained by Igect (https://github.com/igect). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for the upstream notice.

## Stack

- Tauri v2 (Rust backend)
- SvelteKit with Svelte 5 (frontend)
- Vite, Vitest and svelte-check
- yt-dlp and ffmpeg are used as third-party tools and are not bundled as part of this project's code

## Development

Requirements: Node.js, pnpm, Rust (toolchain pinned in `rust-toolchain.toml`) and the Tauri v2 system prerequisites for Windows.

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

## How to ship an update

Installed copies check for a newer version on startup and from About → Updates. To ship one:

1. Bump the version: `node scripts/bump-version.js patch` (or `minor`), then commit the four version files it changes.
2. Push to `main`.
3. Wait for the **Windows installer** workflow to turn green. It signs the installer and keeps the two update files (`Bemo-Downloader-setup.exe` and `latest.json`) in the run's artifact `bemo-downloader-release-files`.
4. Copy both files to the root of the public repo `benowebk-sys/bemo-releases` on `main`, replacing the old ones, and commit (no force push). The app reads `https://raw.githubusercontent.com/benowebk-sys/bemo-releases/main/latest.json`, so the update is offered as soon as that push lands. The workflow cannot write to that repo.

The signing key lives in the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Keep the private key out of the repository. If it is lost, the public key in `src-tauri/tauri.conf.json` must be replaced, and every installed copy must be reinstalled by hand once.

## Store

The Store lists plugins from a bundled snapshot (`src-tauri/store/registry.json`). The registry address is set in one constant, `STORE_REGISTRY_URL`, in `src-tauri/src/commands/plugins.rs`.

## Third-party software

See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for the full list.

- gallery-dl, licensed under GPL-2.0 (https://github.com/mikf/gallery-dl). The Windows installer carries the official `gallery-dl_windows.exe` build from https://github.com/gdl-org/builds as a fallback. The app uses it when the download of the latest version fails. The file is fetched by the installer workflow at build time and is not stored in the repository.

## Project layout

- `src/` - SvelteKit frontend and translations (`src/lib/i18n`)
- `src-tauri/` - Tauri app, Rust workspace (`bemo-core`, `bemo-plugin-sdk`, `bemo-cli`) and plugins
- `browser-extension/` - Chrome and Firefox helper extensions
- `scripts/` - build, i18n and maintenance scripts
