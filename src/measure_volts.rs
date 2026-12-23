use std::fmt::Display;

use crate::{Error, Result, Vcgencmd};

impl Vcgencmd {
    pub fn measure_volts(&mut self, block: Block) -> Result<f64> {
        let response = self.command(format_args!("measure_volts {block}"))?;
        parse_response(&response)
    }
}

fn parse_response(response: &str) -> Result<f64> {
    let stripped = response
        .strip_circumfix("volt=", "V")
        .ok_or_else(|| Error::Parse(response.to_owned()))?;
    match stripped.parse() {
        Ok(volts) => Ok(volts),
        Err(_) => Err(Error::Parse(response.to_owned())),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    /// VC4 core voltage
    Core,
    /// SDRAM core voltage
    SDRamC,
    /// SDRAM I/O voltage
    SDRamI,
    /// SDRAM phy voltage
    SDRamP,
}

impl Display for Block {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Block::Core => "core",
            Block::SDRamC => "sdram_c",
            Block::SDRamI => "sdram_i",
            Block::SDRamP => "sdram_p",
        };
        write!(f, "{s}")
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Result, Vcgencmd, VcgencmdConfig,
        measure_volts::{Block, parse_response},
    };

    #[test]
    fn test_parse_response() -> Result<()> {
        let volts = parse_response("volt=0.8400V")?;
        assert_eq!(volts, 0.84);

        Ok(())
    }

    #[test]
    fn test_measure_volts() -> Result<()> {
        let mut vc = Vcgencmd::new(VcgencmdConfig::default())?;
        let core = vc.measure_volts(Block::Core)?;
        assert!(core.is_finite());
        let sdram_c = vc.measure_volts(Block::SDRamC)?;
        assert!(sdram_c.is_finite());
        let sdram_i = vc.measure_volts(Block::SDRamI)?;
        assert!(sdram_i.is_finite());
        let sdram_p = vc.measure_volts(Block::SDRamP)?;
        assert!(sdram_p.is_finite());

        Ok(())
    }
}
