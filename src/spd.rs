//! DDR5 SPD module identification and JEDEC/XMP/EXPO profile decoding.
//!
//! The kernel's spd5118 driver exposes the 1024-byte EEPROM at
//! `/sys/bus/i2c/devices/<bus>-0050/eeprom`. Reading it requires root,
//! which the ZenTools helper has.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SpdProfile {
    pub source: String,
    pub name: String,
    pub enabled: bool,
    pub mt_s: u32,
    pub tck_ps: u32,
    pub cl: Option<u32>,
    pub cl_supported: Vec<u32>,
    pub t_aa_ps: u32,
    pub t_rcd_ps: u32,
    pub t_rp_ps: u32,
    pub t_ras_ps: u32,
    pub t_rc_ps: u32,
    pub t_wr_ps: u32,
    pub t_rfc1_ns: u32,
    pub t_rfc2_ns: u32,
    pub t_rfcsb_ns: u32,
    pub t_rrd_l_ps: u32,
    pub t_ccd_l_ps: u32,
    pub t_ccd_l_wr_ps: u32,
    pub t_ccd_l_wr2_ps: u32,
    pub t_faw_ps: u32,
    pub t_ccd_l_wtr_ps: u32,
    pub t_ccd_s_wtr_ps: u32,
    pub t_rtp_ps: u32,
    pub vdd_mv: u32,
    pub vddq_mv: u32,
    pub vpp_mv: u32,
    pub checksum_ok: Option<bool>,
    pub secondary_populated: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SpdModule {
    pub slot: u8,
    pub manufacturer_id: u16,
    pub manufacturer: String,
    pub part_number: String,
    pub capacity_mb: Option<u64>,
    #[serde(default)]
    pub spd_revision: u8,
    #[serde(default)]
    pub memory_type: u8,
    #[serde(default)]
    pub module_type: u8,
    #[serde(default)]
    pub manufacture_year: Option<u16>,
    #[serde(default)]
    pub manufacture_week: Option<u8>,
    #[serde(default)]
    pub serial: Option<String>,
    #[serde(default)]
    pub jedec: Option<SpdProfile>,
    #[serde(default)]
    pub xmp: Vec<SpdProfile>,
    #[serde(default)]
    pub expo: Vec<SpdProfile>,
    #[serde(default)]
    pub xmp_header_ok: Option<bool>,
    #[serde(default)]
    pub expo_header_ok: Option<bool>,
}

pub fn read_all() -> Vec<SpdModule> {
    let mut modules = Vec::new();
    let Ok(entries) = fs::read_dir("/sys/bus/i2c/devices") else {
        return modules;
    };
    let capacities = dmi_capacities_mb();
    let mut seen = [false; 2];
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Some((_bus, address)) = name.split_once('-') else {
            continue;
        };
        let slot = match address {
            "0050" | "0051" => 0usize,
            "0052" | "0053" => 1usize,
            _ => continue,
        };
        if seen[slot] {
            continue;
        }
        let Ok(bytes) = fs::read(entry.path().join("eeprom")) else {
            continue;
        };
        let Some(mut module) = decode_bytes(slot as u8, &bytes) else {
            continue;
        };
        module.capacity_mb = capacities.get(slot).copied();
        seen[slot] = true;
        modules.push(module);
    }
    modules
}

pub fn read_file(path: &Path) -> Option<SpdModule> {
    let bytes = fs::read(path).ok()?;
    decode_bytes(0, &bytes)
}

fn decode_bytes(slot: u8, bytes: &[u8]) -> Option<SpdModule> {
    if bytes.len() < 0x400 {
        return None;
    }
    let manufacturer_id = ((bytes[0x200] as u16) << 8) | bytes[0x201] as u16;
    let part_number = ascii_at(bytes, 0x209, 0x1e);
    if part_number.is_empty() {
        return None;
    }
    let manufacturer = manufacturer_name(bytes[0x200] & 0x7f, bytes[0x201], &part_number);
    let (xmp, xmp_header_ok) = decode_xmp(bytes);
    let names: Vec<String> = xmp.iter().map(|profile| profile.name.clone()).collect();
    let (expo, expo_header_ok) = decode_expo(bytes, &names);

    let year = bcd(bytes[0x203]);
    let week = bcd(bytes[0x204]);
    let serial = format!(
        "{:02X}{:02X}{:02X}{:02X}",
        bytes[0x205], bytes[0x206], bytes[0x207], bytes[0x208]
    );

    Some(SpdModule {
        slot,
        manufacturer_id,
        manufacturer,
        part_number,
        capacity_mb: None,
        spd_revision: bytes[1],
        memory_type: bytes[2],
        module_type: bytes[3],
        manufacture_year: Some(2000 + year as u16),
        manufacture_week: Some(week),
        serial: Some(serial),
        jedec: decode_jedec(bytes),
        xmp,
        expo,
        xmp_header_ok,
        expo_header_ok,
    })
}

