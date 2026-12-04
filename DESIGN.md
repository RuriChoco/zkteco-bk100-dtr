# Design Direction (DESIGN.md)

This file defines the visual and UX direction for the organization's BK100 Pro DTR desktop tool. Treat it as design data paired with `AGENTS.md`, `qt-ui-design`, `qt-qml`, `ux-heuristics`, and `antislop`.

## 1. Design read and dials

- **Application Title:** `ZKTeco BK100Pro for DPWH R-IX`
- **Design Read:** Reading this as: internal desktop DTR administration utility for non-technical HR and office staff at DPWH R-IX, in a pure, un-skinned Qt 6 Quick Controls desktop style (`Fusion` / native platform style), dial `ENERGY 1 / RHYTHM 1 / MOTION 1`.
- **Dial:** `ENERGY 1 / RHYTHM 1 / MOTION 1`
  - **ENERGY 1 (Calm):** office staff need certainty and zero distraction while handling payroll and employee records.
  - **RHYTHM 1 (Uniform, predictable):** every phase screen follows the same steady top-to-bottom rhythm (USB source bar, focused primary workspace, optional collapsed technical drawer) so staff never re-learn the layout.
  - **MOTION 1 (Hover and focus feedback only):** zero sliding panels, zero pulsing dots, zero entrance animations. Use standard Qt Quick Controls hover, press, and focus feedback out of the box.

## 2. Target platform and environment (`qt-ui-design` 7-item context)

1. **Target platform:** Desktop (Linux now, Windows target supported via Qt 6 Quick / QML).
2. **Screen shape:** Rectangle, default `1024 x 680`, minimum `780 x 520`, fully resizable.
3. **Resolution and DPI:** Standard desktop monitors (1080p / 1440p, 96 to 144 DPI) with OS HiDPI scaling respected via Qt DPI scaling and `font.pointSize`.
4. **Design system and pure Qt 6 style:** Standard Qt Quick Controls (`import QtQuick.Controls`) with zero custom control skinning. Select Qt's built-in desktop style at runtime via `QQuickStyle` / `qtquickcontrols2.conf` (`Fusion` on Linux and `Fusion` or `FluentWinUI3` on Windows, Qt 6.7+). Do not override `background`, `contentItem`, `indicator`, or `handle` on standard controls (`Button`, `TextField`, `ComboBox`, `TabBar`, `CheckBox`, `Dialog`, `ScrollBar`) and do not hardcode style-specific imports in QML files. Let Qt draw controls, borders, focus rings, and states natively using Qt's `Palette` (`QPalette` / `SystemPalette`), use OS-native icon packs via standard Qt 6 `QIcon::ThemeIcon` `icon.name` values (Breeze/Adwaita on Linux, Windows/Segoe Fluent on Windows), and use OS-native file/folder pickers via `QFileDialog::get*`.
5. **Content priority:**
   - **Primary:** active workspace data view (Employee table, Daily DTR table, or Device Settings checklist) and the single primary action CTA (`Button { highlighted: true }`).
   - **Secondary:** compact top USB source strip, search/filter controls, and inline problem banner (only when issues exist).
   - **Tertiary:** collapsed Technical Details drawer (`Ctrl+D`) for IT troubleshooting.
6. **Viewing distance:** Desk distance (~60 cm).
7. **Locale and input methods:**
   - Primary locale: English (LTR). Format all dates, times, and numbers via `QLocale` rather than hardcoded format strings. Allow 30-40% width expansion headroom on labels and buttons; avoid fixed widths on text controls.
   - Input methods: Mouse and full keyboard (`Tab`, `Shift+Tab`, `Enter`, `Space`, `Escape`, plus standard shortcuts `Ctrl+O`, `Ctrl+N`, `Ctrl+S`, `Ctrl+Z`, `Ctrl+F`, `Ctrl+D`, `F5`).

## 3. Pure Qt 6 palette and semantic status colors (WCAG 2.2 AA verified)

Keep the visual palette pure Qt 6:

- **Standard UI chrome, surfaces, text, borders, buttons, and selection:** driven directly by Qt 6's native `Palette` (`SystemPalette` / `ApplicationWindow.palette`, respecting the OS light/dark `colorScheme` with an optional standard light/dark toggle).
- **Single primary CTA per screen:** use Qt Quick Controls' native `Button { highlighted: true }` (styled by Qt's `highlight` / `highlightedText` palette role) rather than painting a custom button.
- **Minimal semantic status accents (`Theme.qml`):** because `QPalette` has no built-in Error / Warning / Ready banner roles, `Theme.qml` (`pragma Singleton`) provides ONLY the three WCAG 2.2 AA verified status pairs below (plus `isDark` and `reducedMotion`):

### Status banners (Light mode)

