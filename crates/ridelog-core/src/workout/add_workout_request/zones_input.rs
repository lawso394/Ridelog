use crate::workout::Zones;
use super::zone_input::ZoneInput;
use super::invalid_input::InvalidInput;

#[derive(Debug, Clone, PartialEq)]
pub struct ZonesInput {
    pub red: ZoneInput,
    pub yellow: ZoneInput,
    pub green: ZoneInput,
    pub blue: ZoneInput,
    pub white: ZoneInput,
}

impl ZonesInput {
    pub(crate) fn to_zones(&self) -> Result<Zones, Vec<InvalidInput>> {
        let red = self.red.to_zone();
        let yellow = self.yellow.to_zone();
        let green = self.green.to_zone();
        let blue = self.blue.to_zone();
        let white = self.white.to_zone();
        let mut problems = Vec::new();

        match (red, yellow, green, blue, white) {
            (Ok(r), Ok(y), Ok(g), Ok(b), Ok(w)) => {
                match Zones::new(r, y, g, b, w) {
                    Ok(z) => Ok(z),
                    Err(e) => {
                        problems.push(InvalidInput::Zones(e));
                        Err(problems)
                    }
                }
            },
            (r, y, g, b, w) => {
                if let Err(e) = r { problems.push(InvalidInput::RedZone(e)); }
                if let Err(e) = y { problems.push(InvalidInput::YellowZone(e)); }
                if let Err(e) = g { problems.push(InvalidInput::GreenZone(e)); }
                if let Err(e) = b { problems.push(InvalidInput::BlueZone(e)); }
                if let Err(e) = w { problems.push(InvalidInput::WhiteZone(e)); }
                Err(problems)
            }
        }
    }
}