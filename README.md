# ZKTeco BK100Pro for DPWH R-IX

Pure-FOSS desktop utility built in Rust and C++20 Qt 6 Widgets for managing ZKTeco BK100 Pro biometric DTR units over USB flash drives.

## Features

- **Phase 1: Employees (`user.dat` Editor)**
  - Parses and serializes the exact 72-byte `user.dat` layout with biometric UID preservation across `template.fp10`, `template.fp10.1`, and `ssrface.dat`.
  - Live duplicate, overflow, and orphan checks with inline validation, Undo (`Ctrl+Z`), and bulk CSV roster import/export.
  - Safe FAT32 USB root export: writes atomically to the USB root directory and stores `.bak` backups locally on the PC.
- **Phase 2: Attendance DTR Checks (`attlog.dat`)**
  - Parses BK100 Pro tab-delimited attendance logs and pairs daily punches into DPWH-friendly AM In, AM Out, PM In, PM Out, and Total Hours columns.
  - Flags anomalies (unmapped IDs, missing punches, duplicate taps, invalid years) and exports both Daily DTR and Raw Punch CSV reports.
- **Phase 3: Device Settings (`backup/backupdata.dat`)**
  - Inspects backup header metadata, hardware capacity headroom, cross-file integrity, admin role coverage, and access groups/timezones.
  - Exports plain-text diagnostic reports for IT support.

## Workspace Layout

- `crates/bk100-env`: Cross-platform (Linux + Windows) encoding normalization, removable FAT32 USB detection, preflight checks, and local backup paths.
- `crates/bk100-core`: Pure Rust binary codecs (`user.dat`, `template.fp10`, `ssrface.dat`, `backupdata.dat`), DTR parser/analyzer, config evaluator, CSV I/O, and conflict validator.
- `crates/bk100-app`: `cxx` FFI bridge and C++20 Qt 6 Widgets desktop interface.
- `fixtures/`: Synthetic binary and attendance test fixtures matching verified BK100 Pro file layouts (no real biometric or employee data).

## Prerequisites

- Rust toolchain (`rustc` / `cargo`, edition 2021)
- C++20 compiler (`g++` or `clang++`)
- Qt 6 Widgets development package (`Qt6Widgets`, `Qt6Core`) and `pkg-config`

## Build, Test, and Run

```bash
# Run unit and integration tests
cargo test

# Build release or debug binary
cargo build

# Launch the desktop app
cargo run

# Run headless Qt 6 UI self-verification against synthetic fixtures
QT_QPA_PLATFORM=offscreen target/debug/bk100-app --verify-ui target/ui_verify fixtures
```

## License

Application source code is dual-licensed under `MIT OR Apache-2.0`. Qt 6 Widgets is dynamically linked under LGPLv3.
