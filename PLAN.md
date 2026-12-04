# Project Plan: ZKTeco BK100Pro for DPWH R-IX (Rust + Qt 6 QML)

## 1. Verified baseline (hardware and local toolchain)

Everything below was verified directly in this workspace on 2026-12-04:

- **Target hardware:** ZKTeco BK100 Pro (`S/N BFR32626XXXXX`, ZMM220 platform, ZK Finger 10.0, ZK Face 7.0).
- **Hardware-confirmed USB write loop:** Python prototype (`app.py`, `bk100_parser.py`) generated a 288-byte `user.dat` (preserving the original 3 users and adding `uid=4`, `User ID=2`, `Name="Test Unit"`, `Password="12345678"`). Writing it directly to the FAT32 USB root and running **Menu > USB Manager > Upload > User Data** succeeded on the physical BK100 Pro, including the full 8-digit passcode and User ID.
- **Verified local toolchain (Fedora):**
  - `rustc 1.100.0`, `cargo 1.100.0`
  - `g++`, `cmake 4.3.0`, `ninja`, `pkg-config`
  - `Qt 6.11.2` (`Qt6Core`, `Qt6Gui`, `Qt6Qml`, `Qt6Quick`, `Qt6QuickControls2`, `Qt6Widgets`, `qmake6`) in `/usr/lib64`
- **Reference fixtures to preserve:**
  - `fixtures/user.dat` (synthetic 216-byte / 3-user fixture matching hardware layout)
  - `fixtures/template.fp10`, `fixtures/template.fp10.1`
  - `fixtures/ssrface.dat`
  - `fixtures/backup/backupdata.dat` (`ZK format 1.0.0.0` header)
  - `fixtures/phase2/sample_attlog.dat`

## 2. Target architecture (Rust core + thin C++ QML bridge + Qt 6 QML UI)

To keep the app pure FOSS (MIT/Apache-2.0 Rust + LGPLv3 dynamic Qt 6), keep programming languages focused on logic rather than UI layout, and let visual appearance be adjusted without recompiling C++ layouts, the application separates cleanly into three layers:

1. **Rust (`bk100-env`, `bk100-core`, `bk100-app/src`):** owns all domain logic, binary parsing/serialization, conflict checking, CSV/DTR/config workflows, Undo history, and application state. Zero Qt dependencies in `bk100-env` and `bk100-core` so everything runs under `cargo test`.
2. **Thin C++20 Qt/QML bridge (`bk100-app/cpp`):** boots `QGuiApplication` and `QQmlApplicationEngine`, wraps Rust state/commands into typed `QObject` controllers and `QAbstractListModel` view-models (`Q_PROPERTY`, `Q_INVOKABLE`, signals) across the `cxx` FFI boundary, and contains zero business logic and zero hardcoded UI layouts or stylesheets.
3. **Qt 6 QML UI (`bk100-app/qml`):** owns all windows, screens, dialogs, tables, banners, theme tokens (`Theme.qml`), typography scale (`TypeScale.qml`), and keyboard focus flows declaratively.

