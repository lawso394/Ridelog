use crate::workout::add_workout_request::{
    AddWorkoutRequest, AveragesInput, MaxAvgInput, SummaryInput, ZoneInput, ZonesInput,
};
use jiff::Timestamp;
use ridelog_core::workout::averages::Averages;
use ridelog_core::workout::max_avg::MaxAvg;
use ridelog_core::workout::zone::Zone;
use ridelog_core::workout::zones::Zones;
use ridelog_core::workout::{Summary, Workout};
use std::time::Duration;
use uuid::Uuid;

/// Generate a MaxAvgInput Par
pub(super) fn pair_input(max: u32, avg: u32) -> MaxAvgInput {
    MaxAvgInput { max, avg }
}

/// Generate a valid Timestamp for testing
pub(super) fn start_time() -> Timestamp {
    "2026-12-29T06:15:00Z"
        .parse()
        .expect("valid timestamp literal")
}

/// Generate a valid Summary input
pub(super) fn summary_input() -> SummaryInput {
    SummaryInput {
        kcal: 575,
        km: 21.2,
        duration: Duration::from_secs(44 * 60 + 50),
    }
}

/// Generate a valid Zone Input
pub(super) fn zone_input(secs: u64, percentage: u32) -> ZoneInput {
    ZoneInput {
        time_in_zone: Duration::from_secs(secs),
        percentage,
    }
}

/// Generate a valid Averages Input
pub(super) fn averages_input() -> AveragesInput {
    AveragesInput {
        watt: pair_input(592, 176),
        rpm: pair_input(134, 75),
        kmh: pair_input(56, 27),
    }
}

/// Generate a ZonesInput where Zone times add up to 44:50, matching `summary_input()`.
pub(super) fn zones_input() -> ZonesInput {
    ZonesInput {
        red: zone_input(15 * 60 + 38, 35),
        yellow: zone_input(6 * 60 + 34, 15),
        green: zone_input(2 * 60 + 32, 6),
        blue: zone_input(7 * 60 + 36, 17),
        white: zone_input(12 * 60 + 30, 28),
    }
}

/// Generate a valid Averages matching AveragesInput
pub(super) fn expected_averages() -> Averages {
    Averages::new(
        MaxAvg::new(592, 176).unwrap(),
        MaxAvg::new(134, 75).unwrap(),
        MaxAvg::new(56, 27).unwrap(),
    )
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

/// A valid request with no FTW, no averages and no zones.
pub(super) fn add_workout_request(ftw: Option<u32>) -> AddWorkoutRequest {
    AddWorkoutRequest {
        start_time: start_time(),
        ftw,
        summary: summary_input(),
        averages: None,
        zones: None,
    }
}

/// A valid request with everything supplied.
pub(super) fn add_workout_full_request(ftw: Option<u32>) -> AddWorkoutRequest {
    AddWorkoutRequest {
        averages: Some(averages_input()),
        zones: Some(zones_input()),
        ..add_workout_request(ftw)
    }
}

/// Create a basic valid workout
pub(super) fn workout(start_time: Timestamp) -> Workout {
    let summary =
        Summary::new(575, 21.2, Duration::from_secs(44 * 60 + 50)).expect("valid summary");
    Workout::new(start_time, Some(220), summary).unwrap()
}

/// Asserts a workout built from the standard fixtures (`request()` / `full_request()`).
#[track_caller]
pub(super) fn assert_workout(
    workout: &Workout,
    ftw: Option<u32>,
    averages: Option<Averages>,
    zones: Option<Zones>,
) {
    assert_ne!(workout.id(), Uuid::nil());
    assert_eq!(workout.start_time(), start_time());
    assert_eq!(workout.summary(), &expected_summary());
    assert_eq!(workout.ftw(), ftw);
    assert_eq!(workout.averages(), averages);
    assert_eq!(workout.zones(), zones);
}

fn expected_summary() -> Summary {
    Summary::new(575, 21.2, Duration::from_secs(44 * 60 + 50)).expect("valid summary")
}
