# Changelog

## 1.0.2

- Store: plugins that have a download source show an update check and an Update button when a newer release exists.
- About: the Changelog and Project tabs are back, with Bemo Downloader content.
- Telegram uploads: a real plugin error is shown as it is, not hidden behind a generic "command not found".
- FFmpeg H.264 conversion no longer deletes the original before the new file is in place, and never overwrites a different file with the same name.
- gallery-dl is downloaded at a pinned version and its SHA-256 is checked before it is used, the same as yt-dlp and FFmpeg. The copy shipped in the installer is checked the same way.

## 1.0.1

- In-app update check in About, reading the public release feed.
- Updater reads the latest signed release; release files are published per version.
- TikTok: fixed downloads that played without picture; HEVC re-encode goes through the right step; clearer merge error.
- Managed tool downloads are more resilient; the gallery-dl fallback is bundled with the installer.
- Larger icons across the app and a shared icon size scale.
- Arabic: fixed the RTL switch knob, the search icon, the sidebar tooltip and physical CSS; added the missing translations.

## Earlier work (1.0.0 and before)

- Installer workflow with bundled yt-dlp; FFmpeg downloaded on first use in every feature that needs it.
- Tool commands registered for the interface; database vacuum command; Bemo AI dependency command.
- Windows-only project: the build runs on Windows.
- Bemo look: new app icon, boy mascot icons, About page, Arabic (ar) translation with right-to-left layout, English and Arabic installer.
- Store: plugins from the Store registry, installed from their release archives.