| Role | Foreground | Background | Verified Ratio | Usage |
| :--- | :--- | :--- | :---: | :--- |
| Error status (text + symbol) | `#991B1B` | `#FEF2F2` | 7.60:1 | Blocking conflicts (duplicate ID, byte overflow) |
| Warning status (text + symbol) | `#92400E` | `#FFFBEB` | 6.84:1 | Advisory notices (numeric collision, orphan biometrics) |
| Ready / Pass status (text + symbol) | `#166534` | `#F0FDF4` | 6.81:1 | Clean conflict check, verified USB write |

### Status banners (Dark mode)

| Role | Foreground | Background | Verified Ratio | Usage |
| :--- | :--- | :--- | :---: | :--- |
| Error status | `#FCA5A5` | `#450A0A` | 8.51:1 | Blocking conflicts |
| Warning status | `#FCD34D` | `#451A03` | 10.39:1 | Advisory notices |
| Ready / Pass status | `#86EFAC` | `#052E16` | 10.62:1 | Clean conflict check, verified USB write |

### Pure Qt 6 theming discipline

- Do not invent a parallel custom design system on top of Qt Quick Controls. No custom button skins, no gradients, no glassmorphism, no glowing borders, no background grids, no pill-shaped controls, and no custom drop shadows.
- **QML `on`-colour naming rule (`qt-ui-design`):** in `Theme.qml`, never name properties `onError` or `onSurface` alongside `error` or `surface` (QML parses `on<Capital>` as a signal handler); use `errorBg`/`errorFg`, `warningBg`/`warningFg`, `readyBg`/`readyFg`.
- Status never relies on color alone. Always pair color with an explicit text label (`[Error]`, `[Warning]`, `[Ready]`) so Deuteranopia and monochrome viewing remain unambiguous.

## 4. Typography (`qt-ui-design` modular scale and `TypeScale.qml`)

- **Typeface:** Native OS system UI font (`Segoe UI` on Windows, system sans-serif on Linux) chosen so non-technical office staff recognize familiar desktop controls and OS text scaling works out of the box.
- **Monospace font:** System fixed-width font (`QFontDatabase::FixedFont` exposed via `Theme.monoFamily`) used ONLY inside the collapsed Technical Details drawer (72-byte hex view) and never for headings.
- **Modular scale (`TypeScale.qml` singleton):** base `16 px` (`12 pt` at 96 DPI; minimum desktop body size at ~60 cm viewing distance), Minor Third (`1.200`) / compact office ratio, using at most **3 active sizes per screen**:
  - `TypeScale.heading` (`ms(1)`): `14 pt` (~19 px), Medium (`500`), line height `1.2x` for window/section headings.
  - `TypeScale.body` (`ms(0)`): `11-12 pt` (~15-16 px), Regular (`400`), line height `1.45x` for table cells, form inputs, labels, and buttons. Never use Bold (`700`) inside body prose.
  - `TypeScale.caption` (`ms(-1)`): `9.5-10 pt` (~13 px), Regular (`400`), line height `1.4x` for status bar and secondary helper captions only (never primary reading content).
- **Readability and OS scaling:**
  - Use `font.pointSize` (or `TypeScale` values derived from OS DPI) so Windows and Linux "Large text" accessibility settings scale cleanly without truncation or overlap.
  - Keep prose in empty states, error banners, and dialog instructions within `45-75` characters per line using `Layout.maximumWidth` rather than spanning the full window width.

## 5. Motion, focus, and accessibility (WCAG 2.2 AA)

- **Motion (`MOTION 1`):** hover and focus state feedback only. If any functional state transition is ever added (such as focus-ring fade), keep duration `<= 150 ms` (hard cap `<= 400 ms`), animate only GPU-composited `opacity` or `transform`, and gate it on a `Theme.reducedMotion` flag so opting out yields instant transitions.
- **Keyboard and focus (`R-32`, `qt-ui-design` §1.3):**
  - Every interactive QML control must be reachable via `Tab` / `Shift+Tab` in visual reading order (top-left to bottom-right) and operable via `Enter` / `Space`.
  - Rely on Qt Quick Controls' native focus indicator on standard controls; on any custom interactive item, render a clear `activeFocus` border using `palette.highlight`. Never hide focus visuals.
  - No keyboard traps: `Escape` must close every dialog, popup, or overlay and restore focus to its trigger control.
  - Never hide required instructions behind hover-only tooltips.
- **Screen-reader semantics (`qt-qml` + `R-39`):**
  - Built-in Qt Quick Controls supply accessible roles by default; any custom interactive QML component must explicitly set `Accessible.role`, `Accessible.name`, and `activeFocusOnTab: true`.
  - Decorative dividers and icons set `Accessible.ignored: true`.

## 6. Layout, QML modularity, and cognitive-load guardrails

Non-technical employees must never feel overwhelmed when opening the app.

