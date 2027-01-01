use crate::workout::Summary;
use crate::workout::averages::Averages;
use crate::workout::max_avg::MaxAvg;
use crate::workout::zone::Zone;
use crate::workout::zones::Zones;
use jiff::Timestamp;
use std::time::Duration;

/// Generate a valid Timestamp for testing
pub(super) fn start_time() -> Timestamp {
    "2026-12-29T06:15:00Z"
        .parse()
        .expect("valid timestamp literal")
}

pub(super) fn zones() -> Zones {
    Zones::new(
        Zone::new(Duration::from_secs(15 * 60 + 38), 35).unwrap(),
        Zone::new(Duration::from_secs(6 * 60 + 34), 15).unwrap(),
        Zone::new(Duration::from_secs(2 * 60 + 32), 6).unwrap(),
        Zone::new(Duration::from_secs(7 * 60 + 36), 17).unwrap(),
        Zone::new(Duration::from_secs(12 * 60 + 30), 28).unwrap(),
    )
    .expect("valid zones")
}

pub(super) fn zone(minutes: u64, percentage: u32) -> Zone {
    Zone::new(Duration::from_secs(minutes * 60), percentage).unwrap()
}

pub(super) fn summary(offset: u64) -> Summary {
    Summary::new(575, 21.2, Duration::from_secs(44 * 60 + 50 + offset)).expect("valid summary")
}

pub(super) fn averages() -> Averages {
    Averages::new(
        MaxAvg::new(592, 176).unwrap(),
        MaxAvg::new(134, 75).unwrap(),
        MaxAvg::new(56, 27).unwrap(),
    )
}
