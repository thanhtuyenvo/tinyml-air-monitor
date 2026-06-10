# Setup

Toolchain and flashing instructions for the air-monitor firmware.

**Target hardware:** ST Nucleo-F401RE (STM32F401RE, ARM Cortex-M4F)

| Parameter | Value |
| --- | --- |
| Rust target | `thumbv7em-none-eabihf` |
| probe-rs chip | `STM32F401RETx` |
| User LED (LD2) | `PA5` |

References: Nucleo-F401RE user manual (UM1724), STM32F401 reference manual (RM0368).

## Prerequisites

- Windows 10/11
- Nucleo-F401RE board and a USB cable

## Installation

### 1. Rust toolchain

Install via [rustup](https://rustup.rs). To avoid the MSVC build-tools
dependency, use the GNU host:

```
rustup-init.exe --default-host x86_64-pc-windows-gnu
```

### 2. Cross-compilation target

```
rustup target add thumbv7em-none-eabihf
```

### 3. probe-rs

Install per the [probe-rs guide](https://probe.rs). Provides `cargo flash`
and `cargo run`.

### 4. ST-Link driver (Windows)

The ST-Link debug interface requires a WinUSB driver. Without it, flashing
fails with `could not determine driver for interface`.

1. Run [Zadig](https://zadig.akeo.ie).
2. Options > List All Devices.
3. Select **ST-Link Debug (Interface 0)**. Do not select the Serial/COM or
   Mass Storage interfaces.
4. Set driver to **WinUSB** and click Install Driver.

Not required on macOS or Linux.

## Build and flash

Connect the board (USB connector CN1). Then:

```
cargo flash --release --chip STM32F401RETx
```

Equivalent: run `flash.bat`. On success, LD2 blinks.

## Troubleshooting

| Symptom | Cause | Fix |
| --- | --- | --- |
| `could not determine driver for interface` | No WinUSB driver on ST-Link debug channel | Run Zadig (step 4) |
| `No debug probes were found` | Board not connected or not enumerated | Reconnect USB; confirm with `probe-rs list` |
| Unknown/renamed Cargo feature | Dependency feature renamed across versions | Use the feature name reported in the error |
| `undefined symbol: _critical_section_1_0_acquire` | No `critical-section` implementation linked | Enable `critical-section-single-core` on the `cortex-m` dependency |

## References

- [Embedded Rust Book](https://docs.rust-embedded.org/book)
- [Embassy](https://embassy.dev)
- [probe-rs](https://probe.rs)
