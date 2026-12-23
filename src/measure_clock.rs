use std::fmt::Display;

use crate::{Error, Result, Vcgencmd};

impl Vcgencmd {
    /// Measure the specified clock speed
    ///
    /// Equivalent to `vcgencmd measure_clock [clock]`
    pub fn measure_clock(&mut self, clock: ClockType) -> Result<ClockSpeed> {
        let response = self.command(format_args!("measure_clock {clock}"))?;
        parse_response(&response)
    }
}

fn parse_response(response: &str) -> Result<ClockSpeed> {
    let prefix_stripped = response
        .strip_prefix("frequency(")
        .ok_or_else(|| Error::Parse(response.to_owned()))?;
    let middle_index = prefix_stripped
        .find(")=")
        .ok_or_else(|| Error::Parse(response.to_owned()))?;
    let clock_id = prefix_stripped[..middle_index]
        .parse()
        .map_err(|_| Error::Parse(response.to_owned()))?;
    let clock_speed = prefix_stripped[(middle_index + 2)..]
        .parse()
        .map_err(|_| Error::Parse(response.to_owned()))?;
    Ok(ClockSpeed {
        clock_id,
        clock_speed,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockType {
    /// Arm core(s)
    Arm,
    /// GPU core
    Core,
    /// H.264 block
    H264,
    /// Image Sensor Pipeline
    ISP,
    /// 3D block
    V3D,
    /// UART
    UART,
    /// PWM block (analogue audio output)
    PWM,
    /// SD card interface
    EMMC,
    /// Pixel valves
    Pixel,
    /// Analogue video encoder
    Vec,
    /// HDMI
    HDMI,
    /// Display Parallel Interface
    DPI,
}

impl Display for ClockType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            ClockType::Arm => "arm",
            ClockType::Core => "core",
            ClockType::H264 => "h264",
            ClockType::ISP => "isp",
            ClockType::V3D => "v3d",
            ClockType::UART => "uart",
            ClockType::PWM => "pwm",
            ClockType::EMMC => "emmc",
            ClockType::Pixel => "pixel",
            ClockType::Vec => "vec",
            ClockType::HDMI => "hdmi",
            ClockType::DPI => "dpi",
        };
        write!(f, "{s}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockSpeed {
    pub clock_id: u8,
    pub clock_speed: u32,
}

impl ClockSpeed {
    pub fn pretty_print(&self) -> String {
        if self.clock_speed >= 1_000_000_000 {
            format!("{:.1} GHz", self.clock_speed as f64 / 1_000_000_000.0)
        } else if self.clock_speed >= 10_000_000 {
            format!("{} MHz", self.clock_speed / 1_000_000)
        } else if self.clock_speed >= 1_000_000 {
            format!("{:.1} MHz", self.clock_speed as f64 / 1_000_000.1)
        } else if self.clock_speed >= 10_000 {
            format!("{} KHz", self.clock_speed / 1000)
        } else if self.clock_speed >= 1000 {
            format!("{} KHz", self.clock_speed as f64 / 1000.0)
        } else {
            format!("{} Hz", self.clock_speed)
        }
    }
}

impl Display for ClockSpeed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "frequency({})={}", self.clock_id, self.clock_speed)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Result, Vcgencmd, VcgencmdConfig,
        measure_clock::{ClockType, parse_response},
    };

    #[test]
    fn test_parse_response() -> Result<()> {
        let clock_speed = parse_response("frequency(48)=600169920")?;
        assert_eq!(clock_speed.clock_id, 48);
        assert_eq!(clock_speed.clock_speed, 600169920);

        let clock_speed = parse_response("frequency(1)=199995120")?;
        assert_eq!(clock_speed.clock_id, 1);
        assert_eq!(clock_speed.clock_speed, 199995120);

        Ok(())
    }

    #[test]
    fn test_measure_clock() -> Result<()> {
        let mut vc = Vcgencmd::new(VcgencmdConfig::default())?;
        let _arm = vc.measure_clock(ClockType::Arm)?;
        let _core = vc.measure_clock(ClockType::Core)?;
        let _h264 = vc.measure_clock(ClockType::H264)?;
        let _isp = vc.measure_clock(ClockType::ISP)?;
        let _v3d = vc.measure_clock(ClockType::V3D)?;
        let _uart = vc.measure_clock(ClockType::UART)?;
        let _pwm = vc.measure_clock(ClockType::PWM)?;
        let _emmc = vc.measure_clock(ClockType::EMMC)?;
        let _pixel = vc.measure_clock(ClockType::Pixel)?;
        let _vec = vc.measure_clock(ClockType::Vec)?;
        let _hdmi = vc.measure_clock(ClockType::HDMI)?;
        let _dpi = vc.measure_clock(ClockType::DPI)?;

        Ok(())
    }
}
