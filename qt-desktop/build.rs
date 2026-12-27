// SPDX-License-Identifier: AGPL-3.0-only
use cxx_qt_build::{CxxQtBuilder, QmlModule};
fn main() {
    // Optional KDE compositor integration. Other desktop environments can
    // build without KF6 and get the harmless palette-aware outline fallback.
    // Explicit WAPITITUNE_KDE_SHADOW=0 disables this on any distro.
    println!("cargo:rerun-if-env-changed=WAPITITUNE_KDE_SHADOW");
    println!("cargo:rerun-if-changed=assets/wapititune.svg");
    println!("cargo:rerun-if-changed=src/mpris.h");
    println!("cargo:rerun-if-changed=src/wapitivisual.h");
    println!("cargo:rerun-if-changed=assets/shaders/wapitivisual.frag.qsb");
    let kde_include=std::path::Path::new("/usr/include/KF6/KWindowSystem");
    let kde_lib= ["/usr/lib/libKF6WindowSystem.so","/usr/lib64/libKF6WindowSystem.so","/usr/lib/x86_64-linux-gnu/libKF6WindowSystem.so"]
        .iter().any(|p|std::path::Path::new(p).is_file());
    let native_shadow=std::env::var("WAPITITUNE_KDE_SHADOW").as_deref()!=Ok("0")&&kde_include.join("KWindowShadow").is_file()&&kde_lib;
    let builder=CxxQtBuilder::new_qml_module(QmlModule::new("life.rockdock.desktop").qml_file("qml/main.qml").qml_file("qml/GlobalMenuBridge.qml").qml_file("qml/AndroidSync.qml").qml_file("qml/CdImport.qml").qml_file("qml/WapitiVisual.qml").qml_file("qml/WapitiFlow.qml").qml_file("qml/SmartMixMosaic.qml"))
        .qt_module("Network")
        .qt_module("DBus")
        .qt_module("Quick")
        .qt_module("Multimedia")
        .qrc("assets/wapititune.qrc")
        .include_dir("src")
        .files(["src/backend.rs","src/android_backend.rs","src/cd_backend.rs"]);
    let builder=if native_shadow{
        println!("cargo:rustc-link-lib=KF6WindowSystem");
        // Extend the C++ compilation only with the optional public header.
        unsafe{builder.cc_builder(|cc|{cc.include(kde_include).define("WAPITITUNE_KDE_SHADOW",None);})}
    }else{builder};
    builder.build();
}
