// SPDX-License-Identifier: AGPL-3.0-only
#ifndef WAPITITUNE_DESKTOP_H
#define WAPITITUNE_DESKTOP_H
#include <QCoreApplication>
#include <QTranslator>
#include <QLocale>
#include <QSettings>
#include <QLibraryInfo>
#include <QDir>
#include <QJsonArray>
#include <QJsonObject>
#include <QJsonDocument>
#include <QGuiApplication>
#include <QQuickWindow>
#include <QIcon>
#include <QPlatformSurfaceEvent>
#include <cmath>
#include <algorithm>
#ifdef WAPITITUNE_KDE_SHADOW
#include <KWindowShadow>
#endif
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
#include "mpris.h"
#include "wapitivisual.h"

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
// Request an alpha surface before any QQuickWindow is constructed. The
// compositor handles the transparent corners; no shape masks or manual
// window positioning are required, and resize hit targets remain intact.
// Wayland app-id must match the installed freedesktop desktop-entry
// basename. The resource icon supplies the Qt/Awayland fallback too.
inline void set_wapititune_application_identity(){
    QCoreApplication::setApplicationName("Wapititune");
    QGuiApplication::setApplicationDisplayName("Wapititune");
    QGuiApplication::setDesktopFileName("io.github.radio0but.Wapititune");
    QGuiApplication::setWindowIcon(QIcon(":/wapititune/icons/app.svg"));
}
// Language selection affects presentation only, never library records or protocol keys.
inline QStringList available_ui_languages(){
    QStringList result{"fr"};
    for(const auto& file:QDir(":/wapititune/i18n").entryList({"wapititune_*.qm"},QDir::Files)){
        const auto code=file.mid(11,file.size()-14);
        if(!code.isEmpty()&&!result.contains(code))result.append(code);
    }
    return result;
}
inline QString ui_languages_json(){
    QJsonArray list{QJsonObject{{"key","system"},{"label",QCoreApplication::translate("WapitituneUI","Langue du système")}}};
    for(const auto& code:available_ui_languages()){
        const QLocale locale(code);
        auto label=locale.nativeLanguageName();
        if(label.isEmpty())label=code;
        // Distinguish regional catalogs where explicitly provided.
        if(code.contains('_')&&!locale.nativeTerritoryName().isEmpty())
            label+=" ("+locale.nativeTerritoryName()+")";
        list.append(QJsonObject{{"key",code},{"label",label}});
    }
    return QString::fromUtf8(QJsonDocument(list).toJson(QJsonDocument::Compact));
}
inline QString ui_language_preference(){
    QSettings settings("Wapititune","Wapititune");
    const auto value=settings.value("interface/language","system").toString();
    return available_ui_languages().contains(value)?value:QString("system");
}
inline bool save_ui_language_preference(const QString& language){
    if(language!="system"&&!available_ui_languages().contains(language))return false;
    QSettings settings("Wapititune","Wapititune");
    settings.setValue("interface/language",language);settings.sync();
    return settings.status()==QSettings::NoError;
}
inline QString pick_ui_language(){
    QString language=ui_language_preference();
    if(language!="system")return language;
    const auto available=available_ui_languages();
    for(auto code:QLocale::system().uiLanguages()){
        code.replace('-','_');
        if(available.contains(code))return code;
        const auto base=code.section('_',0,0).toLower();
        if(available.contains(base))return base;
    }
    return "en";
}
// Translate only a presentation message, never a persisted data value.
inline QString translate_ui_status(const QString& source){
    const auto bytes=source.toUtf8();
    return QCoreApplication::translate("WapitituneStatus",bytes.constData());
}
inline QString current_ui_language(){
    // Cache the language used by this process, not a pending next-launch preference.
    static const QString language=pick_ui_language();
    return language;
}
inline void install_wapititune_translations(){
    const auto language=current_ui_language();
    static QTranslator appTranslations, qtTranslations;
    if(language!="fr"&&appTranslations.load(":/wapititune/i18n/wapititune_"+language+".qm"))
        QCoreApplication::installTranslator(&appTranslations);
    if(qtTranslations.load(QLocale(language),"qtbase","_",QLibraryInfo::path(QLibraryInfo::TranslationsPath)))
        QCoreApplication::installTranslator(&qtTranslations);
}
inline void enable_window_alpha(){QQuickWindow::setDefaultAlphaBuffer(true);}

