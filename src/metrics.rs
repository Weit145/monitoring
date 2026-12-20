use std::path::Path;
use std::time::{Duration, Instant};

use sysinfo::{Disks, Networks, System};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Snapshot {
    pub cpu_percent: f32,
    pub mem_used: u64,
    pub mem_total: u64,
    pub net_rx_bps: u64,
    pub net_tx_bps: u64,
    pub disk_free: u64,
    pub disk_total: u64,
}

impl Default for Snapshot {
    fn default() -> Self {
        Self {
            cpu_percent: 0.0,
            mem_used: 0,
            mem_total: 0,
            net_rx_bps: 0,
            net_tx_bps: 0,
            disk_free: 0,
            disk_total: 0,
        }
    }
}

pub struct Collector {
    system: Option<System>,
    prev_net: Option<(u64, u64)>,
    prev_time: Instant,
}

impl Collector {
    pub fn new() -> Self {
        Self {
            system: System::new().ok(),
            prev_net: None,
            prev_time: Instant::now(),
        }
    }

    pub fn refresh(&mut self) -> Snapshot {
        let now = Instant::now();
        let dt = now.saturating_duration_since(self.prev_time);
        self.prev_time = now;

        let Some(system) = self.system.as_mut() else {
            return Snapshot::default();
        };

        system.refresh_cpu_usage();
        system.refresh_memory();

        let cpu_percent = system.global_cpu_usage();
        let mem_used = system.used_memory();
        let mem_total = system.total_memory();

        let (disk_free, disk_total) = match Disks::new_with_refreshed_list() {
            Ok(disks) => {
                let root = Path::new("/");
                disks
                    .iter()
                    .find(|disk| disk.mount_point() == root)
                    .or_else(|| disks.iter().next())
                    .map(|disk| (disk.available_space(), disk.total_space()))
                    .unwrap_or((0, 0))
            }
            Err(_) => (0, 0),
        };

        let (cur_rx, cur_tx) = match Networks::new_with_refreshed_list() {
            Ok(networks) => networks.iter().fold((0u64, 0u64), |(rx, tx), (_, data)| {
                (
                    rx.saturating_add(data.total_received()),
                    tx.saturating_add(data.total_transmitted()),
                )
            }),
            Err(_) => (0, 0),
        };

        let (net_rx_bps, net_tx_bps) = match self.prev_net {
            Some((prev_rx, prev_tx)) => (
                rate_delta(prev_rx, cur_rx, dt),
                rate_delta(prev_tx, cur_tx, dt),
            ),
            None => (0, 0),
        };
        self.prev_net = Some((cur_rx, cur_tx));

        Snapshot {
            cpu_percent,
            mem_used,
            mem_total,
            net_rx_bps,
            net_tx_bps,
            disk_free,
            disk_total,
        }
    }
}

impl Default for Collector {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) fn rate_delta(prev: u64, cur: u64, dt: Duration) -> u64 {
    let dt_nanos = dt.as_nanos();
    if dt_nanos == 0 || cur < prev {
        return 0;
    }
    let delta = u128::from(cur - prev);
    let per_sec = delta.saturating_mul(1_000_000_000) / dt_nanos;
    u64::try_from(per_sec).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_delta_zero_dt() {
        assert_eq!(rate_delta(1000, 2000, Duration::ZERO), 0);
    }

    #[test]
    fn rate_delta_regular() {
        assert_eq!(rate_delta(1000, 3000, Duration::from_secs(2)), 1000);
        assert_eq!(rate_delta(0, 5000, Duration::from_secs(1)), 5000);
        assert_eq!(rate_delta(500, 1000, Duration::from_millis(500)), 1000);
    }

    #[test]
    fn rate_delta_counter_reset() {
        assert_eq!(rate_delta(3000, 1000, Duration::from_secs(1)), 0);
    }

    #[test]
    fn rate_delta_no_change() {
        assert_eq!(rate_delta(42, 42, Duration::from_secs(1)), 0);
    }
}
