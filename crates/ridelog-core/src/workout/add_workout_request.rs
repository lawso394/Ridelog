mod averages_input;
mod invalid_input;
mod max_avg_input;
mod summary_input;
mod zone_input;
mod zones_input;

use crate::workout::Workout;
pub use crate::workout::add_workout_request::averages_input::AveragesInput;
pub use crate::workout::add_workout_request::invalid_input::InvalidInput;
pub use crate::workout::add_workout_request::summary_input::SummaryInput;
pub use crate::workout::add_workout_request::zones_input::ZonesInput;
pub use crate::workout::add_workout_request::max_avg_input::MaxAvgInput;
pub use crate::workout::add_workout_request::zone_input::ZoneInput;
use jiff::Timestamp;

#[derive(Debug, Clone, PartialEq)]
pub struct AddWorkoutRequest {
    pub start_time: Timestamp,
    pub ftw: Option<u32>,
    pub summary: SummaryInput,
    pub averages: Option<AveragesInput>,
    pub zones: Option<ZonesInput>,
}

impl AddWorkoutRequest {
    pub(super) fn into_workout(self, default_ftw: u32) -> Result<Workout, Vec<InvalidInput>> {
        let mut problems = Vec::new();

        // Stage 1: convert every part, recording every failure
        let summary = self.summary.to_summary().map_err(|e| problems.push(e)).ok();
        let averages = self
            .averages
            .map(|a| a.to_averages())
            .transpose()
            .map_err(|mut e| problems.append(&mut e))
            .ok();
        let zones = self
            .zones
            .map(|z| z.to_zones())
            .transpose()
            .map_err(|mut e| problems.append(&mut e))
            .ok();

        let (Some(summary), Some(averages), Some(zones)) = (summary, averages, zones) else {
            return Err(problems);
        };

        // Stage 2: build, then attach what was supplied
        let ftw = Some(self.ftw.unwrap_or(default_ftw));
        let mut workout = Workout::new(self.start_time, ftw, summary)
            .map_err(|e| vec![InvalidInput::Workout(e)])?;

        if let Some(a) = averages {
            if let Err(e) = workout.add_averages(a) {
                problems.push(InvalidInput::Workout(e));
            }
        }
        if let Some(z) = zones {
            if let Err(e) = workout.add_zones(z) {
                problems.push(InvalidInput::Workout(e));
            }
        }

        if problems.is_empty() {
            Ok(workout)
        } else {
            Err(problems)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workout::{
        Averages, MaxAvg, MaxAvgError, Summary, SummaryError, WorkoutError, Zone, ZoneError, Zones,
    };
    use std::time::Duration;

    fn start_time() -> Timestamp {
        "2026-12-29T06:15:00Z"
            .parse()
            .expect("valid timestamp literal")
    }

    fn summary_input() -> SummaryInput {
        SummaryInput {
            kcal: 575,
            km: 21.2,
            duration: Duration::from_secs(44 * 60 + 50),
        }
    }

    /// A valid request with no FTW, no averages and no zones.
    fn request(ftw: Option<u32>) -> AddWorkoutRequest {
        AddWorkoutRequest {
            start_time: start_time(),
            ftw,
            summary: summary_input(),
            averages: None,
            zones: None,
        }
    }

    /// A valid request with everything supplied.
    fn full_request(ftw: Option<u32>) -> AddWorkoutRequest {
        AddWorkoutRequest {
            averages: Some(averages_input()),
            zones: Some(zones_input()),
            ..request(ftw)
        }
    }

    fn pair(max: u32, avg: u32) -> MaxAvgInput {
        MaxAvgInput { max, avg }
    }

    fn zone(secs: u64, percentage: u32) -> ZoneInput {
        ZoneInput {
            time_in_zone: Duration::from_secs(secs),
            percentage,
        }
    }

    fn averages_input() -> AveragesInput {
        AveragesInput {
            watt: pair(592, 176),
            rpm: pair(134, 75),
            kmh: pair(56, 27),
        }
    }

    /// Zone times add up to 44:50, matching `summary_input()`.
    fn zones_input() -> ZonesInput {
        ZonesInput {
            red: zone(15 * 60 + 38, 35),
            yellow: zone(6 * 60 + 34, 15),
            green: zone(2 * 60 + 32, 6),
            blue: zone(7 * 60 + 36, 17),
            white: zone(12 * 60 + 30, 28),
        }
    }

    fn expected_averages() -> Averages {
        Averages::new(
            MaxAvg::new(592, 176).unwrap(),
            MaxAvg::new(134, 75).unwrap(),
            MaxAvg::new(56, 27).unwrap(),
        )
    }

    fn expected_zones() -> Zones {
        Zones::new(
            Zone::new(Duration::from_secs(15 * 60 + 38), 35).unwrap(),
            Zone::new(Duration::from_secs(6 * 60 + 34), 15).unwrap(),
            Zone::new(Duration::from_secs(2 * 60 + 32), 6).unwrap(),
            Zone::new(Duration::from_secs(7 * 60 + 36), 17).unwrap(),
            Zone::new(Duration::from_secs(12 * 60 + 30), 28).unwrap(),
        )
        .expect("valid zones")
    }

    #[test]
    fn summary_only_request_builds_workout_with_default_ftw() {
        // Arrange
        let default_ftw = 220;
        let expected_summary =
            Summary::new(575, 21.2, Duration::from_secs(44 * 60 + 50)).expect("valid summary");

        // Act
        let workout = request(None)
            .into_workout(default_ftw)
            .expect("valid request");

        // Assert
        assert_eq!(
            workout,
            Workout {
                id: workout.id,
                start_time: start_time(),
                ftw: Some(default_ftw),
                summary: expected_summary,
                averages: None,
                zones: None,
            }
        );
    }

    #[test]
    fn given_ftw_overrides_default() {
        // Arrange
        let new_ftw = Some(250);
        let expected_summary =
            Summary::new(575, 21.2, Duration::from_secs(44 * 60 + 50)).expect("valid summary");

        // Act
        let workout = request(new_ftw).into_workout(220).expect("valid request");

        // Assert
        assert_eq!(
            workout,
            Workout {
                id: workout.id,
                start_time: start_time(),
                ftw: new_ftw,
                summary: expected_summary,
                averages: None,
                zones: None,
            }
        );
    }

    #[test]
    fn zero_default_ftw_is_rejected() {
        let workout = request(None).into_workout(0);
        assert_eq!(
            workout,
            Err(vec![InvalidInput::Workout(WorkoutError::NoFtwProvided)])
        );
    }

    #[test]
    fn full_request_attaches_averages_and_zones() {
        // Arrange
        let default_ftw = 220;

        // Act
        let workout = full_request(None)
            .into_workout(default_ftw)
            .expect("valid request");

        // Assert
        assert_eq!(
            workout,
            Workout {
                id: workout.id,
                start_time: start_time(),
                ftw: Some(default_ftw),
                summary: Summary::new(575, 21.2, Duration::from_secs(44 * 60 + 50))
                    .expect("valid summary"),
                averages: Some(expected_averages()),
                zones: Some(expected_zones()),
            }
        );
    }

    #[test]
    fn invalid_summary_causes_error() {
        // Arrange
        let invalid_summary_input = SummaryInput {
            kcal: 0,
            km: 21.2,
            duration: Duration::from_secs(44 * 60 + 50),
        };

        // Act
        let workout = AddWorkoutRequest { summary: invalid_summary_input, ..full_request(None) };
        let result = workout.into_workout(220);

        // Assert - only summary should fail
        assert_eq!(
            result,
            Err(vec![InvalidInput::Summary(SummaryError::KcalEmpty)])
        );
    }

    #[test]
    fn invalid_summary_and_watt_pair_causes_errors() {
        // Arrange
        let invalid_summary_input = SummaryInput {
            kcal: 0,
            km: 21.2,
            duration: Duration::from_secs(44 * 60 + 50),
        };

        let invalid_watt_pair = AveragesInput {watt: pair(0, 100), ..averages_input()};
        let workout = AddWorkoutRequest {
            summary: invalid_summary_input,
            averages: Some(invalid_watt_pair),
            ..request(None)
        };

        // Act
        let result = workout.into_workout(220);

        // Assert
        assert_eq!(
            result,
            Err(vec![
                InvalidInput::Summary(SummaryError::KcalEmpty),
                InvalidInput::Watt(MaxAvgError::MaxBelowAvg)
            ])
        );
    }

    #[test]
    fn invalid_watt_and_zones_causes_errors() {
        // Arrange
        let invalid_watt_pair = AveragesInput {watt: pair(0, 100), ..averages_input() };
        let invalid_zone_pair = ZonesInput {blue: zone(0, 12), ..zones_input() };

        let workout = AddWorkoutRequest {
            averages: Some(invalid_watt_pair),
            zones: Some(invalid_zone_pair),
            ..request(None)
        };

        // Act
        let result = workout.into_workout(220);

        // Assert
        assert_eq!(
            result,
            Err(vec![
                InvalidInput::Watt(MaxAvgError::MaxBelowAvg),
                InvalidInput::BlueZone(ZoneError::PercentageShouldBeZero)
            ])
        );
    }

    #[test]
    fn summary_and_zones_mismatch_causes_error() {
        // Arrange
        let mut workout = full_request(None);
        workout.summary.duration += Duration::from_secs(1);

        // Act
        let result = workout.into_workout(220);

        // Assert
        assert_eq!(
            result,
            Err(vec![InvalidInput::Workout(
                WorkoutError::ZonesDurationMismatch
            ),])
        );
    }
}
