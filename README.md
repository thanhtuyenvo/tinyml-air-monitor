# tinyml-air-monitor

On-device indoor air-quality monitoring on an STM32 Cortex-M4, written in
async Rust with [embassy](https://embassy.dev). The end goal is to run a
small machine-learning model directly on the microcontroller (TinyML) that
classifies what is happening in the air, not just report raw numbers.

> Status: work in progress. Built incrementally, one milestone per stage.

## Hardware

- ST Nucleo-F401RE (STM32F401RE, ARM Cortex-M4F)
- Sensirion **SCD41** (CO2, temperature, humidity) over **I2C** (`0x62`)
- Plantower **PMS5003** (PM1/2.5/10 particulate matter) over **UART**

The SCD41 covers CO2, occupancy, and ventilation; the PMS5003 covers
particulate matter (smoke, cooking, dust). Together they feed a model that
classifies indoor air events such as normal, occupied, cooking, and smoke.

## Roadmap

- [x] **M1** Toolchain bring-up and LED blink
- [ ] **M2** Read the SCD41 over I2C with CRC-8 verification
- [ ] **M3** Add the PMS5003 over UART; log both sensors to PC
- [ ] **M4** Collect and label a dataset; train a model offline
- [ ] **M5** Run the trained model on-device with [microflow](https://github.com/matteocarnelos/microflow-rs)

## Build and flash

See [SETUP.md](SETUP.md) for the full toolchain setup. Short version:

```
cargo flash --release --chip STM32F401RETx
```

On success the onboard LED (LD2) blinks.

## Stack

Rust (no_std), embassy-stm32, probe-rs, defmt.
