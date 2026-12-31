use super::invalid_input::InvalidInput;
use super::zone_input::ZoneInput;
use crate::workout::Zones;

#[derive(Debug, Clone, PartialEq)]
pub struct ZonesInput {
    pub red: ZoneInput,
    pub yellow: ZoneInput,
    pub green: ZoneInput,
    pub blue: ZoneInput,
    pub white: ZoneInput,
}

impl ZonesInput {
    pub(super) fn to_zones(&self) -> Result<Zones, Vec<InvalidInput>> {
        let red = self.red.to_zone();
        let yellow = self.yellow.to_zone();
        let green = self.green.to_zone();
        let blue = self.blue.to_zone();
        let white = self.white.to_zone();
        let mut problems = Vec::new();

        match (red, yellow, green, blue, white) {
            (Ok(r), Ok(y), Ok(g), Ok(b), Ok(w)) => {
                Zones::new(r, y, g, b, w).map_err(|e| vec![InvalidInput::Zones(e)])
            }
            (r, y, g, b, w) => {
                if let Err(e) = r {
                    problems.push(InvalidInput::RedZone(e));
                }
                if let Err(e) = y {
                    problems.push(InvalidInput::YellowZone(e));
                }
                if let Err(e) = g {
                    problems.push(InvalidInput::GreenZone(e));
                }
                if let Err(e) = b {
                    problems.push(InvalidInput::BlueZone(e));
                }
                if let Err(e) = w {
                    problems.push(InvalidInput::WhiteZone(e));
                }
                Err(problems)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workout::MaxAvgError::MaxBelowAvg;
    use crate::workout::{Zone, ZoneError, ZonesError};
    use std::time::Duration;

    fn zone(secs: u64, percentage: u32) -> ZoneInput {
        ZoneInput {
            time_in_zone: Duration::from_secs(secs),
            percentage,
        }
    }

    #[test]
    fn converts_valid_input_keeping_each_pair_in_its_slot() {
        let input = ZonesInput {
            red: zone(15 * 60 + 38, 35),
            yellow: zone(6 * 60 + 34, 15),
            green: zone(2 * 60 + 32, 6),
            blue: zone(7 * 60 + 36, 17),
            white: zone(12 * 60 + 30, 28),
        };

        let expected = Zones::new(
            Zone::new(Duration::from_secs(15 * 60 + 38), 35).unwrap(),
            Zone::new(Duration::from_secs(6 * 60 + 34), 15).unwrap(),
            Zone::new(Duration::from_secs(2 * 60 + 32), 6).unwrap(),
            Zone::new(Duration::from_secs(7 * 60 + 36), 17).unwrap(),
            Zone::new(Duration::from_secs(12 * 60 + 30), 28).unwrap(),
        );

        assert_eq!(input.to_zones().unwrap(), expected.unwrap());
    }

    #[test]
    fn invalid_red_returns_error() {
        let input = ZonesInput {
            red: zone(15 * 60 + 38, 101),
            yellow: zone(6 * 60 + 34, 15),
            green: zone(2 * 60 + 32, 6),
            blue: zone(7 * 60 + 36, 17),
            white: zone(12 * 60 + 30, 28),
        };
        let expected = vec![InvalidInput::RedZone(ZoneError::PercentageAboveMaximum)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn invalid_yellow_returns_error() {
        let input = ZonesInput {
            red: zone(15 * 60 + 38, 35),
            yellow: zone(6 * 60 + 34, 150),
            green: zone(2 * 60 + 32, 6),
            blue: zone(7 * 60 + 36, 17),
            white: zone(12 * 60 + 30, 28),
        };
        let expected = vec![InvalidInput::YellowZone(ZoneError::PercentageAboveMaximum)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn invalid_green_returns_error() {
        let input = ZonesInput {
            red: zone(15 * 60 + 38, 35),
            yellow: zone(6 * 60 + 34, 15),
            green: zone(0, 6),
            blue: zone(7 * 60 + 36, 17),
            white: zone(12 * 60 + 30, 28),
        };
        let expected = vec![InvalidInput::GreenZone(ZoneError::PercentageShouldBeZero)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn invalid_blue_returns_error() {
        let input = ZonesInput {
            red: zone(15 * 60 + 38, 35),
            yellow: zone(6 * 60 + 34, 15),
            green: zone(2 * 60 + 32, 6),
            blue: zone(0, 17),
            white: zone(12 * 60 + 30, 28),
        };
        let expected = vec![InvalidInput::BlueZone(ZoneError::PercentageShouldBeZero)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn invalid_white_returns_error() {
        let input = ZonesInput {
            red: zone(15 * 60 + 38, 35),
            yellow: zone(6 * 60 + 34, 15),
            green: zone(2 * 60 + 32, 6),
            blue: zone(7 * 60 + 36, 17),
            white: zone(12 * 60 + 30, 280),
        };
        let expected = vec![InvalidInput::WhiteZone(ZoneError::PercentageAboveMaximum)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn two_invalid_zones_return_multiple_errors() {
        let input = ZonesInput {
            red: zone(0, 35),
            yellow: zone(6 * 60 + 34, 15),
            green: zone(2 * 60 + 32, 6),
            blue: zone(7 * 60 + 36, 17),
            white: zone(12 * 60 + 30, 280),
        };
        let expected = vec![
            InvalidInput::RedZone(ZoneError::PercentageShouldBeZero),
            InvalidInput::WhiteZone(ZoneError::PercentageAboveMaximum),
        ];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn all_zones_invalid_return_multiple_errors() {
        let input = ZonesInput {
            red: zone(0, 35),
            yellow: zone(6 * 60 + 34, 150),
            green: zone(0, 6),
            blue: zone(0, 17),
            white: zone(12 * 60 + 30, 280),
        };

        let expected = vec![
            InvalidInput::RedZone(ZoneError::PercentageShouldBeZero),
            InvalidInput::YellowZone(ZoneError::PercentageAboveMaximum),
            InvalidInput::GreenZone(ZoneError::PercentageShouldBeZero),
            InvalidInput::BlueZone(ZoneError::PercentageShouldBeZero),
            InvalidInput::WhiteZone(ZoneError::PercentageAboveMaximum),
        ];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn zones_do_not_add_to_100_returns_correct_error_wrapper() {
        let input = ZonesInput {
            red: zone(15 * 60 + 38, 38),
            yellow: zone(6 * 60 + 34, 15),
            green: zone(2 * 60 + 32, 6),
            blue: zone(7 * 60 + 36, 17),
            white: zone(12 * 60 + 30, 28),
        };

        let expected = vec![InvalidInput::Zones(ZonesError::PercentageDoesNotCombine)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn bad_zone_and_invalid_addition_only_returns_colour_error() {
        let input = ZonesInput {
            red: zone(15 * 60 + 38, 350),
            yellow: zone(6 * 60 + 34, 15),
            green: zone(2 * 60 + 32, 6),
            blue: zone(7 * 60 + 36, 17),
            white: zone(12 * 60 + 30, 28),
        };

        let expected = vec![InvalidInput::RedZone(ZoneError::PercentageAboveMaximum)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }
}
