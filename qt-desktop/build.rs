// SPDX-License-Identifier: AGPL-3.0-only
use cxx_qt_build::{CxxQtBuilder, QmlModule};
fn main() {
    // Compile the versioned Qt Linguist source into an embedded resource.
    let translations=std::path::Path::new("translations");
    println!("cargo:rerun-if-changed={}",translations.display());
    println!("cargo:rerun-if-env-changed=LRELEASE");
    let out=std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let qrc=out.join("wapititune_i18n.qrc");
    let candidates=if let Some(p)=std::env::var_os("LRELEASE"){vec![std::path::PathBuf::from(p)]}else{
        let mut paths=vec![];
        if let Ok(output)=std::process::Command::new(std::env::var_os("QMAKE").unwrap_or_else(||"qmake6".into())).args(["-query","QT_HOST_BINS"]).output(){
            if output.status.success(){paths.push(std::path::PathBuf::from(String::from_utf8_lossy(&output.stdout).trim()).join("lrelease"));}
        }
        paths.extend(["lrelease6","lrelease-qt6","lrelease"].into_iter().map(std::path::PathBuf::from));paths
    };
    let mut sources:Vec<_>=std::fs::read_dir(translations).expect("translations directory").flatten().map(|e|e.path())
        .filter(|p|p.extension().is_some_and(|e|e=="ts")&&p.file_stem().and_then(|s|s.to_str()).is_some_and(|s|s.strip_prefix("wapititune_").is_some_and(|code|!code.is_empty()&&code.len()<=16&&code.bytes().all(|b|b.is_ascii_alphabetic()||b==b'_')))).collect();
    sources.sort();
    assert!(sources.iter().any(|p|p.file_name().is_some_and(|n|n=="wapititune_en.ts")),"English translation catalog missing");
    let mut qrc_data=String::from("<RCC><qresource prefix=\"/wapititune/i18n\">");
    for ts in sources {
        let name=format!("{}.qm",ts.file_stem().unwrap().to_string_lossy());
        let qm=out.join(&name);
        let compiled=candidates.iter().any(|p|std::process::Command::new(p).arg(&ts).arg("-qm").arg(&qm).status().is_ok_and(|s|s.success()));
        assert!(compiled,"Qt Linguist lrelease is required; set LRELEASE to its absolute path");
        qrc_data.push_str(&format!("<file alias=\"{name}\">{name}</file>"));
    }
    qrc_data.push_str("</qresource></RCC>");
    std::fs::write(&qrc,qrc_data).expect("write translations resource");

    // Optional KDE compositor integration. Other desktop environments can
    // build without KF6 and get the harmless palette-aware outline fallback.
    // Explicit WAPITITUNE_KDE_SHADOW=0 disables this on any distro.
    println!("cargo:rerun-if-env-changed=WAPITITUNE_KDE_SHADOW");
    println!("cargo:rerun-if-changed=assets/wapititune.svg");
    println!("cargo:rerun-if-changed=assets/icons");
    println!("cargo:rerun-if-changed=assets/wapititune.qrc");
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
        .qrc(qrc)
        .include_dir("src")
        .files(["src/backend.rs","src/android_backend.rs","src/cd_backend.rs"]);
    let builder=if native_shadow{
        println!("cargo:rustc-link-lib=KF6WindowSystem");
        // Extend the C++ compilation only with the optional public header.
        unsafe{builder.cc_builder(|cc|{cc.include(kde_include).define("WAPITITUNE_KDE_SHADOW",None);})}
    }else{builder};
    builder.build();
}
