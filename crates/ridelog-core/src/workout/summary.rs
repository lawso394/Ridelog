use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
pub enum SummaryError {
    KcalEmpty,
    KmInvalid,
    DurationEmptyOrInvalid,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Summary {
    kcal: u32,
    km: f64,
    duration: Duration,
}

impl Summary {
    const MAX_DURATION: Duration = Duration::from_secs(6 * 60 * 60); // 6 hours

    pub fn new(kcal: u32, km: f64, duration: Duration) -> Result<Self, SummaryError> {
        if kcal == 0 {
            return Err(SummaryError::KcalEmpty);
        }
        if !km.is_finite() || km <= 0.0 {
            return Err(SummaryError::KmInvalid);
        }

        if duration.is_zero() || duration > Self::MAX_DURATION {
            return Err(SummaryError::DurationEmptyOrInvalid);
        }

        Ok(Self { kcal, km, duration })
    }

    // Getters so tests and callers can inspect the validated fields
    pub fn kcal(&self) -> u32 {
        self.kcal
    }

    pub fn km(&self) -> f64 {
        self.km
    }

    pub fn duration(&self) -> Duration {
        self.duration
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_sample_values() {
        let duration = Duration::from_secs(49 * 60 + 34);
        let result = Summary::new(655, 24.5, duration);

        assert_eq!(
            result,
            Ok(Summary {
                kcal: 655,
                km: 24.5,
                duration
            })
        );
    }

    #[test]
    fn rejects_zero_kcal() {
        let invalid_kcal = Summary::new(0, 1.0, Duration::from_secs(10));
        assert_eq!(invalid_kcal, Err(SummaryError::KcalEmpty));
    }

    #[test]
    fn rejects_invalid_km() {
        let km_input = [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
        for invalid_km in km_input.iter() {
            let result = Summary::new(1, *invalid_km, Duration::from_secs(1));
            assert_eq!(result, Err(SummaryError::KmInvalid), "{:?}", invalid_km);
        }
    }

    #[test]
    fn rejects_zero_km() {
        let invalid_km = Summary::new(1, 0.0, Duration::from_millis(100));
        assert_eq!(invalid_km, Err(SummaryError::KmInvalid));
    }

    #[test]
    fn rejects_zero_duration() {
        let duration = Duration::from_secs(0);
        let result = Summary::new(1, 1.0, duration);
        assert_eq!(result, Err(SummaryError::DurationEmptyOrInvalid));
    }

    #[test]
    fn rejects_more_than_max_duration() {
        let duration = Summary::MAX_DURATION + Duration::from_secs(1);
        let result = Summary::new(1, 1.0, duration);
        assert_eq!(result, Err(SummaryError::DurationEmptyOrInvalid));
    }
}
