// SPDX-License-Identifier: AGPL-3.0-only
use cxx_qt_build::{CxxQtBuilder, QmlModule};
fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("life.rockdock.desktop").qml_file("qml/main.qml").qml_file("qml/GlobalMenuBridge.qml"))
        .qt_module("Network")
        .qt_module("DBus")
        .qt_module("Quick")
        .include_dir("src")
        .files(["src/backend.rs"])
        .build();
}
