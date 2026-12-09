# Roadmap

- [x] Create contributor and architecture docs and lock dependencies.
- [x] Compile the Tauri desktop shell and verify tray startup and single-instance launch.
- [x] Refresh the desktop interface and verify library loading, retry, and responsive layouts with frontend tests and browser checks.
- [x] Rework Playlists, Downloads, Performance, and Settings, and verify the startup logo and its timed handoff to the workspace.
- [ ] Verify the refreshed interface in packaged WebView2 and compare library load time, detail preview latency, and memory while scrolling with the previous build.
- [ ] Verify actual static apply and restore across Windows versions. Static import, thumbnails, history and deduplication have automated coverage.
- [x] Verify the native WorkerW proof of concept with MPV and a generated video on Windows build 26300.
- [x] Verify automatic Eco playback on Windows and validate Balanced, Eco and 540p output through FFmpeg.
- [ ] Measure software-decoder adaptation and RAM on low-end hardware.
- [ ] Verify Explorer restart, battery, fullscreen, display topology and session notifications under interactive workloads.
- [ ] Finish optimization cancellation and hardware-encoder selection.
- [ ] Finish catalog adapters, download controls and bulk library operations.
- [ ] Finish advanced playlist schedules and per-display policy controls.
- [ ] Verify Windows 10, Windows 11 and integrated-GPU acceptance. Complete prolonged stability and live playback benchmarks.
- [x] Produce and smoke-test unsigned x64 NSIS previews with and without media tools. Verify installation, removal, packaged binaries and the WebView2 close lifecycle.
- [ ] Complete redistribution review and code signing for a production release.
- [ ] Set up signed Tauri updater artifacts and an HTTPS release manifest. Verify upgrades from the first updater-enabled version.
- [ ] Verify and publish the independent static product website. See the [website roadmap](../website/docs/ROADMAP.md).
