# Project Plan: ZKTeco BK100Pro for DPWH R-IX (Rust + Qt 6)

## 1. Verified baseline (hardware and local toolchain)

Everything below was verified directly in this workspace on 2026-12-04:

- **Target hardware:** ZKTeco BK100 Pro (`S/N BFR32626XXXXX`, ZMM220 platform, ZK Finger 10.0, ZK Face 7.0).
- **Hardware-confirmed USB write loop:** Python prototype (`app.py`, `bk100_parser.py`) generated a 288-byte `user.dat` (preserving the original 3 users and adding `uid=4`, `User ID=2`, `Name="Test Unit"`, `Password="12345678"`). Writing it directly to the FAT32 USB root and running **Menu > USB Manager > Upload > User Data** succeeded on the physical BK100 Pro, including the full 8-digit passcode and User ID.
- **Verified local toolchain (Fedora):**
  - `rustc 1.100.0`, `cargo 1.100.0`
  - `g++`, `cmake 4.3.0`, `ninja`, `pkg-config`
  - `Qt 6.11.2` (`Qt6Core`, `Qt6Widgets`, `Qt6Quick`, `qmake6`) in `/usr/lib64`
- **Reference fixtures to preserve:**
  - `user.dat.bak.20261204_120410` (original 216-byte hardware dump, 3 users)
  - `template.fp10`, `template.fp10.1` (2,896 bytes each, identical)
  - `ssrface.dat` (61,824 bytes, 24 x 2,576-byte slots)
  - `backup/backupdata.dat` (60,978 bytes, `ZK format 1.0.0.0` header)
  - Existing Python prototype moved into `prototype-py/` once the Rust workspace is scaffolded, kept as a read-only regression reference.

## 2. Target architecture (Rust core + thin C++ Qt 6 Widgets layer)

To keep the app pure FOSS (MIT/Apache-2.0 Rust + LGPLv3 dynamic Qt 6), Windows-like on desktop, and easy to test without a GUI, Rust owns the application and calls thin C++ Qt 6 component wrappers through a typed `cxx` FFI bridge.

```text
bk100/
  AGENTS.md                  # Agent manifesto and Neon/Hydrogen rules
  DESIGN.md                  # UI direction, dials, verified WCAG AA tokens
  PLAN.md                    # This phased plan
  Cargo.toml                 # Rust workspace root
  crates/
    bk100-env/               # Cross-platform (Linux + Windows) environment check crate
      src/
        lib.rs               # Unified preflight report (encoding, filesystem, permissions)
        encoding.rs          # UTF-8 / BOM / CRLF normalization and device text checks
        filesystem.rs        # Removable USB root detection, FAT32 check, case-insensitive lookup
        permissions.rs       # Read/write/atomic-rename probe, read-only mount & lock detection
        paths.rs             # OS-native local backup directory (XDG on Linux, APPDATA on Windows)
    bk100-core/              # Pure Rust domain library (zero Qt deps, uses bk100-env)
      src/
        user_dat.rs          # 72-byte user.dat parser, serializer, atomic writer
        biometrics.rs        # template.fp10 / .1 and ssrface.dat parsers
        backup_meta.rs       # backupdata.dat header parser
        validator.rs         # DB integrity and conflict engine
        csv_io.rs            # Phase 1 roster CSV import/export
        attlog.rs            # Phase 2 attendance DTR parser and CSV/payroll export
        config.rs            # Phase 3 device configuration inspector and checks
    bk100-app/               # Rust binary entry point + C++ Qt 6 Widgets bridge
      build.rs               # Compiles C++20 Qt 6 wrapper via cxx-build + pkg-config/Qt6 (Linux & Windows)
      src/
        main.rs              # App state, Undo stack, orchestration between core and Qt6
        bridge.rs            # cxx::bridge FFI boundary (Rust <-> C++ Qt 6 components)
      cpp/
        qt_bridge.h / .cpp   # Thin Qt 6 Widgets facade (QApplication, MainWindow, dialogs)
        main_window.h / .cpp # Windows-like Fusion UI following DESIGN.md
        employee_dialog.h/.cpp
        usb_dialog.h / .cpp
  fixtures/                  # Read-only hardware dumps used by cargo test
  prototype-py/              # Archived Python/PySide6 proof-of-concept
  anti-slop/                 # Mode 2 post-phase audit reports (audit-001-YYYY-MM-DD.md)
```

### Why this C++ + Rust split works best

- **Thin C++ Qt 6 layer:** C++ only grabs and wraps the exact `Qt6Widgets` components we need (`QMainWindow`, `QTableView`, `QDialog`, `QFileDialog`, `QMessageBox`, `QSplitter`, `QTabWidget`). It performs zero binary parsing and holds no source-of-truth state.
- **Rust owns state and safety:** Rust holds the loaded roster, Undo history, conflict checker, and atomic USB writer. Every hardware safety invariant runs in `cargo test` without spinning up a display server.
- **Single build command:** `cargo build` compiles `bk100-core`, runs `cxx-build` + Qt `moc` on the small C++ wrapper against system `Qt6Widgets`, and links one native binary.

