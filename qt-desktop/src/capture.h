// SPDX-License-Identifier: AGPL-3.0-only
#ifndef WAPITITUNE_CAPTURE_H
#define WAPITITUNE_CAPTURE_H
#include <QGuiApplication>
#include <QImage>
#include <QQuickWindow>
#include <QString>
// Test-only thin capture wrapper. The UI and all library behavior are Rust/QML.
inline bool capture_native_window(const QString& path) {
    for (auto* window : QGuiApplication::topLevelWindows()) {
        if (auto* quick = qobject_cast<QQuickWindow*>(window); quick && quick->isVisible()) {
            const QImage rendered = quick->grabWindow();
            if (!rendered.isNull() && rendered.save(path)) return true;
        }
    }
    return false;
}

// Decode/resize on a dedicated thumbnail worker. Only bounded validated
// local artwork data URLs arrive from Rust; no network or file access here.
#include <QBuffer>
#include <QImageReader>
inline QString thumbnail_uri(const QString& data) {
    if (!data.startsWith("data:image/") || data.size() > 12*1024*1024) return {};
    const auto comma=data.indexOf(',');
    if (comma<0) return {};
    QByteArray bytes=QByteArray::fromBase64(data.mid(comma+1).toLatin1());
    QBuffer input(&bytes); input.open(QIODevice::ReadOnly);
    QImageReader reader(&input);
    auto size=reader.size();
    if (!size.isValid()||size.width()>4096||size.height()>4096) return {};
    const int edge=qMin(size.width(),size.height());
    if(reader.supportsOption(QImageIOHandler::ClipRect)) {
        reader.setClipRect(QRect((size.width()-edge)/2,(size.height()-edge)/2,edge,edge));
        reader.setScaledSize(QSize(144,144));
    }
    QImage image=reader.read();if(image.isNull())return {};
    if(image.width()!=image.height()) {
        const int side=qMin(image.width(),image.height());
        image=image.copy((image.width()-side)/2,(image.height()-side)/2,side,side);
    }
    if(image.size()!=QSize(144,144)) image=image.scaled(144,144,Qt::KeepAspectRatio,Qt::SmoothTransformation);
    QByteArray encoded;QBuffer output(&encoded);output.open(QIODevice::WriteOnly);
    if(!image.save(&output,"PNG"))return {};
    return QString("data:image/png;base64,")+QString::fromLatin1(encoded.toBase64());
}
#include <QCoreApplication>
#include <QMouseEvent>
// Offscreen integration test helper: real Qt pointer events, not a direct
// playlist call. Coordinates are obtained from rendered QML items.
inline bool simulate_native_drag(double x,double y,double dx,double dy) {
    QQuickWindow* window=nullptr;
    for(auto* w:QGuiApplication::topLevelWindows())
        if(auto* q=qobject_cast<QQuickWindow*>(w);q&&q->isVisible()){window=q;break;}
    if(!window)return false;
    auto send=[&](QEvent::Type type,QPointF p,Qt::MouseButton button,Qt::MouseButtons buttons){
        QMouseEvent event(type,p,p,window->mapToGlobal(p.toPoint()),button,buttons,Qt::NoModifier);
        QCoreApplication::sendEvent(window,&event);QCoreApplication::processEvents();
    };
    send(QEvent::MouseButtonPress,{x,y},Qt::LeftButton,Qt::LeftButton);
    for(int i=1;i<=20;++i)send(QEvent::MouseMove,{x+(dx-x)*i/20.0,y+(dy-y)*i/20.0},Qt::NoButton,Qt::LeftButton);
    send(QEvent::MouseButtonRelease,{dx,dy},Qt::LeftButton,Qt::NoButton);
    return true;
}
// Rendered Qt window test input with explicit keyboard modifiers.
inline bool simulate_native_click(double x,double y,int modifiers) {
    QQuickWindow* window=nullptr;
    for(auto* w:QGuiApplication::topLevelWindows())
        if(auto* q=qobject_cast<QQuickWindow*>(w);q&&q->isVisible()){window=q;break;}
    if(!window)return false;
    const QPointF p{x,y};
    const auto mod=modifiers==1?Qt::ShiftModifier:(modifiers==2?Qt::ControlModifier:Qt::NoModifier);
    QMouseEvent press(QEvent::MouseButtonPress,p,p,window->mapToGlobal(p.toPoint()),Qt::LeftButton,Qt::LeftButton,mod);
    QCoreApplication::sendEvent(window,&press);QCoreApplication::processEvents();
    QMouseEvent release(QEvent::MouseButtonRelease,p,p,window->mapToGlobal(p.toPoint()),Qt::LeftButton,Qt::NoButton,mod);
    QCoreApplication::sendEvent(window,&release);QCoreApplication::processEvents();
    return true;
}

