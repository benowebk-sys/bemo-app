# Changelog

## 1.0.10

- Bemo AI: the Facebook Videos list no longer stays on "Loading posts". The whole result is read, a Facebook login wall or other page error shows the load-failed message instead of an empty account, and a read longer than 10 minutes is stopped.

## 1.0.9

- Bemo AI: Facebook share links (facebook.com/share/...) are followed one step at a time, so the real profile address is taken from the redirect. The profile name and its posts are found instead of falling back to a Facebook login page.
- Bemo AI: the share id is no longer used as a page name, and a share page that cannot be followed is skipped instead of failing the whole profile.

## 1.0.8

- Bemo AI: Facebook share links (facebook.com/share/...) are opened first, so the profile can be listed. Facebook profile lists read further back, and a profile that cannot be read now shows a clear message instead of "No posts found".
- Bemo AI: Instagram and TikTok profiles list their posts in "Choose items" again. The list follows the profile's post pages, so posts no longer come back empty.
- Updates: a banner appears at the top when a new version is ready, and the sidebar shows a dot when one is waiting. After an update, a "What's new" box shows the release notes once.

## 1.0.7

- Bemo AI: after a profile card loads, "Choose items" lists the profile's posts as a thumbnail grid (photo or video badge, caption snippet, date). Tick the posts you want, use Select all or Clear, and "Download selected" downloads only those. The Photos and Videos tabs filter the grid. Download all still works as before.
- Instagram and other profiles that need cookies: the list uses the same cookies file or browser setting as the download.
- Tools: Tesseract OCR (with English and Arabic data), LibreOffice, Everything es and fd, and KDE Connect have an Install button in the tool that needs them. Each download is checked against its SHA-256 before anything is installed, and the progress is shown.

## 1.0.6

- Tools: Tesseract OCR (with English and Arabic data), LibreOffice, Everything es and fd, and KDE Connect have an Install button in the tool that needs them. Each download is checked against its SHA-256 before anything is installed, and the progress is shown.

## 1.0.5

- Bemo AI: after a profile card loads, "Choose items" lists the profile's posts as a thumbnail grid (photo or video badge, caption snippet, date). Tick the posts you want, use Select all or Clear, and "Download selected" downloads only those. The Photos and Videos tabs filter the grid. Download all still works as before.
- Instagram and other profiles that need cookies: the list uses the same cookies file or browser setting as the download.

## 1.0.3

- Navigation: the Study and Utilities entries show the boy mascot icon like the other entries, instead of a grey tile.

## 1.0.2

- Store: plugins that have a download source show an update check and an Update button when a newer release exists.
- About: the Changelog and Project tabs are back, with Bemo Downloader content.
- Telegram uploads: a real plugin error is shown as it is, not hidden behind a generic "command not found".
- FFmpeg H.264 conversion no longer deletes the original before the new file is in place, and never overwrites a different file with the same name.
- gallery-dl is downloaded at a pinned version and its SHA-256 is checked before it is used, the same as yt-dlp and FFmpeg. The copy shipped in the installer is checked the same way.
- Audio tags: the cover thumbnail is shown for each track.
- Background removal: a Remove button for the ONNX runtime.
- Token cost tool: the count-only action and the tokenizer family list use the shared token helpers.
- External tools (OCR, Word/PDF, Whisper, file search, KDE Connect, Spicetify): a short note in English and Arabic says what the app downloads and what you install yourself.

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