```text
bk100/
  AGENTS.md                        # Agent manifesto, QML/UX/antislop rules
  DESIGN.md                        # UI direction, dials, WCAG 2.2 AA tokens
  PLAN.md                          # This phased plan
  Cargo.toml                       # Rust workspace root
  crates/
    bk100-env/                     # Cross-platform (Linux + Windows) environment check crate
      src/
        lib.rs                     # Unified preflight report (encoding, filesystem, permissions)
        encoding.rs                # UTF-8 / BOM / CRLF normalization and device text checks
        filesystem.rs              # Removable USB root detection, FAT32 check, case-insensitive lookup
        permissions.rs             # Read/write/atomic-rename probe, read-only mount & lock detection
        paths.rs                   # OS-native local backup directory (XDG on Linux, APPDATA on Windows)
    bk100-core/                    # Pure Rust domain library (zero Qt deps, uses bk100-env)
      src/
        user_dat.rs                # 72-byte user.dat parser, serializer, atomic writer
        biometrics.rs              # template.fp10 / .1 and ssrface.dat parsers
        backup_meta.rs             # backupdata.dat header parser
        validator.rs               # DB integrity and conflict engine
        csv_io.rs                  # Phase 1 roster CSV import/export
        attlog.rs                  # Phase 2 attendance DTR parser and CSV/payroll export
        config.rs                  # Phase 3 device configuration inspector and checks
    bk100-app/                     # Rust entry point + thin C++ QML bridge + Qt 6 QML UI
      build.rs                     # Compiles C++20 QML bridge via cxx-build + Qt6 (Linux & Windows)
      src/
        main.rs                    # App state, Undo stack, orchestration between core and QML bridge
        bridge.rs                  # cxx::bridge FFI boundary (Rust <-> C++ QML view-models)
      cpp/
        qml_bridge.h / .cpp        # QGuiApplication + QQmlApplicationEngine bootstrap
        app_controller.h / .cpp    # Root QObject controller (Q_PROPERTY / Q_INVOKABLE -> Rust)
        employee_model.h / .cpp    # QAbstractListModel for Employee table + filter/search roles
        dtr_model.h / .cpp         # QAbstractListModel for Attendance DTR table roles
        config_model.h / .cpp      # QObject / QAbstractListModel for Device Settings checklist
      qml/
        qmldir                     # QML module manifest + Theme/TypeScale singleton entries
        Main.qml                   # Root bootstrap shell only (window + top USB bar + phase host)
        theme/
          Theme.qml                # pragma Singleton minimal semantic status colors (Error/Warning/Ready) + reducedMotion
          TypeScale.qml            # pragma Singleton modular typography scale (qt-ui-design)
        components/
          UsbSourceBar.qml         # Top USB drive strip + Select USB Drive / Refresh actions
          StatusBanner.qml         # Inline problem/status banner with jump-to-row action
          TechnicalDrawer.qml      # Collapsed-by-default IT diagnostics and 72-byte hex panel
          EmptyErrorState.qml      # Shared R-27 Empty / Loading / Error state view
        screens/
          EmployeesView.qml        # Phase 1 primary Employee workspace
          DtrView.qml              # Phase 2 Attendance DTR workspace
          DeviceSettingsView.qml   # Phase 3 Device Settings read-only health view
        dialogs/
          EmployeeDialog.qml       # Add / Edit employee form with live byte counter & inline checks
          UsbDialog.qml            # Detected removable drives + folder picker fallback
          CsvImportDialog.qml      # CSV import preview and conflict summary
  fixtures/                        # Read-only synthetic fixtures used by cargo test
  anti-slop/                       # Post-build audit reports (audit-NNN-YYYY-MM-DD.md)
```

### Why this Rust + thin C++ bridge + QML split works best

- **Logic stays in compiled languages:** Rust owns state, validation, Undo history, and hardware-safe file I/O; C++ only exposes Rust data to Qt's meta-object system (`QAbstractListModel` / `Q_PROPERTY`).
- **Appearance stays in QML:** Changing spacing, typography, colours, column widths, or dialog layouts happens purely in `.qml` files without rewriting C++ widget code.
- **Single build command:** `cargo build`, `cargo test`, and `cargo run` compile `bk100-env`, `bk100-core`, and `bk100-app` cleanly on Linux and Windows.

## 3. Phased roadmap

### Phase 0: Workspace setup, environment crate, and Rust core parity

**Goal:** Establish the Cargo workspace (Linux and Windows ready), build the cross-platform `bk100-env` preflight crate, and prove 100% byte-for-bit parity with the verified hardware dump before building UI features.

