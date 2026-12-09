use std::path::PathBuf;
use zentools::spd::{self, SpdProfile};

pub fn handle(file: Option<PathBuf>) {
    let modules = match file {
        Some(path) => spd::read_file(&path).into_iter().collect(),
        None => spd::read_all(),
    };
    if modules.is_empty() {
        println!("No DDR5 SPD data (requires root and an spd5118 device).");
        return;
    }
    for module in modules {
        println!(
            "DIMM {}: {} {} (JEDEC 0x{:04X}, SPD {}.{}, type 0x{:02X})",
            module.slot + 1,
            module.manufacturer,
            module.part_number,
            module.manufacturer_id,
            module.spd_revision >> 4,
            module.spd_revision & 0x0f,
            module.memory_type
        );
        if let Some(capacity) = module.capacity_mb {
            println!("  capacity: {capacity} MB");
        }
        if let (Some(year), Some(week)) = (module.manufacture_year, module.manufacture_week) {
            println!("  made: {year}-W{week:02}");
        }
        if let Some(serial) = &module.serial {
            println!("  serial: {serial}");
        }
        if let Some(profile) = &module.jedec {
            print_profile(profile);
        }
        for profile in &module.xmp {
            print_profile(profile);
        }
        for profile in &module.expo {
            print_profile(profile);
        }
    }
}

fn print_profile(profile: &SpdProfile) {
    let state = if profile.source != "JEDEC" && !profile.enabled {
        " [disabled]"
    } else {
        ""
    };
    let crc = match profile.checksum_ok {
        Some(true) => "CRC OK",
        Some(false) => "CRC BAD",
        None => "CRC N/A",
    };
    println!(
        "  {} {}{} {} MT/s CL{} VDD {:.2} V VDDQ {:.2} V VPP {:.2} V {}",
        profile.source,
        profile.name,
        state,
        profile.mt_s,
        profile
            .cl
            .map_or_else(|| "N/A".to_string(), |cl| cl.to_string()),
        profile.vdd_mv as f64 / 1000.0,
        profile.vddq_mv as f64 / 1000.0,
        profile.vpp_mv as f64 / 1000.0,
        crc
    );
    if !profile.cl_supported.is_empty() {
        let values: Vec<String> = profile
            .cl_supported
            .iter()
            .map(|cl| cl.to_string())
            .collect();
        println!("    CL supported: {}", values.join(", "));
    }
    if profile.t_aa_ps > 0 {
        println!(
            "    tAA {:.2} ns ({}), tRCD {:.2} ns ({}), tRP {:.2} ns ({}), tRAS {:.2} ns ({}), tRC {:.2} ns ({}), tWR {:.2} ns ({})",
            profile.t_aa_ps as f64 / 1000.0,
            cycles(profile.t_aa_ps, profile.tck_ps),
            profile.t_rcd_ps as f64 / 1000.0,
            cycles(profile.t_rcd_ps, profile.tck_ps),
            profile.t_rp_ps as f64 / 1000.0,
            cycles(profile.t_rp_ps, profile.tck_ps),
            profile.t_ras_ps as f64 / 1000.0,
            cycles(profile.t_ras_ps, profile.tck_ps),
            profile.t_rc_ps as f64 / 1000.0,
            cycles(profile.t_rc_ps, profile.tck_ps),
            profile.t_wr_ps as f64 / 1000.0,
            cycles(profile.t_wr_ps, profile.tck_ps)
        );
        println!(
            "    tRFC1 {} ns, tRFC2 {} ns, tRFCsb {} ns",
            profile.t_rfc1_ns, profile.t_rfc2_ns, profile.t_rfcsb_ns
        );
        if profile.secondary_populated {
            println!(
                "    tRRD_L {:.2} ns ({}), tCCD_L {:.2} ns ({}), tCCD_L_WR {:.2} ns ({}), tCCD_L_WR2 {:.2} ns ({})",
                profile.t_rrd_l_ps as f64 / 1000.0,
                cycles(profile.t_rrd_l_ps, profile.tck_ps),
                profile.t_ccd_l_ps as f64 / 1000.0,
                cycles(profile.t_ccd_l_ps, profile.tck_ps),
                profile.t_ccd_l_wr_ps as f64 / 1000.0,
                cycles(profile.t_ccd_l_wr_ps, profile.tck_ps),
                profile.t_ccd_l_wr2_ps as f64 / 1000.0,
                cycles(profile.t_ccd_l_wr2_ps, profile.tck_ps)
            );
            println!(
                "    tFAW {:.2} ns ({}), tCCD_L_WTR {:.2} ns ({}), tCCD_S_WTR {:.2} ns ({}), tRTP {:.2} ns ({})",
                profile.t_faw_ps as f64 / 1000.0,
                cycles(profile.t_faw_ps, profile.tck_ps),
                profile.t_ccd_l_wtr_ps as f64 / 1000.0,
                cycles(profile.t_ccd_l_wtr_ps, profile.tck_ps),
                profile.t_ccd_s_wtr_ps as f64 / 1000.0,
                cycles(profile.t_ccd_s_wtr_ps, profile.tck_ps),
                profile.t_rtp_ps as f64 / 1000.0,
                cycles(profile.t_rtp_ps, profile.tck_ps)
            );
        } else {
            println!("    secondary timings: not populated");
        }
    }
}

fn cycles(time_ps: u32, tck_ps: u32) -> String {
    if tck_ps == 0 {
        "N/A".into()
    } else {
        format!("{}", (time_ps as f64 * 0.997 / tck_ps as f64).ceil() as u32)
    }
}
