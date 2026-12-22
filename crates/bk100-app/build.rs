use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=src/bridge.rs");
    println!("cargo:rerun-if-changed=cpp/qt_bridge.h");
    println!("cargo:rerun-if-changed=cpp/qt_bridge.cpp");
    println!("cargo:rerun-if-changed=cpp/models.h");
    println!("cargo:rerun-if-changed=cpp/models.cpp");
    println!("cargo:rerun-if-changed=cpp/app_controller.h");
    println!("cargo:rerun-if-changed=cpp/app_controller.cpp");
    println!("cargo:rerun-if-changed=qml/qml.qrc");
    println!("cargo:rerun-if-changed=qml/qtquickcontrols2.conf");
    println!("cargo:rerun-if-changed=qml/Bk100/Theme/qmldir");
    println!("cargo:rerun-if-changed=../../assets/appico-256.png");
    println!("cargo:rerun-if-changed=../../assets/appico.ico");
    emit_qml_rerun_watches(Path::new("qml"));
    println!("cargo:rerun-if-env-changed=QT6_DIR");
    println!("cargo:rerun-if-env-changed=QT_ROOT_DIR");
    println!("cargo:rerun-if-env-changed=Qt6_DIR");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let qt_cfg = discover_qt6();

    let moc = find_qt_tool("moc");
    let rcc = find_qt_tool("rcc");

    let moc_models = out_dir.join("moc_models.cpp");
    let moc_controller = out_dir.join("moc_app_controller.cpp");
    let qrc_cpp = out_dir.join("qrc_bk100_qml.cpp");
    let icon_qrc_cpp = out_dir.join("qrc_bk100_icon.cpp");

    run_moc(&moc, &qt_cfg.include_paths, Path::new("cpp/models.h"), &moc_models);
    run_moc(
        &moc,
        &qt_cfg.include_paths,
        Path::new("cpp/app_controller.h"),
        &moc_controller,
    );
    run_rcc(&rcc, "bk100_qml", Path::new("qml/qml.qrc"), &qrc_cpp);
    compile_embedded_app_icon(&rcc, &out_dir, &icon_qrc_cpp);

    let mut build = cxx_build::bridge("src/bridge.rs");
    build
        .file("cpp/qt_bridge.cpp")
        .file("cpp/models.cpp")
        .file("cpp/app_controller.cpp")
        .file(&moc_models)
        .file(&moc_controller)
        .file(&qrc_cpp)
        .file(&icon_qrc_cpp)
        .include("cpp")
        .std("c++20");

    // Qt 6 headers on MSVC require /Zc:__cplusplus so __cplusplus reports C++20 instead of 199711L.
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        build.flag("/Zc:__cplusplus");
        build.flag("/permissive-");
    } else if build.get_compiler().is_like_gnu() {
        // Generated cxx::Vec<T>::Vec() passes uninitialized `this` to a const* Rust init stub, triggering a GCC false positive.
        build.flag("-Wno-maybe-uninitialized");
    }

    for inc in &qt_cfg.include_paths {
        build.include(inc);
    }
    for (key, val) in &qt_cfg.defines {
        match val {
            Some(v) => build.define(key, Some(v.as_str())),
            None => build.define(key, None),
        };
    }

    // Compile the C++ static archive before emitting Qt6 link flags so ld resolves symbols left-to-right.
    build.compile("bk100_qt_bridge");
    emit_qt6_link_flags(qt_cfg);

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_windows_resources(&out_dir);
    }
}

fn emit_qml_rerun_watches(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            emit_qml_rerun_watches(&path);
        } else if path.extension().and_then(|s| s.to_str()) == Some("qml") {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
}

struct QtLinkConfig {
    include_paths: Vec<PathBuf>,
    defines: Vec<(String, Option<String>)>,
    lib_dirs: Vec<PathBuf>,
    libs: Vec<String>,
}

fn qt_env_root() -> Option<PathBuf> {
    for key in ["QT6_DIR", "QT_ROOT_DIR", "Qt6_DIR"] {
        if let Ok(val) = env::var(key) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                let path = PathBuf::from(trimmed);
                if path.is_dir() {
                    return Some(path);
                }
            }
        }
    }
    None
}

fn qt_config_from_dirs(inc_dir: PathBuf, lib_dir: PathBuf) -> QtLinkConfig {
    // Qt 6 headers live under include/QtCore (no "6"), while libraries are named Qt6Core.
    let header_dirs = [
        "QtCore",
        "QtGui",
        "QtWidgets",
        "QtQml",
        "QtQmlIntegration",
        "QtNetwork",
        "QtQuick",
        "QtOpenGL",
        "QtQuickControls2",
    ];
    let libs = [
        "Qt6Core",
        "Qt6Gui",
        "Qt6Widgets",
        "Qt6Qml",
        "Qt6Quick",
        "Qt6QuickControls2",
    ];
    let defines = [
        "QT_CORE_LIB",
        "QT_GUI_LIB",
        "QT_WIDGETS_LIB",
        "QT_QML_LIB",
        "QT_QUICK_LIB",
        "QT_QUICKCONTROLS2_LIB",
    ];

    let mut include_paths = vec![inc_dir.clone()];
    for sub in &header_dirs {
        let dir = inc_dir.join(sub);
        if dir.is_dir() {
            include_paths.push(dir);
        }
    }

    QtLinkConfig {
        include_paths,
        defines: defines.iter().map(|d| ((*d).to_string(), None)).collect(),
        lib_dirs: vec![lib_dir],
        libs: libs.iter().map(|s| (*s).to_string()).collect(),
    }
}

