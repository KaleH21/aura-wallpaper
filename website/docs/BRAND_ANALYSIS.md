# AuraWallpaper brand audit

The Desktop shell in `src/app/App.tsx` uses a compact library with a left navigation rail, toolbar, procedural wallpaper thumbnails and a preview hero. Theme preferences support dark, light and system through typed IPC. `src/style.css` imports Tailwind and defines the actual palette. There is no separate Tailwind configuration or shared token package. The website adopts the shipped Windows icon and the same Segoe UI Variable / Segoe UI stack. The app UI also uses a Lucide aperture mark and feature icons.

| Token           | Dark    | Light   |
| --------------- | ------- | ------- |
| Background      | #101117 | #f5f4fa |
| Sidebar/surface | #15161e | #eeedf6 |
| Elevated/card   | #191b25 | #ffffff |
| Border          | #2a2c3a | #d9d5e8 |
| Foreground      | #f3f2f8 | #1a1725 |
| Muted           | #b1afc0 | #5e576d |
| Accent          | #b3a0ff | #6041af |
| On accent       | #1e153d | #ffffff |

Desktop uses 8–15px radii, restrained borders, 14px base typography and no elaborate shadow system. The website preserves the palette, rounds framed media in the same range, adds restrained media depth and sizes text and spacing for public pages. Green #49a785 and error #e97f91 come from Desktop, with accessible text variants where needed.

No screenshots were checked into the Desktop tree. The capture attempt with isolated starter data did not yield a usable native application window. The product tour accepts real captures when available. The four generated Desktop wallpapers are CC0 under the repository notices. See ASSET_LICENSES for provenance.

## Product verification

- Local import, thumbnails, favorites, history, search and grid/list views are implemented in the library and App. Rust and SQLite own local storage.
- Static wallpaper uses Windows IDesktopWallpaper. Live playback uses MPV in a native host with a static fallback. Cross-version behavior remains experimental.
- Performance exposes Eco, Balanced, Quality and Custom, manual playback controls, process CPU and memory, and battery status. The dashboard currently labels GPU and decoder readouts N/A.
- Fullscreen handling is based on monitor coverage. Game Mode is manually toggled from Performance or the tray. Eco releases playback on battery. Balanced releases after sustained coverage. Session and hardware behavior remain preview scope.
- Per-display targeting and basic playlists/day-night scheduling are implemented. Advanced schedules and independent per-display policies are planned.
- Discovery links to providers and direct HTTPS media downloads are opt-in. Catalog adapters are incomplete.
- Tauri and the root changelog identify 0.1.0. Release CI creates an unsigned NSIS artifact. Acceptance documents identify local preview binaries and require redistribution review and signing for production. No public installer, production origin, public repository URL or pricing policy is established by this checkout.
- The root license inventory does not declare a project-wide Desktop license. Website asset rights are tracked separately.
