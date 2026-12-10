<p align="center">
  <img src="assets/appico-hd.png" alt="ZKTeco BK100Pro for DPWH R-IX icon" width="96" height="96" />
</p>

<h1 align="center">User Manual: ZKTeco BK100Pro for DPWH R-IX DEO</h1>

<p align="center">
  Plain-language office guide for managing employee lists, reviewing daily time logs, setting up Overtime rules, and exporting DPWH Daily Time Records (DTR).
</p>

## Select Your Language / Pumili ng Wika / Pilia ang Pinulongan / Escoge Tu Lenguaje

| Language | Jump to Guide |
| :--- | :--- |
| **English** | [Read the English Guide](#english-guide) |
| **Filipino (Tagalog)** | [Basahin ang Gabay sa Filipino](#gabay-sa-filipino) |
| **Bisaya (Cebuano)** | [Basaha ang Giya sa Bisaya](#giya-sa-bisaya) |
| **Chavacano (Zamboangueño)** | [Lee el Guia na Chavacano](#guia-na-chavacano) |

---

# English Guide

[Back to Language Selection](#select-your-language--pumili-ng-wika--pilia-ang-pinulongan--escoge-tu-lenguaje)

## 1. Before You Start (USB Flash Drive Basics)

This app talks to your ZKTeco BK100 Pro biometric machine using a regular USB flash drive. You do not need to connect the machine to the internet or plug a cable into it.

> [!IMPORTANT]
> **Two Golden Rules for the USB Flash Drive:**
> 1. Always use a **FAT32** USB flash drive (most standard flash drives work out of the box).
> 2. Keep the files exported by the machine (`user.dat` and `*_attlog.dat`) in the **main (top-level) folder** of the USB drive. Never put `user.dat` inside a subfolder, or the BK100 Pro will not see it.

When you open the program, you start on the **Home** screen. Each box opens one task:

![Home screen showing Employee Staff Data, Schedule Time Data, Export, and Settings](docs/manual/home.png)

## 2. Connecting Your USB Flash Drive

1. Export the user list or attendance log from your BK100 Pro machine onto your USB flash drive.
2. Plug the USB flash drive into your computer.
3. At the top right of the app, click **Select USB Drive...**.

![Select USB Drive or Folder dialog](docs/manual/select-usb.png)

4. Pick your flash drive from the list and click **Open Selected Drive**.
   - **If your USB drive does not show up automatically:** click **Scan Drives**, or click **Browse Folder...** to pick the USB drive (or a folder on your computer) manually.
   - **If you are setting up a brand-new machine with no `user.dat` yet:** click **Create New user.dat** to start a clean employee list.

## 3. Managing Employee Staff Data

Click **Open Employee Staff Data** from the Home screen. Here you can view, search, add, edit, or remove employees.

![Employee Staff Data screen showing toolbar, CSV dropdown menu, employee table, and bottom summary counter](docs/manual/employees.png)

### Adding or Editing an Employee

1. Click **Add Employee** (or double-click an existing employee row to edit them).
2. Fill in the details:
   - **Employee ID:** the number the employee types on the machine keypad (must be unique for every person).
   - **Device Name:** the short name stored inside the BK100 Pro (`user.dat`, up to 23 characters). Avoid special characters like `Ñ` or `ñ` here because the machine screen cannot display them cleanly.
   - **Full legal name is the same as Device Name:** keep this checked when the machine name is already their exact full name so you do not have to type it twice. Uncheck it if the employee has `Ñ`/`ñ` or a name longer than 23 characters.
   - **Full Legal Name:** the complete legal name printed on DPWH `.xlsx` DTR forms and filenames (supports `Ñ`/`ñ` and long names; saved beside `user.dat` in `legal_names.csv` and mirrored locally by drive UUID so different USB drives never conflict).
   - **Role:** choose **Employee** for regular staff, or **Super Admin** for the person allowed to open the machine's admin menu.
   - **Passcode:** optional for regular employees (up to 8 digits), **required for Super Admin** so nobody gets locked out of the machine.
   - **RFID Card #:** optional; leave blank if your office does not use ID cards.
3. Check the green **[Ready] No conflicts found.** message at the bottom of the window, then click **Add Employee** (or **Save Changes**).

![Add Employee window with live conflict check](docs/manual/add-employee.png)

### Importing or Exporting an Employee List (CSV Menu)

Click the **CSV** button on the toolbar to open a compact menu:
- **Import CSV...:** load a spreadsheet list of employees (`.csv` with `employee_id`, `name`, and optional `full_legal_name` columns). You will see a full preview of who will be added or updated before anything is changed.
- **Export CSV...:** save your current employee list (including `full_legal_name`) to a `.csv` file for Excel or office records.
- **Save CSV Template...:** save a blank `.csv` file with the exact column headers (`employee_id,name,full_legal_name,role,password,card,group`) ready for you to fill in.

### Removing Employees and Using Undo

- Click a row to select one employee, or hold `Ctrl` / `Shift` while clicking to select several rows at once.
- Click **Remove** (or press `Delete`). If an employee already has fingerprints or face data enrolled on the machine, the app will ask you to confirm first.
- **Made a mistake?** Click **Undo** (or press `Ctrl+Z`). You can undo edits and removals safely at any time before saving.

### Saving Back to the USB Drive

1. Check the status bar at the bottom of the screen (for example: `112 employees | 0 problems | Unsaved changes`).
2. Click the blue **Save to USB Drive** button on the right.
3. The app automatically saves a safety backup copy to your computer first (never cluttering your USB drive), writes the updated `user.dat` to the USB drive, and immediately checks the file to confirm it saved properly.
4. Safely eject the USB flash drive, plug it back into the BK100 Pro, and upload the user data from the machine menu.

## 4. Reviewing Schedule Time Data (Attendance Logs)

Click **Open Schedule Time Data** from the Home screen, then click **Load Attendance File...** to open an attendance file from your USB drive (usually named something like `1_attlog.dat`).

![Schedule Time Data showing AM/PM and Overtime columns, warning banner, and filters](docs/manual/schedule-issues.png)

- **Filter by Employee:** use the **Employee Index** dropdown to view just one person's daily logs, or type a name or ID in the search box.
- **Filter by Month & Year:** use the scrollable **Month** dropdown (`December 2026`, `November 2026`, `October 2026`, newest at the top, or `All Months`). The upcoming month appears at the top marked `(No records yet)` as a placeholder until you load a newer `*_attlog.dat` file with punches for that month.
- **Sort Any Column:** click any column heading (like `Date`, `Name`, or `Hours`) to sort ascending or descending.

### Dealing with Attendance Issues (Yellow Warning Banner)

When the app spots punch anomalies, a yellow warning banner appears above the table. Click **Show Issues Only** (or check **Issues only**) to focus only on rows that need attention:

| Warning Shown | What It Means in Plain Words | What To Do |
| :--- | :--- | :--- |
| **[Warning] Missing IN/OUT** | The employee scanned an odd number of times (for example, scanned AM In but forgot to scan PM Out). | Check with the employee or logbook to verify their missed punch before finalizing payroll/DTR. |
| **[Warning] Duplicate tap** | The employee accidentally tapped their finger or face twice within a few minutes. | The app flags this so you know the extra tap was not a separate shift. Review the row's AM/PM times. |
| **[Warning] Unknown ID** | An attendance punch belongs to an Employee ID that is not in your currently loaded `user.dat`. | Make sure you loaded the matching USB drive (`Select USB Drive...`) so names match up, or add the missing employee in Employee Staff Data. |

## 5. Setting Up Overtime (OT) and Half-Day Rules

Open **Settings** from the Home screen to adjust how the app reads punches, switch between **Light** and **Dark** mode, or open your **Local Backup Folder**.

![Settings screen showing Appearance Theme, Local Backup Folder, and Attendance and Overtime Rules](docs/manual/settings-ot.png)

Under **Attendance & Overtime Rules**, three checkboxes control how everyday office situations are handled automatically:

1. **Auto-detect half-day AM and PM shifts** *(Recommended: ON)*
   - **Scenario:** An employee only works the morning (8:00 AM to 12:00 PM) or only the afternoon (1:00 PM to 5:00 PM), giving 2 punches instead of 4.
   - **What it does:** Automatically puts morning punches in **AM In / AM Out** and afternoon punches in **PM In / PM Out** based on the time of day, instead of treating an afternoon shift as a morning shift.
2. **Treat Saturday and Sunday punches as Overtime** *(Recommended: ON)*
   - **Scenario:** Staff report for weekend duty on Saturday or Sunday, but scan normally without pressing the OT button on the BK100 Pro keypad.
   - **What it does:** Automatically routes all Saturday and Sunday scans into the **OT AM / OT PM** columns. Turn this **OFF** if your unit has regular weekend work schedules that should not be counted as overtime.
3. **Treat extra weekday punches (6+ taps) as Overtime** *(Recommended: ON)*
   - **Scenario:** On a regular weekday, an employee scans 4 normal punches (AM In, AM Out, PM In, PM Out) and then stays late for overtime, scanning a 5th and 6th time without pressing the OT key on the machine.
   - **What it does:** Automatically places the 5th and 6th punches into **OT AM / OT PM**. Turn this **OFF** if extra scans should only count as OT when the employee explicitly presses the OT key on the machine.

Changing any rule updates the Schedule Time Data table right away so you can check the result before exporting.

## 6. Exporting DPWH Official DTRs and Spreadsheets

Click **Open Export** from the Home screen (or click **Export...** directly from Schedule Time Data).

![Export Data screen showing DPWH Official DTR, Daily Summary, Raw Punches, and format choices](docs/manual/export.png)

1. Under **1. Choose Data to Export**, pick what you need:
   - **DPWH Official Daily Time Record (1 .xlsx file per employee, saved to a folder):** generates one ready-to-print Excel file per employee per month using the DPWH 1st DEO DTR layout with the official seal, undertime calculations, and their **Full Legal Name**. Each file is named `<EmployeeID>-<FullLegalName>-<YYYY-MM>-DPWH-DTR.xlsx` (for example, `104-Ma. Concepcion Peñaflorida-2026-12-DPWH-DTR.xlsx`).
   - **Employee Staff Data:** exports your staff directory (with both Device Name and Full Legal Name).
   - **Schedule Time Data - Daily Summary:** exports one row per employee per day, including OT AM/PM columns.
   - **Schedule Time Data - Raw Punches:** exports every individual scan timestamp.
2. When exporting attendance data, choose which **Attendance Month** you want to export right inside Step 1 (or choose `All Months`).
3. Under **2. Choose File Format**, pick **CSV (.csv)** or **Excel Workbook (.xlsx)** (DPWH Official DTR always saves as `.xlsx` files).
4. Click **Select Folder & Export DPWH DTRs...** (or **Export Excel/CSV...**) and choose the destination folder or file.
5. Need an empty official form? Click **Save Blank DPWH Template (.xls)...** at the bottom left to save a clean copy of the blank template.

## 7. Common Problems and Quick Solutions

- **"Employee ID is already assigned..." (Red error):** Two employees cannot share the same ID number. Change the Employee ID to an unused number and the red error will turn green.
- **"Super Admin requires a numeric passcode":** Pick a 4-to-8-digit passcode in the Passcode box before saving a Super Admin.
- **"Device Name exceeds 23 bytes" or name contains `Ñ`/`ñ`:** Shorten **Device Name** to plain ASCII letters under 23 characters for the machine screen (for example `Penaflorida, M. C.`), uncheck **Full legal name is the same as Device Name**, and type the complete name with `Ñ`/`ñ` in **Full Legal Name** for DPWH `.xlsx` exports.
- **"I deleted the wrong person!":** Click **Undo** (or press `Ctrl+Z`) right away. If you already saved to USB, open **Settings > Open Folder** next to Local Backup Folder to recover your previous `user.dat` backup.
- **"The BK100 Pro says no file found on USB" or cannot read the USB drive:** Make sure `user.dat` is directly in the main USB folder (not inside a subfolder), then follow the USB flash drive troubleshooting steps below.
- **"Where is the Technical Details button for?":** Regular HR and office staff do not need to open it. It is only for IT staff checking internal slot numbers or raw machine bytes.

### If the BK100 Pro Cannot Read Your USB Flash Drive

Some newer or large-capacity USB flash drives use formats that the BK100 Pro hardware cannot understand. Work through these steps in order:

> [!WARNING]
> **Formatting or changing partitions erases ALL files on the USB flash drive.** Copy any important files to your computer first, and **always read every prompt or command-line output carefully** (especially the drive letter, disk number, or device name) before confirming so you do not accidentally erase your computer's main drive.

1. **Format the USB drive to FAT32:**
   - Do not use NTFS or exFAT. Reformat the USB drive as **FAT32** (this deletes all existing files on the stick).
2. **Keep the FAT32 partition under 32 GB:**
   - If the machine still cannot read the drive and your USB stick is **larger than 32 GB** (such as 64 GB or 128 GB), either switch to a smaller stick (8 GB, 16 GB, or 32 GB) or create a **single FAT32 partition smaller than 32 GB** (for example 16 GB) and leave the rest unallocated.
3. **Switch the USB drive from GPT to MBR:**
   - If it still has problems, set the entire USB drive's partition style to **MBR (Master Boot Record)** instead of **GPT**, then format it to **FAT32**. If the USB stick is larger than 32 GB, you still need to keep the FAT32 partition **under 32 GB**.
4. **Try a different USB flash drive:**
   - If all else fails, use another flash drive brand or an older 4 GB to 32 GB USB 2.0 drive. Some newer USB controller chips simply do not communicate well with the BK100 Pro.

#### How to Prepare the USB Drive on Windows

**Option A: Easy Visual Method (Recommended for most users)**

1. **For drives 32 GB or smaller:** Open **File Explorer**, right-click your USB drive, click **Format...**, choose **FAT32**, and click **Start**.
2. **For drives larger than 32 GB or switching from GPT to MBR:**
   - Right-click the Windows **Start** button and open **Disk Management**.
   - Look at the bottom half of the window and find your USB flash drive by its **size** and **Removable** label (for example, `Disk 1 - Removable - 57.6 GB`). **Do not touch `Disk 0` (your Windows `C:` drive).**
   - Right-click any existing partition box on your USB drive and click **Delete Volume** until the whole bar says **Unallocated**.
   - Right-click the label box on the left side of your USB drive (where it says `Disk 1`) and click **Convert to MBR Disk** (if that option is grayed out, it is already MBR).
   - Right-click the **Unallocated** space > **New Simple Volume** > set the volume size to **`16384` MB (16 GB)** (must be under `32768` MB / 32 GB) > choose **FAT32** > click **Finish**.

**Option B: Windows Command Prompt (`diskpart`, for IT staff)**

> [!CAUTION]
> In the steps below, **`X` is a placeholder** for your USB flash drive's real disk number (such as `1` or `2`). **Never type `X` literally, and never pick your Windows system disk (usually `Disk 0`).**

1. Open **Command Prompt as Administrator** and run `diskpart`.
2. Run `list disk` and read the table carefully. Match your USB flash drive by its **Size** (for example, `Disk 1   Online   57 GB`, while `Disk 0   Online   476 GB` is your computer's hard drive).
3. Run the following commands one line at a time, replacing `X` with your USB drive's actual number (and reading the confirmation message after every line):
   ```text
   select disk X
   clean
   convert mbr
   create partition primary size=16384
   format fs=fat32 quick
   assign
   exit
   ```
   - `select disk X`: selects your USB drive (double-check the message says `Disk X is now the selected disk`).
   - `clean`: erases all old partitions and data on the selected USB drive.
   - `convert mbr`: sets the partition style to MBR instead of GPT.
   - `create partition primary size=16384`: creates a 16 GB partition (under the 32 GB FAT32 limit).
   - `format fs=fat32 quick`: formats the new partition as FAT32.
   - `assign`: gives the USB drive a drive letter so it appears in File Explorer.

#### How to Prepare the USB Drive on Linux

**Option A: Easy Visual Method (Recommended for most users)**

1. Open **Disks** (GNOME Disks) or **KDE Partition Manager**.
2. Click your USB flash drive in the left sidebar. Double-check the **Model name** and **Size** so you are 100% sure it is the USB stick and not your computer's internal drive.
3. Click the drive menu (three dots or **Device > New Partition Table**) and format the whole disk as **MBR / DOS** (*Compatible with all systems and devices*).
4. Click **+** to create a new partition, set its size to **16 GB** (or anything under 32 GB), choose **FAT32**, and apply.

**Option B: Linux Terminal (for IT / advanced users)**

> [!CAUTION]
> In Linux commands, **`/dev/sdX` and `/dev/sdX1` are placeholders, NOT real drive names:**
> - `sdX` means your whole USB flash drive, where `X` is a letter assigned by Linux (usually `sdb`, `sdc`, or `sdd`).
> - `sdX1` means the **first partition** on that USB drive (for example, if your USB drive is `/dev/sdb`, then its first partition is `/dev/sdb1`).
> - **Never type `sdX` literally, and never pick your computer's internal drive** (usually `/dev/sda` or `/dev/nvme0n1`).

1. **Identify your USB drive safely (unplug/replug check):**
   - Run this command **before** plugging in the USB stick, then plug the stick in, wait 3 seconds, and run it **again**:
     ```bash
     lsblk -o NAME,SIZE,TRAN,RM,MODEL,MOUNTPOINTS
     ```
   - Look for the **new line that just appeared** with `TRAN=usb` and `RM=1` (removable). Example output:
     ```text
     NAME        SIZE TRAN RM MODEL                MOUNTPOINTS
     nvme0n1     512G nvme  0 Samsung SSD          /
     sdb          58G usb   1 Kingston DataTraveler /run/media/user/USB
     └─sdb1       58G       1                      /run/media/user/USB
     ```
   - In this example, the USB drive is **`sdb`** (so `sdX` = `sdb` and `sdX1` = `sdb1`). **Always read your own output; your letter might be `sdc` or `sdd`.**
2. **Unmount any mounted partitions on the USB drive** (replace `sdX` with your actual letter, such as `sdb`):
   ```bash
   sudo umount /dev/sdX*
   ```
3. **Set the whole USB drive to MBR (`msdos`) and create one 16 GB FAT32 partition** (under 32 GB):
   ```bash
   sudo parted /dev/sdX mklabel msdos
   sudo parted -a optimal /dev/sdX mkpart primary fat32 1MiB 16GiB
   ```
   - Read what `parted` prints before typing `Yes` to confirm! Make sure the device path shown matches your USB drive.
4. **Format the new first partition (`sdX1`) as FAT32** (replace `sdX1` with your actual partition, such as `sdb1`):
   ```bash
   sudo mkfs.vfat -F 32 -n BK100USB /dev/sdX1
   ```
5. **Confirm the result** with `lsblk -f /dev/sdX` (it should show `vfat` / `FAT32` and `16G`), then safely eject and test on the BK100 Pro.

---

# Gabay sa Filipino

[Bumalik sa Pagpili ng Wika](#select-your-language--pumili-ng-wika--pilia-ang-pinulongan--escoge-tu-lenguaje)

## 1. Bago Magsimula (Mga Paalala sa USB Flash Drive)

Gumagamit ang programang ito ng karaniwang USB flash drive para makipag-ugnayan sa ZKTeco BK100 Pro biometric machine. Hindi kailangan ng internet o kable mula sa machine papunta sa computer.

> [!IMPORTANT]
> **Dalawang Mahalagang Paalala sa USB Flash Drive:**
> 1. Gumamit ng **FAT32** USB flash drive.
> 2. Siguraduhing nasa **pinakalabas (main folder)** ng USB drive ang `user.dat` at `*_attlog.dat`. Huwag ilagay ang `user.dat` sa loob ng subfolder dahil hindi ito mababasa ng BK100 Pro.

Pagbukas ng app, makikita mo ang **Home** screen kung saan maaari kang pumili ng gawain:

![Home screen ng app](docs/manual/home.png)

## 2. Pagkonekta ng USB Flash Drive

1. I-download mula sa BK100 Pro ang listahan ng mga empleyado o attendance log papunta sa USB flash drive.
2. Isaksak ang USB flash drive sa computer.
3. Sa kanang itaas, i-click ang **Select USB Drive...**.
4. Piliin ang iyong USB drive at i-click ang **Open Selected Drive**.
   - Kung hindi ito kusang lumabas, i-click ang **Scan Drives** o **Browse Folder...** para hanapin ito nang mano-mano.
   - Kung bago ang machine at wala pang `user.dat`, i-click ang **Create New user.dat** para gumawa ng bagong listahan.

## 3. Pamamahala ng Employee Staff Data (Listahan ng Empleyado)

I-click ang **Open Employee Staff Data** mula sa Home screen.

![Screen ng Employee Staff Data](docs/manual/employees.png)

- **Pagdagdag o Pag-edit ng Empleyado:** I-click ang **Add Employee** (o i-double-click ang pangalan sa table para i-edit). Ilagay ang **Employee ID** (hindi dapat magkapareho), **Device Name** (maikling ASCII na pangalan sa machine, hanggang 23 letra at iwasan ang `Ñ`/`ñ` sa machine), at **Role** (**Employee** o **Super Admin**). Hayaang naka-check ang **Full legal name is the same as Device Name** kung pareho lang ang pangalan para hindi na mag-type nang dalawang beses, o i-uncheck ito para ilagay ang kumpletong **Full Legal Name** (tumatanggap ng `Ñ`/`ñ` at mahahabang pangalan para sa DPWH `.xlsx` export). Kapag **Super Admin**, kailangan ng numeric **Passcode** (hanggang 8 numero). Hintayin ang berdeng mensahe na `[Ready] No conflicts found.` bago i-save.
- **Pag-import at Pag-export ng CSV:** I-click ang **CSV** dropdown button sa toolbar:
  - **Import CSV...** para magpasok ng maramihang pangalan mula sa `.csv` file (sumusuporta sa `employee_id`, `name`, at opsyonal na `full_legal_name`; may preview muna bago isama).
  - **Export CSV...** para i-save ang kasalukuyang listahan (kasama ang `full_legal_name`) sa `.csv`.
  - **Save CSV Template...** para kumuha ng blangkong template na may tamang column names.
- **Pagbura at Pagbawi (Undo):** Piliin ang empleyado (maaaring gumamit ng `Ctrl` o `Shift` para pumili ng marami) at i-click ang **Remove**. Kapag nagkamali, i-click lang ang **Undo** (`Ctrl+Z`).
- **Pag-save sa USB Drive:** Kapag tapos na at `0 problems` ang nakikita sa ibaba, i-click ang asul na **Save to USB Drive**. Awtomatikong nagtatabi ang app ng backup copy sa computer bago nito palitan ang `user.dat` sa USB drive.

## 4. Pagsusuri ng Schedule Time Data (Attendance Logs)

I-click ang **Open Schedule Time Data**, pagkatapos ay i-click ang **Load Attendance File...** para buksan ang `*_attlog.dat` mula sa USB.

![Screen ng Schedule Time Data na may mga warning](docs/manual/schedule-issues.png)

- Gamitin ang **Employee Index** para tingnan ang log ng isang partikular na empleyado, o pumili ng buwan at taon sa **Month** dropdown (`December 2026`, `November 2026`, pinakabago sa itaas, o `All Months`). Ang susunod na buwan (`No records yet`) ay lilitaw din kapag nag-load ka ng mas bagong `*_attlog.dat` file mula sa USB.
- **Pag-ayos ng mga Problema sa Punch:** Kapag may dilaw na babala sa itaas, i-click ang **Show Issues Only**:
  - **[Warning] Missing IN/OUT:** May nakalimutang pag-scan (halimbawa, nag-IN sa umaga pero hindi nag-OUT sa hapon). I-verify muna ito sa empleyado o logbook.
  - **[Warning] Duplicate tap:** Dalawang beses na magkasunod na nag-scan sa loob ng ilang minuto. Paalala ito upang makita ang tamang oras ng pasok at labas.
  - **[Warning] Unknown ID:** Hindi nakilala ang Employee ID dahil wala ito sa naka-load na `user.dat`. Siguraduhing naka-load ang tamang USB drive o idagdag ang empleyado sa Employee Staff Data.

## 5. Pag-set ng Overtime (OT) at Half-Day Rules sa Settings

Buksan ang **Settings** mula sa Home screen upang baguhin ang tema (**Light** / **Dark**), buksan ang **Local Backup Folder**, o i-configure ang **Attendance & Overtime Rules**:

![Screen ng Settings para sa Overtime Rules](docs/manual/settings-ot.png)

1. **Auto-detect half-day AM and PM shifts:** Kapag 2 beses lang nag-scan ang empleyado (half-day), awtomatikong ilalagay ang pang-umagang scan sa **AM In/Out** at ang pang-hapong scan sa **PM In/Out**.
2. **Treat Saturday and Sunday punches as Overtime:** Lahat ng scan tuwing Sabado at Linggo ay awtomatikong mapupunta sa **OT AM/PM** kahit nakalimutan ng empleyado pindutin ang OT button sa machine. I-uncheck ito kung regular na araw ng trabaho ang weekend sa inyong opisina.
3. **Treat extra weekday punches (6+ taps) as Overtime:** Kapag lumampas sa 4 na normal na scan sa karaniwang araw (ika-5 at ika-6 na scan dahil nag-overtime), awtomatikong mapupunta ang sobrang scan sa **OT AM/PM**.

## 6. Pag-export ng DPWH Official DTR

Buksan ang **Export** mula sa Home screen (o i-click ang **Export...** sa Schedule Time Data):
1. Piliin ang **DPWH Official Daily Time Record (1 .xlsx file per employee, saved to a folder)** at piliin ang **Attendance Month** na ie-export. Gumagawa ito ng hiwalay na Excel file para sa bawat empleyado at buwan gamit ang kanilang **Full Legal Name** sa format na `<EmployeeID>-<FullLegalName>-<YYYY-MM>-DPWH-DTR.xlsx`, may seal at kalkulasyon ng undertime. Maaari ring pumili ng Daily Summary, Raw Punches, o Employee Staff Data.
2. I-click ang **Select Folder & Export DPWH DTRs...** sa kanang ibaba at piliin ang folder kung saan ilalagay ang lahat ng `.xlsx` files.
3. Kung kailangan mo ng blangkong porma, i-click ang **Save Blank DPWH Template (.xls)...**.

## 7. Mabilisang Solusyon sa Karaniwang Problema

- **Dobleng Employee ID:** Palitan ang ID ng numerong hindi pa ginagamit.
- **Masyadong mahaba ang pangalan o may `Ñ`/`ñ`:** Hanggang 23 ASCII na letra lang ang kasya sa **Device Name** ng BK100 Pro; paikliin ito (halimbawa `Penaflorida, M. C.`), i-uncheck ang **Full legal name is the same as Device Name**, at ilagay ang buong pangalan na may `Ñ`/`ñ` sa **Full Legal Name** para sa mga DPWH `.xlsx` file.
- **Nabura ang maling empleyado:** I-click agad ang **Undo** (`Ctrl+Z`). Kung na-save na sa USB, buksan ang **Settings > Open Folder** sa Local Backup Folder para kunin ang lumang backup ng `user.dat`.
- **Hindi mabasa ng machine ang USB:** Tiyaking nasa pinakalabas na folder ng USB ang `user.dat`, pagkatapos ay sundin ang mga hakbang sa ibaba.

### Kapag Hindi Mabasa ng BK100 Pro ang USB Flash Drive

> [!WARNING]
> **Mabubura ang LAHAT ng laman ng USB kapag nag-format o nagpalit ng partition.** Kopyahin muna sa computer ang mahahalagang files, at **basahing mabuti ang bawat nakasulat sa screen o command line** (lalo na ang pangalan at laki ng drive) bago pindutin ang Enter para hindi mabura ang maling drive.

1. **I-format ang USB sa FAT32** (huwag NTFS o exFAT; mabubura nito ang lahat ng files sa USB).
2. **Kung hindi pa rin gumana at mahigit 32 GB ang USB mo** (halimbawa 64 GB o 128 GB): gumamit ng mas maliit na USB (8 GB, 16 GB, o 32 GB), o gumawa ng bagong **FAT32 partition na mas mababa sa 32 GB** (halimbawa 16 GB).
3. **Kung may problema pa rin:** palitan ang buong USB mula **GPT** papuntang **MBR**, pagkatapos ay i-format sa **FAT32** (at panatilihing **mas mababa sa 32 GB** ang partition kung malaki ang kapasidad ng USB).
4. **Kung ayaw pa rin talaga:** gumamit na ng ibang USB flash drive.

#### Paano Ihanda ang USB Drive sa Windows

- **Pinakamadaling paraan (GUI, inirerekomenda):**
  1. Para sa 32 GB pababa: i-right-click ang USB sa **File Explorer > Format... > FAT32 > Start**.
  2. Para sa lagpas 32 GB o pagpalit mula GPT papuntang MBR: buksan ang **Disk Management** (i-right-click ang Start > **Disk Management**), hanapin ang USB base sa laki at **Removable** na nakasulat (**huwag galawin ang `Disk 0`**), i-delete ang mga lumang volume hanggang maging **Unallocated**, i-right-click ang label ng USB > **Convert to MBR Disk**, at gumawa ng bagong **FAT32** volume na `16384` MB (16 GB).
- **Sa Command Prompt (`diskpart`, para sa IT):**

> [!CAUTION]
> Ang **`X`** sa `select disk X` ay **placeholder lamang** para sa totoong numero ng iyong USB na lalabas sa `list disk` (halimbawa `1` o `2`). **Huwag i-type ang letrang `X` nang literal, at huwag kailanman piliin ang main drive ng Windows (karaniwang `Disk 0`).**

```text
list disk
select disk X
clean
convert mbr
create partition primary size=16384
format fs=fat32 quick
assign
exit
```

#### Paano Ihanda ang USB Drive sa Linux

- **Pinakamadaling paraan (GUI, inirerekomenda):** Buksan ang **Disks** (GNOME Disks) o **KDE Partition Manager**, siguraduhing tama ang modelo at laki ng USB, i-format ang buong disk sa **MBR / DOS**, at gumawa ng **FAT32** partition na mas mababa sa 32 GB (halimbawa 16 GB).
- **Sa Terminal (para sa IT / advanced users):**

> [!CAUTION]
> Sa Linux commands, ang **`/dev/sdX` at `/dev/sdX1` ay placeholder lamang at HINDI totoong pangalan ng drive:**
> - Ang `sdX` ay ang buong USB drive (kung saan ang `X` ay letrang ibinibigay ng Linux, tulad ng `sdb` o `sdc`).
> - Ang `sdX1` ay ang **unang partition** ng USB drive na iyon (halimbawa, kung `/dev/sdb` ang USB mo, ang unang partition nito ay `/dev/sdb1`).
> - **Huwag i-type ang `sdX` nang literal, at huwag piliin ang internal drive ng computer** (karaniwang `/dev/sda` o `/dev/nvme0n1`).

1. Patakbuhin ito **bago** isaksak ang USB, pagkatapos ay isaksak ang USB, maghintay ng 3 segundo, at patakbuhin **muli** para makita ang bagong USB na lumabas (`TRAN=usb`, `RM=1`):
   ```bash
   lsblk -o NAME,SIZE,TRAN,RM,MODEL,MOUNTPOINTS
   ```
2. Palitan ang `sdX` at `sdX1` ng totoong letra ng USB mo (halimbawa `sdb` at `sdb1`) at **basahing mabuti ang bawat mensahe sa terminal bago mag-confirm**:
   ```bash
   sudo umount /dev/sdX*
   sudo parted /dev/sdX mklabel msdos
   sudo parted -a optimal /dev/sdX mkpart primary fat32 1MiB 16GiB
   sudo mkfs.vfat -F 32 -n BK100USB /dev/sdX1
   lsblk -f /dev/sdX
   ```

---

# Giya sa Bisaya

[Balik sa Pagpili sa Pinulongan](#select-your-language--pumili-ng-wika--pilia-ang-pinulongan--escoge-tu-lenguaje)

## 1. Sa Dili Pa Magsugod (Mga Pahinumdom sa USB Flash Drive)

Kini nga programa naggamit ug ordinaryo nga USB flash drive aron makakonekta sa ZKTeco BK100 Pro biometric machine. Dili na kinahanglan ug internet o kable gikan sa machine padulong sa computer.

> [!IMPORTANT]
> **Duha ka Importante nga Lagda sa USB Flash Drive:**
> 1. Paggamit ug **FAT32** nga USB flash drive.
> 2. Ibutang ang `user.dat` ug `*_attlog.dat` sa **pinakagawas (main folder)** sa USB drive. Ayaw ibutang ang `user.dat` sulod sa laing folder kay dili kini mabasa sa BK100 Pro.

Pag-abli sa app, makita nimo ang **Home** screen aron makapili sa imong buhaton:

![Home screen sa app](docs/manual/home.png)

## 2. Pagkonekta sa Imong USB Flash Drive

1. I-download gikan sa BK100 Pro ang listahan sa mga empleyado o attendance log ngadto sa imong USB flash drive.
2. Isaksak ang USB flash drive sa computer.
3. Sa ibabaw nga tuo, pindota ang **Select USB Drive...**.
4. Pilia ang imong USB drive ug pindota ang **Open Selected Drive**.
   - Kung wala kini nigawas dayon, pindota ang **Scan Drives** o **Browse Folder...** aron pangitaon kini.
   - Kung bag-o ang machine ug wala pay `user.dat`, pindota ang **Create New user.dat** aron makasugod ug limpyo nga listahan.

## 3. Pagdumala sa Employee Staff Data (Listahan sa Empleyado)

Pindota ang **Open Employee Staff Data** gikan sa Home screen.

![Screen sa Employee Staff Data](docs/manual/employees.png)

- **Pagdugang o Pag-usab sa Empleyado:** Pindota ang **Add Employee** (o i-double-click ang ngalan sa lamesa aron usbon). Isulat ang **Employee ID** (kinahanglan walay kapareha), **Device Name** (mubo nga ASCII nga ngalan sa machine, hangtod 23 ka letra ug likayi ang `Ñ`/`ñ` sa machine), ug **Role** (**Employee** o **Super Admin**). Pasagdi nga naka-check ang **Full legal name is the same as Device Name** kung pareho ra ang ngalan aron dili magbalik-balik ug type, o i-uncheck kini aron isulat ang kompleto nga **Full Legal Name** (modawat ug `Ñ`/`ñ` ug taas nga ngalan para sa DPWH `.xlsx` export). Kung **Super Admin**, kinahanglan naay **Passcode** nga numero (hangtod 8 ka digits). Tan-awa nga berde ang mensahe (`[Ready] No conflicts found.`) una i-save.
- **Pag-import ug Pag-export ug CSV:** Pindota ang **CSV** dropdown button sa ibabaw:
  - **Import CSV...** aron magpasulod ug daghang ngalan gikan sa `.csv` file (mosuporta ug `employee_id`, `name`, ug opsyonal nga `full_legal_name`; makita una ang preview una kini madugang).
  - **Export CSV...** aron i-save ang listahan sa mga empleyado (lakip ang `full_legal_name`) ngadto sa `.csv`.
  - **Save CSV Template...** aron makakuha ug blangko nga template nga andam na sulatan.
- **Pagtangtang ug Pagbawi (Undo):** Pilia ang empleyado (pwede mogamit ug `Ctrl` o `Shift` kung daghan) ug pindota ang **Remove**. Kung nasayop ka, pindota lang ang **Undo** (`Ctrl+Z`).
- **Pag-save Balik sa USB Drive:** Kung `0 problems` na ang nakasulat sa ubos, pindota ang asul nga **Save to USB Drive**. Awtomatiko nga maghimo ug backup copy ang app sa computer una niini ilisan ang `user.dat` sa USB drive.

## 4. Pagtan-aw sa Schedule Time Data (Attendance Logs)

Pindota ang **Open Schedule Time Data**, dayon pindota ang **Load Attendance File...** aron ablihan ang `*_attlog.dat` gikan sa USB.

![Screen sa Schedule Time Data nga naay mga warning](docs/manual/schedule-issues.png)

- Gamita ang **Employee Index** aron tan-awon ang oras sa usa lang ka empleyado, o pilia ang bulan ug tuig sa **Month** dropdown (`December 2026`, `November 2026`, pinakabag-o sa ibabaw, o `All Months`). Ang sunod nga bulan (`No records yet`) makita gihapon inig load nimo ug bag-ong `*_attlog.dat` file gikan sa USB.
- **Pagsulbad sa mga Problema sa Punch:** Kung naay dalag (yellow) nga pahimangno sa ibabaw, pindota ang **Show Issues Only**:
  - **[Warning] Missing IN/OUT:** Naay nakalimtan nga pag-scan (pananglitan, naka-IN sa buntag pero wala naka-OUT sa hapon). Susiha kini uban sa empleyado o sa logbook.
  - **[Warning] Duplicate tap:** Kaduha nagtap ang empleyado sulod sa pipila ka minuto. Pahinumdom kini aron masiguro ang saktong oras.
  - **[Warning] Unknown ID:** Wala mailhi ang Employee ID kay wala kini sa naka-load nga `user.dat`. Siguruha nga saktong USB drive ang gi-ablihan o idugang ang empleyado sa Employee Staff Data.

## 5. Pag-adjust sa Overtime (OT) ug Half-Day Rules sa Settings

Ablihi ang **Settings** gikan sa Home screen aron usbon ang **Light / Dark** theme, ablihan ang **Local Backup Folder**, o i-set ang **Attendance & Overtime Rules**:

![Screen sa Settings para sa Overtime Rules](docs/manual/settings-ot.png)

1. **Auto-detect half-day AM and PM shifts:** Kung 2 ra ka scan ang gibuhat sa empleyado (half-day), awtomatiko nga ibutang ang buntag nga oras sa **AM In/Out** ug ang hapon nga oras sa **PM In/Out**.
2. **Treat Saturday and Sunday punches as Overtime:** Tanan nga scan sa Sabado ug Domingo awtomatiko nga ibutang sa **OT AM/PM** bisan wala gipindot sa empleyado ang OT key sa machine. I-uncheck kini kung normal nga adlaw sa trabaho ang weekend sa inyong opisina.
3. **Treat extra weekday punches (6+ taps) as Overtime:** Kung mulapas sa 4 ka normal nga scan sa ordinaryong adlaw (ika-5 ug ika-6 nga scan para sa overtime), awtomatiko nga ibutang ang sobra sa **OT AM/PM**.

## 6. Pag-export ug DPWH Official DTR

Ablihi ang **Export** gikan sa Home screen (o pindota ang **Export...** sa Schedule Time Data):
1. Pilia ang **DPWH Official Daily Time Record (1 .xlsx file per employee, saved to a folder)** ug pilia ang **Attendance Month** nga i-export. Maghimo kini ug tagsa ka Excel file matag empleyado ug bulan gamit ang ilang **Full Legal Name** nga naka-pormat ug `<EmployeeID>-<FullLegalName>-<YYYY-MM>-DPWH-DTR.xlsx`, naay seal ug undertime. Pwede sab ka mopili ug Daily Summary, Raw Punches, o Employee Staff Data.
2. Pindota ang **Select Folder & Export DPWH DTRs...** sa ubos ug pilia ang folder asa ibutang ang tanan `.xlsx` files.
3. Kung nanginahanglan ka ug blangko nga porma, pindota ang **Save Blank DPWH Template (.xls)...**.

## 7. Kasagaran nga Problema ug Solusyon

- **Kapareha nga Employee ID:** Ilisi ang ID ug numero nga wala pa gigamit.
- **Taas ra kaayo ang ngalan o naay `Ñ`/`ñ`:** 23 ka ASCII nga letra ra ang masulod sa **Device Name** sa BK100 Pro; muboa kini (sama sa `Penaflorida, M. C.`), i-uncheck ang **Full legal name is the same as Device Name**, ug isulat ang tibuok nga ngalan nga naay `Ñ`/`ñ` sa **Full Legal Name** para sa DPWH `.xlsx` exports.
- **Nasayop ug tangtang ug empleyado:** Pindota dayon ang **Undo** (`Ctrl+Z`). Kung na-save na sa USB, ablihi ang **Settings > Open Folder** sa Local Backup Folder aron kuhaon ang karaan nga backup sa `user.dat`.
- **Dili makita sa machine ang file sa USB:** Siguruha nga naa sa pinakagawas nga folder sa USB ang `user.dat`, dayon sunda ang mga lakang sa ubos.

### Kung Dili Mabasa sa BK100 Pro ang Imong USB Flash Drive

> [!WARNING]
> **Mapapas ang TANAN nga sulod sa USB kung mag-format o mag-usab ug partition.** Kopyaha una sa computer ang importanteng files, ug **basaha pag-ayo ang matag nakasulat sa screen o command line** (ilabi na ang ngalan ug gidak-on sa drive) una mo-confirm aron dili masayop ug papason ang main drive sa computer.

1. **I-format ang USB ngadto sa FAT32** (ayaw NTFS o exFAT; mapapas niini ang tanang sulod sa USB).
2. **Kung dili gihapon mogana ug lapas 32 GB ang imong USB** (sama sa 64 GB o 128 GB): paggamit ug mas gamay nga USB (8 GB, 16 GB, o 32 GB), o paghimo ug bag-ong **FAT32 partition nga ubos sa 32 GB** (sama sa 16 GB).
3. **Kung naa gihapoy problema:** usba ang tibuok USB ngadto sa **MBR** imbes **GPT**, dayon i-format sa **FAT32** (ug ipabilin gihapon nga **ubos sa 32 GB** ang partition kung dako ang kapasidad sa USB).
4. **Kung dili gihapon madala:** ilisi na ug laing USB flash drive.

#### Unsaon Pag-andam sa USB Drive sa Windows

- **Pinakasayon nga paagi (GUI, girekomenda):**
  1. Para sa 32 GB paubos: i-right-click ang USB sa **File Explorer > Format... > FAT32 > Start**.
  2. Para sa lapas 32 GB o pag-usab gikan sa GPT ngadto sa MBR: ablihi ang **Disk Management** (i-right-click ang Start > **Disk Management**), pangitaa ang USB pinaagi sa gidak-on ug **Removable** nga marka (**ayaw hilabti ang `Disk 0`**), papasa ang mga karaang volume hangtod mahimong **Unallocated**, i-right-click ang ngalan sa USB > **Convert to MBR Disk**, ug paghimo ug bag-ong **FAT32** volume nga `16384` MB (16 GB).
- **Sa Command Prompt (`diskpart`, para sa IT):**

> [!CAUTION]
> Ang **`X`** sa `select disk X` kay **placeholder ra** para sa tinuod nga numero sa imong USB nga makita sa `list disk` (pananglitan `1` o `2`). **Ayaw i-type ang letrang `X` nga literal, ug ayaw gyud pilia ang main drive sa Windows (kasagaran `Disk 0`).**

```text
list disk
select disk X
clean
convert mbr
create partition primary size=16384
format fs=fat32 quick
assign
exit
```

#### Unsaon Pag-andam sa USB Drive sa Linux

- **Pinakasayon nga paagi (GUI, girekomenda):** Ablihi ang **Disks** (GNOME Disks) o **KDE Partition Manager**, susiha nga sakto ang modelo ug gidak-on sa USB, i-format ang tibuok disk ngadto sa **MBR / DOS**, ug paghimo ug **FAT32** partition nga ubos sa 32 GB (pananglitan 16 GB).
- **Sa Terminal (para sa IT / advanced users):**

> [!CAUTION]
> Sa Linux commands, ang **`/dev/sdX` ug `/dev/sdX1` kay placeholder ra ug DILI tinuod nga ngalan sa drive:**
> - Ang `sdX` mao ang tibuok USB drive (diin ang `X` mao ang letra nga gihatag sa Linux, sama sa `sdb` o `sdc`).
> - Ang `sdX1` mao ang **unang partition** niana nga USB drive (pananglitan, kung `/dev/sdb` ang imong USB, ang unang partition niini kay `/dev/sdb1`).
> - **Ayaw i-type ang `sdX` nga literal, ug ayaw pilia ang internal drive sa computer** (kasagaran `/dev/sda` o `/dev/nvme0n1`).

1. I-run kini **sa wala pa** isaksak ang USB, dayon isaksak ang USB, hulat ug 3 ka segundo, ug i-run **pag-usab** aron makita ang bag-ong USB nga nigawas (`TRAN=usb`, `RM=1`):
   ```bash
   lsblk -o NAME,SIZE,TRAN,RM,MODEL,MOUNTPOINTS
   ```
2. Ilisi ang `sdX` ug `sdX1` sa tinuod nga letra sa imong USB (pananglitan `sdb` ug `sdb1`) ug **basaha pag-ayo ang matag tubag sa terminal una mo-confirm**:
   ```bash
   sudo umount /dev/sdX*
   sudo parted /dev/sdX mklabel msdos
   sudo parted -a optimal /dev/sdX mkpart primary fat32 1MiB 16GiB
   sudo mkfs.vfat -F 32 -n BK100USB /dev/sdX1
   lsblk -f /dev/sdX
   ```

---

# Guia na Chavacano

[Volve na Escogida de Lenguaje](#select-your-language--pumili-ng-wika--pilia-ang-pinulongan--escoge-tu-lenguaje)

## 1. Antes de Principia (Importante para na USB Flash Drive)

Este programa ta usa lang un ordinaryo USB flash drive para comunica con el ZKTeco BK100 Pro biometric machine. No hay necesidad de internet o cable desde el machine hasta na computer.

> [!IMPORTANT]
> **Dos Regla Importante para na USB Flash Drive:**
> 1. Usa siempre un **FAT32** USB flash drive.
> 2. Guarda siempre el `user.dat` y `*_attlog.dat` directamente na **principal (pinaka-afuera) folder** del USB drive. No pone el `user.dat` adentro de otro folder porque el BK100 Pro no hay puede lee con ese.

Cuando abri tu el programa, hay mira tu el **Home** screen donde puede tu escoge cosa tu quiere hace:

![Home screen del app](docs/manual/home.png)

## 2. Como Conecta el USB Flash Drive

1. Descarga (download) desde el BK100 Pro el lista de mga empleado o attendance log para na USB flash drive.
2. Enchufa el USB flash drive na computer.
3. Na derecha arriba, hace click na **Select USB Drive...**.
4. Escoge el de tuyo USB drive y hace click na **Open Selected Drive**.
   - Si acaso no ta sale automatico el USB drive, hace click na **Scan Drives** o **Browse Folder...** para busca con ese manualmente.
   - Si nuevo pa el machine y no hay pa `user.dat`, hace click na **Create New user.dat** para principia un limpio lista.

## 3. Como Maneja el Employee Staff Data (Lista de mga Empleado)

Hace click na **Open Employee Staff Data** desde el Home screen.

![Screen del Employee Staff Data](docs/manual/employees.png)

- **Aumenta o Cambia Empleado:** Hace click na **Add Employee** (o hace double-click na nombre na tabla para cambia). Pone el **Employee ID** (debe no hay igual), **Device Name** (corto ASCII nombre na machine, hasta 23 letra lang y evita el `Ñ`/`ñ` na machine), y **Role** (**Employee** o **Super Admin**). Deja con check el **Full legal name is the same as Device Name** si igual lang el nombre para no necesita escribe dos veces, o quita el check si hay pone el completo **Full Legal Name** (ta acepta `Ñ`/`ñ` y largo mga nombre para na DPWH `.xlsx` export). Si **Super Admin**, necesita pone **Passcode** de mga numero (hasta 8 numero). Mira que verde el mensaje (`[Ready] No conflicts found.`) antes guarda.
- **Importa y Exporta CSV:** Hace click na **CSV** dropdown button arriba:
  - **Import CSV...** para entra mucho nombre desde un `.csv` file (ta suporta `employee_id`, `name`, y opcional `full_legal_name`; puede tu mira el preview antes cambia el lista).
  - **Export CSV...** para guarda el lista de mga empleado (con `full_legal_name`) como `.csv`.
  - **Save CSV Template...** para guarda un blanko template con el exacto mga column listo para llena.
- **Borra y Volve (Undo):** Escoge el empleado (puede usa `Ctrl` o `Shift` para escoge mucho) y hace click na **Remove**. Si acaso ya equivoca tu, hace click lang na **Undo** (`Ctrl+Z`).
- **Guarda Volve na USB Drive:** Cuando ya acaba y ta dice `0 problems` abajo, hace click na azul **Save to USB Drive**. El app automatico ta guarda backup copy na computer antes cambia el `user.dat` na USB drive.

## 4. Como Revisa el Schedule Time Data (Attendance Logs)

Hace click na **Open Schedule Time Data**, despues hace click na **Load Attendance File...** para abri el `*_attlog.dat` desde el USB.

![Screen del Schedule Time Data con mga warning](docs/manual/schedule-issues.png)

- Usa el **Employee Index** para mira el oras de un empleado lang, o escoge mes y año na **Month** dropdown (`December 2026`, `November 2026`, el pinaka-reciente arriba, o `All Months`). El siguiente mes (`No records yet`) hay aparece dayon cuando carga tu mas nuevo `*_attlog.dat` file desde el USB.
- **Como Arregla Problema na Punch:** Cuando tiene amarillo aviso arriba, hace click na **Show Issues Only**:
  - **[Warning] Missing IN/OUT:** Tiene scan que ya olvida el empleado (por ejemplo, ya scan AM In pero no ya scan PM Out). Chekea con el empleado o na logbook antes finaliza el DTR.
  - **[Warning] Duplicate tap:** Dos veces ya scan sunod-sunod adentro de cuantos minuto. Aviso este para claro el husto oras de entrada y salida.
  - **[Warning] Unknown ID:** El Employee ID no ta aparece na `user.dat` que ya abri tu. Asegura que ya abri tu el husto USB drive o aumenta el empleado na Employee Staff Data.

## 5. Como Configura Overtime (OT) y Half-Day Rules na Settings

Abri el **Settings** desde el Home screen para cambia tema (**Light** / **Dark**), abri el **Local Backup Folder**, o configura el **Attendance & Overtime Rules**:

![Screen del Settings para na Overtime Rules](docs/manual/settings-ot.png)

1. **Auto-detect half-day AM and PM shifts:** Si dos scan lang ya hace el empleado (half-day), automatico ta pone el oras de mañana na **AM In/Out** y el oras de tarde na **PM In/Out**.
2. **Treat Saturday and Sunday punches as Overtime:** Todo mga scan na Sabado y Domingo automatico ta anda na **OT AM/PM** maskin ya olvida el empleado pindota el OT button na machine. Quita el check si regular dia de trabajo el weekend na de ustedes oficina.
3. **Treat extra weekday punches (6+ taps) as Overtime:** Si mas de 4 scan na regular dia (ika-5 y ika-6 scan para overtime), automatico ta pone el sobra scan na **OT AM/PM**.

## 6. Como Exporta el DPWH Official DTR

Abri el **Export** desde el Home screen (o hace click na **Export...** na Schedule Time Data):
1. Escoge **DPWH Official Daily Time Record (1 .xlsx file per employee, saved to a folder)** y escoge el **Attendance Month** que quiere tu exporta. Ta crea este un separado Excel file para cada empleado y mes usando su **Full Legal Name** como `<EmployeeID>-<FullLegalName>-<YYYY-MM>-DPWH-DTR.xlsx`, con seal y cuenta de undertime. Puede tambien escoge Daily Summary, Raw Punches, o Employee Staff Data.
2. Hace click na **Select Folder & Export DPWH DTRs...** abajo na derecha y escoge el folder donde hay guarda todo el `.xlsx` files.
3. Si necesita tu blanko porma, hace click na **Save Blank DPWH Template (.xls)...**.

## 7. Comun Problema y Pronto Solucion

- **Igual Employee ID:** Cambia el ID con un numero que no hay pa ta usa.
- **Muy largo el nombre o tiene `Ñ`/`ñ`:** Hasta 23 ASCII letra lang ta cabe na **Device Name** del BK100 Pro; acorta ese (por ejemplo `Penaflorida, M. C.`), quita el check na **Full legal name is the same as Device Name**, y pone el completo nombre con `Ñ`/`ñ` na **Full Legal Name** para na mga DPWH `.xlsx` export.
- **Ya borra mali empleado:** Hace click dayon na **Undo** (`Ctrl+Z`). Si ya guarda ya na USB, abri **Settings > Open Folder** na Local Backup Folder para saca el antiguo backup del `user.dat`.
- **No ta puede lee el machine el USB:** Asegura que el `user.dat` esta directamente na principal folder del USB (no adentro de otro folder), despues segui el mga paso abajo.

### Si el BK100 Pro No Ta Puede Lee el USB Flash Drive

> [!WARNING]
> **Hay borra TODO el laman del USB si hace tu format o cambia partition.** Copia anay na computer el mga importante file, y **lee siempre bien todo cosa ta dice el screen o command line** (especialmente el nombre y tamaño del drive) antes confirma para no borra el mali drive del computer.

1. **Hace format el USB para na FAT32** (no usa NTFS o exFAT; hay borra este todo el laman del USB).
2. **Si no ta sirvi pa y mas grande de 32 GB el de tuyo USB** (como 64 GB o 128 GB): usa otro mas diutay USB (8 GB, 16 GB, o 32 GB), o hace nuevo **FAT32 partition menos de 32 GB** (como 16 GB).
3. **Si tiene pa problema:** cambia el entero USB para queda **MBR** y no **GPT**, despues hace format para **FAT32** (y necesita pa siempre queda **menos de 32 GB** el partition si grande el capacidad del USB).
4. **Si no ta sirvi pa todo:** busca y usa otro USB flash drive.

#### Como Prepara el USB Drive na Windows

- **Pinakafacil manera (GUI, recomendado):**
  1. Para na 32 GB pababa: hace right-click na USB na **File Explorer > Format... > FAT32 > Start**.
  2. Para na mas de 32 GB o cambia desde GPT para MBR: abri **Disk Management** (hace right-click na Start > **Disk Management**), busca el USB por su tamaño y **Removable** (**no toca el `Disk 0`**), borra el mga antiguo volume hasta queda **Unallocated**, hace right-click na nombre del USB > **Convert to MBR Disk**, y hace nuevo **FAT32** volume de `16384` MB (16 GB).
- **Na Command Prompt (`diskpart`, para na IT):**

> [!CAUTION]
> El **`X`** na `select disk X` **placeholder lang** para na husto numero del tuyo USB que ta sale na `list disk` (por ejemplo `1` o `2`). **No escribe el letra `X` literal, y no escoge nunca el main drive del Windows (por lo general `Disk 0`).**

```text
list disk
select disk X
clean
convert mbr
create partition primary size=16384
format fs=fat32 quick
assign
exit
```

#### Como Prepara el USB Drive na Linux

- **Pinakafacil manera (GUI, recomendado):** Abri **Disks** (GNOME Disks) o **KDE Partition Manager**, chekea que husto el modelo y tamaño del USB, hace format el entero disk como **MBR / DOS**, y hace **FAT32** partition menos de 32 GB (por ejemplo 16 GB).
- **Na Terminal (para na IT / advanced users):**

> [!CAUTION]
> Na mga Linux command, el **`/dev/sdX` y `/dev/sdX1` placeholder lang y NO husto nombre de drive:**
> - El `sdX` quiere decir el entero USB drive (donde el `X` un letra asignado del Linux, como `sdb` o `sdc`).
> - El `sdX1` quiere decir el **primero partition** de ese USB drive (por ejemplo, si `/dev/sdb` el tuyo USB, su primero partition `/dev/sdb1`).
> - **No escribe `sdX` literal, y no escoge el internal drive del computer** (por lo general `/dev/sda` o `/dev/nvme0n1`).

1. Corre este **antes** enchufa el USB, despues enchufa el USB, espera 3 segundo, y corre **otra vez** para mira cual nuevo USB ya sale (`TRAN=usb`, `RM=1`):
   ```bash
   lsblk -o NAME,SIZE,TRAN,RM,MODEL,MOUNTPOINTS
   ```
2. Cambia el `sdX` y `sdX1` con el husto letra del tuyo USB (por ejemplo `sdb` y `sdb1`) y **lee siempre bien cosa ta imprimi el terminal antes confirma**:
   ```bash
   sudo umount /dev/sdX*
   sudo parted /dev/sdX mklabel msdos
   sudo parted -a optimal /dev/sdX mkpart primary fat32 1MiB 16GiB
   sudo mkfs.vfat -F 32 -n BK100USB /dev/sdX1
   lsblk -f /dev/sdX
   ```
