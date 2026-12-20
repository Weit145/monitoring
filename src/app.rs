use std::collections::VecDeque;
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

use anyhow::Context;
use glib::ControlFlow;
use muda::MenuEvent;
use tray_icon::{Icon, TrayIconBuilder};

use crate::format;
use crate::icon::{HISTORY_LEN, icon_rgba};
use crate::metrics::{Collector, Snapshot};
use crate::tray;

pub fn run() -> anyhow::Result<()> {
    // The app has no window, so clicking the dock launcher again when it is
    // already running would add a second tray icon. Keep only one instance.
    let Some(_instance_lock) = acquire_instance_lock()? else {
        return Ok(());
    };

    gtk::init()
        .context("failed to initialize GTK; is a display available (DISPLAY / WAYLAND_DISPLAY)?")?;

    let mut collector = Collector::new();
    let snapshot = collector.refresh();
    let tooltip = format::tooltip(&snapshot);

    let menu = tray::build()?;

    let initial_load = load_fraction(&snapshot);
    let mut history: VecDeque<f32> = std::iter::repeat_n(initial_load, HISTORY_LEN).collect();
    let (rgba, width, height) = icon_rgba(history.make_contiguous());
    let icon =
        Icon::from_rgba(rgba.clone(), width, height).context("failed to create tray icon image")?;

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu.menu.clone()))
        .with_icon(icon)
        .with_tooltip(&tooltip)
        .build()
        .context("failed to create system tray icon")?;

    tray::update(&menu, &snapshot, &tooltip);

    let menu_for_tick = menu.clone();
    let tray_for_tick = tray.clone();
    let mut last_icon = Some(rgba);
    let mut icon_ticks: u32 = 0;

    glib::timeout_add_seconds_local(1, move || {
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if menu_for_tick.is_quit(&event.id) {
                gtk::main_quit();
                return ControlFlow::Break;
            }
        }

        let snapshot = collector.refresh();
        let tooltip = format::tooltip(&snapshot);
        tray::update(&menu_for_tick, &snapshot, &tooltip);

        if let Err(err) = tray_for_tick.set_tooltip(Some(&tooltip)) {
            eprintln!("warning: failed to update tray tooltip: {err}");
        }

        push_history(&mut history, load_fraction(&snapshot));

        // tray-icon recreates its temporary icon file on every set_icon call on
        // Linux, so redraw the sparkline at most once every two ticks.
        icon_ticks += 1;
        if icon_ticks >= 2 {
            icon_ticks = 0;
            let (rgba, width, height) = icon_rgba(history.make_contiguous());
            if last_icon.as_deref() != Some(rgba.as_slice()) {
                match Icon::from_rgba(rgba.clone(), width, height) {
                    Ok(icon) => {
                        if let Err(err) = tray_for_tick.set_icon(Some(icon)) {
                            eprintln!("warning: failed to update tray icon: {err}");
                        } else {
                            last_icon = Some(rgba);
                        }
                    }
                    Err(err) => eprintln!("warning: failed to create tray icon image: {err}"),
                }
            }
        }

        ControlFlow::Continue
    });

    gtk::main();
    Ok(())
}

fn acquire_instance_lock() -> anyhow::Result<Option<File>> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    acquire_lock_at(&dir.join("monitoring.lock"))
}

fn acquire_lock_at(path: &Path) -> anyhow::Result<Option<File>> {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)
        .with_context(|| format!("failed to open lock file {}", path.display()))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(err)) => {
            Err(err).with_context(|| format!("failed to lock {}", path.display()))
        }
    }
}

fn push_history(history: &mut VecDeque<f32>, load: f32) {
    while history.len() >= HISTORY_LEN {
        history.pop_front();
    }
    history.push_back(load);
}

fn load_fraction(snapshot: &Snapshot) -> f32 {
    let mem_pct = if snapshot.mem_total > 0 {
        snapshot.mem_used as f32 / snapshot.mem_total as f32 * 100.0
    } else {
        0.0
    };
    let load = snapshot.cpu_percent.max(mem_pct) / 100.0;
    if load.is_finite() {
        load.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_uses_max_of_cpu_and_memory() {
        let cpu_bound = Snapshot {
            cpu_percent: 50.0,
            mem_used: 25,
            mem_total: 100,
            ..Snapshot::default()
        };
        assert_eq!(load_fraction(&cpu_bound), 0.5);

        let mem_bound = Snapshot {
            cpu_percent: 10.0,
            mem_used: 90,
            mem_total: 100,
            ..Snapshot::default()
        };
        assert_eq!(load_fraction(&mem_bound), 0.9);
    }

    #[test]
    fn history_keeps_latest_values_in_order() {
        let mut history: VecDeque<f32> = std::iter::repeat_n(0.2, HISTORY_LEN).collect();

        push_history(&mut history, 0.9);

        assert_eq!(history.len(), HISTORY_LEN);
        assert_eq!(history.front().copied(), Some(0.2));
        assert_eq!(history.back().copied(), Some(0.9));

        for i in 0..HISTORY_LEN - 1 {
            push_history(&mut history, i as f32 / 10.0);
        }
        assert_eq!(history.len(), HISTORY_LEN);
        assert_eq!(history.front().copied(), Some(0.9));
        assert_eq!(history.back().copied(), Some(1.0));
    }

    #[test]
    fn instance_lock_prevents_second_instance() {
        let path = std::env::temp_dir().join(format!(
            "monitoring-lock-test-{}-{}.lock",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));

        let first = acquire_lock_at(&path).unwrap().expect("first lock");
        assert!(acquire_lock_at(&path).unwrap().is_none());

        drop(first);
        let second = acquire_lock_at(&path).unwrap().expect("lock after release");
        drop(second);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn load_handles_zero_total_and_non_finite() {
        let no_mem = Snapshot {
            cpu_percent: 30.0,
            mem_used: 10,
            mem_total: 0,
            ..Snapshot::default()
        };
        assert_eq!(load_fraction(&no_mem), 0.3);

        let nan = Snapshot {
            cpu_percent: f32::NAN,
            ..Snapshot::default()
        };
        assert_eq!(load_fraction(&nan), 0.0);

        let over = Snapshot {
            cpu_percent: 150.0,
            ..Snapshot::default()
        };
        assert_eq!(load_fraction(&over), 1.0);
    }
}
