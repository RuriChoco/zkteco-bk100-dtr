# Windows Code Signing & Trend Micro False-Positive Guide

## Why Trend Micro Flagged `bk100-app.exe`

Endpoint security tools such as Trend Micro Apex One and Vision One apply strict heuristic scoring to newly compiled Windows executables that share these traits:

- No Authenticode digital signature (unknown publisher)
- No PE `VERSIONINFO` block (blank Company, Product, Description, and Copyright)
- No UAC execution-level manifest (`requestedExecutionLevel`)
- Built with `windows_subsystem = "windows"` (no console window) and performing removable USB drive file I/O and local CSV writes

The application now embeds full PE `VERSIONINFO` metadata and an `asInvoker` Windows 10/11 application manifest via [build.rs](../crates/bk100-app/build.rs), and [build.py](../scripts/build.py) supports Authenticode SHA-256 signing locally and in GitHub Actions.

## 1. Generate a Signing Certificate (One Time)

Generate a 3-year RSA-3072 Code Signing certificate inside the gitignored `certs/` folder:

```bash
python3 scripts/build.py gen-cert
```

This creates two files inside `certs/`:

- `certs/bk100-codesign.pfx`: **private** signing keystore (keep secret, never commit or email)
- `certs/bk100-codesign.cer`: **public** X.509 certificate (safe to share with DPWH Regional IT)

`certs/`, `*.pfx`, `*.p12`, `*.pvk`, `*.spc`, `*.key`, `*.pem`, `*.cer`, `*.crt`, and `*.jks` are all ignored in [.gitignore](../.gitignore).

## 2. Enable Automatic Signing in GitHub Actions

Add two repository secrets under **Settings > Secrets and variables > Actions**:

- `WINDOWS_SIGN_PFX_B64`: Base64 encoding of `certs/bk100-codesign.pfx`
  - Linux: `base64 -w 0 certs/bk100-codesign.pfx`
  - Windows PowerShell: `[Convert]::ToBase64String([IO.File]::ReadAllBytes("certs\bk100-codesign.pfx"))`
- `WINDOWS_SIGN_PFX_PASSWORD`: the password chosen when generating the `.pfx`

The workflow in [.github/workflows/windows.yaml](../.github/workflows/windows.yaml) automatically signs `bk100-app.exe` with `signtool.exe` (SHA-256 + RFC 3161 timestamp) before creating the release zip. If the secrets are not set yet, CI still succeeds and logs a warning marking the artifact as `Unsigned`.

## 3. Manual Local Signing

To sign an existing Windows executable locally (using `signtool.exe` on Windows or `osslsigncode` on Linux):

```bash
python3 scripts/build.py sign-windows --file target/release/bk100-app.exe --pfx certs/bk100-codesign.pfx
```

Pass `--no-timestamp` only when signing offline.

## 4. Resolving the Trend Micro Incident with DPWH Regional IT

1. Share only the **public** certificate (`certs/bk100-codesign.cer`), the release `SHA256SUMS.txt`, and the GitHub release URL or source repository link with Regional IT. Never share `bk100-codesign.pfx` or its password.
2. Ask IT to add one of the following in Trend Micro Apex Central / Vision One:
   - An approved **Digital Signature / Certificate** exception for the `bk100-codesign.cer` thumbprint (preferred because future signed builds stay trusted automatically), or
   - A temporary SHA-256 hash exception for the specific `bk100-app.exe` digest listed in `SHA256SUMS.txt`.
3. Optionally submit the signed `bk100-app.exe` through the Trend Micro False Positive Reclassification portal (`success.trendmicro.com` or your regional admin's support ticket) so the heuristic detection is cleared globally.
4. On workstations where Windows SmartScreen or Enterprise policy requires publisher trust, IT can deploy `bk100-codesign.cer` to **Trusted Publishers** (and **Trusted Root Certification Authorities** for self-signed certs) via Group Policy.

## 5. Upgrading to a Publicly Trusted Certificate Later

When budget or agency policy allows, replace `WINDOWS_SIGN_PFX_B64` and `WINDOWS_SIGN_PFX_PASSWORD` with an OV/EV Code Signing `.pfx` issued by a public CA (or migrate to Microsoft Azure Artifact Signing). No source code or workflow changes are required for `.pfx`-based CA certificates.
