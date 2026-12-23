use vcgencmd_rs::{
    Result, Vcgencmd, VcgencmdConfig, measure_clock::ClockType, measure_volts::Block,
};

fn main() -> Result<()> {
    let mut vc = Vcgencmd::new(VcgencmdConfig::default())?;

    let soc_temp = vc.measure_soc_temp()?;
    println!("SoC temp: {soc_temp}℃");

    let pmic_temp = vc.measure_pmic_temp()?;
    println!("PMIC temp: {pmic_temp}℃");

    let throttled = vc.get_throttled()?;
    println!(
        "Throttled: {:#x}
    Undervoltage detected: {}
    Arm frequency capped: {}
    Currently throttled: {}
    Soft temperature limit active: {}
    Undervoltage has occurred: {}
    Arm frequency capping has occurred: {}
    Throttling has occurred: {}
    Soft temperature limit has occurred: {}
",
        throttled.raw_response(),
        throttled.undervoltage_detected(),
        throttled.arm_frequency_capped(),
        throttled.currently_throttled(),
        throttled.soft_temperature_limit_active(),
        throttled.undervoltage_has_occurred(),
        throttled.arm_frequency_capping_has_occurred(),
        throttled.throttling_has_occurred(),
        throttled.soft_temperature_limit_has_occurred()
    );

    let arm = vc.measure_clock(ClockType::Arm)?;
    let core = vc.measure_clock(ClockType::Core)?;
    let h264 = vc.measure_clock(ClockType::H264)?;
    let isp = vc.measure_clock(ClockType::ISP)?;
    let v3d = vc.measure_clock(ClockType::V3D)?;
    let uart = vc.measure_clock(ClockType::UART)?;
    let pwm = vc.measure_clock(ClockType::PWM)?;
    let emmc = vc.measure_clock(ClockType::EMMC)?;
    let pixel = vc.measure_clock(ClockType::Pixel)?;
    let vec = vc.measure_clock(ClockType::Vec)?;
    let hdmi = vc.measure_clock(ClockType::HDMI)?;
    let dpi = vc.measure_clock(ClockType::DPI)?;

    println!(
        "Clocks:
    Arm core(s): {}
    GPU core: {}
    H.264 block: {}
    Image Sensor Pipeline: {}
    3D block: {}
    UART: {}
    PWM block (analogue audio output): {}
    SD card interface: {}
    Pixel valves: {}
    Analogue video encoder: {}
    HDMI: {}
    Display Parallel Interface: {}
",
        arm.pretty_print(),
        core.pretty_print(),
        h264.pretty_print(),
        isp.pretty_print(),
        v3d.pretty_print(),
        uart.pretty_print(),
        pwm.pretty_print(),
        emmc.pretty_print(),
        pixel.pretty_print(),
        vec.pretty_print(),
        hdmi.pretty_print(),
        dpi.pretty_print()
    );

    let core_volts = vc.measure_volts(Block::Core)?;
    let sdram_c_volts = vc.measure_volts(Block::SDRamC)?;
    let sdram_i_volts = vc.measure_volts(Block::SDRamI)?;
    let sdram_p_volts = vc.measure_volts(Block::SDRamP)?;

    println!(
        "Volts:
    VC4 core voltage: {}V
    SDRAM core voltage: {}V
    SDRAM I/O voltage: {}V
    SDRAM phy voltage: {}V
",
        core_volts, sdram_c_volts, sdram_i_volts, sdram_p_volts
    );

    Ok(())
}
