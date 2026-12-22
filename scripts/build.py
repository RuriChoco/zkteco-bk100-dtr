#!/usr/bin/env python3
"""Verbose cross-platform build, verification, packaging, and CI release script for BK100 Pro DTR."""

from __future__ import annotations

import argparse
import base64
import datetime as dt
import getpass
import hashlib
import os
import platform
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import time
import urllib.request
import zipfile
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
APP_BIN_BASE = "bk100-app"
PACKAGE_PREFIX = "bk100-dtr"
DESKTOP_APP_ID = "ph.gov.dpwh.rix.bk100dtr"
DEFAULT_SIGN_SUBJECT = "CN=ZKTeco BK100Pro DTR (DPWH R-IX), O=DPWH Region IX, C=PH"
DEFAULT_TIMESTAMP_URLS = (
    "http://timestamp.digicert.com",
    "http://timestamp.sectigo.com",
)
LINUXDEPLOY_URL = "https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-x86_64.AppImage"
LINUXDEPLOY_QT_URL = "https://github.com/linuxdeploy/linuxdeploy-plugin-qt/releases/download/continuous/linuxdeploy-plugin-qt-x86_64.AppImage"


def utc_now() -> str:
    return dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d %H:%M:%S UTC")


def log(level: str, message: str) -> None:
    print(f"[{utc_now()}] [{level:5s}] {message}", flush=True)


def banner(title: str) -> None:
    line = "-" * 72
    print(f"\n{line}\n[{utc_now()}] [STAGE] {title}\n{line}", flush=True)


def run_cmd(
    cmd: list[str],
    *,
    cwd: Path = REPO_ROOT,
    env: dict[str, str] | None = None,
    check: bool = True,
) -> subprocess.CompletedProcess[str]:
    display = " ".join(cmd)
    log("EXEC", f"cwd={cwd}")
    log("EXEC", f"cmd={display}")
    started = time.monotonic()
    merged_env = os.environ.copy()
    if env:
        merged_env.update(env)
    proc = subprocess.run(cmd, cwd=str(cwd), env=merged_env, text=True)
    elapsed = time.monotonic() - started
    log("EXIT", f"code={proc.returncode} elapsed={elapsed:.2f}s ({cmd[0]})")
    if check and proc.returncode != 0:
        raise SystemExit(proc.returncode)
    return proc


def capture_cmd(cmd: list[str], *, cwd: Path = REPO_ROOT) -> str:
    try:
        out = subprocess.check_output(
            cmd,
            cwd=str(cwd),
            stderr=subprocess.STDOUT,
            text=True,
        )
        return out.strip()
    except Exception:
        return ""


def parse_workspace_version() -> str:
    cargo_toml = REPO_ROOT / "Cargo.toml"
    content = cargo_toml.read_text(encoding="utf-8")
    in_pkg = False
    for raw_line in content.splitlines():
        line = raw_line.strip()
        if line.startswith("["):
            in_pkg = line == "[workspace.package]"
            continue
        if in_pkg:
            m = re.match(r'^version\s*=\s*"([^"]+)"', line)
            if m:
                return m.group(1)
    return "0.1.0"


def format_size(num_bytes: int) -> str:
    units = ["B", "KiB", "MiB", "GiB"]
    size = float(num_bytes)
    for unit in units:
        if size < 1024.0 or unit == units[-1]:
            return f"{size:.2f} {unit}" if unit != "B" else f"{int(size)} B"
        size /= 1024.0
    return f"{num_bytes} B"


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        while True:
            chunk = f.read(1024 * 1024)
            if not chunk:
                break
            h.update(chunk)
    return h.hexdigest()


def find_qt_dir() -> Path | None:
    for key in ("QT6_DIR", "QT_ROOT_DIR", "Qt6_DIR"):
        val = os.environ.get(key, "").strip()
        if val and Path(val).exists():
            return Path(val)
    return None


def find_qmake() -> str | None:
    qt_dir = find_qt_dir()
    if qt_dir:
        for name in ("qmake6.exe", "qmake.exe", "qmake6", "qmake"):
            cand = qt_dir / "bin" / name
            if cand.is_file():
                return str(cand)
    for name in ("qmake6", "qmake"):
        found = shutil.which(name)
        if found:
            return found
    return None


def find_qt_tool(name: str) -> str | None:
    suffix = ".exe" if os.name == "nt" else ""
    exe = f"{name}{suffix}"
    qmake = find_qmake()
    if qmake:
        for prop in ("QT_INSTALL_BINS", "QT_INSTALL_LIBEXECS"):
            val = capture_cmd([qmake, "-query", prop])
            if val:
                cand = Path(val) / exe
                if cand.is_file():
                    return str(cand)
    qt_dir = find_qt_dir()
    if qt_dir:
        for sub in ("bin", "libexec"):
            cand = qt_dir / sub / exe
            if cand.is_file():
                return str(cand)
    return shutil.which(exe)


def binary_path(profile: str) -> Path:
    suffix = ".exe" if os.name == "nt" else ""
    return REPO_ROOT / "target" / profile / f"{APP_BIN_BASE}{suffix}"


def write_github_outputs(path: str | None, values: dict[str, str]) -> None:
    if not path:
        return
    out_file = Path(path)
    out_file.parent.mkdir(parents=True, exist_ok=True)
    with out_file.open("a", encoding="utf-8") as f:
        for k, v in values.items():
            f.write(f"{k}={v}\n")
    log("INFO", f"Wrote {len(values)} output key(s) to {out_file}")


def append_step_summary(path: str | None, markdown: str) -> None:
    if not path:
        return
    out_file = Path(path)
    out_file.parent.mkdir(parents=True, exist_ok=True)
    with out_file.open("a", encoding="utf-8") as f:
        f.write(markdown.rstrip() + "\n\n")
    log("INFO", f"Appended summary block to {out_file}")


