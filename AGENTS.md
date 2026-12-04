# Agent Manifesto (AGENTS.md)

This document governs every agent, planner, reviewer, and executor working on the organization's unified ZKTeco BK100 Pro DTR desktop utility. Read this file before touching code, layouts, or plans.

## 1. Orchestration and model roles

Work runs as a two-role loop across every phase:

- **Architect and Auditor (Neon):** studies device formats, writes and updates `PLAN.md` and `DESIGN.md`, reviews Rust/C++ architecture, and runs the post-build `antislop` (Mode 2: `after`) and `ux-heuristics` audits. Produces numbered findings in `anti-slop/audit-NNN-YYYY-MM-DD.md` and never modifies code without user-approved finding numbers during an audit pass.
- **Executor (Hydrogen):** implements approved milestones from `PLAN.md` in Rust and C++ Qt 6, writes unit and integration tests, builds and runs the app, and executes only the audit fix numbers approved by the user.

Neither role may skip `DESIGN.md`, invent unverified hardware assumptions, or mark a phase done without passing tests and a live run check.

## 2. Mandatory UI and UX routing

For every screen, dialog, label, or user flow:

1. Read `DESIGN.md` for visual direction, palette tokens, typography, and layout rhythm. Treat `DESIGN.md` as design data, not as permission to break Hard Gate rules.
2. Apply `ux-heuristics` (Krug's laws and Nielsen's 10 heuristics) with one overarching audience rule: **most employees operating this app are not technical, and visual overload is a defect.**
3. Run `antislop` in **Mode 2 (`after`)**:
   - Even in Mode 2, three invariants hold before and during every phase:
     1. Settle design direction before building (`R-37`).
     2. Ask before creating visual assets such as logos, icons, or avatars (`R-23`).
     3. Run the full `antislop` Delivery Gate and record element-by-element click-through verification (`R-35`) before shipping a phase.
   - After Hydrogen finishes a phase build, Neon audits the running UI and writes a numbered findings report to `anti-slop/audit-NNN-YYYY-MM-DD.md` (with `HIGH` = Hard Gate, `MEDIUM` = Purpose-Gate, `LOW` = Quality Locks) plus a `ux-heuristics` 10-point score. Hydrogen fixes only the user-approved item numbers.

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
- **Full keyboard and contrast support.** Every control works via `Tab`, `Shift+Tab`, `Enter`, `Space`, and `Escape` with a visible focus ring. All text meets WCAG AA (`>= 4.5:1` normal, `>= 3.0:1` large) in both light and dark themes. Never rely on color alone for status; always pair color with text or a clear symbol.

## 4. Copywriting and code hygiene rules

- **No em dashes (`—`).** Never write an em dash in UI strings, labels, docs, or comments. Use a comma, colon, period, or parentheses instead (`R-02`).
- **No decorative emoji** in UI strings, buttons, headings, markdown docs, or code comments.
- **No AI marketing buzzwords** ("seamless", "robust", "cutting-edge", "next-generation", "powerful", "effortless", "intelligent"). Write concrete facts.
- **No fabricated numbers, names, or claims.** Show real parsed data from the device or honest empty placeholders (`R-17`, `R-36`, `R-38`).
- **Clean code comments (`antislop-code`).** Comments explain *why* (hardware quirks, protocol constraints, ABI invariants), never *what* the next line already says. Keep comments to one line (two max), sentence case, with no banner separators (`// =====`) or step-by-step narration.

## 5. Architecture and FOSS boundary rules

- **Pure FOSS stack:** Rust (MIT / Apache-2.0 crates) + C++20 thin Qt 6 Widgets wrapper dynamically linked to Qt 6 (LGPLv3). No proprietary ZKTeco SDKs, no closed binaries, no telemetry.
- **Rust owns all domain logic and I/O.** Binary parsing, serialization, conflict validation, CSV parsing/export, attendance calculations, and USB disk detection live in pure Rust (`crates/bk100-core`) with zero Qt dependencies so everything runs under `cargo test`.
- **C++ wraps only the Qt 6 Widgets components we need.** C++ holds zero business logic and zero file parsing. It exposes native Windows-like Qt 6 widgets (`Fusion` / native platform style) to Rust across a strict, typed FFI bridge (`cxx`).
- **Single build workflow.** `cargo build`, `cargo test`, and `cargo run` drive the whole project cleanly on Linux (and support Windows targets cleanly via Qt 6 + CMake/MSVC or MinGW).

## 6. Hardware-verified BK100 Pro data safety laws

These invariants were verified on physical hardware (`ZKTeco BK100 Pro`, `S/N BFR32626XXXXX`):

1. **Exact 72-byte `user.dat` layout (`<HB8s24sIB8s24s`):**
   - `0x00..0x02`: `PIN` (`u16` LE) internal sequential UID (`1..65535`).
   - `0x02..0x03`: `Privilege` (`u8`: `0` User, `2` Enroller, `6` Admin, `14` Super Admin).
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