fn decode_jedec(bytes: &[u8]) -> Option<SpdProfile> {
    let tck = u16_at(bytes, 20) as u32;
    if tck == 0 {
        return None;
    }
    let cl_supported = supported_cls(&bytes[24..29]);
    let t_aa = u16_at(bytes, 30) as u32;
    let cl = pick_cl(&cl_supported, t_aa, tck).or_else(|| cl_from_taa(t_aa, tck));
    let mut profile = SpdProfile {
        source: "JEDEC".into(),
        name: format!("{} MT/s", mt_s(tck)),
        enabled: true,
        mt_s: mt_s(tck),
        tck_ps: tck,
        cl,
        cl_supported,
        t_aa_ps: t_aa,
        t_rcd_ps: u16_at(bytes, 32) as u32,
        t_rp_ps: u16_at(bytes, 34) as u32,
        t_ras_ps: u16_at(bytes, 36) as u32,
        t_rc_ps: u16_at(bytes, 38) as u32,
        t_wr_ps: u16_at(bytes, 40) as u32,
        t_rfc1_ns: u16_at(bytes, 42) as u32,
        t_rfc2_ns: u16_at(bytes, 44) as u32,
        t_rfcsb_ns: u16_at(bytes, 46) as u32,
        t_rrd_l_ps: u16_at(bytes, 70) as u32,
        t_ccd_l_ps: u16_at(bytes, 73) as u32,
        t_ccd_l_wr_ps: u16_at(bytes, 76) as u32,
        t_ccd_l_wr2_ps: u16_at(bytes, 79) as u32,
        t_faw_ps: u16_at(bytes, 82) as u32,
        t_ccd_l_wtr_ps: u16_at(bytes, 85) as u32,
        t_ccd_s_wtr_ps: u16_at(bytes, 88) as u32,
        t_rtp_ps: u16_at(bytes, 91) as u32,
        vdd_mv: 1100,
        vddq_mv: 1100,
        vpp_mv: 1800,
        checksum_ok: Some(crc16(&bytes[..0x1fe]) == u16_at(bytes, 0x1fe)),
        secondary_populated: true,
    };
    profile.secondary_populated = secondary_populated(&profile);
    Some(profile)
}

fn decode_xmp(bytes: &[u8]) -> (Vec<SpdProfile>, Option<bool>) {
    if bytes[0x280] != 0x0c || bytes[0x281] != 0x4a {
        return (Vec::new(), None);
    }
    let header_ok = if bytes.len() >= 0x2c0 {
        Some(crc16(&bytes[0x280..0x2be]) == u16_at(bytes, 0x2be))
    } else {
        None
    };
    let enabled = bytes[0x283];
    let names = [
        ascii_at(bytes, 0x28e, 16),
        ascii_at(bytes, 0x29e, 16),
        ascii_at(bytes, 0x2ae, 16),
    ];
    let offsets = [0x2c0usize, 0x300, 0x340, 0x380, 0x3c0];
    let mut profiles = Vec::new();
    for (index, base) in offsets.iter().enumerate() {
        if base + 0x40 > bytes.len() {
            break;
        }
        if bytes[*base..*base + 4] == *b"EXPO" {
            continue;
        }
        let tck = u16_at(bytes, base + 5) as u32;
        if tck == 0 {
            continue;
        }
        let t_aa = u16_at(bytes, base + 13) as u32;
        let checksum_ok = crc16(&bytes[*base..*base + 0x3e]) == u16_at(bytes, base + 0x3e);
        if !checksum_ok || !(100..=2000).contains(&tck) || !(1000..=50000).contains(&t_aa) {
            continue;
        }
        let cl_supported = supported_cls(&bytes[base + 7..base + 12]);
        let cl = pick_cl(&cl_supported, t_aa, tck);
        let mut profile = SpdProfile {
            source: "XMP".into(),
            name: names
                .get(index)
                .cloned()
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| format!("XMP profile {}", index + 1)),
            enabled: enabled & (1 << index) != 0,
            mt_s: mt_s(tck),
            tck_ps: tck,
            cl,
            cl_supported,
            t_aa_ps: t_aa,
            t_rcd_ps: u16_at(bytes, base + 15) as u32,
            t_rp_ps: u16_at(bytes, base + 17) as u32,
            t_ras_ps: u16_at(bytes, base + 19) as u32,
            t_rc_ps: u16_at(bytes, base + 21) as u32,
            t_wr_ps: u16_at(bytes, base + 23) as u32,
            t_rfc1_ns: u16_at(bytes, base + 25) as u32,
            t_rfc2_ns: u16_at(bytes, base + 27) as u32,
            t_rfcsb_ns: u16_at(bytes, base + 29) as u32,
            t_rrd_l_ps: u16_at(bytes, base + 31) as u32,
            t_ccd_l_wr_ps: u16_at(bytes, base + 34) as u32,
            t_ccd_l_wr2_ps: u16_at(bytes, base + 37) as u32,
            t_ccd_l_wtr_ps: u16_at(bytes, base + 40) as u32,
            t_ccd_s_wtr_ps: u16_at(bytes, base + 43) as u32,
            t_ccd_l_ps: u16_at(bytes, base + 46) as u32,
            t_rtp_ps: u16_at(bytes, base + 49) as u32,
            t_faw_ps: u16_at(bytes, base + 52) as u32,
            vdd_mv: voltage_mv(bytes[*base + 1]),
            vddq_mv: voltage_mv(bytes[*base + 2]),
            vpp_mv: voltage_mv(bytes[*base]),
            checksum_ok: Some(checksum_ok),
            secondary_populated: false,
        };
        profile.secondary_populated = secondary_populated(&profile);
        profiles.push(profile);
    }
    (profiles, header_ok)
}