- [x] Scaffold `Cargo.toml`, `crates/bk100-env`, `crates/bk100-core`, and `crates/bk100-app` with Linux `pkg-config` and Windows `QT6_DIR` / `qmake6` discovery in `build.rs`.
- [x] Implement `crates/bk100-env` (`encoding.rs`, `filesystem.rs`, `permissions.rs`, `paths.rs`).
- [x] Implement `user_dat.rs`, `biometrics.rs`, `backup_meta.rs`, and `validator.rs` in `bk100-core`.
- [x] Pass `cargo test` asserting bit-for-bit parity, conflict detection, and cross-platform preflight checks.

---

### Phase 1: Employee User Entry (Primary HR workflow)

**Goal:** Deliver a calm, non-technical desktop workflow (`ZKTeco BK100Pro for DPWH R-IX`) for Linux and Windows that manages BK100 Pro employees and writes `user.dat` safely to the USB root.

- [x] **USB drive detection and direct root write (`bk100-env` + `bk100-core`):** FAT32/removable USB detection, preflight checks, atomic root `user.dat` write, local PC `.bak` backups, and read-back verification.
- [x] **Bulk CSV import and roster CSV export (`csv_io.rs`).**
- [x] **Initial Phase 1 UI (legacy C++ Widgets implementation; scheduled for QML migration in Phase 4).**
- [ ] **Hardware test:** Upload a Rust-generated `user.dat` via USB root onto the physical BK100 Pro and verify on the device.

---

### Phase 2: Attendance DTR Checks and CSV Export

**Goal:** Read BK100 Pro USB attendance logs, detect punch anomalies before payroll, and export clean CSV reports.

- [x] **Attendance parser and DTR integrity checks (`attlog.rs`):** tab-delimited `attlog.dat` parsing, join against `user.dat`, missing IN/OUT detection, duplicate rapid-tap detection, invalid date / unknown Employee ID checks, and Daily/Raw CSV export.
- [x] **Initial Phase 2 UI (legacy C++ Widgets implementation; scheduled for QML migration in Phase 4).**
- [ ] **Hardware fixture verification:** Confirm against a fresh real BK100 Pro **Download Attendance Data** dump.

---

### Phase 3: Configuration Checks

**Goal:** Inspect and verify device configuration and backup files so IT/HR can catch misconfigured DTR units across the organization's roster.

- [x] **Backup and device health parser (`config.rs`):** `backup/backupdata.dat` header parsing, cross-file consistency (`user.dat`, `template.fp10` == `template.fp10.1`, `ssrface.dat`), capacity headroom warnings, admin role coverage, and access group/timezone inspection.
- [x] **Initial Phase 3 UI (legacy C++ Widgets implementation; scheduled for QML migration in Phase 4).**
- [ ] **Hardware fixture verification:** Confirm against a real BK100 Pro backup/config dump.

---

### Phase 4: QML UI Migration (Replace hardcoded C++ Qt Widgets UI)

**Goal:** Move all UI layout, styling, screens, and dialogs out of hardcoded C++ Qt Widgets (`main_window.cpp`, `dialogs.cpp`, `dtr_tab.cpp`, `config_tab.cpp`) into modular Qt 6 Quick (QML) files backed by a thin C++ view-model bridge, without changing Rust core logic.

- [x] **Build system & thin C++ QML bridge (`build.rs`, `crates/bk100-app/cpp/`):**
  - Switch `bk100-app` linkage from `Qt6Widgets` to `Qt6Gui`, `Qt6Qml`, `Qt6Quick`, and `Qt6QuickControls2` (with `moc` and QML resource/module registration).
  - Replace hardcoded widget classes (`main_window.*`, `dialogs.*`, `dtr_tab.*`, `config_tab.*`) with thin view-models (`qt_bridge.*`, `app_controller.*`, `models.*`) exposing Rust state and commands to QML via `Q_PROPERTY`, `Q_INVOKABLE`, signals, and `QAbstractListModel`.
  - Keep zero UI layout, zero stylesheets, and zero business logic in C++.
