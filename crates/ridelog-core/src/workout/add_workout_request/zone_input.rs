use crate::workout::{Zone, ZoneError};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub struct ZoneInput {
    pub time_in_zone: Duration,
    pub percentage: u32,
}

impl ZoneInput {
    pub(super) fn to_zone(&self) -> Result<Zone, ZoneError> {
        Zone::new(self.time_in_zone, self.percentage)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_valid_input_preserving_both_values() {
        let time = Duration::from_secs(12 * 60 + 35);
        let input = ZoneInput {
            time_in_zone: time,
            percentage: 25,
        };

        let result = input.to_zone().expect("valid zone");

        assert_eq!(result.time_in_zone(), time);
        assert_eq!(result.percentage(), 25);
    }

    #[test]
    fn percentage_above_100_passes_domain_error_through() {
        let input = ZoneInput {
            time_in_zone: Duration::from_secs(12 * 60),
            percentage: 101,
        };

        let result = input.to_zone();

        assert_eq!(result, Err(ZoneError::PercentageAboveMaximum));
    }

    #[test]
    fn percentage_with_no_time_passes_domain_error_through() {
        let input = ZoneInput {
            time_in_zone: Duration::from_secs(0),
            percentage: 1,
        };

        let result = input.to_zone();

        assert_eq!(result, Err(ZoneError::PercentageShouldBeZero));
    }
}