def cmd_metadata(args: argparse.Namespace) -> int:
    banner("Resolve Build & Release Metadata")

    crate_version = parse_workspace_version()
    short_sha = capture_cmd(["git", "rev-parse", "--short=8", "HEAD"]) or "nogit"
    full_sha = capture_cmd(["git", "rev-parse", "HEAD"]) or "nogit"
    branch = (
        os.environ.get("GITHUB_REF_NAME")
        or capture_cmd(["git", "rev-parse", "--abbrev-ref", "HEAD"])
        or "main"
    )
    ref_type = os.environ.get("GITHUB_REF_TYPE", "branch")
    event_name = os.environ.get("GITHUB_EVENT_NAME", "local")
    build_number = (
        os.environ.get("GITHUB_RUN_NUMBER")
        or capture_cmd(["git", "rev-list", "--count", "HEAD"])
        or "1"
    )

    # Check configured token secrets without revealing their values.
    has_token_keys = bool(os.environ.get(args.check_env_key, "").strip())
    has_github_token = bool(os.environ.get("GITHUB_TOKEN", "").strip())
    has_any_token = has_token_keys or has_github_token
    token_source = (
        args.check_env_key
        if has_token_keys
        else ("GITHUB_TOKEN" if has_github_token else "none")
    )

    is_tag_push = ref_type == "tag"
    is_pr = event_name in ("pull_request", "pull_request_target")

    if args.release_tag.strip():
        release_tag = args.release_tag.strip()
    elif is_tag_push:
        release_tag = branch
    else:
        release_tag = f"v{crate_version}-ci.{build_number}.{short_sha}"

    # Auto prerelease marks branch/dispatch builds and pre-release tags (-alpha/-beta/-rc/-ci).
    if args.prerelease == "true":
        prerelease = True
    elif args.prerelease == "false":
        prerelease = False
    else:
        stable_semver = bool(re.match(r"^v?\d+\.\d+\.\d+$", release_tag))
        prerelease = not (is_tag_push and stable_semver)

    if args.publish_release == "true":
        should_release = has_any_token and not is_pr
    elif args.publish_release == "false":
        should_release = False
    else:
        should_release = (not is_pr) and has_any_token

    release_name = f"ZKTeco BK100Pro DTR {release_tag}"
    version_label = f"{crate_version}-{build_number}-{short_sha}" if not is_tag_push else release_tag.lstrip("v")

    outputs = {
        "crate_version": crate_version,
        "version_label": version_label,
        "build_number": build_number,
        "short_sha": short_sha,
        "full_sha": full_sha,
        "branch": branch,
        "ref_type": ref_type,
        "event_name": event_name,
        "release_tag": release_tag,
        "release_name": release_name,
        "prerelease": "true" if prerelease else "false",
        "should_release": "true" if should_release else "false",
        "has_token_keys": "true" if has_token_keys else "false",
        "token_source": token_source,
    }

    for k, v in outputs.items():
        log("META", f"{k:16s} = {v}")

    write_github_outputs(args.github_output, outputs)

    summary = "\n".join(
        [
            "### Build Metadata",
            "",
            "| Field | Value |",
            "| :--- | :--- |",
            f"| Workspace Version | `{crate_version}` |",
            f"| Build Number | `{build_number}` |",
            f"| Commit | `{short_sha}` (`{branch}`) |",
            f"| Event | `{event_name}` (`{ref_type}`) |",
            f"| Release Tag | `{release_tag}` |",
            f"| Prerelease | `{outputs['prerelease']}` |",
            f"| Publish Release | `{outputs['should_release']}` (token: `{token_source}`) |",
        ]
    )
    append_step_summary(args.step_summary, summary)
    return 0


def cmd_check(args: argparse.Namespace) -> int:
    banner("Inspect Toolchain & Run Workspace Tests")

    log("ENV", f"OS           : {platform.system()} {platform.release()} ({platform.machine()})")
    log("ENV", f"Python       : {sys.version.splitlines()[0]}")
    log("ENV", f"rustc        : {capture_cmd(['rustc', '--version']) or 'NOT FOUND'}")
    log("ENV", f"cargo        : {capture_cmd(['cargo', '--version']) or 'NOT FOUND'}")
    log("ENV", f"QT6_DIR      : {os.environ.get('QT6_DIR', '(unset)')}")
    log("ENV", f"QT_ROOT_DIR  : {os.environ.get('QT_ROOT_DIR', '(unset)')}")
    log("ENV", f"Qt6_DIR      : {os.environ.get('Qt6_DIR', '(unset)')}")

    qmake = find_qmake()
    log("ENV", f"qmake        : {qmake or 'NOT FOUND'}")
    if qmake:
        for prop in ("QT_VERSION", "QT_INSTALL_HEADERS", "QT_INSTALL_LIBS", "QT_INSTALL_BINS", "QT_INSTALL_LIBEXECS"):
            log("QT6", f"{prop:20s} = {capture_cmd([qmake, '-query', prop])}")

    for tool in ("moc", "rcc", "qmllint", "windeployqt"):
        log("TOOL", f"{tool:12s} : {find_qt_tool(tool) or '(not found)'}")

    if args.skip_tests:
        log("INFO", "Skipping cargo test (--skip-tests).")
        return 0

    cmd = ["cargo", "test", "--workspace"]
    if args.locked:
        cmd.append("--locked")
    if args.verbose:
        cmd.append("--verbose")
    run_cmd(cmd)
    return 0


def cmd_build(args: argparse.Namespace) -> int:
    banner(f"Compile ZKTeco BK100Pro DTR ({args.profile})")

    if args.clean:
        log("INFO", "Cleaning target directory (--clean)...")
        run_cmd(["cargo", "clean"])

    cmd = ["cargo", "build", "--workspace"]
    if args.profile == "release":
        cmd.append("--release")
    if args.locked:
        cmd.append("--locked")
    if args.jobs:
        cmd.extend(["--jobs", str(args.jobs)])
    if args.verbose:
        cmd.append("--verbose")

    run_cmd(cmd)

    bin_file = binary_path(args.profile)
    if not bin_file.is_file():
        log("ERROR", f"Expected compiled binary not found at {bin_file}")
        return 1

    size = bin_file.stat().st_size
    log("OK", f"Built binary: {bin_file} ({format_size(size)}, sha256={sha256_file(bin_file)[:16]}...)")
    return 0


