use std::time::Duration;

/// Why a duration/percentage pair was rejected.
#[derive(Debug, PartialEq, Eq)]
pub enum ZoneError {
    PercentageAboveMaximum,
    PercentageShouldBeZero,
}

/// A duration and the percentage of the workout it represents.
///
/// Rejects a percentage above 100, and a non-zero percentage with a zero
/// duration. A non-zero duration with 0% is valid: the console rounds, so a
/// short stretch in a long workout shows as 0%.
///
/// Rules that need the workout's elapsed time (each duration within it, all
/// durations summing to it) belong on the Workout root, not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zone {
    time_in_zone: Duration,
    percentage: u32,
}

impl Zone {
    const MAX_PERCENTAGE: u32 = 100;

    pub fn new(time_in_zone: Duration, percentage: u32) -> Result<Self, ZoneError> {
        if percentage > Self::MAX_PERCENTAGE {
            return Err(ZoneError::PercentageAboveMaximum);
        }
        if time_in_zone.is_zero() && percentage != 0 {
            return Err(ZoneError::PercentageShouldBeZero);
        }

        Ok(Self {
            time_in_zone,
            percentage,
        })
    }

    pub fn time_in_zone(&self) -> Duration {
        self.time_in_zone
    }

    pub fn percentage(&self) -> u32 {
        self.percentage
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_sample_values() {
        let duration = Duration::from_secs(12 * 60 + 35);
        let result = Zone::new(duration, 25);

        assert_eq!(
            result,
            Ok(Zone {
                time_in_zone: duration,
                percentage: 25
            })
        );
    }

    #[test]
    fn accepts_exactly_100_percent() {
        let time_in_zone = Duration::from_secs(10);
        let result = Zone::new(time_in_zone, 100);

        assert_eq!(
            result,
            Ok(Zone {
                time_in_zone,
                percentage: 100
            })
        );
    }

    #[test]
    fn accepts_zero_time_in_zone_with_zero_percent() {
        let time_in_zone = Duration::ZERO;
        let result = Zone::new(time_in_zone, 0);

        assert_eq!(
            result,
            Ok(Zone {
                time_in_zone,
                percentage: 0
            })
        );
    }

    #[test]
    fn accepts_non_zero_time_in_zone_with_zero_percent() {
        let time_in_zone = Duration::from_secs(10);
        let result = Zone::new(time_in_zone, 0);

        assert_eq!(
            result,
            Ok(Zone {
                time_in_zone,
                percentage: 0
            })
        );
    }

    #[test]
    fn rejects_percentage_above_100() {
        let inputs = [101, 255, u32::MAX];
        for percentage in inputs {
            let result = Zone::new(Duration::from_secs(10), percentage);
            assert_eq!(
                result,
                Err(ZoneError::PercentageAboveMaximum),
                "{percentage}"
            );
        }
    }

    #[test]
    fn rejects_percentage_when_no_time_in_zone() {
        let result = Zone::new(Duration::ZERO, 1);

        assert_eq!(result, Err(ZoneError::PercentageShouldBeZero));
    }
}
