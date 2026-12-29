use super::zone::Zone;
use std::time::Duration;

/// Why a set of five zones was rejected.
#[derive(Debug, PartialEq, Eq)]
pub enum ZonesError {
    PercentageDoesNotCombine,
}

/// Time in each of the 5 zones (time and percentage).
///
/// Each zone is validated when it is built, so a `Zones` cannot hold an
/// invalid zone. The five percentages must add up to roughly 100: the console
/// rounds each one to a whole number, so five rounded values can total
/// anywhere from 98 to 102.
///
/// Rules that need the workout's elapsed time (the five durations summing to
/// it) belong on the Workout root, not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zones {
    red: Zone,
    yellow: Zone,
    green: Zone,
    blue: Zone,
    white: Zone,
}

impl Zones {
    const MIN_PERCENTAGE_TOTAL: u32 = 98;
    const MAX_PERCENTAGE_TOTAL: u32 = 102;

    pub fn new(
        red: Zone,
        yellow: Zone,
        green: Zone,
        blue: Zone,
        white: Zone,
    ) -> Result<Self, ZonesError> {
        // Each zone is at most 100, so this sum cannot overflow.
        let total = red.percentage()
            + yellow.percentage()
            + green.percentage()
            + blue.percentage()
            + white.percentage();

        if !(Self::MIN_PERCENTAGE_TOTAL..=Self::MAX_PERCENTAGE_TOTAL).contains(&total) {
            return Err(ZonesError::PercentageDoesNotCombine);
        }

        Ok(Self {
            red,
            yellow,
            green,
            blue,
            white,
        })
    }

    pub fn red(&self) -> Zone {
        self.red
    }

    pub fn yellow(&self) -> Zone {
        self.yellow
    }

    pub fn green(&self) -> Zone {
        self.green
    }

    pub fn blue(&self) -> Zone {
        self.blue
    }

    pub fn white(&self) -> Zone {
        self.white
    }

    pub fn total_time(&self) -> Option<Duration> {
        [self.red, self.yellow, self.green, self.blue, self.white]
            .iter()
            .try_fold(Duration::ZERO, |sum, zone| {
                sum.checked_add(zone.time_in_zone())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn zone(minutes: u64, percentage: u32) -> Zone {
        Zone::new(Duration::from_secs(minutes * 60), percentage).unwrap()
    }

    /// Builds zones from five percentages (red, yellow, green, blue, white).
    fn from_percentages(p: [u32; 5]) -> Result<Zones, ZonesError> {
        Zones::new(
            zone(1, p[0]),
            zone(1, p[1]),
            zone(1, p[2]),
            zone(1, p[3]),
            zone(1, p[4]),
        )
    }

    #[test]
    fn accepts_sample_values() {
        // A real reading: the rounded percentages total 101.
        let red = Zone::new(Duration::from_secs(15 * 60 + 38), 35).unwrap();
        let yellow = Zone::new(Duration::from_secs(6 * 60 + 34), 15).unwrap();
        let green = Zone::new(Duration::from_secs(2 * 60 + 32), 6).unwrap();
        let blue = Zone::new(Duration::from_secs(7 * 60 + 36), 17).unwrap();
        let white = Zone::new(Duration::from_secs(12 * 60 + 30), 28).unwrap();

        let result = Zones::new(red, yellow, green, blue, white);

        assert_eq!(
            result,
            Ok(Zones {
                red,
                yellow,
                green,
                blue,
                white
            })
        );
    }

    #[test]
    fn accepts_totals_within_rounding_tolerance() {
        for total in 98..=102 {
            let result = from_percentages([total - 80, 20, 20, 20, 20]);
            assert!(result.is_ok(), "total {total}");
        }
    }

    #[test]
    fn rejects_totals_outside_rounding_tolerance() {
        let low = from_percentages([17, 20, 20, 20, 20]); // 97
        let high = from_percentages([23, 20, 20, 20, 20]); // 103
        let zero = from_percentages([0, 0, 0, 0, 0]);
        let far_too_high = from_percentages([100, 100, 100, 100, 100]);

        assert_eq!(low, Err(ZonesError::PercentageDoesNotCombine), "97");
        assert_eq!(high, Err(ZonesError::PercentageDoesNotCombine), "103");
        assert_eq!(zero, Err(ZonesError::PercentageDoesNotCombine), "0");
        assert_eq!(
            far_too_high,
            Err(ZonesError::PercentageDoesNotCombine),
            "500"
        );
    }
}