fn discover_qt6() -> QtLinkConfig {
    if let Some(qt_root) = qt_env_root() {
        let inc = qt_root.join("include");
        let lib = qt_root.join("lib");
        if inc.is_dir() && lib.is_dir() {
            return qt_config_from_dirs(inc, lib);
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let modules = [
            "Qt6Core",
            "Qt6Gui",
            "Qt6Widgets",
            "Qt6Qml",
            "Qt6Quick",
            "Qt6QuickControls2",
        ];
        let mut include_paths = Vec::new();
        let mut defines = Vec::new();
        let mut lib_dirs = Vec::new();
        let mut libs = Vec::new();
        let mut all_ok = true;

        for module in &modules {
            match pkg_config::Config::new().cargo_metadata(false).probe(module) {
                Ok(lib) => {
                    for p in lib.include_paths {
                        if !include_paths.contains(&p) {
                            include_paths.push(p);
                        }
                    }
                    for d in lib.defines {
                        if !defines.contains(&d) {
                            defines.push(d);
                        }
                    }
                    for lp in lib.link_paths {
                        if !lib_dirs.contains(&lp) {
                            lib_dirs.push(lp);
                        }
                    }
                    for l in lib.libs {
                        if !libs.contains(&l) {
                            libs.push(l);
                        }
                    }
                }
                Err(_) => {
                    all_ok = false;
                    break;
                }
            }
        }

        if all_ok {
            return QtLinkConfig {
                include_paths,
                defines,
                lib_dirs,
                libs,
            };
        }
    }

    if let Some((inc_dir, lib_dir)) = query_qmake6_dirs() {
        return qt_config_from_dirs(inc_dir, lib_dir);
    }

    panic!("Qt6 QML modules (Qt6Core, Qt6Gui, Qt6Qml, Qt6Quick, Qt6QuickControls2) not found.");
}

fn find_qt_tool(tool: &str) -> PathBuf {
    let exe_name = if cfg!(target_os = "windows") {
        format!("{tool}.exe")
    } else {
        tool.to_string()
    };

    if let Some(qt_root) = qt_env_root() {
        for sub in ["libexec", "bin"] {
            let candidate = qt_root.join(sub).join(&exe_name);
            if candidate.is_file() {
                return candidate;
            }
        }
    }

    for prop in ["QT_INSTALL_LIBEXECS", "QT_INSTALL_BINS"] {
        if let Some(dir) = query_qmake6_var(prop) {
            let candidate = dir.join(&exe_name);
            if candidate.is_file() {
                return candidate;
            }
        }
    }

    PathBuf::from(exe_name)
}

fn run_moc(moc: &Path, include_paths: &[PathBuf], header: &Path, output: &Path) {
    let mut cmd = Command::new(moc);
    cmd.arg("-Icpp");
    for inc in include_paths {
        cmd.arg(format!("-I{}", inc.display()));
    }
    cmd.arg(header).arg("-o").arg(output);
    let status = cmd
        .status()
        .unwrap_or_else(|e| panic!("Failed to run moc ({}): {e}", moc.display()));
    assert!(
        status.success(),
        "moc failed on {} with status {status}",
        header.display()
    );
}

fn run_rcc(rcc: &Path, name: &str, qrc: &Path, output: &Path) {
    let status = Command::new(rcc)
        .args(["--name", name])
        .arg(qrc)
        .arg("-o")
        .arg(output)
        .status()
        .unwrap_or_else(|e| panic!("Failed to run rcc ({}): {e}", rcc.display()));
    assert!(
        status.success(),
        "rcc failed on {} with status {status}",
        qrc.display()
    );
}

fn compile_embedded_app_icon(rcc: &Path, out_dir: &Path, output: &Path) {
    let icon_src = Path::new("../../assets/appico-256.png");
    let staged_png = out_dir.join("appico-256.png");
    std::fs::copy(icon_src, &staged_png).unwrap_or_else(|e| {
        panic!(
            "Failed to stage app icon {} -> {}: {e}",
            icon_src.display(),
            staged_png.display()
        )
    });
    let icon_qrc = out_dir.join("bk100_icon.qrc");
    let qrc_xml = "<RCC>\n    <qresource prefix=\"/bk100/icons\">\n        <file>appico-256.png</file>\n    </qresource>\n</RCC>\n";
    std::fs::write(&icon_qrc, qrc_xml).expect("Failed to write generated bk100_icon.qrc");
    run_rcc(rcc, "bk100_icon", &icon_qrc, output);
}

fn embed_windows_resources(out_dir: &Path) {
    let ico_src = Path::new("../../assets/appico.ico");
    let staged_ico = out_dir.join("appico.ico");
    std::fs::copy(ico_src, &staged_ico).unwrap_or_else(|e| {
        panic!(
            "Failed to stage Windows icon {} -> {}: {e}",
            ico_src.display(),
            staged_ico.display()
        )
    });

    let ver_major = env::var("CARGO_PKG_VERSION_MAJOR").unwrap_or_else(|_| "0".to_string());
    let ver_minor = env::var("CARGO_PKG_VERSION_MINOR").unwrap_or_else(|_| "1".to_string());
    let ver_patch = env::var("CARGO_PKG_VERSION_PATCH").unwrap_or_else(|_| "0".to_string());
    let ver_str = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_string());

    let manifest_path = out_dir.join("bk100_app.manifest");
    let manifest_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity
    version="{ver_major}.{ver_minor}.{ver_patch}.0"
    processorArchitecture="*"
    name="ph.gov.dpwh.rix.bk100dtr"
    type="win32"/>
  <description>ZKTeco BK100Pro DTR Utility for DPWH Region IX</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}}"/>
    </application>
  </compatibility>
