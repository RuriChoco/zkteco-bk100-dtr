# ZKTeco BK100Pro for DPWH R-IX

Pure-FOSS desktop utility built in Rust, thin C++20 Qt 6 view-models, and pure Qt 6 Quick (QML) for managing ZKTeco BK100 Pro biometric DTR units over USB flash drives.

## Home Screen Selections

- **Employee Staff Data:** Manage employee database records (`user.dat`), add/edit/delete staff with live conflict and byte-limit validation, preserve biometric UIDs (`template.fp10`, `template.fp10.1`, `ssrface.dat`), undo edits (`Ctrl+Z`), and import/export CSV name lists.
- **Schedule Time Data:** Inspect daily Time IN/OUT and Overtime IN/OUT records from `attlog.dat`, filter by date range or employee index, sort by any column, and flag missing punches or rapid duplicate taps.
- **Export:** Export Employee Staff Data, Daily Schedule Time Data, or Raw Punch Records to CSV (`.csv`) or Excel (`.xlsx`).
- **Settings:** Configure light/dark/system theme, reduced motion, default export format, inspect BK100 Pro device health (`backupdata.dat`), and export diagnostic reports.
- **Exit:** Clean exit with unsaved-changes guard.

## Workspace Layout

- `crates/bk100-env`: Cross-platform (Linux + Windows) encoding normalization, removable FAT32 USB detection, preflight checks, and local backup paths.
- `crates/bk100-core`: Pure Rust binary codecs (`user.dat`, `template.fp10`, `ssrface.dat`, `backupdata.dat`), DTR parser/analyzer, config evaluator, CSV I/O, `.xlsx` exporter, and conflict validator.
- `crates/bk100-app`: `cxx` FFI bridge, thin C++20 `QObject`/`QAbstractListModel` view-models, and pure Qt 6 Quick (QML) desktop UI (`crates/bk100-app/qml`).
- `fixtures/`: Synthetic binary and attendance test fixtures matching verified BK100 Pro file layouts (no real biometric or employee data).

## Prerequisites

- Rust toolchain (`rustc` / `cargo`, edition 2021)
- C++20 compiler (`g++` or `clang++`)
- Qt 6 Quick development packages (`Qt6Core`, `Qt6Gui`, `Qt6Qml`, `Qt6Quick`, `Qt6QuickControls2`), `moc`, `rcc`, and `pkg-config`

## Build, Test, and Run

```bash
# Run unit and integration tests
cargo test

# Build debug or release binary
cargo build

# Launch the desktop app
cargo run

# Run headless Qt 6 QML UI self-verification against synthetic fixtures
QT_QPA_PLATFORM=offscreen target/debug/bk100-app --verify-ui target/ui_verify fixtures
```

## License

Application source code is dual-licensed under `MIT OR Apache-2.0`. Qt 6 modules are dynamically linked under LGPLv3.