// Native Qt key delivery for explicit offscreen regression tests only.
#include <QKeyEvent>
inline bool simulate_native_key(int key,int modifiers,const QString& text){
    QQuickWindow* window=nullptr;
    for(auto* w:QGuiApplication::topLevelWindows())
        if(auto* q=qobject_cast<QQuickWindow*>(w);q&&q->isVisible()){window=q;break;}
    if(!window)return false;
    auto mod=Qt::NoModifier;
    Qt::KeyboardModifiers flags=mod;
    if(modifiers&1)flags|=Qt::ShiftModifier;
    if(modifiers&2)flags|=Qt::ControlModifier;
    QKeyEvent press(QEvent::KeyPress,key,flags,text);
    QCoreApplication::sendEvent(window,&press);QCoreApplication::processEvents();
    QKeyEvent release(QEvent::KeyRelease,key,flags,text);
    QCoreApplication::sendEvent(window,&release);QCoreApplication::processEvents();return true;
}

// Best-effort startup modifier query; some Wayland compositors do not expose
// global modifier state before a window is focused. Explicit CLI/menu available.
inline bool startup_library_modifier_pressed(){
    const auto mods=QGuiApplication::queryKeyboardModifiers()|QGuiApplication::keyboardModifiers();
    return mods.testFlag(Qt::ControlModifier)||mods.testFlag(Qt::ShiftModifier);
}


// A genuine Qt MIME enter/leave/drop sequence, used only by isolated smoke
// tests. No desktop pointer injection and no access to the physical display.
#include <QMimeData>
#include <QDragEnterEvent>
#include <QDragLeaveEvent>
#include <QDropEvent>
#include <QJsonDocument>
#include <QJsonArray>
#include <QUrl>
inline bool simulate_native_url_drop(double x,double y,const QString& payload,bool commit){
    QQuickWindow* window=nullptr;
    for(auto* w:QGuiApplication::topLevelWindows())
        if(auto* q=qobject_cast<QQuickWindow*>(w);q&&q->isVisible()){window=q;break;}
    if(!window)return false;
    const auto parsed=QJsonDocument::fromJson(payload.toUtf8());
    if(!parsed.isArray())return false;
    QList<QUrl> urls;
    for(const auto& value:parsed.array()){
        if(!value.isString())return false;
        urls.append(QUrl(value.toString()));
    }
    if(urls.isEmpty())return false;
    QMimeData data;data.setUrls(urls);
    QDragEnterEvent enter(QPointF(x,y),Qt::CopyAction|Qt::MoveAction,&data,Qt::LeftButton,Qt::NoModifier);
    QCoreApplication::sendEvent(window,&enter);QCoreApplication::processEvents();
    const bool accepted=enter.isAccepted();
    if(!commit||!accepted){
        QDragLeaveEvent leave;QCoreApplication::sendEvent(window,&leave);QCoreApplication::processEvents();return accepted;
    }
    QDropEvent drop(QPointF(x,y),Qt::CopyAction|Qt::MoveAction,&data,Qt::LeftButton,Qt::NoModifier);
    QCoreApplication::sendEvent(window,&drop);QCoreApplication::processEvents();
    return drop.isAccepted()&&drop.dropAction()==Qt::CopyAction;
}

#endif // WAPITITUNE_CAPTURE_H