</assembly>
"#
    );
    std::fs::write(&manifest_path, manifest_xml).expect("Failed to write bk100_app.manifest");

    // Pure numeric VERSIONINFO flags avoid requiring winver.h on rc.exe or windres.
    let rc_path = out_dir.join("bk100_app.rc");
    let rc_src = format!(
        r#"1 ICON "appico.ico"
1 24 "bk100_app.manifest"

1 VERSIONINFO
FILEVERSION {ver_major},{ver_minor},{ver_patch},0
PRODUCTVERSION {ver_major},{ver_minor},{ver_patch},0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "DPWH Region IX (1st DEO)\0"
      VALUE "FileDescription", "ZKTeco BK100Pro DTR Utility\0"
      VALUE "FileVersion", "{ver_str}.0\0"
      VALUE "InternalName", "bk100-app\0"
      VALUE "LegalCopyright", "GPL-3.0-or-later (Mizumo-prjkt & RuriChoco)\0"
      VALUE "OriginalFilename", "bk100-app.exe\0"
      VALUE "ProductName", "ZKTeco BK100Pro for DPWH R-IX\0"
      VALUE "ProductVersion", "{ver_str}\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#
    );
    std::fs::write(&rc_path, rc_src).expect("Failed to write bk100_app.rc");

    let is_msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    if is_msvc {
        let res_path = out_dir.join("bk100_app.res");
        let status = Command::new("rc.exe")
            .current_dir(out_dir)
            .args(["/nologo", "/fo"])
            .arg(&res_path)
            .arg(&rc_path)
            .status()
            .expect("Failed to run rc.exe to embed Windows resources");
        assert!(status.success(), "rc.exe failed with status {status}");
        println!("cargo:rustc-link-arg-bins={}", res_path.display());
    } else {
        let obj_path = out_dir.join("bk100_app_res.o");
        let status = Command::new("windres")
            .current_dir(out_dir)
            .arg(&rc_path)
            .arg("-O")
            .arg("coff")
            .arg("-o")
            .arg(&obj_path)
            .status()
            .expect("Failed to run windres to embed Windows resources");
        assert!(status.success(), "windres failed with status {status}");
        println!("cargo:rustc-link-arg-bins={}", obj_path.display());
    }
}

fn emit_qt6_link_flags(cfg: QtLinkConfig) {
    for dir in cfg.lib_dirs {
        println!("cargo:rustc-link-search=native={}", dir.display());
    }
    for lib in cfg.libs {
        #[cfg(target_os = "windows")]
        println!("cargo:rustc-link-lib={lib}");
        #[cfg(not(target_os = "windows"))]
        println!("cargo:rustc-link-lib=dylib={lib}");
    }
}

fn query_qmake6_var(var: &str) -> Option<PathBuf> {
    for bin in ["qmake6", "qmake"] {
        let Ok(out) = Command::new(bin).args(["-query", var]).output() else {
            continue;
        };
        if !out.status.success() {
            continue;
        }
        let path = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
        if path.exists() {
            return Some(path);
        }
    }
    None
}

fn query_qmake6_dirs() -> Option<(PathBuf, PathBuf)> {
    let inc = query_qmake6_var("QT_INSTALL_HEADERS")?;
    let lib = query_qmake6_var("QT_INSTALL_LIBS")?;
    if inc.is_dir() && lib.is_dir() {
        Some((inc, lib))
    } else {
        None
    }
}
