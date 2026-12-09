# Testing

Run `scripts/test.ps1` for frontend and Rust checks. Run `scripts/desktop-test.ps1 -ToolsDirectory <tools-dir>` in an interactive session to generate a temporary clip, inspect it with FFprobe, start embedded MPV, query its video output, pause and resume, and check process cleanup. Use `scripts/smoke-installer.ps1 -Installer <setup.exe>` from a dedicated test profile for the NSIS and WebView lifecycle checks.

## Windows acceptance matrix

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
