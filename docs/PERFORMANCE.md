# Performance

## Offline music debug smoke test

Windows 10 Home build 19045 on an Intel Core i5-1135G7 ran the x64 GNU debug build with embedded UI assets and a local WAV fixture at volume zero. Each row reports the range from three smoke runs after closing both the main window and the mini player. Working-set sums can count shared pages more than once.

| State | Core working set | MPV working set | Combined working set | Combined private memory |
| --- | ---: | ---: | ---: | ---: |
| Audio playing in the background | 44.20–51.16 MiB | 40.73–41.54 MiB | 85.27–92.70 MiB | 54.76–60.20 MiB |
| Audio stopped | 42.64–46.76 MiB | Process exited | 42.64–46.76 MiB | 8.42–13.30 MiB |

CPU averages, dual wallpaper/audio playback and the cost of the open mini player still need a sustained measurement on an optimized Windows release build. See [the local music plan](../plan/LOCAL_MUSIC_PLAN.md).

## Windows preview measurements

Measured the optimized x64 NSIS build on Windows build 26300.0 with an Intel Core i3-12100F (8 logical processors), NVIDIA GeForce GT 1030 driver 32.0.15.6094 and WebView2 158.0.4370.61. Each phase used five snapshots approximately one second apart. CPU averages exclude the first snapshot, which has no previous sample. Working-set sums can count shared pages more than once. Private memory helps interpret the difference.

| Phase | Processes | Mean working set | Mean private memory | Mean total CPU |
| --- | ---: | ---: | ---: | ---: |
| Started in tray | 1 | 26.52 MiB | 3.53 MiB | 0.00% |
| Management window open | 7 | 347.02 MiB | 183.64 MiB | 1.16% |
| Management window closed again | 1 | 39.03 MiB | 6.30 MiB | 0.00% |

The raw baseline samples are `.tooling/benchmark-base-tray.csv`, `.tooling/benchmark-base-open.csv` and `.tooling/benchmark-base-reclosed.csv`. The tray and reclosed samples each contained only the AuraWallpaper core. The open sample includes the WebView2 processes and the startup activity of the management window. These are short local measurements, and the open-window figures show the cost of the WebView.

## Pending benchmarks

The refreshed desktop interface still needs a before-and-after measurement in packaged WebView2. Use the same wallpaper library and measure time to the first usable grid, time to the detail preview, and process-tree memory while scrolling. The browser layout check used fixture data and produced no WebView2 resource measurements.

The startup screen waits at most 1.2 seconds for the initial IPC calls. That value is the handoff limit. Measure startup and animation costs separately in packaged WebView2.

The WorkerW integration test verifies a generated 640×360 H.264 clip and process cleanup. It does not measure 1080p hardware decoding, GPU utilization, integrated-GPU behavior, gaming impact, sleep recovery or long-running leaks. Run `scripts/benchmark.ps1` against the application process during those scenarios. Initial targets are 15–40 MB idle for the core, 50–150 MB for core plus one 1080p player, and under 3% CPU for H.264 with hardware decoding on suitable hardware.

## Automatic variants on Windows

Balanced uses up to 1920×1080 at 24 fps and Eco up to 1280×720 at 15 fps. When MPV reports software decoding, Balanced uses up to 1280×720 at 24 fps and Eco up to 960×540 at 15 fps. FFmpeg preserves the input aspect ratio. Balanced and Eco cap MPV's demuxer read-ahead buffer at 8 MiB. That setting covers compressed packets. The decoder and renderer have separate allocations.

Measured six snapshots about a second apart with the management window closed on the same Windows 26300 and GeForce GT 1030 system. The previous Eco build played the 3440×1440 H.264 source at 60 fps. The new Eco build prepared and played a 1280×536 variant at 15 fps. MPV reported D3D11VA and its playback position advanced. Encoding finished before the new playback measurements.

| Metric | Previous Eco | Automatic Eco |
| --- | ---: | ---: |
| Core + MPV working set | 195.12 MiB | 151.65 MiB |
| MPV working set | 151.25 MiB | 131.69 MiB |
| MPV private bytes | 512.80 MiB | 198.15 MiB |
| MPV CPU | 2.06% | 0.46% |

The earlier core process had previously opened its management window. The new core started directly in the tray, so MPV's separate measurements are the cleaner comparison. Hardware, codec and driver can change the results. A low-end integrated GPU and software-only playback still need performance measurement.

Clippy and the Rust and frontend suites passed. The native WorkerW test verified decoder reporting. The FFmpeg integration test inspected the actual Balanced, Eco and 540p outputs and checked cancellation before encoding.

Website asset sizes and web audit status are tracked in the [website performance report](../website/docs/PERFORMANCE.md).

## Windows 1.0.1 measurement plan

Use the same local wallpaper and displays to compare MPV working set, private bytes and CPU across Eco, Balanced, Quality and Custom. Wait for encoding to finish, verify the playback position advances, and record whether MPV reports hardware decoding. Sample during a profile transition separately because background encoding has its own temporary cost. Measure the WebView with Details open and again after closing it. This release has no new interactive Windows RAM measurements yet.
