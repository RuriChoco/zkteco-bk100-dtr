# Agent Manifesto (AGENTS.md)

This document governs every agent, planner, reviewer, and executor working on the organization's unified ZKTeco BK100 Pro DTR desktop utility. Read this file before touching code, QML layouts, or plans.

## 0. Required Agent Skills & Environment Prerequisites

> [!IMPORTANT]
> **This workspace requires three skill suites to be installed and active in your agent environment before editing source code or QML layouts:**
> 1. **Anti-Slop (`antislop`):** core filter plus `antislop-ui`, `antislop-copywriting`, `antislop-human`, `antislop-layoutmobile`, and `antislop-code`.
> 2. **Qt 6 QML Skills:** `qt-qml` and `qt-qml-review` (plus `qt-qml-test`, `qt-qml-profiler`, and `qt-qml-docs` when writing tests, profiling, or documenting QML).
> 3. **UX Heuristics:** `ux-heuristics` and `ux-heuristics-audit`.
>
> **Missing any of these skills?** Check **[skills.sh](https://skills.sh)** to find and install them into your agent environment before starting implementation or review. Working without these skills causes avoidable QML regressions, accessibility gaps, and UI/copy slop that will fail workspace gates.

## 1. Orchestration and model roles

Work runs as a two-role loop across every phase:

- **Architect and Auditor (Neon):** studies device formats, writes and updates `PLAN.md` and `DESIGN.md`, reviews Rust/C++/QML architecture, and runs the post-build audit suite:
  1. `antislop` post-build audit: writes numbered findings to `anti-slop/audit-NNN-YYYY-MM-DD.md` (`HIGH` = Hard Gate, `MEDIUM` = Purpose-Gate, `LOW` = Quality Locks).
  2. `ux-heuristics-audit` (paired with `ux-heuristics`): runs a structured usability audit against Nielsen's 10 heuristics with `Critical` / `Major` / `Minor` / `Cosmetic` severity ratings, a `Top 3 priorities` list, and a 10-point diagnostic score.
  3. `qt-qml-review`: runs read-only Qt 6 QML linting (`qt_qml_lint.py` + `qmllint`) and deep analysis (A1-A7).
  4. `qt-ui-design` Section 5 audit: checks desktop UI compliance (motion, typography, keyboard, colour, localisation, WCAG 2.2 AA).
  Neon never modifies code during an audit pass without user-approved finding numbers.
- **Executor (Hydrogen):** implements approved milestones from `PLAN.md` in Rust (domain logic, state, I/O), thin C++20 Qt/QML bridge code (view-models and `cxx` bindings only), and Qt 6 QML (declarative UI and styling). Follows `antislop`, `ux-heuristics`, `qt-ui-design`, and `qt-qml` **during** implementation, writes unit and integration tests, builds and runs the app, runs `qt-qml-review` and the `antislop` Delivery Gate (`R-35`) before handoff, and executes only the audit fix numbers approved by the user.

Neither role may skip `DESIGN.md`, invent unverified hardware assumptions, hardcode UI layouts in C++, or mark a phase done without passing tests and a live run check.

## 2. Mandatory UI, UX, and QML policy

Every screen, dialog, label, QML component, and user flow must follow all required skill tracks before, during, and after implementation. If your environment does not yet have them loaded, install them from [skills.sh](https://skills.sh) first.

### 2.1 UX experience (`ux-heuristics` and `ux-heuristics-audit`)

- **During design and build (`ux-heuristics`):** apply Krug's Three Laws ("Don't Make Me Think", painless obvious clicks, cut half the words), Krug's Trunk Test (instant orientation on every screen), and Nielsen's 10 Usability Heuristics. One overarching audience rule applies everywhere: **most employees operating this app are not technical, and visual overload is a defect.**
- **After build (`ux-heuristics-audit`):** audit every new or modified screen and flow against Nielsen's 10 heuristics:
  - Every finding must name the violated heuristic (#1 to #10), carry a severity rating (`Critical`, `Major`, `Minor`, `Cosmetic`) weighted by frequency x impact x persistence, and state a concrete fix.
  - Flag only issues that plausibly cost a real user time, confidence, or task completion. Resolve heuristic tensions (such as minimalism vs. help text) toward the user's primary task.
  - End every audit with a `Top 3 priorities` list and the `ux-heuristics` 10-point score (goal: 9-10 with zero Critical/Major issues).

### 2.2 Qt/QML design policy (`qt-ui-design`, `qt-qml`, and `qt-qml-review`)

- **Design policy (`qt-ui-design` + pure Qt 6 theming):**
  - Read `DESIGN.md` for visual direction, dials, typography, and layout rhythm. Treat `DESIGN.md` as design data, never as permission to break Hard Gate rules (`R-37`).
  - **Pure Qt 6 look and feel (no custom skinning):** use standard Qt Quick Controls (`import QtQuick.Controls`) as designed by Qt, rendered by Qt's built-in desktop styles (`Fusion` on Linux / cross-platform, or native `FluentWinUI3` on Windows via runtime `QQuickStyle` / `qtquickcontrols2.conf`).
  - **Rely on Qt's native `Palette` (`QPalette` / `SystemPalette` / `Control.palette`) and OS-native icon packs (`icon.name`)** for window, surface, text, border, selection, disabled, hover, focus-ring visuals, and standard button icons in both light and dark modes (following OS `colorScheme` with an optional standard light/dark switch). Use Qt 6 / Freedesktop standard icon names (`drive-removable-media-usb`, `document-open`, `document-save`, `view-refresh`, `list-add`, `list-remove`, `edit-undo`, `application-exit`, etc.) so Linux uses Breeze/Adwaita and Windows uses native Windows/Segoe Fluent icons without custom icon packs. Bind `icon.color` on `ToolButton` and `MenuItem` controls (whose Fusion templates omit `defaultIconColor`) so monochrome icons always adapt across Light and Dark modes. Use built-in control semantics such as `Button { highlighted: true }` for the single primary CTA instead of custom-painted buttons.
  - **Do not override control internals** (`background`, `contentItem`, `indicator`, `handle`) or add custom chrome, gradients, shadows, or rounded-pill styling. Only define a tiny semantic status helper (`Theme.qml` for `[Error]`, `[Warning]`, `[Ready]` banner colors where `QPalette` has no built-in role, plus `reducedMotion`) and a `TypeScale.qml` singleton for OS-scalable `font.pointSize` hierarchy.
  - Confirm and respect all seven desktop context inputs recorded in `DESIGN.md`: target platform, screen shape, resolution/DPI, Qt Quick Controls style, content priority, viewing distance (~60 cm), and locale/input methods.
  - Follow the QML `on`-colour naming rule in any QML singleton: never name properties `onSurface` or `onPrimary` in the same object as `surface` or `primary` (QML parses `on<Capital>` as a signal handler); use `textOnSurface` or `*Fg` instead.
  - Keep animations functional, GPU-composited (`transform`/`opacity` only), within duration budgets (and strictly standard Qt hover/focus feedback under `MOTION 1`), and gated by a reduced-motion setting.
  - Format dates, times, and numbers via `QLocale`, leave 30-40% text-expansion headroom on containers/buttons (and wrap toolbars dynamically from child `implicitWidth` rather than hardcoded pixel breakpoints so Linux `Fusion` and Windows `FluentWinUI3` both fit cleanly), and meet WCAG 2.2 AA (contrast, full keyboard operation, visible native `activeFocus` indicator, no focus traps, non-color secondary status cues, OS Large font tolerance).
- **QML implementation rules (`qt-qml`):**
  - `Main.qml` is a bootstrap shell only: root window and top-level navigation wiring, with zero business logic, zero multi-level nested item trees, and zero inline dialogs or delegates.
  - Extract every screen, panel, dialog, toolbar, reusable control, and delegate into its own PascalCase `.qml` file (treat ~150-200 lines or 3+ nesting levels as a split threshold).
  - Use Qt 6 unversioned plain imports (`import QtQuick`, `import QtQuick.Controls`, `import QtQuick.Layouts`). Do **not** hardcode style-specific imports (`QtQuick.Controls.Basic`, `QtQuick.Controls.Fusion`, etc.) in `.qml` files so runtime style selection (`QQuickStyle` / `QT_QUICK_CONTROLS_STYLE` / `qtquickcontrols2.conf`) stays intact across Linux and Windows.
  - Prefer declarative bindings (`prop: expr`) over imperative JS assignment (`=`), avoid circular dependencies, and use `Layout.*` attached properties for layout math.
  - Use `Loader` (with `active: false` when unused and `status === Loader.Ready` guards) for conditional dialogs, popups, and heavy panels; avoid `Qt.createComponent(url)` strings.
  - In `ListView` / `TableView` delegates: use `required property` for model roles, access roles explicitly (`model.roleName`), keep delegates minimal, avoid mutable JS variables in delegates, and use `ListView.reuseItems: true` for large lists. Lock data table headers (`interactive: false`, `resizableColumns: false`) and auto-fit column widths to container width so non-technical operators cannot accidentally collapse or break table layouts.
  - In `states`, use Qt 6 `PropertyChanges { itemId.prop: value }` syntax (no `target:`).
  - Set `Accessible.role`, `Accessible.name`, `activeFocusOnTab: true`, and `KeyNavigation`/`FocusScope` on custom interactive QML items, and `Accessible.ignored: true` on decorative items.
  - Wrap every user-visible string literal in `qsTr()` with `%1` placeholders (no string concatenation).
  - Avoid unnecessary `clip: true`, subtree `opacity`, transparent `Rectangle` wrappers (use `Item`), unnecessary `Item` wrappers, animated `Canvas`, and stacked `ShaderEffect` passes.
- **QML code review (`qt-qml-review`):**
  - Run `qt-qml-review` on all changed or newly created `.qml` files before committing and during every post-build audit.
  - Execute all three phases in order: Phase 1 deterministic Python linter + `qmllint` (`qt_qml_lint.py --summary --qmllint`), Phase 2 deep analysis across A1-A7 (bindings, layout, loaders, delegates, states, performance, logic/wiring), and Phase 3 consolidated report (suppressing findings below confidence 60).

### 2.3 Anti-slop discipline (`antislop` during build and after build)

Run `antislop` in **both** stages so slop is prevented during authoring and verified again after the build:

1. **During build (prevent slop from the start):**
   - Apply all `antislop` rules while designing and writing QML and copy: Hard Gate (`R-02`, `R-03`, `R-17`, `R-18`, `R-23`..`R-28`, `R-32`..`R-40`), Purpose-Gate (`R-01`, `R-04`, `R-06`..`R-10`, `R-12`..`R-14`, `R-19`, `R-22`, each with a written one-line reason per `R-31`), Liveliness dials and levers (`ENERGY 1 / RHYTHM 1 / MOTION 1`), Craftsmanship Standard (`C-1`..`C-5`), and Quality Locks.
   - Uphold the three universal invariants on every milestone: settle design direction before building (`R-37`), ask before creating visual assets such as logos, icons, or avatars (`R-23`), and run the full four-block `antislop` Delivery Gate with recorded element-by-element click-through verification (`R-35`) before handing off.
2. **After build (post-build slop audit):**
   - After Hydrogen finishes a phase or UI build, Neon audits the running UI and writes a numbered findings report to `anti-slop/audit-NNN-YYYY-MM-DD.md` (`HIGH` = Hard Gate, `MEDIUM` = Purpose-Gate, `LOW` = Quality Locks), accompanied by the `ux-heuristics-audit`, `qt-qml-review`, and `qt-ui-design` findings.
   - Hydrogen fixes only the finding numbers explicitly approved by the user, then re-runs verification and updates the report.

## 3. Non-technical operator UX rules

These rules keep the interface calm and usable for HR and office staff:

- **One primary task per screen.** Every screen has one clear focal point and one prominent primary action button.
- **Plain office language only.** Use "Employee ID", "Employee Name", "Save to USB Drive", and "Check for Problems". Never show jargon like `PIN2`, `uint16`, `struct`, `0x0004`, or `ssrface.dat` on the main workflow screen.
- **Hide technical diagnostics behind progressive disclosure.** Internal UIDs, raw 72-byte hex dumps, and file-level diagnostics live inside a collapsed "Technical Details" panel for IT troubleshooting only.
- **Prevent errors before they happen.** Validate inputs inline while typing, disable invalid submits, and write three-part error messages: what went wrong, why, and what to do next (for example: "Employee ID 9999 is already assigned to UID 1. Enter a different ID.").
- **Prefer Undo over nag dialogs.** Support Undo (`Ctrl+Z`) for non-destructive edits. Reserve confirmation dialogs strictly for destructive actions (such as deleting an employee who has enrolled fingerprints or face data).
- **Cut half the words.** No welcome banners, no polite filler ("Please kindly note"), no wall-of-text instructions.
- **No dead controls or phantom tabs.** Do not render buttons or navigation tabs for unbuilt phases unless clearly labeled "Coming in Phase 2" (or omit them until that phase begins).
- **Complete states on every data view.** Every table or view ships with real Empty, Loading, and Error states that name the cause and the exact next button to click.
- **Full keyboard and contrast support.** Every control works via `Tab`, `Shift+Tab`, `Enter`, `Space`, and `Escape` with a visible focus ring. All text meets WCAG 2.2 AA (`>= 4.5:1` normal, `>= 3.0:1` large text and UI components) in both light and dark themes. Never rely on color alone for status; always pair color with text or a clear symbol.

## 4. Copywriting and code hygiene rules

- **No em dashes (`—`).** Never write an em dash in UI strings, labels, docs, or comments. Use a comma, colon, period, or parentheses instead (`R-02`).
- **No decorative emoji** in UI strings, buttons, headings, markdown docs, or code comments.
- **No AI marketing buzzwords** ("seamless", "robust", "cutting-edge", "next-generation", "powerful", "effortless", "intelligent"). Write concrete facts.
- **No fabricated numbers, names, or claims.** Show real parsed data from the device or honest empty placeholders (`R-17`, `R-36`, `R-38`).
- **Clean code comments (`antislop-code`).** Comments explain *why* (hardware quirks, protocol constraints, ABI invariants), never *what* the next line already says. Keep comments to one line (two max), sentence case, with no banner separators (`// =====`) or step-by-step narration.

## 5. Architecture and FOSS boundary rules

- **Pure FOSS stack:** Rust (`GPL-3.0-or-later` workspace crates) + thin C++20 Qt 6 / QML bridge + Qt 6 Quick (QML) dynamically linked to Qt 6 (`Qt6Core`, `Qt6Gui`, `Qt6Qml`, `Qt6Quick`, `Qt6QuickControls2`, LGPLv3). No proprietary ZKTeco SDKs, no closed binaries, no telemetry.
- **Strict logic vs. appearance separation (no hardcoded UI in C++):**
  - **Rust owns all domain logic, state, and I/O.** Binary parsing, serialization, conflict validation, CSV parsing/export, attendance calculations, config checks, Undo stack, and USB disk detection live in pure Rust (`crates/bk100-env`, `crates/bk100-core`, and `crates/bk100-app/src`). `bk100-env` and `bk100-core` have zero Qt dependencies so all business logic runs under `cargo test`.
  - **C++ is a thin QML bridge only.** C++ (`crates/bk100-app/cpp`) starts `QApplication` and `QQmlApplicationEngine`, exposes Rust state and commands to QML as typed `QObject` controllers and `QAbstractListModel` subclasses (`Q_PROPERTY`, `Q_INVOKABLE`, signals) across the `cxx` FFI bridge, provides thin static native OS file/folder picker calls (`QFileDialog::get*` so Linux uses KDE/GTK/Portal pickers and Windows uses Explorer without `QtQuick.Dialogs` `SideBar.qml`), and holds zero business logic, zero file parsing, and **zero custom UI construction**.
  - **FORBIDDEN in C++:** hardcoding screens, layouts, widget trees, stylesheets, colors, fonts, spacing, or form geometry in C++ (`QMainWindow`, `QWidget`, `QVBoxLayout`, `QTableWidget`, `QDialog`, `setStyleSheet`, etc.). Existing legacy Qt Widgets C++ UI files must be migrated to QML rather than expanded.
  - **QML owns all UI layout and appearance.** All views, dialogs, tables, status banners, theme tokens (`Theme.qml`), typography scale (`TypeScale.qml`), and keyboard focus flows live in declarative QML (`crates/bk100-app/qml`). Visual and layout tweaks must be achievable by editing QML files alone, without changing C++ or Rust logic. QML performs zero binary I/O or business-rule computation; it binds to C++/Rust view-models and calls controller methods.
- **Single build workflow.** `cargo build`, `cargo test`, `cargo run`, and `python3 scripts/build.py` drive the whole project cleanly on Linux and Windows (compiling the thin C++ bridge, bundling/loading the QML module via `build.rs`, and running headless UI verification).

## 6. Hardware-verified BK100 Pro data safety laws

These invariants were verified on physical hardware (`ZKTeco BK100 Pro`, `S/N BFR32626XXXXX`):

1. **Exact 72-byte `user.dat` layout (`<HB8s24sIB8s24s`):**
   - `0x00..0x02`: `PIN` (`u16` LE) internal sequential UID (`1..65535`).
   - `0x02..0x03`: `Privilege` (`u8`: `0` Employee / User Mode, `14` Super Admin).
   - `0x03..0x0B`: `Password` (8 bytes ASCII, null-padded; full 8-digit passcodes verified working on hardware).
   - `0x0B..0x23`: `Name` (24 bytes, max 23 UTF-8 bytes + trailing `\0`).
   - `0x23..0x27`: `Card` (`u32` LE, `0` if unused).
   - `0x27..0x28`: `Group` (`u8`, default `1`).
   - `0x28..0x30`: `TimeZones` (`[u16; 4]` LE, preserve existing bytes on edit).
   - `0x30..0x48`: `PIN2` (24 bytes ASCII, max 23 bytes + trailing `\0`; visible Employee ID on DTR).
2. **Biometric foreign-key protection:** `template.fp10`, `template.fp10.1`, and `ssrface.dat` link to users by internal `PIN` (`u16`), not `PIN2`. Never mutate an existing user's `PIN`, and never assign a new user a `PIN` already present in `user.dat`, `template.fp10`, or `ssrface.dat`.
3. **USB root requirement:** the BK100 Pro only reads `user.dat` from the root directory of a FAT32 USB flash drive. Never place exported `user.dat` inside a subfolder on the USB drive, and never leave `.bak` files on the USB drive. Store automatic pre-overwrite backups locally in the application's backup folder on the PC.
4. **Atomic write and read-back check:** every write to `user.dat` writes to a temporary file, renames atomically, and immediately re-parses the written file to confirm record count and byte length (`N * 72` bytes) before reporting success.
5. **Reference oracle:** keep the original 216-byte hardware dump (`user.dat.bak.20261204_120410`) and Python prototype as regression fixtures; Rust serialization must match original bytes bit-for-bit.
