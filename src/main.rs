#![allow(dead_code)]

mod app;
mod format;
mod icon;
mod metrics;
mod tray;

fn main() -> anyhow::Result<()> {
    app::run()
}
