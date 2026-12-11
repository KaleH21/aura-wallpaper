# Testing

## Lock screen picture

ESLint, TypeScript, the Vite production build and all 16 Vitest tests passed. The two new cases verify that the Details dialog sends static images and live wallpaper IDs to the lock screen command and leaves desktop wallpaper selection alone. Rust formatting, Clippy for all targets and 12 Rust tests passed with the Windows x64 toolchain. The three opt-in native media tests were skipped.

The packaged Windows 10 and 11 lock screen checks remain in the roadmap.

## AuraWallpaper 1.0.3 release

ESLint, TypeScript, 14 Vitest tests, Vite, Rust formatting, Clippy and 12 Rust unit tests passed. The new regression test opens the YouTube source directly from the release highlights on Overview.

Windows CI passed for the release source. The separate MPV integration test replayed the MP3, FLAC and WAV fixtures against 1.0.3.

The signed Windows workflow attached the 73,817,152-byte ZIP. Its SHA-256 is `7e8a91ea2b5f94d0e8ad76e7673131782e43780a77826996aa449a22a3d4fdbd`. The ZIP contains the same NSIS executable as the updater asset. The production updater key verified the executable and signed filename. The executable inside the NSIS payload is x64 and carries version 1.0.3. Its payload includes MPV, FFmpeg and FFprobe.

The extracted executable started in an isolated Windows 10 profile. WebView2 displayed the Overview release highlights and followed the YouTube shortcut. The packaged app opened its music database and registered the YouTube WebView2 adapter. The installer has an updater signature and its Windows Authenticode status is `NotSigned`.

## YouTube links

ESLint, TypeScript, 13 Vitest tests, the Vite production build, Rust formatting, Clippy and 12 Rust unit tests passed. Regression tests verify link validation, loading the player only after selection, detaching it on focus loss and offering the browser fallback.

An isolated Windows 10 WebView2 smoke test saved a video and playlist, reloaded the view, and read both records back. The official sample video rendered the YouTube player and Play control. The embed document returned HTTP 200 with the test application's HTTPS identifier in `Referer`. Switching back to local music removed the iframe. Playback across playlist entries and the Windows 10/11 release installers remain in the acceptance checklist.

## Offline music

ESLint, TypeScript, 11 Vitest tests, the Vite production build, Rust formatting, Clippy and 10 Rust unit tests passed. The additional MPV integration test migrated a v2 database, imported tagged MP3, FLAC and WAV fixtures with Unicode paths, checked duplicate handling and confirmed that each format advanced through the pinned MPV build. It also verified that dropping each audio session terminated the child process and that removing a track kept its source file.

An isolated Windows 10 Home build 19045 smoke test used a debug executable with embedded Vite assets and the pinned media tools. WebView2 rendered the music library and mini player. The music commands created and renamed a playlist, added a track, and verified that deleting the playlist kept the track in the library. Both windows closed while the same MPV process kept playing. Windows found the Aura SMTC session and accepted Pause and Play with the windows closed. Reopening Aura recovered the running session, and Stop terminated MPV. Repeat on the release installers for Windows 10 and Windows 11, including a tray click-through, media keys, sleep and audio device changes.

The FFmpeg profile integration test passed. The optional native WorkerW test returned `DesktopUnavailable` on the same Windows 10 desktop in both the music build and an isolated build of the original `HEAD`. WorkerW acceptance remains tracked separately in the roadmap.

## Recent releases

AuraWallpaper 1.0.2 passed ESLint, TypeScript, ten frontend tests, Vite, Rust formatting, Clippy and the Windows CI test suite. The signed Windows release workflow built and packaged the x64 installer successfully. The public 73,640,816-byte ZIP matched its SHA-256, and the public update feed returned the verified 1.0.2 installer URL and signature.

The update bell passed ESLint, TypeScript, all ten frontend tests and the Vite production build. Its regression test verifies one automatic check, the available version in the bell and dialog, and installation only after the user selects it. The test uses mocked desktop commands.

Windows CI passed ESLint, TypeScript, nine frontend tests, Vite, Rust formatting, Clippy and the Rust test suite for 1.0.1. The preview regression test covers opening Details, respecting reduced motion, and unloading the video when Details closes. The bundled FFmpeg encoded a 12-second test source into a muted 596,988-byte H.264 preview at 640×360 and 15 fps. FFprobe reported a duration of 10 seconds. Interactive Windows playback and memory acceptance remain on the roadmap.

The 1.0.1 Windows release workflow built the installer, signed its updater artifact, and attached the verified ZIP. Draft asset URLs required repair before publication. The corrected manifest was compared with the attached signature, verified against the final tagged URL, and published using the original build.

The 1.0.0 release changes passed desktop ESLint, TypeScript, eight frontend tests, Vite build, Rust formatting, Clippy, seven Rust unit tests and the FFmpeg profile integration test. The staged FFmpeg encoded an H.264 clip, FFprobe read its 320×180 video stream, and MPV decoded a frame.