def cmd_verify_ui(args: argparse.Namespace) -> int:
    banner(f"Run Headless Qt 6 UI Verification ({args.profile})")

    bin_file = binary_path(args.profile)
    if not bin_file.is_file():
        log("ERROR", f"Binary not found at {bin_file}. Run 'build' first.")
        return 1

    out_dir = Path(args.out_dir).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    fixtures = (REPO_ROOT / "fixtures").resolve()

    env = {"QT_QPA_PLATFORM": "offscreen"}
    qt_dir = find_qt_dir()
    if qt_dir:
        if os.name == "nt":
            qt_bin = str(qt_dir / "bin")
            env["PATH"] = qt_bin + os.pathsep + os.environ.get("PATH", "")
            log("ENV", f"Prepended Qt6 bin to PATH: {qt_bin}")
        else:
            qt_lib = qt_dir / "lib"
            if qt_lib.is_dir():
                existing_ld = os.environ.get("LD_LIBRARY_PATH", "")
                env["LD_LIBRARY_PATH"] = f"{qt_lib}:{existing_ld}" if existing_ld else str(qt_lib)
                log("ENV", f"Prepended Qt6 lib to LD_LIBRARY_PATH: {qt_lib}")
            qt_plugins = qt_dir / "plugins"
            if qt_plugins.is_dir():
                env["QT_PLUGIN_PATH"] = str(qt_plugins)
            qt_qml = qt_dir / "qml"
            if qt_qml.is_dir():
                env["QML_IMPORT_PATH"] = str(qt_qml)

    run_cmd([str(bin_file), "--verify-ui", str(out_dir), str(fixtures)], env=env)

    produced = sorted(p for p in out_dir.iterdir() if p.is_file())
    log("INFO", f"UI verification produced {len(produced)} file(s) in {out_dir}:")
    for p in produced:
        log("FILE", f"  {p.name:32s} {format_size(p.stat().st_size)}")
    return 0


def find_signtool() -> str | None:
    found = shutil.which("signtool.exe") or shutil.which("signtool")
    if found:
        return found
    kits_bin = Path(r"C:\Program Files (x86)\Windows Kits\10\bin")
    if kits_bin.is_dir():
        candidates = sorted(kits_bin.glob("*/x64/signtool.exe"), reverse=True)
        if candidates:
            return str(candidates[0])
    return None


def _resolve_signing_inputs(
    pfx_path: str | None,
    pfx_b64: str | None,
    password: str | None,
) -> tuple[Path | None, str, Path | None]:
    resolved_pass = password if password is not None else os.environ.get("WINDOWS_SIGN_PFX_PASSWORD", "")
    explicit_path = (pfx_path or os.environ.get("WINDOWS_SIGN_PFX_PATH", "")).strip()
    if explicit_path:
        path = Path(explicit_path).expanduser().resolve()
        if not path.is_file():
            raise SystemExit(f"Signing PFX file not found: {path}")
        return path, resolved_pass, None

    raw_b64 = (pfx_b64 if pfx_b64 is not None else os.environ.get("WINDOWS_SIGN_PFX_B64", "")).strip()
    if raw_b64:
        try:
            decoded = base64.b64decode(raw_b64, validate=False)
        except Exception as exc:
            raise SystemExit(f"Invalid base64 in WINDOWS_SIGN_PFX_B64: {exc}") from exc
        if not decoded:
            raise SystemExit("WINDOWS_SIGN_PFX_B64 decoded to empty bytes.")
        fd, tmp_name = tempfile.mkstemp(prefix="bk100_sign_", suffix=".pfx")
        tmp_path = Path(tmp_name)
        try:
            os.fchmod(fd, 0o600)
        except AttributeError:
            pass
        with os.fdopen(fd, "wb") as handle:
            handle.write(decoded)
        return tmp_path, resolved_pass, tmp_path

    return None, resolved_pass, None


def sign_windows_binary(
    exe_path: Path,
    *,
    pfx_path: str | None = None,
    pfx_b64: str | None = None,
    password: str | None = None,
    timestamp_urls: tuple[str, ...] = DEFAULT_TIMESTAMP_URLS,
    no_timestamp: bool = False,
) -> bool:
    """Sign a Windows PE executable with Authenticode SHA-256. Returns True if signed."""
    target = exe_path.resolve()
    if not target.is_file():
        raise SystemExit(f"Target executable not found: {target}")

    resolved_pfx, resolved_pass, temp_pfx = _resolve_signing_inputs(pfx_path, pfx_b64, password)
    if resolved_pfx is None:
        log("WARN", f"No signing certificate configured; leaving {target.name} unsigned.")
        return False

    try:
        if os.name == "nt":
            signtool = find_signtool()
            if not signtool:
                raise SystemExit("signtool.exe not found. Install the Windows 10/11 SDK.")

            urls = (None,) if no_timestamp else timestamp_urls
            signed = False
            for tsa_url in urls:
                cmd = [
                    signtool,
                    "sign",
                    "/fd",
                    "SHA256",
                    "/f",
                    str(resolved_pfx),
                ]
                if resolved_pass:
                    cmd.extend(["/p", resolved_pass])
                if tsa_url:
                    cmd.extend(["/tr", tsa_url, "/td", "SHA256"])
                cmd.extend(["/d", "ZKTeco BK100Pro for DPWH R-IX", str(target)])

                # Do not print the command line because /p contains the private key password.
                tsa_label = tsa_url or "no-timestamp"
                log("SIGN", f"Signing {target.name} with signtool.exe (SHA-256, {tsa_label})...")
                started = time.monotonic()
                proc = subprocess.run(cmd, cwd=str(REPO_ROOT), text=True)
                elapsed = time.monotonic() - started
                log("EXIT", f"code={proc.returncode} elapsed={elapsed:.2f}s (signtool.exe)")
                if proc.returncode == 0:
                    signed = True
                    break
                log("WARN", f"signtool.exe failed with timestamp server {tsa_label}.")

            if not signed:
                raise SystemExit("signtool.exe failed to sign executable with all configured timestamp servers.")

            verify = subprocess.run(
                [signtool, "verify", "/v", str(target)],
                cwd=str(REPO_ROOT),
                text=True,
                capture_output=True,
            )
            if verify.returncode == 0:
                log("OK", f"Authenticode signature verified: {target.name}")
            else:
                log(
                    "INFO",
                    "Executable signed; signtool verify returned non-zero (expected for self-signed certs not yet in Trusted Root).",
                )
            return True

        osslsigncode = shutil.which("osslsigncode")
        if not osslsigncode:
            log(
                "WARN",
                "osslsigncode not found on this host. Sign on Windows with signtool.exe, install osslsigncode, or use GitHub Actions CI.",
            )
            return False

        signed_tmp = target.with_suffix(target.suffix + ".signed")
        try:
            cmd = [
                osslsigncode,
                "sign",
                "-pkcs12",
                str(resolved_pfx),
                "-h",
                "sha256",
                "-n",
                "ZKTeco BK100Pro for DPWH R-IX",
                "-in",
                str(target),
                "-out",
                str(signed_tmp),
            ]
            if resolved_pass:
                cmd.extend(["-pass", resolved_pass])
            if not no_timestamp and timestamp_urls:
                cmd.extend(["-ts", timestamp_urls[0]])
            log("SIGN", f"Signing {target.name} with osslsigncode (SHA-256)...")
            started = time.monotonic()
            proc = subprocess.run(cmd, cwd=str(REPO_ROOT), text=True)
            elapsed = time.monotonic() - started
            log("EXIT", f"code={proc.returncode} elapsed={elapsed:.2f}s (osslsigncode)")
            if proc.returncode != 0:
                raise SystemExit(f"osslsigncode failed with exit code {proc.returncode}")
            signed_tmp.replace(target)
            log("OK", f"Signed executable: {target.name}")
            return True
        finally:
            if signed_tmp.exists():
                signed_tmp.unlink()
    finally:
        if temp_pfx and temp_pfx.exists():
            temp_pfx.unlink()