fn decode_expo(bytes: &[u8], names: &[String]) -> (Vec<SpdProfile>, Option<bool>) {
    if bytes[0x340..0x344] != *b"EXPO" {
        return (Vec::new(), None);
    }
    let header_ok = Some(crc16(&bytes[0x340..0x3be]) == u16_at(bytes, 0x3be));
    let enabled = bytes[0x345];
    let mut profiles = Vec::new();
    for (index, base) in [0x34ausize, 0x372].iter().enumerate() {
        let tck = u16_at(bytes, base + 4) as u32;
        if tck == 0 {
            continue;
        }
        let t_aa = u16_at(bytes, base + 6) as u32;
        let mut profile = SpdProfile {
            source: "EXPO".into(),
            name: names
                .get(index)
                .cloned()
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| format!("EXPO profile {}", index + 1)),
            enabled: enabled & (1 << index) != 0,
            mt_s: mt_s(tck),
            tck_ps: tck,
            cl: cl_from_taa(t_aa, tck),
            cl_supported: Vec::new(),
            t_aa_ps: t_aa,
            t_rcd_ps: u16_at(bytes, base + 8) as u32,
            t_rp_ps: u16_at(bytes, base + 10) as u32,
            t_ras_ps: u16_at(bytes, base + 12) as u32,
            t_rc_ps: u16_at(bytes, base + 14) as u32,
            t_wr_ps: u16_at(bytes, base + 16) as u32,
            t_rfc1_ns: u16_at(bytes, base + 18) as u32,
            t_rfc2_ns: u16_at(bytes, base + 20) as u32,
            t_rfcsb_ns: u16_at(bytes, base + 22) as u32,
            t_rrd_l_ps: u16_at(bytes, base + 24) as u32,
            t_ccd_l_ps: u16_at(bytes, base + 26) as u32,
            t_ccd_l_wr_ps: u16_at(bytes, base + 28) as u32,
            t_ccd_l_wr2_ps: u16_at(bytes, base + 30) as u32,
            t_faw_ps: u16_at(bytes, base + 32) as u32,
            t_ccd_l_wtr_ps: u16_at(bytes, base + 34) as u32,
            t_ccd_s_wtr_ps: u16_at(bytes, base + 36) as u32,
            t_rtp_ps: u16_at(bytes, base + 38) as u32,
            vdd_mv: voltage_mv(bytes[*base]),
            vddq_mv: voltage_mv(bytes[*base + 1]),
            vpp_mv: voltage_mv(bytes[*base + 2]),
            checksum_ok: header_ok,
            secondary_populated: true,
        };
        profile.secondary_populated = secondary_populated(&profile);
        profiles.push(profile);
    }
    (profiles, header_ok)
}

fn secondary_populated(profile: &SpdProfile) -> bool {
    profile.t_rrd_l_ps != 0
        || profile.t_ccd_l_ps != 0
        || profile.t_ccd_l_wr_ps != 0
        || profile.t_ccd_l_wr2_ps != 0
        || profile.t_faw_ps != 0
        || profile.t_ccd_l_wtr_ps != 0
        || profile.t_ccd_s_wtr_ps != 0
        || profile.t_rtp_ps != 0
}

