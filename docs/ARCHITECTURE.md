# Architecture

AuraWallpaper targets Windows 10 and 11 x64. Tauri hosts the React management window and the persistent tray. Rust owns SQLite, input validation, file storage, Windows integration and media processes. The UI uses typed IPC and a scoped asset protocol for generated thumbnails and previews. SQLite stores metadata under the application data directory.

The management window uses shared responsive layout and theme styles. Discovery, playlists, performance, and wallpaper details are loaded on demand. The library retains its displayed results during a filter request and uses paged IPC responses. The detail dialog shows the cached thumbnail while Rust creates or loads a muted H.264 preview of up to 10 seconds at 640×360 and 15 fps. Closing the dialog unloads the preview.

The Overview introduces the current release and links directly to the local music library, mini player and YouTube source. The highlights are static text and use the packaged application version.

Startup reuses the bundled app icon while the preferences request and the first library request settle. The workspace replaces the startup screen after at most 1.2 seconds of waiting, so a slow request can finish in the existing page state. The animation runs in CSS and follows the system reduced-motion preference. Settings is loaded on demand.

Static wallpaper uses IDesktopWallpaper. A live session owns a native child surface and MPV process. Probe Explorer topology before embedding, and apply a static frame if the topology or decoder fails. Keep optional network work isolated from startup. Pause policies are separate from a user's chosen wallpaper so that a temporary interruption can be reversed.

WorkerW selection checks Explorer ownership and client bounds for the target monitor. Fullscreen detection excludes AuraWallpaper's own windows.

The lock screen action resolves the library item's existing JPEG variant and passes it to Windows using `LockScreen.SetImageFileAsync` on a blocking Rust worker. The per-user Windows lock screen owns the resulting image. Live wallpapers supply the still frame created during import.

A small native window receives power, session and display changes while the main window is closed. Closing the management window destroys its WebView and retains the tray engine. The explicit exit command stops playback and releases native resources. The Rust event loop owns MPV hosts and releases them when the desktop is unavailable. Foreground coverage and player liveness are sampled while live playback is configured.

Local music uses a separate Rust worker with a bounded command channel and one audio-only MPV child. The worker owns the queue, process and IPC pipe. Closing the main or mini player window destroys its own WebView while the worker keeps playing. The native tray and Windows System Media Transport Controls send commands to the same worker. SMTC attaches to the persistent system-events window. React subscribes to revisioned playback snapshots and lightweight position events. The track library is paged in SQLite and references original files. The asset protocol serves only generated music covers from a scoped cache.

YouTube is an on-demand view in Music. Rust canonicalizes links from supported YouTube hosts and stores their IDs and optional labels. The app CSP allows the official YouTube embed paths in an iframe. WebView2 adds the app identifier as a `Referer` header only to YouTube embed document requests. The iframe is removed when users leave the view, the app loses focus or the player scrolls out of view. The saved link opens in the default browser as a fallback. [YouTube embed requirements](https://developers.google.com/youtube/terms/required-minimum-functionality)

All four profiles resolve playback sources against their configured limits. One background encoder creates and caches missing desktop variants. An active session keeps its current video while the replacement is prepared. A new session uses the static fallback until it has a suitable source. MPV uses D3D11VA when available, limits packet buffering and software decoder threads, and skips audio tracks. A short IPC probe checks the decoder and reduces the Eco and Balanced targets for software decoding. The engine cancels automatic encoding when there is no active request for the variant. Eco continues playback on battery and releases the player during fullscreen coverage.

Windows integration must be verified on a real desktop session before release. See [Tauri](https://v2.tauri.app/), [MPV](https://mpv.io/manual/stable/), [FFmpeg](https://ffmpeg.org/documentation.html), and [Win32](https://learn.microsoft.com/en-us/windows/win32/).

The Windows release build downloads checksum-pinned MPV, FFmpeg and FFprobe and bundles them in the executable-relative `tools` directory. The website distributes the NSIS installer in a ZIP with an `app` directory. Tauri Updater uses the signed NSIS installer directly. Static wallpaper generation and media tool setup at install time work offline.

The [website](../website/docs/ARCHITECTURE.md) is an independent Astro SSG project in this repository. The Desktop and website builds own separate dependency and test scopes. Website release metadata is verified at build time.

Signed release builds check for updates through Rust and Tauri Updater after the management window opens. The toolbar bell shows when an update is available and opens the same check and install controls used by Settings. Both surfaces share one frontend update state and one startup check. Update packages travel over HTTPS and must carry a signature bound to the announced version. The static GitHub Releases manifest lets the website and update feed deploy independently.
