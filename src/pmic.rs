//! DDR5 DIMM PMIC telemetry (JEDEC PMIC50x0) over the DIMM SMBus.
//!
//! Reads the PMIC ADC through `/dev/i2c-N`. The ZenTools helper runs as
//! root, so it can access the SMBus adapter that hosts the SPD hubs and
//! the on-DIMM PMICs.

use serde::{Deserialize, Serialize};

/// One on-DIMM PMIC reading. Fields are `None` when that rail could not
/// be sampled (or when the device is not a supported PMIC).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PmicReading {
    pub address: u8,
    pub slot: u8,
    pub vendor_id: u16,
    pub revision: u8,
    pub vdd_v: Option<f64>,
    pub vddq_v: Option<f64>,
    pub swc_v: Option<f64>,
    pub vpp_v: Option<f64>,
    pub ldo_1v8_v: Option<f64>,
    pub ldo_1v0_v: Option<f64>,
}

#[cfg(target_os = "linux")]
pub fn read_all() -> Vec<PmicReading> {
    linux::read_all()
}

#[cfg(not(target_os = "linux"))]
pub fn read_all() -> Vec<PmicReading> {
    Vec::new()
}

#[cfg(target_os = "linux")]
mod linux {
    use super::PmicReading;
    use std::fs::{self, OpenOptions};
    use std::io;
    use std::os::unix::io::{AsRawFd, RawFd};
    use std::thread::sleep;
    use std::time::Duration;

    const I2C_SLAVE: libc::c_ulong = 0x0703;
    const I2C_SMBUS: libc::c_ulong = 0x0720;
    const I2C_SMBUS_BYTE_DATA: u32 = 2;
    const I2C_SMBUS_READ: u8 = 1;
    const I2C_SMBUS_WRITE: u8 = 0;

    const PMIC_ADDRESSES: [u8; 4] = [0x48, 0x49, 0x4a, 0x4b];

    const REG_ADC_SELECT: u8 = 0x30;
    const REG_ADC_VALUE: u8 = 0x31;
    const REG_REVISION: u8 = 0x3b;
    const REG_VENDOR_HI: u8 = 0x3c;
    const REG_VENDOR_LO: u8 = 0x3d;

    const ADC_ENABLE: u8 = 0x80;
    const ADC_NULL: u8 = 4;
    const ADC_SETTLE_MS: u64 = 10;
    const ADC_RETRIES: u32 = 5;

    const SWA: u8 = 0;
    const SWB: u8 = 1;
    const SWC: u8 = 2;
    const SWD: u8 = 3;
    const LDO_1V8: u8 = 8;
    const LDO_1V0: u8 = 9;

    #[repr(C)]
    union SmbusData {
        byte: u8,
        block: [u8; 34],
    }

    #[repr(C)]
    struct I2cSmbusIoctlData {
        read_write: u8,
        command: u8,
        size: u32,
        data: *mut SmbusData,
    }

    fn select(fd: RawFd, address: u8) -> io::Result<()> {
        let rc = unsafe { libc::ioctl(fd, I2C_SLAVE, address as libc::c_ulong) };
        if rc < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    fn read_byte(fd: RawFd, register: u8) -> io::Result<u8> {
        let mut data = SmbusData { byte: 0 };
        let mut transfer = I2cSmbusIoctlData {
            read_write: I2C_SMBUS_READ,
            command: register,
            size: I2C_SMBUS_BYTE_DATA,
            data: &mut data as *mut SmbusData,
        };
        let rc = unsafe {
            libc::ioctl(
                fd,
                I2C_SMBUS,
                &mut transfer as *mut I2cSmbusIoctlData,
            )
        };
        if rc < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(unsafe { data.byte })
    }

    fn write_byte(fd: RawFd, register: u8, value: u8) -> io::Result<()> {
        let mut data = SmbusData { byte: value };
        let mut transfer = I2cSmbusIoctlData {
            read_write: I2C_SMBUS_WRITE,
            command: register,
            size: I2C_SMBUS_BYTE_DATA,
            data: &mut data as *mut SmbusData,
        };
        let rc = unsafe {
            libc::ioctl(
                fd,
                I2C_SMBUS,
                &mut transfer as *mut I2cSmbusIoctlData,
            )
        };
        if rc < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// Locate the SMBus that carries the SPD5118 hubs. The PMICs share it.
    fn find_spd_bus() -> Option<u32> {
        if let Ok(entries) = fs::read_dir("/sys/bus/i2c/devices") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                let Some((bus, address)) = name.split_once('-') else {
                    continue;
                };
                if !matches!(address, "0050" | "0051" | "0052" | "0053") {
                    continue;
                }
                let device_name = fs::read_to_string(entry.path().join("name")).unwrap_or_default();
                if device_name.trim() != "spd5118" {
                    continue;
                }
                if let Ok(bus) = bus.parse() {
                    return Some(bus);
                }
            }
        }

        let mut fallback = None;
        if let Ok(entries) = fs::read_dir("/sys/class/i2c-dev") {
            for entry in entries.flatten() {
                let file_name = entry.file_name();
                let file_name = file_name.to_string_lossy();
                let Some(bus) = file_name
                    .strip_prefix("i2c-")
                    .and_then(|value| value.parse::<u32>().ok())
                else {
                    continue;
                };
                let name = fs::read_to_string(entry.path().join("name")).unwrap_or_default();
                if name.contains("SMBus PIIX4 adapter port 0") {
                    return Some(bus);
                }
                if name.contains("SMBus") && fallback.is_none() {
                    fallback = Some(bus);
                }
            }
        }
        fallback
    }

