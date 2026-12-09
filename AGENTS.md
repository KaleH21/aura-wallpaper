# Repository Guidelines

Read [the architecture](docs/ARCHITECTURE.md) and [the roadmap](docs/ROADMAP.md) before editing. Preserve working behavior and the documented architecture. Record justified changes to architecture or scope. Keep one implementation per responsibility, use real integrations, and keep secrets and machine-specific absolute paths out of source. Resolve compiler errors and test failures before closing a milestone.

## Frontend

Use strict TypeScript and avoid `any`. Organize reusable, accessible components by feature. Lazy-load expensive views and media, limit avoidable re-renders, and release listeners, timers, and subscriptions. Keep system access behind typed Tauri commands.

## Rust and Windows

Prefer safe Rust, typed errors, and `Result`. Avoid panics, `unwrap`, and `expect` in production paths. Isolate and explain unsafe Win32 operations. Move blocking work off the UI thread. Own native handles and child processes explicitly. Bound queues, limit allocations in hot paths, and clean up during shutdown.

## Performance

Release the WebView when the window closes and release the media process when playback stops. Prefer Windows events to frequent polling. Page the library and load media on demand. Bound retry attempts. Render wallpaper through the native video engine and measure resource costs before adding UI effects.

## Verification and Documentation

Test critical features and add regression tests for fixes where feasible. Run formatting checks, lint, type checking, and tests for each milestone. Record what actually ran. Update the roadmap and changelog, record architectural and technical changes in their respective documents, and record measured benchmarks in [the performance report](docs/PERFORMANCE.md). Mark a milestone complete after verifying its acceptance criteria.
