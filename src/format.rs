use crate::metrics::Snapshot;

pub fn format_bytes(bytes: u64) -> String {
    format!("{bytes} B")
}

pub fn format_rate(bps: u64) -> String {
    format!("{bps} B/s")
}

pub fn format_percent(pct: f32) -> String {
    format!("{pct:.0}%")
}

pub fn tooltip(s: &Snapshot) -> String {
    format!(
        "CPU: {}\nRAM: {} / {}",
        format_percent(s.cpu_percent),
        format_bytes(s.mem_used),
        format_bytes(s.mem_total),
    )
}
