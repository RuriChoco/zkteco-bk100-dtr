# Design Direction (DESIGN.md)

This file defines the visual and UX direction for the organization's BK100 Pro DTR desktop tool. Treat it as design data paired with `AGENTS.md`.

## 1. Design read and dials

- **Application Title:** `ZKTeco BK100Pro for DPWH R-IX`
- **Design Read:** Internal desktop DTR administration utility for non-technical HR and office staff at DPWH R-IX, in a calm Windows-like native Qt 6 Widgets style.
- **Dial:** `ENERGY 1 / RHYTHM 1 / MOTION 1`
  - **ENERGY 1 (Calm):** office staff need certainty and zero distraction while handling payroll and employee records.
  - **RHYTHM 1 (Uniform, predictable):** every phase screen follows the same steady top-to-bottom rhythm (USB source bar, focused primary workspace, optional collapsed technical drawer) so staff never re-learn the layout.
  - **MOTION 1 (Hover and focus feedback only):** zero sliding panels, zero pulsing dots, zero entrance animations. Every interaction responds within 100 ms with native Qt button/focus feedback.

## 2. Target platform and environment

- **Target platform:** Desktop (Linux now, Windows target supported via Qt 6 Widgets).
- **Window geometry:** Rectangle, default `1024 x 680`, minimum `780 x 520`, fully resizable.
- **Viewing distance:** Desk distance (~60 cm).
- **Locale and direction:** English (LTR). Dates and times use `QLocale` system formatting.
- **Input methods:** Mouse and full keyboard (`Tab`, `Shift+Tab`, `Enter`, `Space`, `Escape`, plus standard shortcuts `Ctrl+O`, `Ctrl+N`, `Ctrl+S`, `Ctrl+Z`, `Ctrl+F`, `F5`).
- **Qt 6 style:** Qt 6 Widgets using the `Fusion` style on Linux (and native Windows / `Fusion` on Windows) so controls match familiar Windows desktop conventions without proprietary themes or heavy QML runtime overhead.

## 3. Color palette and contrast (WCAG AA verified)

Limit the interface to neutral surfaces plus one deliberate office-blue accent (`#1D4ED8`) and three semantic status pairs. Every contrast ratio below was verified with `antislop-human/contrast-check.py`.

### Light mode (default for office desktops)

| Role | Foreground | Background | Verified Ratio | Usage |
| :--- | :--- | :--- | :---: | :--- |
| Primary text | `#111827` | `#FFFFFF` | 17.74:1 | Table cells, headings, input values |
| Secondary text | `#374151` | `#FFFFFF` | 10.31:1 | Form labels, column headers |
| Muted surface text | `#4B5563` | `#F8FAFC` | 7.22:1 | Status bar, helper captions, summary bar |
| Primary action (one per screen) | `#FFFFFF` | `#1D4ED8` | 6.70:1 | Single primary CTA ("Save to USB Drive" / "Add Employee") |
| Error status (text + symbol) | `#991B1B` | `#FEF2F2` | 7.60:1 | Blocking conflicts (duplicate ID, byte overflow) |
| Warning status (text + symbol) | `#92400E` | `#FFFBEB` | 6.84:1 | Advisory notices (numeric collision, orphan biometrics) |
| Ready / Pass status (text + symbol) | `#166534` | `#F0FDF4` | 6.81:1 | Clean conflict check, verified USB write |

### Dark mode (optional toggle, respecting system theme)

| Role | Foreground | Background | Verified Ratio | Usage |
| :--- | :--- | :--- | :---: | :--- |
| Primary text | `#F9FAFB` | `#111827` | 16.98:1 | Table cells, headings, input values |
| Secondary text | `#D1D5DB` | `#1F2937` | 9.96:1 | Form labels, toolbar panels |
| Muted text | `#9CA3AF` | `#111827` | 6.99:1 | Helper captions, status bar |
| Primary action | `#FFFFFF` | `#2563EB` | 5.17:1 | Single primary CTA |
| Error status | `#FCA5A5` | `#450A0A` | 8.51:1 | Blocking conflicts |
| Warning status | `#FCD34D` | `#451A03` | 10.39:1 | Advisory notices |
| Ready / Pass status | `#86EFAC` | `#052E16` | 10.62:1 | Clean conflict check, verified USB write |