fn u16_at(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn crc16(bytes: &[u8]) -> u16 {
    let mut crc: u32 = 0;
    for &byte in bytes {
        crc ^= (byte as u32) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
            crc &= 0xffff;
        }
    }
    crc as u16
}

fn voltage_mv(code: u8) -> u32 {
    // JEDEC encodes 1.10 V as 0x22: 1.00 V in the high bits plus 2 x 5 mV.
    ((code as u32 >> 5) * 100 + (code as u32 & 0x1f) * 5) * 10
}

fn mt_s(tck_ps: u32) -> u32 {
    if tck_ps == 0 {
        return 0;
    }
    let raw = 2_000_000.0 / tck_ps as f64;
    ((raw / 100.0).round() * 100.0) as u32
}

fn ticks(time_ps: u32, tck_ps: u32) -> u32 {
    if time_ps == 0 || tck_ps == 0 {
        return 0;
    }
    (time_ps as f64 * 0.997 / tck_ps as f64).ceil() as u32
}

fn supported_cls(mask: &[u8]) -> Vec<u32> {
    let mut values = Vec::new();
    for cl in (20u32..=98).step_by(2) {
        let bit = (cl - 20) / 2;
        if let Some(byte) = mask.get((bit / 8) as usize) {
            if *byte & (1u8 << (bit % 8)) != 0 {
                values.push(cl);
            }
        }
    }
    values
}

fn pick_cl(supported: &[u32], t_aa_ps: u32, tck_ps: u32) -> Option<u32> {
    supported
        .iter()
        .copied()
        .find(|cl| (*cl as f64 * tck_ps as f64) >= (t_aa_ps as f64 * 0.997))
}

fn cl_from_taa(t_aa_ps: u32, tck_ps: u32) -> Option<u32> {
    if t_aa_ps == 0 || tck_ps == 0 {
        return None;
    }
    let mut cl = ticks(t_aa_ps, tck_ps);
    if cl % 2 != 0 {
        cl += 1;
    }
    Some(cl)
}

fn ascii_at(bytes: &[u8], offset: usize, len: usize) -> String {
    bytes
        .get(offset..offset + len)
        .map(|value| {
            String::from_utf8_lossy(value)
                .trim_matches(|c: char| c == '\0' || c == ' ')
                .to_string()
        })
        .unwrap_or_default()
}

fn bcd(value: u8) -> u8 {
    (value >> 4) * 10 + (value & 0x0f)
}

/// Populated DIMM capacities from SMBIOS Type 17 records (in MiB).
fn dmi_capacities_mb() -> Vec<u64> {
    let Ok(data) = fs::read("/sys/firmware/dmi/tables/DMI") else {
        return Vec::new();
    };
    let mut capacities = Vec::new();
    let mut offset = 0usize;
    while offset + 4 <= data.len() {
        let structure_type = data[offset];
        let length = data[offset + 1] as usize;
        if length < 4 || offset + length > data.len() {
            break;
        }
        if structure_type == 127 {
            break;
        }
        if structure_type == 17 && length >= 0x20 {
            let size = u16::from_le_bytes([data[offset + 0x0c], data[offset + 0x0d]]);
            let capacity_mb = if size == 0x7fff {
                u32::from_le_bytes([
                    data[offset + 0x1c],
                    data[offset + 0x1d],
                    data[offset + 0x1e],
                    data[offset + 0x1f],
                ]) as u64
            } else if size == 0 || size == 0xffff {
                0
            } else if size & 0x8000 != 0 {
                (size & 0x7fff) as u64 / 1024
            } else {
                size as u64
            };
            if capacity_mb > 0 {
                capacities.push(capacity_mb);
            }
        }
        let mut next = offset + length;
        while next + 1 < data.len() && !(data[next] == 0 && data[next + 1] == 0) {
            next += 1;
        }
        offset = next + 2;
    }
    capacities
}

/// Total installed DIMM capacity from SMBIOS Type 17 records (in MiB).
pub fn installed_capacity_mb() -> Option<u64> {
    let capacities = dmi_capacities_mb();
    let total: u64 = capacities.iter().sum();
    (total > 0).then_some(total)
}

fn manufacturer_name(bank: u8, id: u8, part_number: &str) -> String {
    let name = match (bank, id) {
        (0, 0x2c) if part_number.starts_with("CT") => "Crucial",
        (0, 0x2c) => "Micron",
        (0, 0xce) => "Samsung",
        (0, 0xad) => "SK hynix",
        (0, 0x98) => "Kingston",
        (0, 0x4f) => "Transcend",
        (0, 0x9b) => "Crucial",
        _ => return format!("JEDEC {bank:02X}:{id:02X}"),
    };
    name.to_string()
}
