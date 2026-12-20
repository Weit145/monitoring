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
    state: Option<sysinfo::System>,
}

impl Collector {
    pub fn new() -> Self {
        Self {
            state: sysinfo::System::new().ok(),
        }
    }

    pub fn refresh(&mut self) -> Snapshot {
        Snapshot::default()
    }
}

impl Default for Collector {
    fn default() -> Self {
        Self::new()
    }
}
