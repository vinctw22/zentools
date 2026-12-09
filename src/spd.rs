//! DDR5 SPD module identification.
//!
//! The kernel's spd5118 driver exposes the 1024-byte EEPROM at
//! `/sys/bus/i2c/devices/<bus>-0050/eeprom`. Reading it requires root,
//! which the ZenTools helper has.

use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SpdModule {
    pub slot: u8,
    pub manufacturer_id: u16,
    pub manufacturer: String,
    pub part_number: String,
    pub capacity_mb: Option<u64>,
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
        if bytes.len() < 0x227 {
            continue;
        }
        let manufacturer_id = ((bytes[0x200] as u16) << 8) | bytes[0x201] as u16;
        let part_number = String::from_utf8_lossy(&bytes[0x209..0x227])
            .trim_matches(|c: char| c == '\0' || c == ' ')
            .to_string();
        let manufacturer = manufacturer_name(bytes[0x200] & 0x7f, bytes[0x201], &part_number);
        if part_number.is_empty() {
            continue;
        }
        seen[slot] = true;
        modules.push(SpdModule {
            slot: slot as u8,
            manufacturer_id,
            manufacturer,
            part_number,
            capacity_mb: capacities.get(slot).copied(),
        });
    }
    modules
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
