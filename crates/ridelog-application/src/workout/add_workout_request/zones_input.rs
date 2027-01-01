use super::invalid_input::InvalidInput;
use super::zone_input::ZoneInput;
use ridelog_core::workout::Zones;

#[derive(Debug, Clone, PartialEq)]
pub struct ZonesInput {
    pub red: ZoneInput,
    pub yellow: ZoneInput,
    pub green: ZoneInput,
    pub blue: ZoneInput,
    pub white: ZoneInput,
}

impl ZonesInput {
    pub fn to_zones(&self) -> Result<Zones, Vec<InvalidInput>> {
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
    use ridelog_core::workout::{ ZoneError, ZonesError};
    use crate::workout::test_support::{zone_input, zones, zones_input};

    #[test]
    fn converts_valid_input_keeping_each_pair_in_its_zone() {
        let input = zones_input();

        let expected = zones();

        assert_eq!(input.to_zones().unwrap(), expected);
    }

    #[test]
    fn invalid_red_returns_error() {
        let input = ZonesInput {
            red: zone_input(15 * 60 + 38, 101),
            yellow: zone_input(6 * 60 + 34, 15),
            green: zone_input(2 * 60 + 32, 6),
            blue: zone_input(7 * 60 + 36, 17),
            white: zone_input(12 * 60 + 30, 28),
        };
        let expected = vec![InvalidInput::RedZone(ZoneError::PercentageAboveMaximum)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn invalid_yellow_returns_error() {
        let input = ZonesInput {
            red: zone_input(15 * 60 + 38, 35),
            yellow: zone_input(6 * 60 + 34, 150),
            green: zone_input(2 * 60 + 32, 6),
            blue: zone_input(7 * 60 + 36, 17),
            white: zone_input(12 * 60 + 30, 28),
        };
        let expected = vec![InvalidInput::YellowZone(ZoneError::PercentageAboveMaximum)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn invalid_green_returns_error() {
        let input = ZonesInput {
            red: zone_input(15 * 60 + 38, 35),
            yellow: zone_input(6 * 60 + 34, 15),
            green: zone_input(0, 6),
            blue: zone_input(7 * 60 + 36, 17),
            white: zone_input(12 * 60 + 30, 28),
        };
        let expected = vec![InvalidInput::GreenZone(ZoneError::PercentageShouldBeZero)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn invalid_blue_returns_error() {
        let input = ZonesInput {
            red: zone_input(15 * 60 + 38, 35),
            yellow: zone_input(6 * 60 + 34, 15),
            green: zone_input(2 * 60 + 32, 6),
            blue: zone_input(0, 17),
            white: zone_input(12 * 60 + 30, 28),
        };
        let expected = vec![InvalidInput::BlueZone(ZoneError::PercentageShouldBeZero)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn invalid_white_returns_error() {
        let input = ZonesInput {
            red: zone_input(15 * 60 + 38, 35),
            yellow: zone_input(6 * 60 + 34, 15),
            green: zone_input(2 * 60 + 32, 6),
            blue: zone_input(7 * 60 + 36, 17),
            white: zone_input(12 * 60 + 30, 280),
        };
        let expected = vec![InvalidInput::WhiteZone(ZoneError::PercentageAboveMaximum)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn two_invalid_zones_return_multiple_errors() {
        let input = ZonesInput {
            red: zone_input(0, 35),
            yellow: zone_input(6 * 60 + 34, 15),
            green: zone_input(2 * 60 + 32, 6),
            blue: zone_input(7 * 60 + 36, 17),
            white: zone_input(12 * 60 + 30, 280),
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
            red: zone_input(0, 35),
            yellow: zone_input(6 * 60 + 34, 150),
            green: zone_input(0, 6),
            blue: zone_input(0, 17),
            white: zone_input(12 * 60 + 30, 280),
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
            red: zone_input(15 * 60 + 38, 38),
            yellow: zone_input(6 * 60 + 34, 15),
            green: zone_input(2 * 60 + 32, 6),
            blue: zone_input(7 * 60 + 36, 17),
            white: zone_input(12 * 60 + 30, 28),
        };

        let expected = vec![InvalidInput::Zones(ZonesError::PercentageDoesNotCombine)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn bad_zone_and_invalid_addition_only_returns_colour_error() {
        let input = ZonesInput {
            red: zone_input(15 * 60 + 38, 350),
            yellow: zone_input(6 * 60 + 34, 15),
            green: zone_input(2 * 60 + 32, 6),
            blue: zone_input(7 * 60 + 36, 17),
            white: zone_input(12 * 60 + 30, 28),
        };

        let expected = vec![InvalidInput::RedZone(ZoneError::PercentageAboveMaximum)];

        let result = input.to_zones();

        assert_eq!(result, Err(expected));
    }
}