def cmd_gen_cert(args: argparse.Namespace) -> int:
    banner("Generate Windows Code Signing Certificate (Self-Signed)")

    out_dir = Path(args.out_dir).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    pfx_path = out_dir / "bk100-codesign.pfx"
    cer_path = out_dir / "bk100-codesign.cer"

    password = args.password
    if password is None:
        password = os.environ.get("WINDOWS_SIGN_PFX_PASSWORD", "")
    if not password:
        if sys.stdin.isatty():
            password = getpass.getpass("Enter password for bk100-codesign.pfx: ")
            confirm = getpass.getpass("Confirm password: ")
            if password != confirm:
                log("ERROR", "Passwords do not match.")
                return 1
        else:
            log("ERROR", "Provide --password or set WINDOWS_SIGN_PFX_PASSWORD in non-interactive mode.")
            return 1
    if not password:
        log("ERROR", "Certificate password cannot be empty.")
        return 1

    if os.name == "nt":
        ps_script = f"""
$ErrorActionPreference = 'Stop'
$pw = ConvertTo-SecureString -String $env:BK100_CERT_PW -Force -AsPlainText
$cert = New-SelfSignedCertificate -Type CodeSigningCert `
  -Subject '{args.subject.replace("'", "''")}' `
  -KeyAlgorithm RSA -KeyLength 3072 -HashAlgorithm SHA256 `
  -NotAfter (Get-Date).AddDays({int(args.days)}) `
  -CertStoreLocation 'Cert:\\CurrentUser\\My'
Export-PfxCertificate -Cert $cert -FilePath '{str(pfx_path).replace("'", "''")}' -Password $pw | Out-Null
Export-Certificate -Cert $cert -FilePath '{str(cer_path).replace("'", "''")}' | Out-Null
Write-Output ("THUMBPRINT=" + $cert.Thumbprint)
"""
        env = {"BK100_CERT_PW": password}
        proc = subprocess.run(
            ["pwsh", "-NoProfile", "-Command", ps_script],
            env={**os.environ, **env},
            capture_output=True,
            text=True,
        )
        if proc.returncode != 0:
            log("ERROR", proc.stderr.strip() or proc.stdout.strip() or "PowerShell cert generation failed.")
            return proc.returncode
        thumbprint = ""
        for line in proc.stdout.splitlines():
            if line.startswith("THUMBPRINT="):
                thumbprint = line.split("=", 1)[1].strip()
        log("OK", f"Created PFX : {pfx_path}")
        log("OK", f"Created CER : {cer_path}")
        if thumbprint:
            log("INFO", f"Thumbprint  : {thumbprint}")
    else:
        openssl = shutil.which("openssl")
        if not openssl:
            log("ERROR", "openssl not found in PATH.")
            return 1

        subj_parts = [p.strip() for p in args.subject.split(",") if p.strip()]
        openssl_subj = "/" + "/".join(subj_parts)
        with tempfile.TemporaryDirectory(prefix="bk100_cert_") as tmp_str:
            tmp_dir = Path(tmp_str)
            cnf_path = tmp_dir / "codesign.cnf"
            key_path = tmp_dir / "codesign.key"
            pem_path = tmp_dir / "codesign.pem"
            cnf_path.write_text(
                "\n".join(
                    [
                        "[req]",
                        "distinguished_name = dn",
                        "x509_extensions = v3_codesign",
                        "prompt = no",
                        "[dn]",
                        *[p for p in subj_parts if "=" in p],
                        "[v3_codesign]",
                        "basicConstraints = critical, CA:FALSE",
                        "keyUsage = critical, digitalSignature",
                        "extendedKeyUsage = critical, codeSigning",
                        "subjectKeyIdentifier = hash",
                        "authorityKeyIdentifier = keyid:always, issuer",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            run_cmd(
                [
                    openssl,
                    "req",
                    "-x509",
                    "-newkey",
                    "rsa:3072",
                    "-nodes",
                    "-sha256",
                    "-days",
                    str(int(args.days)),
                    "-subj",
                    openssl_subj,
                    "-config",
                    str(cnf_path),
                    "-extensions",
                    "v3_codesign",
                    "-keyout",
                    str(key_path),
                    "-out",
                    str(pem_path),
                ]
            )
            run_cmd(
                [
                    openssl,
                    "x509",
                    "-in",
                    str(pem_path),
                    "-outform",
                    "DER",
                    "-out",
                    str(cer_path),
                ]
            )
            pkcs12_cmd = [
                openssl,
                "pkcs12",
                "-export",
                "-out",
                str(pfx_path),
                "-inkey",
                str(key_path),
                "-in",
                str(pem_path),
                "-certpbe",
                "AES-256-CBC",
                "-keypbe",
                "AES-256-CBC",
                "-macalg",
                "sha256",
                "-passout",
                "env:BK100_CERT_PW",
            ]
            log("EXEC", "openssl pkcs12 -export ... (password passed via environment)")
            proc = subprocess.run(
                pkcs12_cmd,
                env={**os.environ, "BK100_CERT_PW": password},
                text=True,
            )
            if proc.returncode != 0:
                log("ERROR", f"openssl pkcs12 failed with code {proc.returncode}")
                return proc.returncode

        try:
            pfx_path.chmod(0o600)
        except OSError:
            pass

        fp_sha1 = capture_cmd([openssl, "x509", "-inform", "DER", "-in", str(cer_path), "-noout", "-fingerprint", "-sha1"])
        fp_sha256 = capture_cmd([openssl, "x509", "-inform", "DER", "-in", str(cer_path), "-noout", "-fingerprint", "-sha256"])
        log("OK", f"Created PFX (private, keep secret): {pfx_path}")
        log("OK", f"Created CER (public, share with IT): {cer_path}")
        if fp_sha1:
            log("INFO", fp_sha1)
        if fp_sha256:
            log("INFO", fp_sha256)

    log("INFO", "Next steps:")
    log("INFO", f"  1. Add GitHub Secret WINDOWS_SIGN_PFX_B64 from base64 of {pfx_path.name}")
    log("INFO", "  2. Add GitHub Secret WINDOWS_SIGN_PFX_PASSWORD with the password you just set")
    log("INFO", f"  3. Share ONLY {cer_path.name} (never the .pfx) with DPWH Regional IT for Trend Micro whitelisting.")
    return 0


def cmd_sign_windows(args: argparse.Namespace) -> int:
    banner("Sign Windows Executable (Authenticode SHA-256)")
    target = Path(args.file).resolve() if args.file else binary_path("release")
    ts_urls = (args.timestamp_url,) if args.timestamp_url else DEFAULT_TIMESTAMP_URLS
    signed = sign_windows_binary(
        target,
        pfx_path=args.pfx,
        password=args.password,
        timestamp_urls=ts_urls,
        no_timestamp=args.no_timestamp,
    )
    if not signed:
        return 1
    log("OK", f"SHA-256 ({target.name}): {sha256_file(target)}")
    return 0


def cmd_package(args: argparse.Namespace) -> int:
    banner(f"Package Distributable Archive ({args.platform} / {args.profile})")

    bin_file = binary_path(args.profile)
    if not bin_file.is_file():
        log("ERROR", f"Binary not found at {bin_file}. Run 'build' first.")
        return 1

    dist_root = Path(args.dist_dir).resolve()
    release_dir = Path(args.release_dir).resolve()
    if dist_root.exists():
        shutil.rmtree(dist_root)
    dist_root.mkdir(parents=True, exist_ok=True)
    release_dir.mkdir(parents=True, exist_ok=True)

    version_tag = args.version or parse_workspace_version()
    bundle_name = f"{PACKAGE_PREFIX}-{version_tag}-{args.platform}-x86_64"
    stage_dir = dist_root / bundle_name
    stage_dir.mkdir(parents=True, exist_ok=True)

    staged_bin = stage_dir / bin_file.name
    shutil.copy2(bin_file, staged_bin)
    log("COPY", f"{bin_file} -> {staged_bin}")

    for extra_rel in ("README.md", "MANUAL.md", "LICENSE", "fixtures/user_dat_template.json"):
        src = REPO_ROOT / extra_rel
        if src.is_file():
            dst = stage_dir / Path(extra_rel).name
            shutil.copy2(src, dst)
            log("COPY", f"{src} -> {dst}")

    if args.platform == "linux":
        for extra_rel in (
            f"assets/linux/{DESKTOP_APP_ID}.desktop",
            "assets/appico-256.png",
        ):
            src = REPO_ROOT / extra_rel
            if src.is_file():
                dst_name = f"{DESKTOP_APP_ID}.png" if extra_rel.endswith(".png") else Path(extra_rel).name
                dst = stage_dir / dst_name
                shutil.copy2(src, dst)
                log("COPY", f"{src} -> {dst}")

    sign_status = "N/A"
    if args.platform == "windows":
        windeployqt = find_qt_tool("windeployqt")
        if not windeployqt:
            log("ERROR", "windeployqt.exe not found; cannot bundle Qt 6 runtime DLLs for Windows.")
            return 1
        qml_dir = REPO_ROOT / "crates" / "bk100-app" / "qml"
        # Rust always links release MSVC CRT and non-debug Qt6Core.lib, so deploy release Qt DLLs.
        deploy_cmd = [
            windeployqt,
            "--qmldir",
            str(qml_dir),
            "--release",
            "--no-translations",
            "--no-compiler-runtime",
            "--verbose",
            "1",
            str(staged_bin),
        ]
        run_cmd(deploy_cmd)

        has_signing_input = bool(
            (args.sign_pfx or "").strip()
            or os.environ.get("WINDOWS_SIGN_PFX_PATH", "").strip()
            or os.environ.get("WINDOWS_SIGN_PFX_B64", "").strip()
        )
        if has_signing_input:
            did_sign = sign_windows_binary(
                staged_bin,
                pfx_path=args.sign_pfx or None,
                no_timestamp=args.no_timestamp,
            )
            sign_status = "Signed (Authenticode SHA-256)" if did_sign else "Unsigned"
        else:
            log("WARN", "WINDOWS_SIGN_PFX_B64 / WINDOWS_SIGN_PFX_PATH not set; packaging unsigned bk100-app.exe.")
            sign_status = "Unsigned"

        archive_path = release_dir / f"{bundle_name}.zip"
        file_count = 0
        with zipfile.ZipFile(archive_path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
            for item in sorted(stage_dir.rglob("*")):
                if item.is_file():
                    arcname = item.relative_to(dist_root).as_posix()
                    zf.write(item, arcname)
                    file_count += 1
        log("OK", f"Created Windows zip: {archive_path} ({file_count} files, {format_size(archive_path.stat().st_size)})")
    else:
        archive_path = release_dir / f"{bundle_name}.tar.gz"
        file_count = 0
        with tarfile.open(archive_path, "w:gz") as tf:
            for item in sorted(stage_dir.rglob("*")):
                if item.is_file():
                    arcname = item.relative_to(dist_root).as_posix()
                    tf.add(item, arcname=arcname)
                    file_count += 1
        log("OK", f"Created Linux tarball: {archive_path} ({file_count} files, {format_size(archive_path.stat().st_size)})")

    if args.step_summary:
        summary_lines = [
            f"### {args.platform.capitalize()} Build Artifact",
            "",
            "| File | Size | SHA-256 |",
            "| :--- | :--- | :--- |",
            f"| `{archive_path.name}` | {format_size(archive_path.stat().st_size)} | `{sha256_file(archive_path)}` |",
        ]
        if args.platform == "windows":
            summary_lines.append(
                f"| `{staged_bin.name}` ({sign_status}) | {format_size(staged_bin.stat().st_size)} | `{sha256_file(staged_bin)}` |"
            )
        append_step_summary(args.step_summary, "\n".join(summary_lines))
    return 0


def ensure_appimage_tool(name: str, url: str, tools_dir: Path, allow_download: bool) -> Path | None:
    for candidate_name in (name, f"{name}-x86_64.AppImage"):
        found = shutil.which(candidate_name)
        if found:
            return Path(found)

    local_path = tools_dir / f"{name}-x86_64.AppImage"
    if local_path.is_file():
        local_path.chmod(local_path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
        return local_path

    if not allow_download:
        return None

    tools_dir.mkdir(parents=True, exist_ok=True)
    tmp_path = local_path.with_suffix(".download")
    log("FETCH", f"Downloading {url} -> {local_path}")
    urllib.request.urlretrieve(url, tmp_path)
    tmp_path.replace(local_path)
    local_path.chmod(local_path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    log("OK", f"Downloaded {local_path.name} ({format_size(local_path.stat().st_size)})")
    return local_path


def cmd_appimage(args: argparse.Namespace) -> int:
    banner(f"Build Linux AppImage ({args.profile})")

    if os.name == "nt":
        log("ERROR", "AppImage packaging is only supported on Linux.")
        return 1

    bin_file = binary_path(args.profile)
    if not bin_file.is_file():
        log("ERROR", f"Binary not found at {bin_file}. Run 'build' first.")
        return 1

    qmake = find_qmake()
    if not qmake:
        log("ERROR", "qmake6 / qmake not found; cannot deploy Qt 6 libraries into AppImage.")
        return 1

    tools_dir = Path(args.tools_dir).resolve()
    linuxdeploy = ensure_appimage_tool("linuxdeploy", LINUXDEPLOY_URL, tools_dir, args.download_tools)
    linuxdeploy_qt = ensure_appimage_tool(
        "linuxdeploy-plugin-qt", LINUXDEPLOY_QT_URL, tools_dir, args.download_tools
    )
    if not linuxdeploy or not linuxdeploy_qt:
        log(
            "ERROR",
            "Missing linuxdeploy or linuxdeploy-plugin-qt. Install them in PATH or re-run with --download-tools.",
        )
        return 1

    appdir = Path(args.appdir).resolve()
    release_dir = Path(args.release_dir).resolve()
    if appdir.exists():
        shutil.rmtree(appdir)
    release_dir.mkdir(parents=True, exist_ok=True)

    usr_bin = appdir / "usr" / "bin"
    usr_apps = appdir / "usr" / "share" / "applications"
    usr_icons = appdir / "usr" / "share" / "icons" / "hicolor" / "256x256" / "apps"
    usr_doc = appdir / "usr" / "share" / "doc" / PACKAGE_PREFIX
    for d in (usr_bin, usr_apps, usr_icons, usr_doc):
        d.mkdir(parents=True, exist_ok=True)

    staged_bin = usr_bin / APP_BIN_BASE
    shutil.copy2(bin_file, staged_bin)
    staged_bin.chmod(staged_bin.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)

    desktop_src = REPO_ROOT / "assets" / "linux" / f"{DESKTOP_APP_ID}.desktop"
    icon_src = REPO_ROOT / "assets" / "appico-256.png"
    staged_desktop = usr_apps / f"{DESKTOP_APP_ID}.desktop"
    staged_icon = usr_icons / f"{DESKTOP_APP_ID}.png"
    shutil.copy2(desktop_src, staged_desktop)
    shutil.copy2(icon_src, staged_icon)

    for extra_rel in ("README.md", "MANUAL.md", "LICENSE", "fixtures/user_dat_template.json"):
        src = REPO_ROOT / extra_rel
        if src.is_file():
            shutil.copy2(src, usr_doc / Path(extra_rel).name)

    version_tag = args.version or parse_workspace_version()
    out_appimage = release_dir / f"{PACKAGE_PREFIX}-{version_tag}-linux-x86_64.AppImage"
    qml_dir = REPO_ROOT / "crates" / "bk100-app" / "qml"

    # Select only existing portable Qt 6 plugins (avoid dragging distro-specific KDE/KF6 or kimg_* plugins into AppImage).
    qt_plugins_root = Path(capture_cmd([qmake, "-query", "QT_INSTALL_PLUGINS"]) or "")
    desired_platform_plugins = [
        "libqwayland.so",
        "libqwayland-generic.so",
        "libqwayland-egl.so",
        "libqoffscreen.so",
    ]
    extra_platform_plugins = [
        p
        for p in desired_platform_plugins
        if qt_plugins_root.is_dir() and (qt_plugins_root / "platforms" / p).is_file()
    ]
    desired_plugins = [
        "wayland-shell-integration",
        "wayland-decoration-client",
        "wayland-graphics-integration-client",
        "xcbglintegrations",
        "iconengines/libqsvgicon.so",
        "imageformats/libqsvg.so",
        "imageformats/libqico.so",
        "platformthemes/libqxdgdesktopportal.so",
    ]
    extra_plugins = [
        p for p in desired_plugins if qt_plugins_root.is_dir() and (qt_plugins_root / p).exists()
    ]

    # Put both linuxdeploy and linuxdeploy-plugin-qt directories on PATH so linuxdeploy discovers the Qt plugin.
    plugin_dirs = [str(linuxdeploy_qt.parent), str(linuxdeploy.parent), os.environ.get("PATH", "")]
    env = {
        "APPIMAGE_EXTRACT_AND_RUN": "1",
        "ARCH": "x86_64",
        "NO_STRIP": "1",
        "QMAKE": qmake,
        "QML_SOURCES_PATHS": str(qml_dir),
        "QML_MODULES_PATHS": str(qml_dir),
        "EXTRA_PLATFORM_PLUGINS": ";".join(extra_platform_plugins),
        "EXTRA_QT_PLUGINS": ";".join(extra_plugins),
        "LDAI_OUTPUT": str(out_appimage),
        "PATH": os.pathsep.join(d for d in plugin_dirs if d),
    }

    qt_dir = find_qt_dir()
    if qt_dir:
        qt_lib = qt_dir / "lib"
        if qt_lib.is_dir():
            existing_ld = os.environ.get("LD_LIBRARY_PATH", "")
            env["LD_LIBRARY_PATH"] = f"{qt_lib}:{existing_ld}" if existing_ld else str(qt_lib)

    # Step 1: Populate AppDir structure, desktop file, icon, and core binary dependencies.
    run_cmd(
        [
            str(linuxdeploy),
            "--appdir",
            str(appdir),
            "--executable",
            str(staged_bin),
            "--desktop-file",
            str(staged_desktop),
            "--icon-file",
            str(staged_icon),
        ],
        env=env,
    )

    # Step 2: Deploy Qt 6 libraries, plugins, and QML modules directly so optional distro plugins
    # (such as KDE kimg_* imageformats or unused SQL/PDF drivers) can be excluded cleanly.
    run_cmd(
        [
            str(linuxdeploy_qt),
            "--appdir",
            str(appdir),
            "--exclude-library=*kimg_*",
            "--exclude-library=*libqpdf*",
            "--exclude-library=*libqsql*",
            "--exclude-library=*libheif*",
            "--exclude-library=*libfbclient*",
            "--exclude-library=*libpq*",
            "--exclude-library=*libmysql*",
            "--exclude-library=*libodbc*",
        ],
        env=env,
    )

    # Step 2b: Ensure critical Qt 6 Wayland EGL client buffer integration and SVG icon plugins
    # are present (linuxdeploy-plugin-qt skips wayland-graphics-integration-client and iconengines).
    extra_deploy_dirs: list[Path] = []
    explicit_plugin_copies = [
        ("wayland-graphics-integration-client", "libqt-plugin-wayland-egl.so"),
        ("wayland-graphics-integration-client", "libdmabuf-server.so"),
        ("wayland-graphics-integration-client", "libdrm-egl-server.so"),
        ("wayland-graphics-integration-client", "libshm-emulation-server.so"),
        ("iconengines", "libqsvgicon.so"),
    ]
    for subdir, filename in explicit_plugin_copies:
        src_plugin = qt_plugins_root / subdir / filename
        if src_plugin.is_file():
            dst_dir = appdir / "usr" / "plugins" / subdir
            dst_dir.mkdir(parents=True, exist_ok=True)
            dst_plugin = dst_dir / filename
            if not dst_plugin.exists():
                shutil.copy2(src_plugin, dst_plugin)
                log("COPY", f"Explicit Qt plugin: {src_plugin} -> {dst_plugin}")
            if dst_dir not in extra_deploy_dirs:
                extra_deploy_dirs.append(dst_dir)

    # Guardrail: fail fast if Wayland EGL buffer integration is missing when libqwayland is present.
    wayland_platforms = list((appdir / "usr" / "plugins" / "platforms").glob("libqwayland*.so"))
    wayland_egl_plugin = (
        appdir / "usr" / "plugins" / "wayland-graphics-integration-client" / "libqt-plugin-wayland-egl.so"
    )
    if wayland_platforms and not wayland_egl_plugin.is_file():
        log(
            "ERROR",
            f"Wayland platform plugin present ({wayland_platforms[0].name}) but missing {wayland_egl_plugin}",
        )
        return 1

    # Step 3: Patch RPATHs/deps for explicitly copied Qt plugins (keeping host Wayland/EGL drivers)
    # and pack AppDir into the final portable x86_64 AppImage.
    pack_cmd = [
        str(linuxdeploy),
        "--appdir",
        str(appdir),
        "--exclude-library=libwayland-client.so*",
        "--exclude-library=libwayland-egl.so*",
        "--exclude-library=libEGL.so*",
        "--exclude-library=libGL.so*",
        "--exclude-library=libOpenGL.so*",
    ]
    for dep_dir in extra_deploy_dirs:
        pack_cmd.extend(["--deploy-deps-only", str(dep_dir)])
    pack_cmd.extend(["--output", "appimage"])
    run_cmd(pack_cmd, env=env)

    if not out_appimage.is_file():
        log("ERROR", f"Expected AppImage not created at {out_appimage}")
        return 1

    out_appimage.chmod(out_appimage.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    log(
        "OK",
        f"Created Linux AppImage: {out_appimage} ({format_size(out_appimage.stat().st_size)}, sha256={sha256_file(out_appimage)[:16]}...)",
    )

    if args.step_summary:
        append_step_summary(
            args.step_summary,
            "\n".join(
                [
                    "### Linux AppImage Artifact",
                    "",
                    "| File | Size | SHA-256 |",
                    "| :--- | :--- | :--- |",
                    f"| `{out_appimage.name}` | {format_size(out_appimage.stat().st_size)} | `{sha256_file(out_appimage)}` |",
                ]
            ),
        )
    return 0


def cmd_checksums(args: argparse.Namespace) -> int:
    banner("Generate Release SHA-256 Checksums")

    release_dir = Path(args.release_dir).resolve()
    if not release_dir.is_dir():
        log("ERROR", f"Release directory does not exist: {release_dir}")
        return 1

    files = sorted(
        p for p in release_dir.iterdir()
        if p.is_file() and p.name != "SHA256SUMS.txt"
    )
    if not files:
        log("ERROR", f"No release files found in {release_dir}")
        return 1

    lines = []
    for p in files:
        digest = sha256_file(p)
        lines.append(f"{digest}  {p.name}")
        log("HASH", f"{digest}  {p.name} ({format_size(p.stat().st_size)})")

    out_path = release_dir / "SHA256SUMS.txt"
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    log("OK", f"Wrote {len(lines)} checksum(s) to {out_path}")
    return 0


def cmd_report(args: argparse.Namespace) -> int:
    banner("Generate Release Notes & Build Report")

    release_dir = Path(args.release_dir).resolve()
    files = sorted(p for p in release_dir.iterdir() if p.is_file())
    if not files:
        log("ERROR", f"No release assets in {release_dir}")
        return 1

    short_sha = capture_cmd(["git", "rev-parse", "--short=8", "HEAD"]) or "unknown"
    prev_tag = capture_cmd(["git", "describe", "--tags", "--abbrev=0", "HEAD~1"])
    log_range = f"{prev_tag}..HEAD" if prev_tag else "-n 10"
    if prev_tag:
        changelog = capture_cmd(["git", "log", "--no-merges", "--pretty=format:- %s (%h)", log_range])
    else:
        changelog = capture_cmd(["git", "log", "--no-merges", "-n", "10", "--pretty=format:- %s (%h)"])

    lines = [
        f"## ZKTeco BK100Pro for DPWH R-IX ({args.release_tag})",
        "",
        f"- **Build Number:** `{args.build_number}`",
        f"- **Commit:** `{short_sha}`",
        f"- **Prerelease:** `{args.prerelease}`",
        f"- **Built At:** `{utc_now()}`",
    ]
    if args.linux_status or args.windows_status:
        linux_st = args.linux_status or "unknown"
        win_st = args.windows_status or "unknown"
        lines.append(f"- **Platform Builds:** Linux `{linux_st}`, Windows `{win_st}`")
    lines.extend(
        [
            "",
            "### Release Assets",
            "",
            "| File | Size | SHA-256 |",
            "| :--- | :--- | :--- |",
        ]
    )
    for p in files:
        lines.append(f"| `{p.name}` | {format_size(p.stat().st_size)} | `{sha256_file(p)}` |")

    if changelog:
        lines.extend(["", "### Recent Changes", "", changelog])

    body = "\n".join(lines) + "\n"
    out_path = Path(args.output)
    out_path.write_text(body, encoding="utf-8")
    log("OK", f"Wrote release notes to {out_path} ({len(body)} bytes)")
    append_step_summary(args.step_summary, body)
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="build.py",
        description="Verbose build, test, UI verification, packaging, and CI release script for BK100 Pro DTR.",
    )
    sub = parser.add_subparsers(dest="command", required=True)

    p_meta = sub.add_parser("metadata", help="Resolve CI/release metadata and token availability.")
    p_meta.add_argument("--check-env-key", default="TOKEN_KEYS")
    p_meta.add_argument("--publish-release", choices=("auto", "true", "false"), default="auto")
    p_meta.add_argument("--prerelease", choices=("auto", "true", "false"), default="auto")
    p_meta.add_argument("--release-tag", default="")
    p_meta.add_argument("--github-output", default=None)
    p_meta.add_argument("--step-summary", default=None)
    p_meta.set_defaults(func=cmd_metadata)

    p_check = sub.add_parser("check", help="Print toolchain diagnostics and run Rust unit tests.")
    p_check.add_argument("--skip-tests", action="store_true")
    p_check.add_argument("--locked", action="store_true")
    p_check.add_argument("--verbose", action="store_true")
    p_check.set_defaults(func=cmd_check)

    p_build = sub.add_parser("build", help="Compile the Rust + Qt 6 QML desktop application.")
    p_build.add_argument("--profile", choices=("debug", "release"), default="release")
    p_build.add_argument("--clean", action="store_true")
    p_build.add_argument("--locked", action="store_true")
    p_build.add_argument("--jobs", type=int, default=None)
    p_build.add_argument("--verbose", action="store_true")
    p_build.set_defaults(func=cmd_build)

    p_verify = sub.add_parser("verify-ui", help="Run offscreen Qt 6 UI verification suite.")
    p_verify.add_argument("--profile", choices=("debug", "release"), default="release")
    p_verify.add_argument("--out-dir", default="target/ui_verify")
    p_verify.set_defaults(func=cmd_verify_ui)

    p_pkg = sub.add_parser("package", help="Stage and archive a distributable platform bundle.")
    p_pkg.add_argument("--platform", choices=("linux", "windows"), required=True)
    p_pkg.add_argument("--profile", choices=("debug", "release"), default="release")
    p_pkg.add_argument("--version", default="")
    p_pkg.add_argument("--dist-dir", default="target/dist")
    p_pkg.add_argument("--release-dir", default="target/release-assets")
    p_pkg.add_argument("--sign-pfx", default="", help="Optional PFX path for Windows Authenticode signing.")
    p_pkg.add_argument("--no-timestamp", action="store_true", help="Skip RFC 3161 timestamping when signing.")
    p_pkg.add_argument("--step-summary", default=None)
    p_pkg.set_defaults(func=cmd_package)

    p_cert = sub.add_parser("gen-cert", help="Generate a self-signed Windows Code Signing certificate (.pfx + .cer).")
    p_cert.add_argument("--out-dir", default="certs")
    p_cert.add_argument("--subject", default=DEFAULT_SIGN_SUBJECT)
    p_cert.add_argument("--days", type=int, default=1095)
    p_cert.add_argument("--password", default=None)
    p_cert.set_defaults(func=cmd_gen_cert)

    p_sign = sub.add_parser("sign-windows", help="Sign a Windows executable with Authenticode SHA-256.")
    p_sign.add_argument("--file", default="")
    p_sign.add_argument("--pfx", default=None)
    p_sign.add_argument("--password", default=None)
    p_sign.add_argument("--timestamp-url", default="")
    p_sign.add_argument("--no-timestamp", action="store_true")
    p_sign.set_defaults(func=cmd_sign_windows)

    p_appimg = sub.add_parser("appimage", help="Build a portable Linux x86_64 AppImage with Qt 6 bundled.")
    p_appimg.add_argument("--profile", choices=("debug", "release"), default="release")
    p_appimg.add_argument("--version", default="")
    p_appimg.add_argument("--appdir", default="target/AppDir")
    p_appimg.add_argument("--release-dir", default="target/release-assets")
    p_appimg.add_argument("--tools-dir", default="target/tools")
    p_appimg.add_argument("--download-tools", action="store_true", help="Download linuxdeploy and Qt plugin if missing.")
    p_appimg.add_argument("--step-summary", default=None)
    p_appimg.set_defaults(func=cmd_appimage)

    p_sum = sub.add_parser("checksums", help="Generate SHA256SUMS.txt for release assets.")
    p_sum.add_argument("--release-dir", required=True)
    p_sum.set_defaults(func=cmd_checksums)

    p_rep = sub.add_parser("report", help="Generate Markdown release notes and job summary.")
    p_rep.add_argument("--release-dir", required=True)
    p_rep.add_argument("--release-tag", required=True)
    p_rep.add_argument("--prerelease", default="true")
    p_rep.add_argument("--build-number", default="1")
    p_rep.add_argument("--linux-status", default="")
    p_rep.add_argument("--windows-status", default="")
    p_rep.add_argument("--output", required=True)
    p_rep.add_argument("--step-summary", default=None)
    p_rep.set_defaults(func=cmd_report)

    return parser


def main() -> int:
    parser = build_parser()
    args = parser.parse_args()
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())
