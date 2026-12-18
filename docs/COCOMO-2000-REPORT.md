# COCOMO II.2000 Post-Architecture Report — Motorola C350 Rust OS (`c350`)

**Project:** `c350` (`#![no_std]` `#![no_main]` Bare-Metal Rust OS for Motorola C350)  
**Model:** COCOMO II.2000 Post-Architecture (`A = 2.94`, `B = 0.91`, `C = 3.67`, `D = 0.28`)  
**Total Size:** **3,765 SLOC** (`3.765 KSLOC`) across 41 source, linker, build, and CI files (`4,427` physical lines)

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component | Files | Physical Lines | Non-Comment SLOC | Share |
|---|---:|---:|---:|---:|
| `c350-arch` | 5 | 412 | 292 | 7.8% |
| `c350-drivers` | 8 | 1,042 | 869 | 23.1% |
| `c350-kernel` | 6 | 846 | 725 | 19.3% |
| `c350-os` | 16 | 1,831 | 1,639 | 43.5% |
| `linker + build + CI/CD` | 6 | 296 | 240 | 6.4% |
| **Total** | **41** | **4,427** | **3,765** | **100.0%** |

---

## 2. Scale Factors (`E`)

Using standard COCOMO II.2000 nominal scale factor ratings (`ΣSF = 18.97`):

| Scale Factor | Rating | Value |
|---|---|---:|
| `PREC` (Precedentedness) | Nominal | 3.72 |
| `FLEX` (Development Flexibility) | Nominal | 3.04 |
| `RESL` (Architecture / Risk Resolution) | Nominal | 4.24 |
| `TEAM` (Team Cohesion) | Nominal | 3.29 |
| `PMAT` (Process Maturity) | Nominal | 4.68 |
| **Sum (`ΣSF`)** | | **18.97** |

$$E = B + 0.01 \times \sum_{j=1}^{5} SF_j = 0.91 + 0.01 \times 18.97 = 1.0997$$

$$F = D + 0.2 \times (E - B) = 0.28 + 0.2 \times (1.0997 - 0.91) = 0.31794$$

---

## 3. Effort Adjustment Factor (`EAF`)

For an embedded `#![no_std]` bare-metal OS with strict memory, timing, and hardware-spec constraints:

| Cost Driver | Rating | Multiplier | Rationale |
|---|---|---:|---|
| `RELY` (Required Reliability) | High | 1.10 | Bare-metal kernel, CRC32 `P2kFs` persistence, zero OS safety net |
| `CPLX` (Product Complexity) | High | 1.17 | Boot assembly, MMIO drivers, RTOS scheduler, iTAP engine, 16-voice audio, 3 games |
| `TIME` (Execution Time Constraint) | High | 1.11 | Deterministic IRQ/event loop & 16-channel polyphonic/LCD refresh |
| `STOR` (Main Storage Constraint) | High | 1.05 | 1 MB flash & 128 KB SRAM static budget (zero heap) |
| All other drivers | Nominal | 1.00 | Standard baseline |
| **Combined `EAF`** | | **1.50** | `1.10 × 1.17 × 1.11 × 1.05 ≈ 1.500` |

---

## 4. Effort, Schedule & Staffing Estimates

$$\text{PM} = A \times (\text{KSLOC})^E \times \text{EAF}, \qquad \text{TDEV} = C \times (\text{PM})^F, \qquad \text{Staff} = \frac{\text{PM}}{\text{TDEV}}$$

| Scenario | `EAF` | Effort (`PM`) | Schedule (`TDEV`) | Average Staffing |
|---|---:|---:|---:|---:|
| **Nominal Baseline** | 1.00 | **12.63 Person-Months** | **8.22 Months** | **1.54 FTE** |
| **Embedded Bare-Metal OS** | 1.50 | **18.95 Person-Months** | **9.35 Months** | **2.03 FTE** |

---

## 5. Firmware & Quality Metrics

- **Compiled Firmware Binary (`c350-os.bin`)**: `44,072` bytes / `1,048,576` bytes (`4.20%` of Motorola C350 1 MB internal NOR flash)
- **Automated Verification**: `14` passing unit tests across all 4 crates (`c350-arch`, `c350-drivers`, `c350-kernel`, `c350-os`)
- **Dual-Target CI/CD**: Automated builds for `aarch64-unknown-none` and Motorola Neptune `armv4t-none-eabi`