The local Windows GNU x64 NSIS installer was extracted and its app version, updater configuration and media tool hashes were verified. The extracted executable started its tray and created a library in an isolated directory. The download ZIP preserved the installer's SHA-256. A full installer and desktop playback smoke test on a clean Windows profile remains open.

Run `scripts/test.ps1` for frontend and Rust checks. Run `scripts/desktop-test.ps1 -ToolsDirectory <tools-dir>` in an interactive session to generate a temporary clip, inspect it with FFprobe, start embedded MPV, query its video output, pause and resume, and check process cleanup. Use `scripts/smoke-installer.ps1 -Installer <setup.exe>` from a dedicated test profile for the NSIS and WebView lifecycle checks.

## Desktop interface refresh

ESLint, TypeScript, the Vite production build, Vitest (four tests), and the Rust formatting check passed. Vitest covers featured apply, Favorites filtering, retry after a library error, and keeping cards visible while a filter loads.

Headless Chrome checked the production UI with fixture IPC responses at viewport widths of 1260, 760, and 600 pixels. The Vietnamese interface was checked in dark and light themes. Checks covered the overview, grid and list layouts, details dialog and its apply feedback, discovery, downloads, playlists, performance, settings, and about. Packaged WebView2 and live Windows integration remain in the acceptance matrix below.

The local `AuraWallpaper_0.1.0_x64-ui-setup.exe` was built as an unsigned NSIS installer with the staged media tools. The executable was confirmed to contain the current frontend asset keys, and the extracted installer payload matched the SHA-256 hashes of the built executable and staged media files. The running AuraWallpaper session was left open, so this build did not run the install and uninstall smoke test.

## Startup and layout update

ESLint, TypeScript, the production build, Vitest (six tests), and the Rust formatting check passed. The startup tests verify the handoff after the first library response and the handoff when a request remains pending. Headless Chrome checked the revised layouts at 1260, 760, and 600 pixels, switched between the playlist editor and schedule, applied the light theme, and verified that reduced motion disables the startup spinner. Browser tests used fixture IPC responses.

The unsigned Windows x64 installer `AuraWallpaper_0.1.0_x64-layout-startup-setup.exe` contains the current logo and updated frontend chunks. The extracted executable and media payload matched their source hashes. The existing app session stayed open, so install, uninstall, and native WebView2 launch were outside this check.

## Windows acceptance matrix

For 0.1.2, the media setup script downloaded the pinned upstream archives to an isolated directory and verified their SHA-256 values. The extracted FFprobe inspected the H.264 fixture and MPV decoded a frame. The seven Rust unit tests include offline sample repair with favorites preserved.

The public 0.1.2 release manifest and installer were fetched without GitHub authentication. The installer passed Minisign verification against the release public key, and its signed version matched the manifest. The website build and the 61-route link audit passed with the same installer staged for download.

The 0.1.2 base package executable showed four static sample thumbnails in WebView2 for a fresh isolated library without media tools. After removing one sample's PNG, thumbnail and fallback JPEG, a second launch regenerated all three files and kept the favorite. The packaged setup script installed MPV, FFmpeg and FFprobe in the expected tools folder. Rust formatting, Clippy, seven unit tests, and the explicit WorkerW playback and FFmpeg profile tests passed. Frontend lint, typecheck and eight Vitest tests passed.

On Windows build 26300, the 0.1.1 native WorkerW test passed on the Explorer desktop with the MPV tools extracted from the 0.1.0 media installer. It verified video output, pause, resume, and player cleanup. The bounded FFmpeg variant test, six Rust unit tests and six frontend tests also passed.

For the 0.1.2 updater, the Rust and frontend suites passed. Frontend tests exercise automatic checks, explicit installation, and retry after the feed changes. A local Windows x64 NSIS bundle generated an updater signature bound to version 0.1.2 using a temporary key. An upgrade against the production feed still needs verification.

Repeat these cases on Windows 10 and Windows 11 x64 with an integrated GPU and a two-display setup.

| Scenario | Verify |
| --- | --- |
| Static media | Import each supported image format, apply all scaling modes and restore the previous image. Select each display and verify its assignment. |
| Live media | Import MP4, WebM, MKV, MOV and GIF. Apply, pause, resume and stop. Keep icons, Start, taskbar, Windows+D and desktop context menus interactive. Check the Alt+Tab list. |
| Explorer recovery | Use the test machine's Explorer restart action. Check bounded recovery or static fallback. Terminate the test MPV instance and check recovery and cleanup. |
| Power and displays | Lock and unlock, switch AC and battery, sleep and resume, disconnect the secondary display and rotate an attached display. |
| Game mode | Start a fullscreen game, toggle game mode and confirm the configured player release behavior along with decoded video activity. |
| Background lifecycle | Enable autostart and sign in again. Open and close the management UI. Exit through the tray and check the entire process tree for remaining children. |
| Offline and downloads | Start offline, import local media and apply a saved image. Use a permitted direct HTTPS asset and verify cancel, retry, resume and duplicate detection. |
| Installation | Install as a standard user, verify Start entry and uninstall. Record WebView2 behavior on a clean machine. |

Record the test environment, observed result and any optional unavailable telemetry.
