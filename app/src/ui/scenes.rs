//! The made-up scenes screenshot mode captures (see `shots.rs`): a healthy
//! connection, a weak one, the settings, roaming, and the About tab.

use super::{Tab, UiApp};
use crate::model::{Sample, Snapshot, UpdateStatus, WifiInfo};
use crate::settings::Settings;
use crate::timefmt::now_ms;
use std::collections::VecDeque;

pub const COUNT: usize = 5;
const SAMPLES: usize = 600;

impl UiApp {
    pub(super) fn show_scene(&mut self, scene: usize) {
        let weak = scene == 1;
        let history = samples(weak);
        let drops = history.iter().filter(|s| s.ms.is_none()).count() as u64;
        let snap = Snapshot {
            last_ping_ms: history.back().and_then(|s| s.ms),
            have_ping: true,
            total: history.len() as u64,
            drops,
            high_latency: 0,
            wifi: Some(WifiInfo {
                ssid: "HomeNetwork".into(),
                bssid: "a4:2b:b0:11:22:33".into(),
                band: if weak { "2.4 GHz" } else { "5 GHz" }.into(),
                channel: if weak { 6 } else { 36 },
                signal_pct: if weak { 34 } else { 92 },
                rssi: if weak { -83 } else { -52 },
                rx_mbps: if weak { 58 } else { 866 },
                tx_mbps: if weak { 43 } else { 866 },
            }),
            link_loss: u32::from(weak),
            driver_events: 0,
            reroaming: false,
            roams: u32::from(weak),
            adapter: Some("Intel(R) Wi-Fi 6 AX201 160MHz".into()),
            update: UpdateStatus::UpToDate,
            version: env!("CARGO_PKG_VERSION").into(),
        };
        let settings = Settings { auto_roam: scene == 3, ..Settings::default() };
        self.data.connected = true;
        self.data.history = history;
        self.data.snap = snap;
        self.panel.sync_from(&settings);
        self.panel.show_roaming = scene == 3;
        self.data.settings = settings;
        self.tab = match scene {
            2 | 3 => Tab::Settings,
            4 => Tab::About,
            _ => Tab::Status,
        };
    }
}

/// Ten minutes of one-second pings with a little jitter and a few dropouts.
fn samples(weak: bool) -> VecDeque<Sample> {
    let start = now_ms() - SAMPLES as i64 * 1000;
    let mut seed = 0x2545_F491u32;
    (0..SAMPLES)
        .map(|i| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let jitter = seed % 12;
            let ms = if weak {
                let dropped = (330..338).contains(&i) || (452..457).contains(&i) || i % 97 == 41;
                let spike = if i % 23 < 4 { 180 } else { 0 };
                (!dropped).then_some(140 + jitter * 9 + spike)
            } else {
                let dropped = (214..217).contains(&i) || i == 431;
                let spike = if i % 131 == 77 { 46 } else { 0 };
                (!dropped).then_some(14 + jitter + spike)
            };
            Sample { t: start + i as i64 * 1000, ms }
        })
        .collect()
}