### QML structure (logic stays in Rust/C++, appearance lives in QML)

- `Main.qml` is a bootstrap shell only: root `ApplicationWindow`, top USB bar, phase tab bar, and a `StackLayout` / `Loader` host for phase views. Zero business logic and zero inline dialogs or delegates.
- Every screen, dialog, toolbar, banner, and delegate lives in its own PascalCase `.qml` file under `crates/bk100-app/qml/` (`screens/`, `dialogs/`, `components/`, `theme/`). Split components around ~150-200 lines or 3+ nesting levels.
- Visual updates (padding, alignment, font scale, colours, column proportions, dialog layout) must require editing QML files only, with zero C++ recompilation of layout code.

### Screen anatomy (Trunk Test compliant)

1. **Top USB Bar (single compact row):**
   - Shows the active USB drive or folder in plain words (for example: `USB Drive: KINGSTON (FAT32)` or `Folder: /path/to/bk100-usb`).
   - Two clear actions: `Select USB Drive...` (auto-detects mounted removable drives first, with a folder picker fallback) and `Refresh`.
   - Never displays 4 oversized metric cards when a single quiet summary strip ("3 employees | 0 problems | Ready to save") tells the operator what matters in one glance.
2. **Navigation (top tab strip, only built phases shown):**
   - Phase 1 ships: **Employees** (active).
   - Phase 2 adds: **Attendance DTR**.
   - Phase 3 adds: **Device Settings**.
   - Unbuilt sections do not ship as dead links (`R-24`). If shown on a roadmap menu, they are visibly marked "Coming in Phase 2" or omitted until ready.
3. **Primary Workspace (one focal point):**
   - **Action strip:** `+ Add Employee`, `Edit`, `Remove`, `Import CSV...`, search box (`Search by ID or Name`), and on the far right the single highlighted primary CTA (`Button { highlighted: true }`): **`Save to USB Drive`**.
   - **Employee Table (clean, scannable columns only):**
     1. `Employee ID` (what staff type on the DTR keypad)
     2. `Employee Name`
     3. `Role` (`Employee`, `Enroller`, `Admin`, `Super Admin`)
     4. `Biometrics` (`Fingerprint + Face`, `Fingerprint`, `Face`, `Not enrolled yet`)
     5. `Status` (`Saved`, `New`, `Edited`, `[Error] Duplicate ID`)
   - Columns like `Internal UID`, `Group`, `TimeZones`, and `Card #` (when all zero) stay hidden from the default view or sit inside the Edit dialog and collapsed Technical Details drawer to prevent visual overload.
4. **Inline Problem Banner (visible ONLY when a conflict or warning exists):**
   - When everything is clean, no noisy log panel steals vertical space.
   - When an error or warning exists, a concise banner appears directly above the table stating the count and clicking it jumps to the affected employee row.
5. **Collapsible "Technical Details" Drawer (collapsed by default):**
   - Expands on click (`Ctrl+D`) for IT admins to inspect Internal UID (`PIN`), exact 72-byte hex preview, file checksums (`template.fp10` vs `template.fp10.1`), and full DB integrity checklist.

### Plain-language vocabulary table

| Avoid (technical jargon) | Use (plain office language) |
| :--- | :--- |
| `PIN2` | `Employee ID` |
| `PIN` / `uint16` | `Internal Slot` (shown only in Technical Details) |
| `Export user.dat` | `Save to USB Drive` |
| `Privilege 0` | `Employee` |
| `Privilege 14` | `Super Admin` |
| `Validation error` | `Employee ID 9999 is already used. Pick a different ID.` |
| `Orphaned FP template` | `This employee has saved fingerprints on the machine. Removing them will unlink those fingerprints.` |

## 7. Required UI states (R-27)

Every data screen implements all three states explicitly:

- **Empty state (no USB selected or 0 employees):** explains why the list is empty and offers one direct button ("No USB drive loaded. Plug in your DTR flash drive and click Select USB Drive.").
- **Loading state (reading USB files or importing CSV):** shows a visible progress label ("Reading employee data from USB drive...") and disables conflicting actions until finished.
- **Error state (unreadable file, permission error, or missing `user.dat`):** explains what failed in plain English and gives the recovery action ("Could not find user.dat on this drive. Make sure you ran Download User Data on the BK100 Pro first, then click Refresh.").

## 8. Confirmed product identity and platform decisions (R-23)

Confirmed by the owner on 2026-12-04:
1. **Application name:** `ZKTeco BK100Pro for DPWH R-IX`.
2. **Logo / app icon:** Plain text window header for now; custom logo or icon deferred until later. Do not generate placeholder artwork or invented logos.
3. **Target OSes:** Build and support both **Linux and Windows** from Phase 1, backed by a dedicated environment check crate (`crates/bk100-env`) to handle encoding, filesystem, and permission differences cleanly across both platforms.
