use zentools::pmic;

pub fn handle() {
    let readings = pmic::read_all();
    if readings.is_empty() {
        println!("No DDR5 DIMM PMIC detected (requires i2c access; run as root).");
        return;
    }
    for reading in readings {
        println!(
            "DIMM {}: PMIC 0x{:02X} vendor 0x{:04X} rev 0x{:02X}",
            reading.slot + 1,
            reading.address,
            reading.vendor_id,
            reading.revision
        );
        for (label, value) in [
            ("VDD", reading.vdd_v),
            ("VDDQ", reading.vddq_v),
            ("SWC", reading.swc_v),
            ("VPP", reading.vpp_v),
            ("LDO 1.8V", reading.ldo_1v8_v),
            ("LDO 1.0V", reading.ldo_1v0_v),
        ] {
            match value {
                Some(value) => println!("  {label:<9} {value:.3} V"),
                None => println!("  {label:<9} N/A"),
            }
        }
    }
}
