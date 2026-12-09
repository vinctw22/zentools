use zentools::spd;

pub fn handle() {
    let modules = spd::read_all();
    if modules.is_empty() {
        println!("No DDR5 SPD data (requires root and an spd5118 device).");
        return;
    }
    if let Some(capacity) = spd::installed_capacity_mb() {
        println!("Installed capacity: {} MB", capacity);
    }
    for module in modules {
        println!(
            "DIMM {}: {} {} (JEDEC 0x{:04X})",
            module.slot + 1,
            module.manufacturer,
            module.part_number,
            module.manufacturer_id
        );
    }
}
