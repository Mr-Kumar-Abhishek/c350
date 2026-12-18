# Motorola C350 Bare-Metal Rust OS (`c350`)

**Project Page:** [https://mr-kumar-abhishek.github.io/c350/](https://mr-kumar-abhishek.github.io/c350/)  
**COCOMO II.2000 Report:** [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md) · [Web Report](https://mr-kumar-abhishek.github.io/c350/cocomo.html)

A freestanding `#![no_std]` `#![no_main]` operating system kernel and firmware image written in Rust (zero external crates) modeled on the **Motorola C350** hardware and software specifications from [`https://www.mobosdata.com/phone/motorola-c350/`](https://www.mobosdata.com/phone/motorola-c350/).

## Target Specifications

| Subsystem | Motorola C350 Specification | OS Implementation |
|---|---|---|
| **Platform / CPU** | Motorola Neptune (ARM7TDMI-S / ARMv4T, 52 MHz) | Freestanding `#![no_std]` `#![no_main]` boot & linker scripts (`AArch64` native build + `ARMv4T` Neptune target) |
| **Display** | CSTN LCD, **96 × 65** pixels (5 text lines), **4,096 colors** (12-bit RGB444), downloadable wallpapers & screensavers | `Rgb444` 12-bit framebuffer (`96×65`), 5×7 ASCII bitmap font, MMIO LCD controller & backlight PWM |
| **Memory & Storage** | ~**1 MB** internal NOR flash (`256 × 4 KB` sectors), **no** memory card slot | Static SRAM pool + `P2kFs` 1 MB flash store |
| **Quotas** | Phonebook: **100** entries; Call records: **10** dialed / **5** received / **5** missed; Voice dial: **25** entries | Strictly enforced fixed-capacity tables in `c350-kernel` |
| **Network & SIM** | 2G **GSM** 900/1800 (850/1900), **GPRS Class 8**, Mini-SIM (no EDGE, Wi-Fi, Bluetooth, IR, GPS, Radio) | GSM/GPRS Class 8 baseband UART driver + ISO-7816 Mini-SIM state machine |
| **Connectivity** | **Mini-USB** (PC sync & data) | Mini-USB FIFO driver + AT-command & P2K sync parser |
| **Sound** | **16-voice polyphonic** ringtones + composer, **vibration** (no loudspeaker, no 3.5 mm jack) | 16-channel polyphonic tone synthesizer + vibration motor GPIO |
| **Battery** | Removable **Li-Ion 600 mAh** (up to **190 h** standby, **4 h** talk time) | PMU ADC driver + 600 mAh discharge model |
| **Apps & Games** | iTAP predictive text, SMS, **EMS 5.0** (send/read with 5 icons), **WAP 1.2.1** browser (WML), Organizer (Clock/Alarm, Calendar, Calculator, Currency, **Stopwatch**, **Countdown Timer**), Interactive **16-ch Ringtone Composer**, Phonebook Direct Dial, Band Switching (`900/1800` ↔ `850/1900`), Keypad Lock (`Menu + *`), Silver/Black cover themes, **MotoGP**, **AstroSmash**, **Snood21** | Complete built-in `#![no_std]` application suite |

## Architecture

```
crates/c350-arch     ──  _start boot asm, exception vectors, MMIO, nostdlib intrinsics
crates/c350-drivers  ──  96x65 RGB444 LCD, keypad, 1MB NOR flash, GSM/GPRS, 16-voice audio, Mini-USB, 600mAh PMU
crates/c350-kernel   ──  RTOS task scheduler, IRQ event ring, 1kHz timer, memory budget, P2kFs (1MB)
crates/c350-os       ──  #![no_std] #![no_main] firmware image (kernel_main, UI, iTAP, AT, apps, 3 games)
```

## Build & Verify

```bash
# Run all unit tests across the workspace
make test

# Build freestanding bare-metal ELF and raw 1 MB-constrained firmware binary
make size

# Inspect ELF headers and sections
readelf -h -l -S target/release/c350-os
```
