# Third-party notices

Bemo Downloader is licensed under the GNU General Public License version 3 (GPL-3.0). See [LICENSE](LICENSE).

This file lists the outside components that the project includes, uses or downloads, with the license stated for each. The license is taken from the component's own license file or from the file header in this repository. Components that are not listed here keep the license given in their own packages (see `pnpm-lock.yaml` and `src-tauri/Cargo.lock`).

## Upstream project

Bemo Downloader is developed by Belal Mohamed and is derived from LibreGet (https://github.com/OpenSelena/libreget), an independent fork of OmniGet (https://github.com/tonhowtf/omniget) by Antonio Leandro. LibreGet is maintained by Igect (https://github.com/igect) and is licensed under GPL-3.0 (see its README at https://github.com/OpenSelena/libreget). The project owner states that OmniGet is also GPL-3.0; that was not checked against the upstream file here.

Note: the upstream copyright lines for the forked source files are not present in this repository's history. They should be added from the upstream source before the next release.

## Components

| Component | License | Where it is used | Notes |
| --- | --- | --- | --- |
| gallery-dl | GPL-2.0 (GNU GPL version 2) | Run by the app for image and gallery downloads. The Windows installer carries the official `gallery-dl_windows.exe` build as a fallback, fetched at build time and not stored in this repository. | License checked in the upstream LICENSE file: https://github.com/mikf/gallery-dl |
| yt-dlp | The Unlicense (public domain) | Downloaded by the app on first run, not bundled in the installer. | License checked in the upstream LICENSE file: https://github.com/yt-dlp/yt-dlp |
| FFmpeg and ffprobe | LGPL-2.1 or later; the pinned builds the app downloads are GPL builds, so GPL terms apply to them | Downloaded by the app on first run from the pinned release in `src-tauri/bemo-core/src/core/dependencies.rs`. | See https://ffmpeg.org/legal.html |
| cat-catch code (file headers credit xifangczy) | GPL-3.0 | `browser-extension/chrome/src/` and `browser-extension/firefox/src/`: `capture-rules.js`, `deep-search-bridge.js`, `deep-search.js`, `hls-size.js`, `media-signature.js`, `track-pairing.js`; and `src-tauri/bemo-core/src/core/media_signature.rs` | Each file keeps its copyright line. Upstream: https://github.com/xifangczy/cat-catch |
| grammers-session plugin (file headers credit the grammers project developers) | MIT OR Apache-2.0 (as stated in `src-tauri/plugins/grammers-session/Cargo.toml`) | `src-tauri/plugins/grammers-session/` | Each file keeps its copyright line. |
| Humanizer skill text | MIT License, Copyright (c) 2025 Siqi Chen | `src-tauri/bemo-core/src/core/tools/humanizer_skill.txt` | The file header states the license and source: https://github.com/blader/humanizer |
| Noto Serif Lao font | SIL Open Font License 1.1 | `static/fonts/noto-serif-lao-lao-wght-normal.woff2` | License text in `static/fonts/NotoSerifLao-OFL.txt` |
