use std::fmt::{Debug, Display};

use crate::{Error, Result, Vcgencmd};

impl Vcgencmd {
    /// Check whether the device is throttled.
    ///
    /// Equivalent to `vcgencmd get_throttled`
    pub fn get_throttled(&mut self) -> Result<Throttled> {
        let response = self.command(format_args!("get_throttled"))?;
        parse_response(&response)
    }
}

fn parse_response(response: &str) -> Result<Throttled> {
    let stripped = response
        .strip_prefix("throttled=0x")
        .ok_or_else(|| Error::Parse(response.to_owned()))?;
    match u32::from_str_radix(stripped, 16) {
        Ok(throttled) => Ok(Throttled(throttled)),
        Err(_) => Err(Error::Parse(response.to_owned())),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Throttled(u32);

impl From<u32> for Throttled {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl Debug for Throttled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Throttled")
            .field("undervoltage_detected", &self.undervoltage_detected())
            .field("arm_frequency_capped", &self.arm_frequency_capped())
            .field("currently_throttled", &self.currently_throttled())
            .field(
                "soft_temperature_limit_active",
                &self.soft_temperature_limit_active(),
            )
            .field(
                "undervoltage_has_occurred",
                &self.undervoltage_has_occurred(),
            )
            .field(
                "arm_frequency_capping_has_occurred",
                &self.arm_frequency_capping_has_occurred(),
            )
            .field("throttling_has_occurred", &self.throttling_has_occurred())
            .field(
                "soft_temperature_limit_has_occurred",
                &self.soft_temperature_limit_has_occurred(),
            )
            .finish()
    }
}

impl Display for Throttled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "throttled={:#x}", self.0)
    }
}

impl Throttled {
    pub fn raw_response(&self) -> u32 {
        self.0
    }

    pub fn undervoltage_detected(&self) -> bool {
        self.0 & 0x1 != 0
    }

    pub fn arm_frequency_capped(&self) -> bool {
        self.0 & 0x2 != 0
    }

    pub fn currently_throttled(&self) -> bool {
        self.0 & 0x4 != 0
    }

    pub fn soft_temperature_limit_active(&self) -> bool {
        self.0 & 0x8 != 0
    }

    pub fn undervoltage_has_occurred(&self) -> bool {
        self.0 & 0x10000 != 0
    }

    pub fn arm_frequency_capping_has_occurred(&self) -> bool {
        self.0 & 0x20000 != 0
    }

    pub fn throttling_has_occurred(&self) -> bool {
        self.0 & 0x40000 != 0
    }

    pub fn soft_temperature_limit_has_occurred(&self) -> bool {
        self.0 & 0x80000 != 0
    }
}

#[cfg(test)]
mod tests {
    use crate::{Result, Vcgencmd, VcgencmdConfig, get_throttled::parse_response};

    #[test]
    fn test_parse_response() -> Result<()> {
        let response = "throttled=0x0";
        let throttled = parse_response(response)?;
        assert_eq!(throttled.raw_response(), 0x0);
        assert!(!throttled.undervoltage_detected());
        assert!(!throttled.arm_frequency_capped());
        assert!(!throttled.currently_throttled());
        assert!(!throttled.soft_temperature_limit_active());
        assert!(!throttled.undervoltage_has_occurred());
        assert!(!throttled.arm_frequency_capping_has_occurred());
        assert!(!throttled.throttling_has_occurred());
        assert!(!throttled.soft_temperature_limit_has_occurred());

        let response = "throttled=0x50000";
        let throttled = parse_response(response)?;
        assert_eq!(throttled.raw_response(), 0x50000);
        assert!(!throttled.undervoltage_detected());
        assert!(!throttled.arm_frequency_capped());
        assert!(!throttled.currently_throttled());
        assert!(!throttled.soft_temperature_limit_active());
        assert!(throttled.undervoltage_has_occurred());
        assert!(!throttled.arm_frequency_capping_has_occurred());
        assert!(throttled.throttling_has_occurred());
        assert!(!throttled.soft_temperature_limit_has_occurred());

        let response = "throttled=0x50005";
        let throttled = parse_response(response)?;
        assert_eq!(throttled.raw_response(), 0x50005);
        assert!(throttled.undervoltage_detected());
        assert!(!throttled.arm_frequency_capped());
        assert!(throttled.currently_throttled());
        assert!(!throttled.soft_temperature_limit_active());
        assert!(throttled.undervoltage_has_occurred());
        assert!(!throttled.arm_frequency_capping_has_occurred());
        assert!(throttled.throttling_has_occurred());
        assert!(!throttled.soft_temperature_limit_has_occurred());

        let response = "throttled=0xa000a";
        let throttled = parse_response(response)?;
        assert_eq!(throttled.raw_response(), 0xa000a);
        assert!(!throttled.undervoltage_detected());
        assert!(throttled.arm_frequency_capped());
        assert!(!throttled.currently_throttled());
        assert!(throttled.soft_temperature_limit_active());
        assert!(!throttled.undervoltage_has_occurred());
        assert!(throttled.arm_frequency_capping_has_occurred());
        assert!(!throttled.throttling_has_occurred());
        assert!(throttled.soft_temperature_limit_has_occurred());

        Ok(())
    }

    #[test]
    fn test_get_throttled() -> Result<()> {
        let mut vc = Vcgencmd::new(VcgencmdConfig::default())?;
        let _throttled = vc.get_throttled()?;

        Ok(())
    }
}
