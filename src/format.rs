use crate::metrics::Snapshot;

const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

pub fn format_bytes(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

pub fn format_rate(bps: u64) -> String {
    format!("{}/s", format_bytes(bps))
}

pub fn format_percent(pct: f32) -> String {
    format!("{pct:.0}%")
}

pub fn tooltip(s: &Snapshot) -> String {
    format!(
        "CPU {} · RAM {}/{} · ↓ {} ↑ {} · {} free",
        format_percent(s.cpu_percent),
        format_bytes(s.mem_used),
        format_bytes(s.mem_total),
        format_rate(s.net_rx_bps),
        format_rate(s.net_tx_bps),
        format_bytes(s.disk_free),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;
    const TB: u64 = 1024 * GB;

    #[test]
    fn format_bytes_boundaries() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1), "1 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(KB), "1.0 KB");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(MB), "1.0 MB");
        assert_eq!(format_bytes(GB), "1.0 GB");
        assert_eq!(format_bytes(TB), "1.0 TB");
        assert_eq!(format_bytes(2048 * TB), "2048.0 TB");
    }

    #[test]
    fn format_bytes_matches_example() {
        assert_eq!(format_bytes(4_400_000_000), "4.1 GB");
    }

    #[test]
    fn format_rate_cases() {
        assert_eq!(format_rate(0), "0 B/s");
        assert_eq!(format_rate(1024), "1.0 KB/s");
        assert_eq!(format_rate(1_250_000), "1.2 MB/s");
        assert_eq!(format_rate(512), "512 B/s");
    }

    #[test]
    fn format_percent_rounding() {
        assert_eq!(format_percent(0.0), "0%");
        assert_eq!(format_percent(0.4), "0%");
        assert_eq!(format_percent(23.7), "24%");
        assert_eq!(format_percent(99.6), "100%");
        assert_eq!(format_percent(100.0), "100%");
    }

    #[test]
    fn tooltip_format() {
        let snap = Snapshot {
            cpu_percent: 12.0,
            mem_used: 4_400_000_000,
            mem_total: 16 * GB,
            net_rx_bps: 1_250_000,
            net_tx_bps: 300 * KB,
            disk_free: 120 * GB,
            disk_total: 500 * GB,
        };
        assert_eq!(
            tooltip(&snap),
            "CPU 12% · RAM 4.1 GB/16.0 GB · ↓ 1.2 MB/s ↑ 300.0 KB/s · 120.0 GB free"
        );
    }

    #[test]
    fn tooltip_default_snapshot() {
        let snap = Snapshot::default();
        assert_eq!(
            tooltip(&snap),
            "CPU 0% · RAM 0 B/0 B · ↓ 0 B/s ↑ 0 B/s · 0 B free"
        );
    }
}