    fn read_channel(fd: RawFd, channel: u8) -> Option<u8> {
        write_byte(fd, REG_ADC_SELECT, ADC_ENABLE | (channel << 3)).ok()?;
        sleep(Duration::from_millis(ADC_SETTLE_MS));
        for _ in 0..ADC_RETRIES {
            if let Ok(value) = read_byte(fd, REG_ADC_VALUE) {
                if value != 0 {
                    return Some(value);
                }
            }
            sleep(Duration::from_millis(2));
        }
        None
    }

    pub(super) fn read_all() -> Vec<PmicReading> {
        let Some(bus) = find_spd_bus() else {
            return Vec::new();
        };
        let Ok(file) = OpenOptions::new()
            .read(true)
            .write(true)
            .open(format!("/dev/i2c-{bus}"))
        else {
            return Vec::new();
        };
        let fd = file.as_raw_fd();
        let mut readings = Vec::new();
        let mut seen = [false; 2];

        for address in PMIC_ADDRESSES {
            let slot = ((address - 0x48) / 2) as usize;
            if seen[slot] || select(fd, address).is_err() {
                continue;
            }
            let (Ok(vendor_hi), Ok(vendor_lo)) =
                (read_byte(fd, REG_VENDOR_HI), read_byte(fd, REG_VENDOR_LO))
            else {
                continue;
            };
            let vendor_id = ((vendor_hi as u16) << 8) | vendor_lo as u16;
            if vendor_id == 0 || vendor_id == 0xffff {
                continue;
            }
            let revision = read_byte(fd, REG_REVISION).unwrap_or(0);
            let saved_select = read_byte(fd, REG_ADC_SELECT).ok();

            // Clear the previous result so the first channel cannot return a stale value.
            let _ = write_byte(fd, REG_ADC_SELECT, ADC_ENABLE | (ADC_NULL << 3));
            sleep(Duration::from_millis(5));
            let _ = read_byte(fd, REG_ADC_VALUE);

            let vdd_v = read_channel(fd, SWA).map(|raw| raw as f64 * 0.015);
            let vddq_v = read_channel(fd, SWB).map(|raw| raw as f64 * 0.015);
            let swc_v = read_channel(fd, SWC).map(|raw| raw as f64 * 0.015);
            let vpp_v = read_channel(fd, SWD).map(|raw| raw as f64 * 0.015);
            let ldo_1v8_v = read_channel(fd, LDO_1V8).map(|raw| raw as f64 * 0.015);
            let ldo_1v0_v = read_channel(fd, LDO_1V0).map(|raw| raw as f64 * 0.015);

            if let Some(saved) = saved_select {
                let _ = write_byte(fd, REG_ADC_SELECT, saved);
            }

            seen[slot] = true;
            readings.push(PmicReading {
                address,
                slot: slot as u8,
                vendor_id,
                revision,
                vdd_v,
                vddq_v,
                swc_v,
                vpp_v,
                ldo_1v8_v,
                ldo_1v0_v,
            });
        }
        readings
    }
}
