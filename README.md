<p align="center">
  <img src="assets/appico-hd.png" alt="ZKTeco BK100Pro for DPWH R-IX icon" width="128" height="128" />
</p>

<h1 align="center">ZKTeco BK100Pro for DPWH R-IX DEO</h1>

<p align="center">
  Pure-FOSS desktop utility in Rust, C++20, and Qt 6 Quick (QML) for managing ZKTeco BK100 Pro biometric Daily Time Record (DTR) terminals over FAT32 USB flash drives.
</p>

---

Built for DPWH R-IX District Engineer Office (DEO) Pagadian City, this desktop app replaces manual keypad entry on ZKTeco BK100 Pro units with a native Linux and Windows interface for editing employee rosters, reviewing attendance logs, and generating DPWH-formatted DTR workbooks without proprietary SDKs or telemetry.

> [!NOTE]
> **Looking for the step-by-step office guide?** Read the [User Manual (MANUAL.md)](MANUAL.md) with screenshots and guides in **English, Filipino, Bisaya, and Chavacano**.

## Features

| Area | What you can do |
| :--- | :--- |
| **Employee Staff Data** | Load `user.dat` or create a new file from template; add, edit, search, sort, multi-select, and bulk-remove staff; validate Employee IDs, UTF-8 byte limits, and Super Admin passcodes inline; undo edits (`Ctrl+Z`); import, export, or generate CSV templates from the compact **CSV** dropdown menu; inspect raw 72-byte hex records in the collapsed Technical Details drawer (`Ctrl+D`). |
| **Schedule Time Data** | Open BK100 Pro attendance logs (`*_attlog.dat`), inspect daily AM/PM and Overtime IN/OUT punches, filter by date range, search, or Employee Index, sort by any column, and isolate missing punches, duplicate taps, or unmapped IDs. |
| **Export** | Export Employee Staff Data, Daily Schedule summaries, or Raw Punches to `.csv` or `.xlsx`, generate DPWH Official DTR workbooks (`.xlsx`, one sheet per employee with undertime calculations), or save the embedded blank DPWH template (`dtr.xls`). |
| **Settings** | Switch between System, Light, and Dark themes; configure reduced motion, default export format, and DTR overtime/half-day rules; inspect USB backup health (`backupdata.dat`) and export plain-text diagnostic reports. |

> [!IMPORTANT]
> **BK100 Pro USB Safety Invariants**
> - The BK100 Pro only reads `user.dat` from the **root directory** of a FAT32 USB flash drive. Never move exported `user.dat` into a subfolder.
> - Internal UIDs (`PIN`) link `user.dat` to `template.fp10`, `template.fp10.1`, and `ssrface.dat`. Existing UIDs are never mutated, and new records always receive unused slots.
> - Every save writes atomically, re-parses the output (`N * 72` bytes) to verify integrity, and stores pre-overwrite `.bak` backups locally on the PC rather than on the USB drive.

## Prerequisites

- **Rust toolchain:** `rustc` and `cargo` (Edition 2021)
- **C++20 compiler:** `g++` or `clang++` (Linux) / MSVC 2022 (Windows)
- **Qt 6 Quick development libraries:** `Qt6Core`, `Qt6Gui`, `Qt6Qml`, `Qt6Quick`, `Qt6QuickControls2`, plus `moc`, `rcc`, and `pkg-config` (Linux)
- **Python 3:** optional, used by `scripts/build.py` for cross-platform CI, verification, and packaging

## Quick Start

### Using Cargo

```bash
# Run all Rust unit and integration tests
cargo test

# Build the desktop application
cargo build

# Launch the app (optionally pass a USB folder path as the first argument)
cargo run -- fixtures
```

### Using `scripts/build.py`

```bash
# Check toolchain environment and run Rust unit tests
python3 scripts/build.py check

# Compile a release build
python3 scripts/build.py build --profile release

# Run headless Qt 6 UI verification against synthetic fixtures
python3 scripts/build.py verify-ui --profile release

# Package a distributable archive (linux or windows)
python3 scripts/build.py package --platform linux --profile release

# Build a portable Linux x86_64 AppImage with Qt 6 and the embedded app icon
python3 scripts/build.py appimage --profile release --download-tools
```

> [!TIP]
> You can also run the headless UI self-check directly against a debug build on Linux:
> ```bash
> QT_QPA_PLATFORM=offscreen target/debug/bk100-app --verify-ui target/ui_verify fixtures
> ```

## Workspace Architecture

Business logic, binary codecs, and I/O live exclusively in Rust (`bk100-env`, `bk100-core`) with zero Qt dependencies. C++20 serves only as a thin `cxx` bridge exposing typed `QObject` controllers and `QAbstractTableModel` view-models to declarative Qt 6 QML views.

| Path | Responsibility |
| :--- | :--- |
| `crates/bk100-env` | Cross-platform (Linux + Windows) encoding normalization, FAT32 USB drive detection, preflight checks, and local backup paths. |
| `crates/bk100-core` | Pure Rust binary codecs (`user.dat`, `template.fp10`, `ssrface.dat`, `backupdata.dat`), DTR parser/analyzer, config evaluator, CSV I/O, `.xlsx` / DPWH DTR exporter, and conflict validator. |
| `crates/bk100-app` | `cxx` FFI bridge, thin C++20 view-models (`cpp/`), and pure Qt 6 Quick QML UI (`qml/`) styled with native `Fusion` (Linux) and `FluentWinUI3` (Windows). |
| `assets/` | Application pixel-art icons, Pixilart source project, banner graphic, and embedded blank DPWH DTR template (`xlsx/dtr.xls`). |
| `fixtures/` | Synthetic binary and attendance test fixtures matching hardware-verified BK100 Pro formats (contains no real employee or biometric data). |
| `scripts/build.py` | Cross-platform build, test, offscreen UI verification, packaging, checksum, and release-note automation. |

## Project Icon & Editing on Pixilart

The application icon assets live in `assets/`:

| File | Description |
| :--- | :--- |
| `assets/APPICOPIX.pixil` | Editable Pixilart project source file (preserves layers and pixel grid). |
| `assets/appico.png` | Standard PNG export (`200 x 200`). |
| `assets/appico-256.png` | Freedesktop / AppImage / Qt embedded RGBA PNG icon (`256 x 256`). |
| `assets/appico.ico` | Multi-resolution Windows executable icon (`16` to `256` px, embedded into `bk100-app.exe`). |
| `assets/appico-hd.png` | High-resolution PNG export (`1000 x 1000`, crisp pixel scaling). |
| `assets/appico_layer.zip` | Archived individual PNG layers exported from Pixilart. |

### How to Modify the Icon at pixilart.com

1. Open [pixilart.com/draw](https://www.pixilart.com/draw) in your browser.
2. In the top menu, select **File > Open .pixil** and choose `assets/APPICOPIX.pixil` from this repository.
3. Edit the pixel art and layers as needed while keeping crisp pixel edges (avoid blur or anti-aliasing filters).
4. Save the updated editable source via **File > Save .pixil** and replace `assets/APPICOPIX.pixil`.
5. Export updated PNGs via **File > Download**:
   - Export at `200 x 200` (`.png`) to replace `assets/appico.png`.
   - Export at `1000 x 1000` (`.png`) to replace `assets/appico-hd.png`.
   - Optionally export **All Layers (.zip)** to update `assets/appico_layer.zip`.

---

*Last reviewed: 2026-12-08*
