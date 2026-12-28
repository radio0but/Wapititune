// SPDX-License-Identifier: AGPL-3.0-only
mod backend;
mod localization;
mod android_backend;
mod cd_backend;
mod smoke_device_fixture;
use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};
fn main() {
    let mut app = QGuiApplication::new();
    backend::qobject::enable_window_alpha();
    backend::qobject::set_wapititune_application_identity();
    backend::qobject::install_wapititune_translations();
    let mut engine = QQmlApplicationEngine::new();
    let loaded=engine.as_mut().is_some_and(|engine|backend::qobject::load_qml_checked(engine,&QUrl::from(
        "qrc:/qt/qml/life/rockdock/desktop/qml/main.qml",
    )));
    if !loaded {
        eprintln!("Wapititune : impossible de charger l’interface Qt. Vérifiez les modules Qt/QML installés.");
        std::process::exit(1);
    }
    if let Some(app) = app.as_mut() {
        let status = app.exec();
        if status != 0 {
            std::process::exit(status)
        }
    }
}