**Palette discipline:**
- The blue accent (`#1D4ED8` / `#2563EB`) appears ONLY on the primary action button and the active selection/focus ring, never across decorative cards or headers.
- Status never relies on color alone. Always pair color with an explicit text label (`[Error]`, `[Warning]`, `[Ready]`).
- No gradients, no glassmorphism, no glowing borders, no background grids, and no pill-shaped controls everywhere. Use crisp native desktop corners (`4px` controls, `6px` containers).

## 4. Typography

- **Typeface:** Native OS system UI font (`Segoe UI` on Windows, system sans-serif on Linux) chosen so non-technical office staff immediately recognize familiar desktop controls and OS text scaling works out of the box.
- **Monospace font:** System fixed-width font (`QFontDatabase::FixedFont`) used ONLY inside the collapsed Technical Details drawer (72-byte hex view) and never for headings.
- **Scale (maximum 3 active sizes per screen):**
  - Window section heading: `14 pt` Medium (500)
  - Body, table cells, form inputs, buttons: `10.5 pt` Regular (400) (roughly 14-16 px at standard desktop DPI, scales with OS DPI)
  - Helper caption and status bar: `9.5 pt` Regular (400)

## 5. Layout and cognitive-load guardrails

Non-technical employees must never feel overwhelmed when opening the app.

### Screen anatomy (Trunk Test compliant)

1. **Top USB Bar (single compact row):**
   - Shows the active USB drive or folder in plain words (for example: `USB Drive: KINGSTON (FAT32)` or `Folder: /path/to/bk100-usb`).
   - Two clear actions: `Select USB Drive...` (auto-detects mounted removable drives first, with a folder picker fallback) and `Refresh`.
   - Never displays 4 oversized metric cards when a single quiet summary strip ("3 employees | 0 problems | Ready to save") tells the operator what matters in one glance.
2. **Navigation (left rail or top tab strip, only built phases shown):**
   - Phase 1 ships: **Employees** (active).
   - Phase 2 adds: **Attendance DTR**.
   - Phase 3 adds: **Device Settings**.
   - Unbuilt sections do not ship as dead links (`R-24`). If shown on a roadmap menu, they are visibly marked "Coming in Phase 2" or omitted until ready.
3. **Primary Workspace (one focal point):**
   - **Action strip:** `+ Add Employee`, `Edit`, `Remove`, `Import CSV...`, search box (`Search by ID or Name`), and on the far right the single blue primary CTA: **`Save to USB Drive`**.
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

## 6. Required UI states (R-27)

Every data screen implements all three states explicitly:

- **Empty state (no USB selected or 0 employees):** explains why the list is empty and offers one direct button ("No USB drive loaded. Plug in your DTR flash drive and click Select USB Drive.").
- **Loading state (reading USB files or importing CSV):** shows a visible progress label ("Reading employee data from USB drive...") and disables conflicting actions until finished.
- **Error state (unreadable file, permission error, or missing `user.dat`):** explains what failed in plain English and gives the recovery action ("Could not find user.dat on this drive. Make sure you ran Download User Data on the BK100 Pro first, then click Refresh.").

## 7. Confirmed product identity and platform decisions (R-23)

Confirmed by the owner on 2026-12-04:
1. **Application name:** `ZKTeco BK100Pro for DPWH R-IX`.
2. **Logo / app icon:** Plain text window header for now; custom logo or icon deferred until later. Do not generate placeholder artwork or invented logos.
3. **Target OSes:** Build and support both **Linux and Windows** from Phase 1, backed by a dedicated environment check crate (`crates/bk100-env`) to handle encoding, filesystem, and permission differences cleanly across both platforms.
