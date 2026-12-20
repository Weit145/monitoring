# monitoring

A minimal Linux system tray monitor: CPU, RAM, network and disk usage at a glance.

It lives in your system tray as a tiny live sparkline (mini graph) of recent load history, sampled once per second and redrawn every couple of seconds. Click the icon to see the current metrics in a menu.

## Features

- **CPU usage** — global CPU load in percent.
- **RAM usage** — used / total memory.
- **Network** — current download and upload rates (all interfaces combined).
- **Disk** — free space on `/` (falls back to the first detected disk).
- **Live sparkline tray icon** — a minimalist mini graph of the last 12 load samples. The line is colored by the current load: green below 60%, amber from 60% to 85%, red above 85%. Load is the maximum of CPU and memory usage.
- **Metrics in the tray menu** — CPU, RAM, Net and Disk at a glance by clicking the icon (a hover tooltip is also set for cross-platform use, but is usually not shown on Linux).
- **Quit** — exit cleanly from the tray menu.

## Requirements

Linux with a system tray (X11 or a Wayland compositor supporting the StatusNotifier/AppIndicator protocol).

- Rust toolchain (stable, edition 2024)
- GTK 3 development libraries
- AppIndicator development libraries

On Ubuntu / Debian:

```bash
sudo apt install libgtk-3-dev libayatana-appindicator3-dev
```

On GNOME, install the [AppIndicator and KStatusNotifierItem Support](https://extensions.gnome.org/extension/615/appindicator-support/) extension to see tray icons.

## Build & run

```bash
cargo build --release
./target/release/monitoring
```

Or run directly from source:

```bash
cargo run
```

## Add to Ubuntu Dock

Install the app icon and a desktop launcher, and pin it to the dock on the left:

```bash
./scripts/install-dock.sh
```

The script builds the release binary if needed, installs `assets/monitoring.svg` into the user icon theme, creates `~/.local/share/applications/monitoring.desktop`, and adds it to GNOME's favorite apps. Clicking the dock icon starts the app; launching it again while it is already running is ignored.

## Usage

- The tray icon appears in your panel as a live sparkline of recent load on a rounded badge; samples are collected once per second and the icon is redrawn about every two seconds to avoid needless tray churn.
- **Click the icon** to open the menu with current CPU, RAM, network and disk metrics.
- Choose **Quit** in the menu to exit.
- On Linux (StatusNotifier/AppIndicator), the hover tooltip is usually not displayed; the code sets it for cross-platform use, but here the metrics (CPU, RAM, Net, Disk) are available in the menu by clicking the icon.
- The sparkline line color reflects current load (max of CPU and memory usage): green < 60%, amber 60–85%, red > 85%.

## Project structure

```
src/
├── main.rs     # entry point
├── app.rs      # GTK/glib event loop, 1s refresh timer, tray lifecycle, single-instance lock
├── metrics.rs  # sysinfo collector and metric snapshot
├── format.rs   # byte, rate and percent formatting
├── icon.rs     # renders the sparkline tray icon as RGBA pixels
└── tray.rs     # tray menu: metric rows and Quit item
assets/
└── monitoring.svg   # app icon for the desktop launcher / dock
scripts/
└── install-dock.sh  # installs the launcher and pins it to Ubuntu Dock
```

## Tech stack

- [Rust](https://www.rust-lang.org/)
- [sysinfo](https://crates.io/crates/sysinfo) — CPU, memory, network and disk metrics
- [tray-icon](https://crates.io/crates/tray-icon) — system tray icon
- [muda](https://crates.io/crates/muda) — native menu
- [gtk](https://crates.io/crates/gtk) / [glib](https://crates.io/crates/glib) — event loop and Linux integration

## License

[MIT](LICENSE) © 2026 Weit145
