use crate::workout::{MaxAvg, MaxAvgError};

#[derive(Debug, Clone, PartialEq)]
pub struct MaxAvgInput {
    pub max: u32,
    pub avg: u32,
}

impl MaxAvgInput {
    pub(super) fn to_max_avg(&self) -> Result<MaxAvg, MaxAvgError> {
        MaxAvg::new(self.max, self.avg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_valid_input_keeping_max_and_avg_in_their_slots() {
        let input = MaxAvgInput { max: 592, avg: 176 };

        let result = input.to_max_avg().expect("valid pair");

        assert_eq!(result.max(), 592);
        assert_eq!(result.avg(), 176);
    }

    #[test]
    fn max_below_average_passes_domain_error_through() {
        let input = MaxAvgInput { max: 1, avg: 2 };

        let result = input.to_max_avg();

        assert_eq!(result, Err(MaxAvgError::MaxBelowAvg))
    }

    #[test]
    fn zero_average_passes_domain_error_through() {
        let input = MaxAvgInput { max: 5, avg: 0 };

        let result = input.to_max_avg();

        assert_eq!(result, Err(MaxAvgError::AvgEmpty))
    }
}