## 3. Phased roadmap

### Phase 0: Workspace setup, environment crate, and Rust core parity

**Goal:** Establish the Cargo workspace (Linux and Windows ready), build the cross-platform `bk100-env` preflight crate, and prove 100% byte-for-bit parity with the verified hardware dump before writing UI code.

- [x] Archive the Python prototype into `prototype-py/` and copy immutable hardware fixtures (`user.dat.bak.20261204_120410`, `template.fp10`, `template.fp10.1`, `ssrface.dat`, `backup/backupdata.dat`) into `fixtures/`.
- [x] Scaffold `Cargo.toml`, `crates/bk100-env`, `crates/bk100-core`, and `crates/bk100-app` (minimal `cxx` + Qt 6 `QApplication` smoke test window with Linux `pkg-config` and Windows `QT6_DIR` / `qmake6` discovery in `build.rs`).
- [x] Implement `crates/bk100-env`:
  - `encoding.rs`: UTF-8 BOM stripping (for Windows Excel CSVs), CRLF/LF normalization, and ASCII/UTF-8 byte-length validation for BK100 Pro fields.
  - `filesystem.rs`: removable USB root detection on Linux (`/run/media/$USER`, `/media/$USER`, `/mnt`, `/proc/mounts` vfat/FAT32 check) and Windows (removable drive letters `D:\`..`Z:\`, FAT32 volume check), plus case-insensitive file lookup (`USER.DAT` vs `user.dat`).
  - `permissions.rs`: non-destructive writability and atomic-rename preflight on the USB root and local backup directory, surfacing read-only mounts, write-protect switches, and Windows file locks in plain English.
  - `paths.rs`: OS-native local backup directory (`XDG_DATA_HOME` / `~/.local/share/bk100-dpwh-rix` on Linux, `%APPDATA%\bk100-dpwh-rix` on Windows).
- [x] Implement `user_dat.rs`, `biometrics.rs`, `backup_meta.rs`, and `validator.rs` in `bk100-core`.
- [x] Pass `cargo test` asserting:
  - `bk100-env` encoding, case-insensitive lookup, and read-only permission checks pass on Linux (and compile cleanly for `x86_64-pc-windows-*`).
  - Re-serializing `fixtures/user.dat` produces the exact 216 bytes (bit-for-bit identical).
  - Re-creating the verified 4-user hardware test (`uid=4`, `User ID=2`, `Name="Test Unit"`, `Password="12345678"`) produces the exact 288 bytes confirmed on hardware.
  - All conflict checks trigger accurately (duplicate UID, duplicate Employee ID, leading-zero collision, duplicate RFID card, > 23-byte name, > 8-byte password, orphaned fingerprint/face templates).

**Exit gate:** `cargo test` green across `bk100-env` and `bk100-core`, and a minimal Rust-launched Qt 6 window (`ZKTeco BK100Pro for DPWH R-IX`) opens and closes cleanly on Linux with Windows build configuration documented and ready.

---

### Phase 1: Employee User Entry (Primary HR workflow)

**Goal:** Deliver a calm, non-technical desktop app (`ZKTeco BK100Pro for DPWH R-IX`) for Linux and Windows that manages BK100 Pro employees and writes `user.dat` safely to the USB root.

- [x] **USB drive detection and direct root write (powered by `bk100-env`):**
  - Auto-detect mounted FAT32/removable USB drives on both Linux and Windows, with a manual folder picker fallback.
  - Run `bk100-env` preflight checks (FAT32 check, case-insensitive `user.dat` lookup, writability/permission check) before reading or writing, showing plain-English fixes if a drive is read-only or not FAT32.
  - Write `user.dat` directly to the USB root directory (never a subfolder).
  - Save automatic timestamped pre-overwrite backups locally in the OS-native PC backup folder so the USB drive stays clean.
  - Atomic write (`tmp` + rename) plus immediate read-back verification.
- [x] **Employee management UI (following `DESIGN.md`):**
  - Clean table showing plain-language columns (`Employee ID`, `Employee Name`, `Role`, `Biometrics`, `Status`).
  - `+ Add Employee` and `Edit` dialog with live inline conflict checks, live byte counter (`0 / 23 bytes`), auto-assigned safe Internal UID (locked for existing employees), and plain-English fix guidance.
  - `Remove` action with explicit biometric-orphan warning when removing an enrolled employee.
  - In-memory **Undo (`Ctrl+Z`)** for add, edit, and remove operations before writing to USB.
  - Inline problem banner (hidden when clean; clickable to jump directly to offending rows).
  - Collapsed **Technical Details** drawer (`Ctrl+D`) for IT staff showing Internal UID, 72-byte hex preview, file sizes, and full DB integrity checklist.
  - Complete Empty, Loading, and Error states (`R-27`), full keyboard navigation (`R-32`), and working Light/Dark theme support (`R-34`).
- [x] **Bulk CSV import and roster CSV export (`csv_io.rs`):**
  - Import staff rows from `.csv` (`employee_id,name,role,password,card,group`), preview parsed rows and conflicts before committing, and auto-assign safe UIDs above all existing users and biometrics.
  - Export current employee roster to `.csv` for HR records.
- [ ] **Hardware test:** Upload a Phase 1 Rust-generated `user.dat` via USB root onto the BK100 Pro and verify on the physical device.

**Exit gate (Neon Mode 2 audit):**
1. Hydrogen completes build, `cargo test`, and element-by-element click-through log (`R-35`).
2. Neon runs `antislop` Mode 2 audit + `ux-heuristics` evaluation and writes `anti-slop/audit-001-YYYY-MM-DD.md`.
3. User approves specific finding numbers; Hydrogen fixes approved items and re-verifies.

---

### Phase 2: Attendance DTR Checks and CSV Export

**Goal:** Read BK100 Pro USB attendance logs, detect punch anomalies before payroll, and export clean CSV reports.

**Prerequisite before coding Phase 2:** Pull a real USB **Download Attendance Data** dump from the BK100 Pro (`*_attlog.dat` and/or SSR `.xls` report) into `fixtures/phase2/` so we inspect the exact firmware format rather than guessing.

- [x] **Attendance parser (`attlog.rs`):**
  - Parse the BK100 Pro attendance log format (tab-delimited `attlog.dat` and/or binary punch records, confirmed from the real device dump).
  - Join punches against `user.dat` by `Employee ID` so reports show real employee names alongside IDs (and flag punches from unknown/unmapped IDs).
- [x] **DTR integrity checks:**
  - Flag missing IN or missing OUT pairs on a workday.
  - Flag duplicate rapid punches (for example, accidental double-tap within 2 minutes).
  - Flag punches with out-of-range dates or unknown Employee IDs.
  - Filter by date range (pay period cutoff), employee, or "Show issues only".
- [x] **CSV export for HR and payroll:**
  - Raw verified punches CSV (`date,time,employee_id,employee_name,punch_type,verify_mode`).
  - Daily summary CSV (`date,employee_id,employee_name,time_in,time_out,total_hours,status_note`).
- [x] **Phase 2 UI tab (`Attendance DTR`):**
  - Follows the same calm `ENERGY 1 / RHYTHM 1 / MOTION 1` layout from `DESIGN.md`: date-range bar, clear issue banner, scannable daily DTR table, single primary **`Export DTR to CSV`** button.

**Exit gate:** Verified against real BK100 Pro attendance logs + `cargo test` + Neon Mode 2 `antislop` and `ux-heuristics` audit.

---

### Phase 3: Configuration Checks

**Goal:** Inspect and verify device configuration and backup files so IT/HR can catch misconfigured DTR units across the organization's roster.

**Prerequisite before coding Phase 3:** Capture a real device backup (`backup/backupdata.dat`) plus any USB-exported configuration files (such as `AttSettingE.xls` or SSR schedule files if supported by the firmware) into `fixtures/phase3/`.

- [x] **Backup and device health parser (`config.rs`):**
  - Parse `backup/backupdata.dat` metadata (format version, device serial number, backup timestamp) and verify archive integrity.
  - Verify cross-file consistency across the USB snapshot (`user.dat`, `template.fp10` == `template.fp10.1`, `ssrface.dat`, attendance logs).
  - Check device capacity headroom against BK100 Pro hardware limits (3,000 fingerprints, 800 faces, 250,000 logs) and warn before a unit approaches full capacity.
  - Inspect admin/role setup (verify at least one Admin or Super Admin exists, warn if zero admins or unexpected admin accounts exist).
  - Inspect schedule/timezone assignments (flag non-default `Group` or `TimeZones` discrepancies).
- [x] **Phase 3 UI tab (`Device Settings`):**
  - Read-only first: clear checklist of device health, capacity, admin coverage, and backup freshness in plain English, with an option to export a diagnostic summary for IT support.

**Exit gate:** Verified against real BK100 Pro config/backup fixtures + `cargo test` + Neon Mode 2 `antislop` and `ux-heuristics` audit.

## 4. Orchestrator handoff workflow (Neon and Hydrogen)

For every phase:

1. **Study and confirm (Neon):** Verify real device fixtures and open R-23 questions in `DESIGN.md` with the user.
2. **Execute (Hydrogen):** Implement the phase tasks in Rust + C++ Qt 6, run `cargo test` and a live launch check, and report element-by-element verification (`R-35`).
3. **Audit (Neon):** Run `antislop` Mode 2 (`after`) and `ux-heuristics` scoring against the built app and save `anti-slop/audit-NNN-YYYY-MM-DD.md`.
4. **Approve and refine (User -> Hydrogen):** User picks which audit numbers to fix; Hydrogen fixes only those items and re-runs tests.
5. **Hardware sign-off (User):** Test the exported USB file on the physical BK100 Pro before advancing to the next phase.
