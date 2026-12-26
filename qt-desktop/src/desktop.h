// SPDX-License-Identifier: AGPL-3.0-only
#pragma once
#include <QCoreApplication>
#include <QGuiApplication>
#include <QClipboard>
#include <QQmlApplicationEngine>
#include <QDesktopServices>
#include <QDBusConnection>
#include <QDBusConnectionInterface>
#include <QDBusMessage>
#include <QDBusPendingCallWatcher>
#include <QDBusPendingReply>
#include <QString>
#include <QStringList>
#include <QUrl>

// Explicit user action only. Rust verifies exactly one existing local file
// and provides its encoded URI and containing directory. No shell command,
// no scan or blocking D-Bus wait. File managers implementing the freedesktop
// interface highlight the selected file; otherwise open its containing folder.
inline bool reveal_local_file(const QString& uri, const QString& directory) {
    const QUrl file(uri), folder(directory);
    if (!file.isLocalFile() || !folder.isLocalFile()) return false;
    auto bus = QDBusConnection::sessionBus();
    if (!bus.isConnected()) return QDesktopServices::openUrl(folder);
    auto request = QDBusMessage::createMethodCall(
        "org.freedesktop.FileManager1", "/org/freedesktop/FileManager1",
        "org.freedesktop.FileManager1", "ShowItems");
    request << QStringList{uri} << QString();
    auto* watcher = new QDBusPendingCallWatcher(bus.asyncCall(request, 1800), QCoreApplication::instance());
    QObject::connect(watcher, &QDBusPendingCallWatcher::finished,
        [folder](QDBusPendingCallWatcher* completed) {
            QDBusPendingReply<> reply = *completed;
            if (reply.isError()) QDesktopServices::openUrl(folder);
            completed->deleteLater();
        });
    return true;
}

// Explicit local copy button only. This never reads clipboard contents.
inline bool copy_location_text(const QString& text) {
    if (text.isEmpty() || text.size() > 8192 || text.contains(QChar::Null)) return false;
    auto* clipboard=QGuiApplication::clipboard();
    if (!clipboard) return false;
    clipboard->setText(text,QClipboard::Clipboard);
    return true;
}
// Smoke harness only: offscreen clipboard belonging to the test process.
// The production UI never reads the user's clipboard.
inline QString test_offscreen_clipboard_text() {
    if (QGuiApplication::platformName() != "offscreen" || qEnvironmentVariableIsEmpty("ROCKDOCK_QT_CAPTURE")) return {};
    auto* clipboard=QGuiApplication::clipboard();
    return clipboard?clipboard->text(QClipboard::Clipboard):QString{};
}

// The embedded qrc root is synchronously loaded. Fail rather than leaving an
// invisible event loop alive if QML has a syntax/module/startup error.
inline bool load_qml_checked(QQmlApplicationEngine& engine, const QUrl& url) {
    engine.load(url);
    return !engine.rootObjects().isEmpty();
}

// Detect a live KDE menu consumer and a menu object actually exported by Qt.
// No changes are made to the desktop's panel or registration service.
inline bool native_menu_host_available() {
    if (qEnvironmentVariableIsSet("KDE_NO_GLOBAL_MENU") ||
        QCoreApplication::testAttribute(Qt::AA_DontUseNativeMenuBar)) return false;
    const auto platform = QGuiApplication::platformName();
    if (platform != "xcb" && !platform.startsWith("wayland")) return false;
    auto bus = QDBusConnection::sessionBus();
    auto* iface = bus.interface();
    return bus.isConnected() && iface &&
        iface->isServiceRegistered("com.canonical.AppMenu.Registrar").value() &&
        iface->isServiceRegistered("org.kde.kappmenuview").value();
}
inline bool native_menu_exported() {
    auto bus = QDBusConnection::sessionBus();
    for (int i=0; i<64; ++i)
        if (bus.objectRegisteredAt(QString("/MenuBar/%1").arg(i))) return true;
    return false;
}
