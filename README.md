# zentools

AMD Ryzen CPU management and monitoring tool for Linux.

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust-orange.svg)](https://www.rust-lang.org/)

EPP power profile control, SMU telemetry monitoring, and DDR4/DDR5 memory timing readout in a single binary. Supports Zen 2 through Zen 5.

An optional **Qt 6 / QML desktop app** adds live graphs, per-core telemetry,
per-channel memory tables, firmware capture import, EPP profiles, and idle/load
snapshot comparisons. The interface runs as your normal user; hardware access
is authorized separately.

```bash
just run-gui             # build and launch (Qt 6 development packages + LLD)
just run-gui --demo      # preview with simulated telemetry; hardware writes disabled
just install-gui         # optional release build + user desktop launcher
```

See [the GUI guide](docs/gui.md) for dependencies and usage, including the
optional [system service with Unix socket IPC](docs/gui.md#system-service-and-ipc).

## Linux DDR5 telemetry fork

This fork is tested on the following configuration:

| Component | Detail |
|-----------|--------|
| CPU | AMD Ryzen 9 7900X (Raphael, Zen 4, family 19h model 61h) |
| Motherboard | ASRock B650M-HDV/M.2, BIOS 4.21, AGESA ComboAm5PI 1.3.0.1 |
| Memory | 2 × Crucial CT64G56C46U5.M16B1 (64 GB DDR5-5600, running DDR5-6000 CL40) |
| OS | Fedora 45, kernel 7.3.8 |
| Telemetry | `ryzen_smu` 0.1.7 |

Changes on top of upstream:

- **Per-DIMM DDR5 PMIC telemetry** through `i2c-dev`: VDD, VDDQ, VPP, the
  1.8 V / 1.0 V LDOs, plus the JEDEC PMIC50x0 ADC sequence.
- **SPD module identification and profiles**: manufacturer, part number,
  per-DIMM capacity, JEDEC baseline timings, XMP 3.0 profiles, and EXPO
  profiles, with CRC checks.
- **Raphael PM table 0x540004** parsing: MCLK / UCLK / FCLK, PPT / TDC / EDC
  limits and currents, VSOC, VDD MISC, and CLDO VDDP.
- **Memory mapping decode**: BGS / BGS Alt status using the UMC decode from
  [memtimings-linux](https://github.com/connor-gh/memtimings-linux), plus
  tRCpb, tRPpb, tRFCsb (ns), tRRDDLR, tFAWSLR / tFAWDLR, tWRPRE, tRDPRE, and
  the refresh mode.
- **Desktop UI**: dark Qt/QML theme, board / BIOS / AGESA / memory summary on
  the Overview page, a collapsible per-core section, and the DIMM PMIC and
  module rows on the Memory page.
- Fixed the stale `Waiting for system authorization...` banner after a
  successful hardware authorization.

Known limitations:

- BGS / BGS Alt come from the UMC registers. Linux has no AMD_ACPI WMI, so the
  BIOS `BankSwapMode` value itself is not readable; only the resolved UMC state
  is shown.
- ODT / RTT / drive-strength settings and CPU VDDIO come from APOB/WMI and are
  not exposed on Linux.
- Per-bank / per-rank fields can legitimately read `0` when AGESA leaves them
  on auto; `tWRPRE` / `tRDPRE` can be `N/A` on Raphael.

GUI build note for this configuration: Qt 6.12.1 was used from the official
online installer (`QMAKE=~/Qt/6.12.1/gcc_64/bin/qmake`), with
`RUSTFLAGS="-C target-cpu=native -C link-arg=-fuse-ld=lld"` and the Fedora
`gcc-c++`, `cmake`, `make`, `lld`, and `mesa-libGL-devel` packages.

### SPD profiles on the tested kit

The Crucial `CT64G56C46U5.M16B1` modules carry both XMP 3.0 and EXPO data.
The XMP profiles have primary timings but no secondary block; the EXPO
profiles are complete.

| Source | Profile | VDD / VDDQ / VPP | tAA / tRCD / tRP | tRAS / tRC | tRFC1 | Secondary | CRC |
|--------|---------|------------------|------------------|------------|-------|-----------|-----|
| JEDEC | 5600 MT/s CL46 | 1.10 / 1.10 / 1.80 V | 16.0 / 16.0 / 16.0 ns | 32.0 / 48.0 ns | 410 ns | full | OK |
| XMP | 5600 CL46 | 1.10 / 1.10 / 1.80 V | 16.4 / 16.0 / 16.0 ns | 32.0 / 48.0 ns | 410 ns | not populated | OK |
| XMP | 5200 CL42 | 1.10 / 1.10 / 1.80 V | 16.0 / 16.0 / 16.0 ns | 32.0 / 48.0 ns | 410 ns | not populated | OK |
| EXPO | 5600 CL46 | 1.10 / 1.10 / 1.80 V | 16.4 / 16.0 / 16.0 ns | 32.0 / 48.0 ns | 410 ns | full | OK |
| EXPO | 5200 CL42 | 1.10 / 1.10 / 1.80 V | 16.0 / 16.0 / 16.0 ns | 32.0 / 48.0 ns | 410 ns | full | OK |

## GUI and CLI

The desktop app is primarily the tuning surface:

- **Memory** is the working area for controller timings, subtimings, BGS /
  BGS Alt, and the per-DIMM PMIC voltages.
- **Overview** summarizes the platform (CPU, board, BIOS, AGESA, memory
  capacity), clocks, voltages, PPT / TDC / EDC, and the collapsible per-core
  view.

### Memory

![ZenTools Memory page](docs/images/zentools-memory.png)

![ZenTools SPD profiles](docs/images/zentools-spd-profiles.png)

The Memory page shows the live DDR5 speed and per-DIMM capacity, the SPD
module part number, MCLK / command rate / gear-down / power-down / nitro, and
the DIMM PMIC VDD, VDDQ, and VPP rails. The four timing cards cover Primary,
Secondary & refresh, Tertiary, and Additional subtimings; the Raphael
additions include tRCpb / tRPpb, tRFC (ns), tRFCsb (ns), tREFI (ns),
tRRDDLR, tFAWSLR / tFAWDLR, tWRPRE / tRDPRE, and the refresh mode. BGS and
BGS Alt are decoded from the UMC registers (Enabled / Disabled). The SPD
PROFILES panel groups the JEDEC baseline, XMP 3.0, and EXPO profiles with their
primary and secondary timings; XMP reports `not populated` where the module
leaves secondary timings empty.

### Overview

![ZenTools Overview page](docs/images/zentools-overview.png)

The Overview page shows the board, BIOS, AGESA, and memory summary, the live
MCLK / UCLK / FCLK, core / SoC / VDD MISC / VDDP voltages, PPT / TDC / EDC
consumption and limits, and the per-core section (collapsed by default).

### CLI

The CLI remains the headless, scriptable path:

- `zentools pmic` — per-DIMM PMIC VDD / VDDQ / VPP and LDO readings.
- `zentools spd` — DIMM manufacturer, part number, capacity, and JEDEC /
  XMP 3.0 / EXPO profiles. Use `--file <dump>` to decode a saved 1024-byte
  SPD image.
- `zentools mem` — primary timings and subtimings for every channel; add
  `--raw` for the captured UMC registers and refresh banks.
- `zentools smu info` — SMU version, codename, PM table version and size.
- `zentools smu pm-table` — decode the Raphael 0x540004 PM table (clocks,
  PPT / TDC / EDC, voltages).
- `zentools smu monitor` — live temperature, power, voltage, and per-core
  telemetry.
- `zentools-helper` — privileged helper used by the GUI through `pkexec` or
  the optional Unix-socket service.

## Features

| Command | What it does | Requires |
|---------|-------------|----------|
| `zentools epp show` | Show current EPP power profile for all CPUs | sudo, amd-pstate driver |
| `zentools epp performance` | Set max performance profile | sudo |
| `zentools -p0` .. `zentools -p3` | Quick EPP level (0=perf, 1=bal-perf, 2=bal-power, 3=power) | sudo |
| `zentools smu info` | SMU version, codename, PM table info | sudo, ryzen_smu module |
| `zentools smu monitor` | Live CPU monitoring (temp, power, voltage, per-core) | sudo |
| `zentools smu debug` | Full diagnostic dump (driver, registers, PM table scan) | sudo |
| `zentools smu pm-table -f` | Read PM table (use `--raw` for hex dump) | sudo, ryzen_smu module |
| `zentools mem` | Show primary timings and subtimings for every detected channel | sudo, readable ryzen_smu metadata for DDR5 detection |
| `zentools mem --raw` | Include captured UMC registers and all refresh banks | sudo |

## Install

### Fedora (tested)

This fork was built and tested on Fedora 45 with Rust 1.100.1 and Qt 6.12.1.

Install the build dependencies:

```sh
sudo dnf install -y gcc-c++ cmake make lld mesa-libGL-devel kernel-devel i2c-tools dmidecode
```

Qt 6.12.1 was installed with the official online installer; point `QMAKE` at it.
Fedora's Qt 6 development packages should also work if they provide Qt 6.5 or
newer.

Build the CLI and helper:

```sh
cargo build --release --bin zentools --bin zentools-helper
```

Build the desktop app:

```sh
export QMAKE="$HOME/Qt/6.12.1/gcc_64/bin/qmake"
export RUSTFLAGS="-C target-cpu=native -C link-arg=-fuse-ld=lld"
cargo build --release -p zentools-gui --no-default-features --bin zentools-gui
```

Install the CLI:

```sh
sudo install -m 0755 target/release/zentools /usr/local/bin/zentools
```

The GUI loads `zentools-helper` from the same directory as the GUI binary. A
per-user layout:

```sh
mkdir -p ~/zentools-gui-run
cp target/release/zentools-gui target/release/zentools-helper ~/zentools-gui-run/
```

Run it with the Qt 6.12.1 runtime:

```sh
export LD_LIBRARY_PATH="$HOME/Qt/6.12.1/gcc_64/lib"
export QML_IMPORT_PATH="$HOME/Qt/6.12.1/gcc_64/qml"
export QT_PLUGIN_PATH="$HOME/Qt/6.12.1/gcc_64/plugins"
~/zentools-gui-run/zentools-gui
```

Load the telemetry modules:

```sh
sudo modprobe ryzen_smu  # PM table and SMU telemetry
sudo modprobe msr        # RAPL package power
```

`ryzen_smu` is not in Fedora's tree; build it against the running kernel. The
`kernel-devel` package must match `uname -r`:

```sh
git clone https://github.com/amkillam/ryzen_smu.git
cd ryzen_smu
make
sudo install -D -m 0644 ryzen_smu.ko "/lib/modules/$(uname -r)/extra/ryzen_smu.ko"
sudo depmod -a
echo ryzen_smu | sudo tee /etc/modules-load.d/ryzen_smu.conf
sudo modprobe ryzen_smu
```

### Build from source (other distributions)

```bash
git clone --branch Fedora-b650m-hdvm2 https://github.com/vinctw22/zentools.git
cd zentools

# Build + install to ~/.local/bin with symlinks
just install

# Or into /usr/local/bin (via sudo)
just install --system

# Or manually
cargo build --release
sudo cp target/release/zentools /usr/local/bin/
```

The `just install` command creates busybox-style symlinks so you can also run:
- `zen-epp show` instead of `zentools epp show`
- `zen-smu info` instead of `zentools smu info`
- `zen-mem` instead of `zentools mem`

### Prerequisites

- AMD Ryzen CPU (Zen 2 or newer)
- Rust 1.100.0+ (edition 2024)
- Linux with root access
- `amd-pstate` driver in active mode (for EPP)
- [`ryzen_smu`](https://github.com/amkillam/ryzen_smu) kernel module (for SMU features, optional for basic monitoring)

```bash
# Load ryzen_smu
sudo modprobe ryzen_smu

# Load msr module (for RAPL power monitoring without ryzen_smu)
sudo modprobe msr
```

## CPU Support

| Generation | Desktop | PM Table | Memory Timings |
|-----------|---------|----------|----------------|
| Zen 2 | Matisse (3000) | Full (20 fields + per-core) | DDR4 |
| Zen 3 | Vermeer (5000) | Full (shared with Zen 2) | DDR4 |
| Zen 4 | Raphael (7000) | Partial (5 fields + per-core) | DDR5 |
| Zen 5 | Granite Ridge (9000) | Partial (8 fields, clocks + voltages) | DDR5 |

EPP control and direct register monitoring (temperature, RAPL power) work on all generations. PM table field mapping varies — see [docs/pmtable.md](docs/pmtable.md) for the full offset reference.

## Quick Examples

```bash
# Set performance mode
sudo zen -p0

# Live monitoring
sudo zen smu monitor

# Memory timings
sudo zen mem

# Per-channel subtimings and refresh-bank register values
sudo zen mem --raw

# Full diagnostic
sudo zen smu debug

# Check what data sources are available
sudo zen smu check
```

## Documentation

| Document | Contents |
|----------|----------|
| [docs/architecture.md](docs/architecture.md) | Project structure, module design, separation of concerns |
| [docs/detection.md](docs/detection.md) | CPU identification, tiered data sources, register addresses |
| [docs/pmtable.md](docs/pmtable.md) | PM table versions, field offset maps, reverse engineering guide |
| [docs/memory.md](docs/memory.md) | UMC register map, DDR4/DDR5 differences, timing parameters |
| [docs/probing.md](docs/probing.md) | AOD firmware getters, electrical settings, frequency and power experiments |
| [docs/gui.md](docs/gui.md) | Desktop app setup, EPP profiles, capture comparison and Qt architecture |
| [docs/dependencies.md](docs/dependencies.md) | Crate dependencies, system requirements, build profile |

## Development

```bash
just check    # Run lint + compile check + all tests
just test     # Run tests only
just lint     # Clippy with warnings as errors
just fmt      # Format code
just build    # Release build
just install  # Build + install + create symlinks
```

## Helping with Zen 5

AMD does not publish PM table documentation. Only 8 of ~613 potential fields are mapped for Zen 5. If you have a Ryzen 9000 series CPU:

```bash
# Capture idle
sudo zen smu pm-table -f --raw > idle.txt

# Run a stress test, then capture
sudo zen smu pm-table -f --raw > load.txt

# Compare
diff idle.txt load.txt
```

Correlate changing offsets with known values from `sensors`, `zen smu debug`, or `zen mem`. See [docs/pmtable.md](docs/pmtable.md) for details.

## Credits

This project builds on the work of several open-source projects:

**[ryzen_smu](https://github.com/amkillam/ryzen_smu)** by [@leogx9r](https://github.com/leogx9r) and [@amkillam](https://github.com/amkillam) (GPL-2.0)
The kernel module that exposes the SMU interface. PM table access, SMU mailbox addresses, and codename mappings all originate from this project. The `monitor_cpu.py` script provided the Zen 2/3 PM table offset map.

**[ZenStates-Core](https://github.com/irusanov/ZenStates-Core)** by [@irusanov](https://github.com/irusanov) (MIT)
The 8 confirmed Zen 5 PM table offsets (FCLK, UCLK, MCLK, VDDCR_SOC, VDD_MISC, CLDO_VDDP, CLDO_VDDG_IOD, CLDO_VDDG_CCD) come from the `PowerTable.cs` reverse engineering work.

**[ZenTimings](https://github.com/irusanov/ZenTimings)** by [@irusanov](https://github.com/irusanov) (MIT)
The UMC register map for DDR4/DDR5 memory timing readout. Register addresses, bit field layouts, and DDR4 vs DDR5 differences are all derived from this Windows tool — `zen mem` is essentially the Linux port.

**[ryzen_smu_hwmon](https://github.com/FrozenGalaxy/ryzen_smu_hwmon)** by [@FrozenGalaxy](https://github.com/FrozenGalaxy)
Zen 4 (Raphael/7950X3D) PM table offsets for temperature, power, and voltage.

**[zenpower5](https://github.com/mattkeenan/zenpower5)** by [@mattkeenan](https://github.com/mattkeenan)
Zen 5 temperature register addresses and RAPL power monitoring approach.

**[kylon/ryzen_smu](https://github.com/kylon/ryzen_smu)** — Additional Zen 5 PM table version/size mappings.

**[Death4two/RyzenSMUDebug-LINUX](https://github.com/Death4two/RyzenSMUDebug-LINUX)** — Granite Ridge SMU command references.

## Disclaimer

This software talks directly to your CPU's hardware registers. It reads PCI config space, MSR registers, and pokes around in memory controller internals that AMD pretends don't exist.

**EPP control** is safe — it writes to the same sysfs interface your desktop environment uses. **SMU monitoring** is read-only — we look but don't touch. **Memory timing readout** is also read-only.

That said:

THIS SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND. IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR ANY CLAIM, DAMAGES, OR OTHER LIABILITY ARISING FROM THE USE OF THIS SOFTWARE, INCLUDING BUT NOT LIMITED TO:

- Your CPU spontaneously deciding it's had enough
- Incorrect readings leading to incorrect conclusions leading to incorrect BIOS settings leading to an expensive paperweight
- The existential dread of discovering your "DDR5-6000" is actually running at 4800 because you forgot to enable EXPO
- Kernel panics from loading sketchy out-of-tree kernel modules (looking at you, ryzen_smu)
- Your cat walking across the keyboard while `zen smu monitor` is running with sudo

If your silicon catches fire, you get to keep both pieces. We tested this on exactly one (1) AMD Ryzen 9 9950X and it's still alive. Your results may vary. Probably fine. No promises.

## License

MIT. See [LICENSE](LICENSE).

## Origin

Started as a bash script called `eppcli` for toggling EPP settings. Grew into a Rust project when the author wanted SMU monitoring on a Zen 5 system and discovered that AMD's idea of documentation is "buy the chip and figure it out yourself."
