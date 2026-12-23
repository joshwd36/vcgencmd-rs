use crate::{Error, Result, Vcgencmd};

impl Vcgencmd {
    /// Measure the system-on-chip temperature in ℃
    ///
    /// Equivalent to `vcgencmd measure_temp`
    pub fn measure_soc_temp(&mut self) -> Result<f64> {
        let response = self.command(format_args!("measure_temp"))?;
        parse_response(&response)
    }

    /// Measure the power-management-integrated-circuit temperature in ℃
    ///
    /// Equivalent to `vcgencmd measure_temp pmic`
    pub fn measure_pmic_temp(&mut self) -> Result<f64> {
        let response = self.command(format_args!("measure_temp pmic"))?;
        parse_response(&response)
    }
}

fn parse_response(response: &str) -> Result<f64> {
    let stripped = response
        .strip_circumfix("temp=", "'C")
        .ok_or_else(|| Error::Parse(response.to_owned()))?;
    match stripped.parse() {
        Ok(temp) => Ok(temp),
        Err(_) => Err(Error::Parse(response.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use crate::{Result, Vcgencmd, VcgencmdConfig, measure_temp::parse_response};

    #[test]
    fn test_parse_response() -> Result<()> {
        let parsed = parse_response("temp=54.5'C")?;
        assert_eq!(parsed, 54.5);
        Ok(())
    }

    #[test]
    fn test_soc_temp() -> Result<()> {
        let mut vc = Vcgencmd::new(VcgencmdConfig::default())?;
        let temp = vc.measure_soc_temp()?;
        assert!(temp.is_finite());
        Ok(())
    }

    #[test]
    fn test_pmic_temp() -> Result<()> {
        let mut vc = Vcgencmd::new(VcgencmdConfig::default())?;
        let temp = vc.measure_pmic_temp()?;
        assert!(temp.is_finite());
        Ok(())
    }
}