// Native optional KDE/Wayland/X11 compositor shadow, outside the window
// surface (so it cannot consume layout space or intercept mouse input).
#ifdef WAPITITUNE_KDE_SHADOW
class WapitituneNativeShadow final : public QObject {
    QWindow* target;
    KWindowShadow* shadow;
    static constexpr int pad=14, radius=8, extent=pad+radius;
    static KWindowShadowTile::Ptr makeTile(bool corner,int flipX,int flipY,bool vertical){
        const int w=corner||vertical?extent:1;
        const int h=corner||!vertical?extent:1;
        QImage image(w,h,QImage::Format_ARGB32_Premultiplied);image.fill(Qt::transparent);
        for(int y=0;y<h;++y)for(int x=0;x<w;++x){
            const double px=flipX? w-1-x:x, py=flipY?h-1-y:y;
            const double distance=corner?std::max(0.0,std::hypot(extent-0.5-px,extent-0.5-py)-radius)
                :std::max(0.0,pad-0.5-(vertical?px:py));
            const int alpha=int(108.0*std::exp(-distance*distance/(2*5.0*5.0)));
            image.setPixelColor(x,y,QColor(0,0,0,alpha));
        }
        auto tile=KWindowShadowTile::Ptr::create();tile->setImage(image);return tile;
    }
public:
    explicit WapitituneNativeShadow(QWindow* w):QObject(w),target(w),shadow(new KWindowShadow(this)){
        setObjectName("WapitituneNativeShadow");
        shadow->setWindow(target);
        shadow->setPadding(QMargins(pad,pad,pad,pad));
        shadow->setTopLeftTile(makeTile(true,0,0,false));
        shadow->setTopRightTile(makeTile(true,1,0,false));
        shadow->setBottomLeftTile(makeTile(true,0,1,false));
        shadow->setBottomRightTile(makeTile(true,1,1,false));
        shadow->setTopTile(makeTile(false,0,0,false));
        shadow->setBottomTile(makeTile(false,0,1,false));
        shadow->setLeftTile(makeTile(false,0,0,true));
        shadow->setRightTile(makeTile(false,1,0,true));
        target->installEventFilter(this);
    }
    bool update(){
        const bool normal=target->isVisible()&&target->visibility()==QWindow::Windowed;
        if(!normal){if(shadow->isCreated())shadow->destroy();return false;}
        return shadow->isCreated()||shadow->create();
    }
protected:
    bool eventFilter(QObject* watched,QEvent* event) override{
        if(watched==target&&event->type()==QEvent::PlatformSurface){
            auto *e=static_cast<QPlatformSurfaceEvent*>(event);
            if(e->surfaceEventType()==QPlatformSurfaceEvent::SurfaceAboutToBeDestroyed&&shadow->isCreated())shadow->destroy();
        }
        return QObject::eventFilter(watched,event);
    }
};
#endif
inline bool refresh_native_shadow(){
#ifdef WAPITITUNE_KDE_SHADOW
    for(auto* window:QGuiApplication::topLevelWindows()){
        if(!qobject_cast<QQuickWindow*>(window)||!window->title().startsWith("Wapititune"))continue;
        // No private Qt ABI, no manually enlarged transparent hitbox. A
        // compositor without the KDE protocol simply returns false.
        auto* holder=window->findChild<QObject*>("WapitituneNativeShadow",Qt::FindDirectChildrenOnly);
        auto* manager=holder?static_cast<WapitituneNativeShadow*>(holder):new WapitituneNativeShadow(window);
        return manager->update();
    }
#endif
    return false;
}

inline bool load_qml_checked(QQmlApplicationEngine& engine, const QUrl& url) {
    engine.load(url);
    if(engine.rootObjects().isEmpty())return false;
    install_wapititune_mpris(engine.rootObjects().first());
    install_wapitivisual(engine.rootObjects().first());
    return true;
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

#endif // WAPITITUNE_DESKTOP_H
