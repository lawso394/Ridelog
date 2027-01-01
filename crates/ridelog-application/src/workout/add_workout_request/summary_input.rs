use super::invalid_input::InvalidInput;
use ridelog_core::workout::Summary;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub struct SummaryInput {
    pub kcal: u32,
    pub km: f64,
    pub duration: Duration,
}

impl SummaryInput {
    pub fn to_summary(&self) -> Result<Summary, InvalidInput> {
        Summary::new(self.kcal, self.km, self.duration).map_err(InvalidInput::Summary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ridelog_core::workout::SummaryError::{KcalEmpty, KmInvalid};

    #[test]
    fn converts_valid_input_preserving_all_values() {
        let duration = Duration::from_secs(49 * 60 + 34);
        let input = SummaryInput {
            kcal: 655,
            km: 24.5,
            duration,
        };

        let result = input.to_summary().expect("valid summary");

        assert_eq!(result.kcal(), 655);
        assert_eq!(result.km(), 24.5);
        assert_eq!(result.duration(), duration);
    }

    #[test]
    fn invalid_kcal_is_wrapped_by_invalid_input() {
        let duration = Duration::from_secs(49 * 60 + 34);
        let input = SummaryInput {
            kcal: 0,
            km: 24.5,
            duration,
        };

        let result = input.to_summary();

        assert_eq!(result, Err(InvalidInput::Summary(KcalEmpty)))
    }

    #[test]
    fn invalid_km_is_wrapped_by_invalid_input() {
        let duration = Duration::from_secs(49 * 60 + 34);
        let input = SummaryInput {
            kcal: 100,
            km: 0.0,
            duration,
        };

        let result = input.to_summary();

        assert_eq!(result, Err(InvalidInput::Summary(KmInvalid)))
    }
}
