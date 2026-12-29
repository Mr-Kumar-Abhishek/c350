# Motorola C350 Bare-Metal Rust OS (`c350`) — COCOMO II.2000 & COCOMO 81 Report

- **Repository:** `https://github.com/Mr-Kumar-Abhishek/c350`
- **Live Site:** `https://mr-kumar-abhishek.github.io/c350/`
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated) & Basic COCOMO 81
- **Cost Rate:** `$11,257.20 / PM` (`152 hrs / PM`, USD only)
- **Measured Non-Blank SLOC:** `3,765` (`3.7650 KSLOC` across 41 files)
- **Firmware Footprint:** `44,072 / 1,048,576` bytes (`4.20%` of 1 MB flash) · `14` passing unit tests

## COCOMO II.2000 & COCOMO 81 Estimates (USD)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 3.765 | 9.66 | 1,467.6 | 5.92 | 1.63 | **$108,691** |
| Basic COCOMO 81 — Semi-Detached | 3.765 | 13.24 | 2,012.9 | 6.17 | 2.14 | **$149,076** |
| COCOMO II.2000 — Nominal | 3.765 | 12.63 | 1,920.3 | 8.22 | 1.54 | **$142,215** |
| COCOMO II.2000 — Classical Calibrated | 3.765 | 5.31 | 807.8 | 6.09 | 0.87 | **$59,826** |

## Methodology & Calibration Equations

Post-Architecture equations (Boehm et al., 2000): `E = 2.94 · K^E_exp · EAF`, `T = 3.67 · E^F`, `P = E / T`, `Cost_USD = E · $11,257.20`.

- **Nominal:** `ΣSF = 18.97`, `E_exp = 1.0997`, `F = 0.31794`, `EAF = 1.000000`
- **Classical Calibrated:** `ΣSF = 11.56`, `E_exp = 1.0256`, `F = 0.30312`, `EAF = 0.464095`