- [x] **Pure Qt 6 theming and typography (`crates/bk100-app/qml/Bk100/Theme/`):**
  - Use Qt Quick Controls' built-in runtime style (`Fusion` on Linux / `Fusion` or `FluentWinUI3` on Windows via `QQuickStyle` / `qtquickcontrols2.conf`) and Qt's native `Palette` for light/dark themes, with zero custom control skinning (`background`/`contentItem`/`indicator`/`handle` overrides).
  - Implement minimal `Theme.qml` (`pragma Singleton`, only the 3 WCAG 2.2 AA status banner pairs `errorBg`/`errorFg`, `warningBg`/`warningFg`, `readyBg`/`readyFg` plus `reducedMotion`) and `TypeScale.qml` (`pragma Singleton`, `qt-ui-design` modular scale).
- [x] **Modular QML shell, shared components, screens, and dialogs (`crates/bk100-app/qml/`):**
  - `Main.qml`: thin root bootstrap shell (`ApplicationWindow`, `UsbSourceBar`, `StatusBanner`, `StackLayout` host).
  - Shared components: `UsbSourceBar.qml`, `StatusBanner.qml`, `TechnicalDrawer.qml`, `EmptyErrorState.qml`.
  - Screens: `HomeView.qml`, `EmployeesView.qml`, `ScheduleView.qml`, `ExportView.qml`, `SettingsView.qml` (with Empty/Error states, `required property` delegates, `qsTr()`, keyboard navigation, and accessible names).
  - Dialogs (loaded lazily via `Loader` with `active: false` when closed, Escape-closable): `EmployeeDialog.qml`, `UsbDialog.qml`, `CsvImportDialog.qml`.
- [ ] **Verification and four-part audit gate:**
  - `cargo test` green across `bk100-env` and `bk100-core`.
  - `qt-qml-review` (`qt_qml_lint.py --summary --qmllint` + deep analysis A1-A7) clean.
  - Live app launch + element-by-element click-through verification (`R-35`) across light/dark modes, keyboard-only traversal, and OS Large font size.
  - Neon post-build audit: `antislop` audit (`anti-slop/audit-NNN-YYYY-MM-DD.md`), `ux-heuristics-audit` (severity ratings, Top 3 priorities, 10/10 score), `qt-qml-review`, and `qt-ui-design` Section 5 checklist.

## 4. Orchestrator handoff workflow (Neon and Hydrogen)

For every phase or UI milestone:

1. **Study and confirm (Neon):** Verify real device fixtures, `qt-ui-design` context, and open `R-23` questions in `DESIGN.md` with the user.
2. **Execute (Hydrogen):**
   - Implement approved tasks in Rust (logic/state), thin C++ (QML view-model bridge only), and Qt 6 QML (all UI and styling).
   - Apply `antislop` (during build), `ux-heuristics`, `qt-ui-design`, and `qt-qml` while authoring.
   - Run `cargo test`, `qt-qml-review` before handoff/commit, live launch check, and record the four-block `antislop` Delivery Gate including element-by-element click-through verification (`R-35`).
3. **Audit (Neon):** Run the post-build audit suite against the running app and QML source:
   - `antislop` post-build audit -> numbered findings (`HIGH`/`MEDIUM`/`LOW`) in `anti-slop/audit-NNN-YYYY-MM-DD.md`.
   - `ux-heuristics-audit` -> Nielsen's 10 heuristics findings (`Critical`/`Major`/`Minor`/`Cosmetic`), `Top 3 priorities`, and `ux-heuristics` 10-point score.
   - `qt-qml-review` -> `qt_qml_lint.py` + `qmllint` + A1-A7 deep analysis report.
   - `qt-ui-design` Section 5 audit -> desktop extended checklist (`Critical`/`Warning`/`Opportunity`).
4. **Approve and refine (User -> Hydrogen):** User picks which audit finding numbers to fix; Hydrogen fixes only those approved items, re-runs tests and `qt-qml-review`, and re-verifies.
5. **Hardware sign-off (User):** Test exported USB files on the physical BK100 Pro before closing a hardware-facing phase.
