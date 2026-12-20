use muda::{Menu, MenuId, MenuItem, PredefinedMenuItem};

use crate::format::{format_bytes, format_percent, format_rate};
use crate::metrics::Snapshot;

pub const QUIT_ID: &str = "quit";

#[derive(Clone)]
pub struct TrayMenu {
    pub menu: Menu,
    cpu: MenuItem,
    ram: MenuItem,
    net: MenuItem,
    disk: MenuItem,
    quit: MenuItem,
}

pub fn build() -> anyhow::Result<TrayMenu> {
    let cpu = MenuItem::with_id("cpu", "CPU: -", false, None);
    let ram = MenuItem::with_id("ram", "RAM: -", false, None);
    let net = MenuItem::with_id("net", "Net: -", false, None);
    let disk = MenuItem::with_id("disk", "Disk: -", false, None);
    let separator = PredefinedMenuItem::separator();
    let quit = MenuItem::with_id(QUIT_ID, "Quit", true, None);

    let menu = Menu::with_items(&[&cpu, &ram, &net, &disk, &separator, &quit])
        .map_err(|err| anyhow::anyhow!("failed to build tray menu: {err}"))?;

    Ok(TrayMenu {
        menu,
        cpu,
        ram,
        net,
        disk,
        quit,
    })
}

impl TrayMenu {
    pub fn is_quit(&self, id: &MenuId) -> bool {
        id == self.quit.id()
    }
}

/// Updates the metric rows in place. The tooltip text is applied to the tray
/// icon by the caller via `TrayIcon::set_tooltip`; the parameter lets callers
/// keep tooltip and menu updates in one call.
pub fn update(menu: &TrayMenu, snapshot: &Snapshot, _tooltip: &str) {
    menu.cpu
        .set_text(format!("CPU: {}", format_percent(snapshot.cpu_percent)));
    menu.ram.set_text(format!(
        "RAM: {} / {}",
        format_bytes(snapshot.mem_used),
        format_bytes(snapshot.mem_total)
    ));
    menu.net.set_text(format!(
        "Net: ↓ {} ↑ {}",
        format_rate(snapshot.net_rx_bps),
        format_rate(snapshot.net_tx_bps)
    ));
    menu.disk
        .set_text(format!("Disk: {} free", format_bytes(snapshot.disk_free)));
}

#[cfg(test)]
mod tests {
    use super::*;

    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;

    #[test]
    fn update_sets_metric_rows() {
        let menu = build().unwrap();
        let snap = Snapshot {
            cpu_percent: 12.0,
            mem_used: 4_400_000_000,
            mem_total: 16 * GB,
            net_rx_bps: 1_250_000,
            net_tx_bps: 300 * KB,
            disk_free: 120 * GB,
            disk_total: 500 * GB,
        };

        update(&menu, &snap, "tooltip");

        assert_eq!(menu.cpu.text(), "CPU: 12%");
        assert_eq!(menu.ram.text(), "RAM: 4.1 GB / 16.0 GB");
        assert_eq!(menu.net.text(), "Net: ↓ 1.2 MB/s ↑ 300.0 KB/s");
        assert_eq!(menu.disk.text(), "Disk: 120.0 GB free");
    }

    #[test]
    fn metric_rows_disabled_and_quit_enabled() {
        let menu = build().unwrap();
        assert!(!menu.cpu.is_enabled());
        assert!(!menu.ram.is_enabled());
        assert!(!menu.net.is_enabled());
        assert!(!menu.disk.is_enabled());
        assert!(menu.quit.is_enabled());
    }

    #[test]
    fn quit_id_matches_only_quit() {
        let menu = build().unwrap();
        assert!(menu.is_quit(&MenuId::new(QUIT_ID)));
        assert!(!menu.is_quit(&MenuId::new("cpu")));
        assert_eq!(menu.quit.id(), QUIT_ID);
    }
}
