use super::invalid_input::InvalidInput;
use super::max_avg_input::MaxAvgInput;
use ridelog_core::workout::Averages;

#[derive(Debug, Clone, PartialEq)]
pub struct AveragesInput {
    pub watt: MaxAvgInput,
    pub rpm: MaxAvgInput,
    pub kmh: MaxAvgInput,
}

impl AveragesInput {
    pub fn to_averages(&self) -> Result<Averages, Vec<InvalidInput>> {
        let watts = self.watt.to_max_avg();
        let rpm = self.rpm.to_max_avg();
        let kmh = self.kmh.to_max_avg();

        match (watts, rpm, kmh) {
            (Ok(w), Ok(r), Ok(k)) => Ok(Averages::new(w, r, k)),
            (w, r, k) => {
                let mut problems = Vec::new();
                if let Err(e) = w {
                    problems.push(InvalidInput::Watt(e));
                }
                if let Err(e) = r {
                    problems.push(InvalidInput::Rpm(e));
                }
                if let Err(e) = k {
                    problems.push(InvalidInput::Kmh(e));
                }
                Err(problems)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ridelog_core::workout::MaxAvg;
    use ridelog_core::workout::MaxAvgError::{AvgEmpty, MaxBelowAvg};
    use crate::workout::test_support::pair_input;

    #[test]
    fn converts_valid_input_keeping_each_pair_in_its_slot() {
        let input = AveragesInput {
            watt: pair_input(592, 176),
            rpm: pair_input(134, 75),
            kmh: pair_input(56, 27),
        };

        let expected = Averages::new(
            MaxAvg::new(592, 176).unwrap(),
            MaxAvg::new(134, 75).unwrap(),
            MaxAvg::new(56, 27).unwrap(),
        );

        assert_eq!(input.to_averages(), Ok(expected));
    }

    #[test]
    fn invalid_watts_returns_watt_error() {
        let input = AveragesInput {
            watt: pair_input(1, 176),
            rpm: pair_input(134, 75),
            kmh: pair_input(56, 27),
        };
        let expected = vec![InvalidInput::Watt(MaxBelowAvg)];

        let result = input.to_averages();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn invalid_rpm_returns_rpm_error() {
        let input = AveragesInput {
            watt: pair_input(200, 176),
            rpm: pair_input(13, 75),
            kmh: pair_input(56, 27),
        };
        let expected = vec![InvalidInput::Rpm(MaxBelowAvg)];

        let result = input.to_averages();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn invalid_kmh_returns_kmh_error() {
        let input = AveragesInput {
            watt: pair_input(200, 176),
            rpm: pair_input(134, 75),
            kmh: pair_input(56, 0),
        };
        let expected = vec![InvalidInput::Kmh(AvgEmpty)];

        let result = input.to_averages();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn watt_and_kmh_invalid_returns_correct_error_sequence() {
        let input = AveragesInput {
            watt: pair_input(100, 176),
            rpm: pair_input(134, 75),
            kmh: pair_input(56, 0),
        };
        let expected = vec![InvalidInput::Watt(MaxBelowAvg), InvalidInput::Kmh(AvgEmpty)];

        let result = input.to_averages();

        assert_eq!(result, Err(expected));
    }

    #[test]
    fn all_invalid_report_all_errors() {
        let input = AveragesInput {
            watt: pair_input(100, 176),
            rpm: pair_input(14, 75),
            kmh: pair_input(56, 0),
        };
        let expected = vec![
            InvalidInput::Watt(MaxBelowAvg),
            InvalidInput::Rpm(MaxBelowAvg),
            InvalidInput::Kmh(AvgEmpty),
        ];

        let result = input.to_averages();

        assert_eq!(result, Err(expected));
    }
}
