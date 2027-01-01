mod averages_input;
mod invalid_input;
mod max_avg_input;
mod summary_input;
mod zone_input;
mod zones_input;

use crate::workout::Workout;
pub use crate::workout::add_workout_request::averages_input::AveragesInput;
pub use crate::workout::add_workout_request::invalid_input::InvalidInput;
pub use crate::workout::add_workout_request::max_avg_input::MaxAvgInput;
pub use crate::workout::add_workout_request::summary_input::SummaryInput;
pub use crate::workout::add_workout_request::zone_input::ZoneInput;
pub use crate::workout::add_workout_request::zones_input::ZonesInput;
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
    use crate::workout::test_support::*;
    use crate::workout::{
        MaxAvgError, Summary, SummaryError, WorkoutError, ZoneError
    };
    use std::time::Duration;

    #[test]
    fn summary_only_request_builds_workout_with_default_ftw() {
        // Arrange
        let default_ftw = 220;
        let expected_summary =
            Summary::new(575, 21.2, Duration::from_secs(44 * 60 + 50)).expect("valid summary");

        // Act
        let workout = add_workout_request(None)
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
        let workout = add_workout_request(new_ftw).into_workout(220).expect("valid request");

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
        let workout = add_workout_request(None).into_workout(0);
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
        let workout = add_workout_full_request(None)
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
                zones: Some(zones()),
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
        let workout = AddWorkoutRequest {
            summary: invalid_summary_input,
            ..add_workout_full_request(None)
        };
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

        let invalid_watt_pair = AveragesInput {
            watt: pair_input(0, 100),
            ..averages_input()
        };
        let workout = AddWorkoutRequest {
            summary: invalid_summary_input,
            averages: Some(invalid_watt_pair),
            ..add_workout_request(None)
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
        let invalid_watt_pair = AveragesInput {
            watt: pair_input(0, 100),
            ..averages_input()
        };
        let invalid_zone_pair = ZonesInput {
            blue: zone_input(0, 12),
            ..zones_input()
        };

        let workout = AddWorkoutRequest {
            averages: Some(invalid_watt_pair),
            zones: Some(invalid_zone_pair),
            ..add_workout_request(None)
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
        let mut workout = add_workout_full_request(None);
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
