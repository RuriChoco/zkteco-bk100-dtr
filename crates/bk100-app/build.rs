#[cfg(target_os = "windows")]
use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=src/bridge.rs");
    println!("cargo:rerun-if-changed=cpp/qt_bridge.h");
    println!("cargo:rerun-if-changed=cpp/qt_bridge.cpp");
    println!("cargo:rerun-if-changed=cpp/main_window.h");
    println!("cargo:rerun-if-changed=cpp/main_window.cpp");
    println!("cargo:rerun-if-changed=cpp/dtr_tab.h");
    println!("cargo:rerun-if-changed=cpp/dtr_tab.cpp");
    println!("cargo:rerun-if-changed=cpp/config_tab.h");
    println!("cargo:rerun-if-changed=cpp/config_tab.cpp");
    println!("cargo:rerun-if-changed=cpp/dialogs.h");
    println!("cargo:rerun-if-changed=cpp/dialogs.cpp");
    println!("cargo:rerun-if-env-changed=QT6_DIR");

    let mut build = cxx_build::bridge("src/bridge.rs");
    build
        .file("cpp/qt_bridge.cpp")
        .file("cpp/main_window.cpp")
        .file("cpp/dtr_tab.cpp")
        .file("cpp/config_tab.cpp")
        .file("cpp/dialogs.cpp")
        .include("cpp")
        .std("c++20");

    let qt_libs = collect_qt6_includes(&mut build);
    // Compile the C++ static archive before emitting Qt6 link flags so ld resolves symbols left-to-right.
    build.compile("bk100_qt_bridge");
    emit_qt6_link_flags(qt_libs);
}

struct QtLinkConfig {
    lib_dirs: Vec<PathBuf>,
    libs: Vec<String>,
}

#[cfg(target_os = "windows")]
fn collect_qt6_includes(build: &mut cc::Build) -> QtLinkConfig {
    if let Ok(qt_dir) = env::var("QT6_DIR") {
        let qt_root = PathBuf::from(qt_dir);
        let inc = qt_root.join("include");
        build.include(&inc);
        build.include(inc.join("QtCore"));
        build.include(inc.join("QtGui"));
        build.include(inc.join("QtWidgets"));
        return QtLinkConfig {
            lib_dirs: vec![qt_root.join("lib")],
            libs: vec![
                "Qt6Widgets".to_string(),
                "Qt6Gui".to_string(),
                "Qt6Core".to_string(),
            ],
        };
    }

    if let Some((inc_dir, lib_dir)) = query_qmake6() {
        build.include(&inc_dir);
        build.include(inc_dir.join("QtCore"));
        build.include(inc_dir.join("QtGui"));
        build.include(inc_dir.join("QtWidgets"));
        return QtLinkConfig {
            lib_dirs: vec![lib_dir],
            libs: vec![
                "Qt6Widgets".to_string(),
                "Qt6Gui".to_string(),
                "Qt6Core".to_string(),
            ],
        };
    }

    panic!("Qt6 not found on Windows. Set QT6_DIR or add qmake6 to PATH.");
}

#[cfg(not(target_os = "windows"))]
fn collect_qt6_includes(build: &mut cc::Build) -> QtLinkConfig {
    if let Ok(lib) = pkg_config::Config::new()
        .cargo_metadata(false)
        .probe("Qt6Widgets")
    {
        for inc in &lib.include_paths {
            build.include(inc);
        }
        for define in &lib.defines {
            match &define.1 {
                Some(val) => build.define(&define.0, Some(val.as_str())),
                None => build.define(&define.0, None),
            };
        }
        return QtLinkConfig {
            lib_dirs: lib.link_paths,
            libs: lib.libs,
        };
    }

    if let Some((inc_dir, lib_dir)) = query_qmake6() {
        build.include(&inc_dir);
        build.include(inc_dir.join("QtCore"));
        build.include(inc_dir.join("QtGui"));
        build.include(inc_dir.join("QtWidgets"));
        return QtLinkConfig {
            lib_dirs: vec![lib_dir],
            libs: vec![
                "Qt6Widgets".to_string(),
                "Qt6Gui".to_string(),
                "Qt6Core".to_string(),
            ],
        };
    }

    panic!("Qt6Widgets not found via pkg-config or qmake6.");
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

fn query_qmake6() -> Option<(PathBuf, PathBuf)> {
    let inc_out = Command::new("qmake6")
        .args(["-query", "QT_INSTALL_HEADERS"])
        .output()
        .ok()?;
    let lib_out = Command::new("qmake6")
        .args(["-query", "QT_INSTALL_LIBS"])
        .output()
        .ok()?;
    if !inc_out.status.success() || !lib_out.status.success() {
        return None;
    }
    let inc = PathBuf::from(String::from_utf8_lossy(&inc_out.stdout).trim());
    let lib = PathBuf::from(String::from_utf8_lossy(&lib_out.stdout).trim());
    if inc.is_dir() && lib.is_dir() {
        Some((inc, lib))
    } else {
        None
    }
}
