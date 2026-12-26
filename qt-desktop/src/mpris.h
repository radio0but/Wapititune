// SPDX-License-Identifier: AGPL-3.0-only
#ifndef WAPITITUNE_MPRIS_H
#define WAPITITUNE_MPRIS_H
#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusObjectPath>
#include <QDBusVariant>
#include <QDBusVirtualObject>
#include <QJsonDocument>
#include <QJsonObject>
#include <QMetaObject>
#include <QPointer>
#include <QQuickWindow>
#include <QTimer>
#include <QGuiApplication>
#include <QCoreApplication>
#include <algorithm>
#include <cmath>

// MPRIS v2.2: local session-bus facade only. QML owns the sole player and
// decides which of its existing actions is available; this object never
// loads a source, exposes a local path, or starts playback itself.
class WapitituneMpris final : public QDBusVirtualObject {
    inline static const QString path = "/org/mpris/MediaPlayer2";
    inline static const QString rootInterface = "org.mpris.MediaPlayer2";
    inline static const QString playerInterface = "org.mpris.MediaPlayer2.Player";
    inline static const QString properties = "org.freedesktop.DBus.Properties";
    inline static const QString noTrack = "/org/mpris/MediaPlayer2/TrackList/NoTrack";
    QPointer<QObject> root;
    QDBusConnection bus;
    QString name;
    QTimer timer;
    QVariantMap last;
    qint64 lastSeekSerial = -1;

    QJsonObject snapshot() const {
        if (!root) return {};
        const auto text=root->property("mprisStateJson").toString();
        if (text.size()>32768) return {};
        return QJsonDocument::fromJson(text.toUtf8()).object();
    }
    static qint64 number(const QJsonObject& s,const QString& k) {
        const double n=s.value(k).toDouble(0);
        // Inputs are milliseconds/serials from the app, not arbitrary D-Bus
        // doubles. Bound before integer/microsecond conversion.
        return std::isfinite(n)?qint64(std::clamp(n,0.0,9007199254740.0)):0;
    }
    static QString safeText(const QJsonObject& s,const QString& k){
        return s.value(k).toString().left(1024);
    }
    static QString trackId(const QJsonObject& s){
        return s.value("loaded").toBool()?
            "/life/rockdock/Wapititune/Track/"+QString::number(number(s,"epoch")):noTrack;
    }
    static QVariantMap metadata(const QJsonObject& s){
        if (!s.value("loaded").toBool()) return {};
        QVariantMap out{{"mpris:trackid",QVariant::fromValue(QDBusObjectPath(trackId(s)))}};
        if(number(s,"durationMs")>0)out["mpris:length"]=number(s,"durationMs")*1000;
        if(auto title=safeText(s,"title");!title.isEmpty())out["xesam:title"]=title;
        if(auto artist=safeText(s,"artist");!artist.isEmpty())out["xesam:artist"]=QStringList{artist};
        if(auto album=safeText(s,"album");!album.isEmpty())out["xesam:album"]=album;
        return out;
    }
    QVariantMap rootProps() const {
        return {{"CanQuit",false},{"CanRaise",qobject_cast<QWindow*>(root.data())!=nullptr},
            {"CanSetFullscreen",false},{"Fullscreen",false},{"HasTrackList",false},
            {"Identity",QString("Wapititune")},{"DesktopEntry",QString("io.github.radio0but.Wapititune")},
            {"SupportedUriSchemes",QStringList{}},{"SupportedMimeTypes",QStringList{}}};
    }
    static QVariantMap playerProps(const QJsonObject& s){
        auto state=s.value("status").toString();
        if(state!="Playing"&&state!="Paused")state="Stopped";
        auto loop=s.value("loop").toString();
        if(loop!="Track"&&loop!="Playlist")loop="None";
        const bool loaded=s.value("loaded").toBool();
        const double volume=s.value("volume").toDouble(0.65);
        return {{"PlaybackStatus",state},{"LoopStatus",loop},{"Shuffle",s.value("shuffle").toBool()},
            {"Rate",1.0},{"MinimumRate",1.0},{"MaximumRate",1.0},
            {"Volume",std::isfinite(volume)?std::clamp(volume,0.0,1.0):0.65},
            {"Metadata",metadata(s)},{"Position",(loaded?number(s,"positionMs"):0)*1000},
            {"CanGoNext",loaded&&s.value("canNext").toBool()},
            {"CanGoPrevious",loaded&&s.value("canPrevious").toBool()},
            {"CanPlay",loaded&&s.value("canPlay").toBool()},{"CanPause",loaded&&s.value("canPause").toBool()},
            {"CanSeek",loaded&&s.value("canSeek").toBool()},{"CanControl",true}};
    }
    bool action(const QString& key,const QVariant& value={}){
        if(!root)return false;
        QVariant result;
        // QML JS functions expose QVariant arguments/return values; keys are
        // chosen from a local allowlist, never arbitrary remote method names.
        const bool ok=QMetaObject::invokeMethod(root,"mprisAction",Qt::DirectConnection,
            Q_RETURN_ARG(QVariant,result),Q_ARG(QVariant,QVariant(key)),Q_ARG(QVariant,value));
        return ok&&result.toBool();
    }
    static bool reply(const QDBusConnection& c,const QDBusMessage& m,const QVariantList& args={}){
        if(m.isReplyRequired())c.send(m.createReply(args));return true;
    }
    static bool error(const QDBusConnection& c,const QDBusMessage& m,const QString& key,const QString& text){
        if(m.isReplyRequired())c.send(m.createErrorReply("org.freedesktop.DBus.Error."+key,text));return true;
    }
    void update(){
        const auto s=snapshot();
        auto now=playerProps(s);now.remove("Position");now.remove("CanControl");
        QVariantMap changed;
        for(auto it=now.cbegin();it!=now.cend();++it)if(last.value(it.key())!=it.value())changed.insert(it.key(),it.value());
        if(!changed.isEmpty()){
            auto signal=QDBusMessage::createSignal(path,properties,"PropertiesChanged");
            signal<<playerInterface<<changed<<QStringList{};bus.send(signal);
        }
        last=now;
        const auto serial=number(s,"seekSerial");
        if(lastSeekSerial>=0&&serial!=lastSeekSerial&&s.value("loaded").toBool()){
            auto signal=QDBusMessage::createSignal(path,playerInterface,"Seeked");
            signal<<(number(s,"positionMs")*1000);bus.send(signal);
        }
        lastSeekSerial=serial;
    }
public:
    explicit WapitituneMpris(QObject* object,QDBusConnection connection)
        :QDBusVirtualObject(object),root(object),bus(connection){}
    bool start(){
        if(!bus.isConnected()||!root||!bus.registerVirtualObject(path,this,QDBusConnection::SingleNode))return false;
        const QString primary="org.mpris.MediaPlayer2.Wapititune";
        if(bus.registerService(primary))name=primary;
        else{
            const QString instance=primary+".instance"+QString::number(QCoreApplication::applicationPid());
            if(bus.registerService(instance))name=instance;
        }
        if(name.isEmpty()){bus.unregisterObject(path);return false;}
        last=playerProps(snapshot());last.remove("Position");last.remove("CanControl");
        lastSeekSerial=number(snapshot(),"seekSerial");
        timer.setInterval(200);QObject::connect(&timer,&QTimer::timeout,this,[this]{update();});timer.start();
        return true;
    }
    ~WapitituneMpris() override{
        timer.stop();
        if(!name.isEmpty()){bus.unregisterObject(path);bus.unregisterService(name);}
    }
    QString introspect(const QString& requested)const override{
        if(requested!=path)return {};
        return QStringLiteral(R"XML(
<interface name="org.mpris.MediaPlayer2">
 <method name="Raise"/><method name="Quit"/>
 <property name="CanQuit" type="b" access="read"/>
 <property name="CanRaise" type="b" access="read"/>
 <property name="CanSetFullscreen" type="b" access="read"/>
 <property name="Fullscreen" type="b" access="readwrite"/>
 <property name="HasTrackList" type="b" access="read"/>
 <property name="Identity" type="s" access="read"/>
 <property name="DesktopEntry" type="s" access="read"/>
 <property name="SupportedUriSchemes" type="as" access="read"/>
 <property name="SupportedMimeTypes" type="as" access="read"/>
</interface>
<interface name="org.mpris.MediaPlayer2.Player">
 <method name="Next"/><method name="Previous"/><method name="Pause"/><method name="PlayPause"/><method name="Stop"/><method name="Play"/>
 <method name="Seek"><arg direction="in" name="Offset" type="x"/></method>
 <method name="SetPosition"><arg direction="in" name="TrackId" type="o"/><arg direction="in" name="Position" type="x"/></method>
 <method name="OpenUri"><arg direction="in" name="Uri" type="s"/></method>
 <signal name="Seeked"><arg name="Position" type="x"/></signal>
 <property name="PlaybackStatus" type="s" access="read"/>
 <property name="LoopStatus" type="s" access="readwrite"/>
 <property name="Rate" type="d" access="readwrite"/>
 <property name="Shuffle" type="b" access="readwrite"/>
 <property name="Metadata" type="a{sv}" access="read"/>
 <property name="Volume" type="d" access="readwrite"/>
 <property name="Position" type="x" access="read"><annotation name="org.freedesktop.DBus.Property.EmitsChangedSignal" value="false"/></property>
 <property name="MinimumRate" type="d" access="read"/>
 <property name="MaximumRate" type="d" access="read"/>
 <property name="CanGoNext" type="b" access="read"/>
 <property name="CanGoPrevious" type="b" access="read"/>
 <property name="CanPlay" type="b" access="read"/>
 <property name="CanPause" type="b" access="read"/>
 <property name="CanSeek" type="b" access="read"/>
 <property name="CanControl" type="b" access="read"><annotation name="org.freedesktop.DBus.Property.EmitsChangedSignal" value="false"/></property>
</interface>
<interface name="org.freedesktop.DBus.Properties">
 <method name="Get"><arg direction="in" type="s"/><arg direction="in" type="s"/><arg direction="out" type="v"/></method>
 <method name="GetAll"><arg direction="in" type="s"/><arg direction="out" type="a{sv}"/></method>
 <method name="Set"><arg direction="in" type="s"/><arg direction="in" type="s"/><arg direction="in" type="v"/></method>
 <signal name="PropertiesChanged"><arg type="s"/><arg type="a{sv}"/><arg type="as"/></signal>
</interface>
)XML");
    }
    bool handleMessage(const QDBusMessage& m,const QDBusConnection& c) override{
        if(m.path()!=path||m.type()!=QDBusMessage::MethodCallMessage)return false;
        const auto iface=m.interface(),method=m.member();
        const auto a=m.arguments();const auto s=snapshot();const auto p=playerProps(s);
        const auto can=[&p](const QString& k){return p.value(k).toBool();};
        const auto invalid=[&]{return error(c,m,"InvalidArgs","Invalid MPRIS request");};
        if(iface==properties){
            if(a.empty()||a[0].metaType().id()!=QMetaType::QString)return invalid();
            const QString which=a[0].toString();
            if(which!=rootInterface&&which!=playerInterface)return error(c,m,"UnknownInterface","Unknown MPRIS interface");
            const auto values=which==rootInterface?rootProps():p;
            if(method=="GetAll"&&a.size()==1)return reply(c,m,{values});
            if(a.size()<2||a[1].metaType().id()!=QMetaType::QString)return invalid();
            const auto key=a[1].toString();
            if(!values.contains(key))return error(c,m,"UnknownProperty","Unknown MPRIS property");
            if(method=="Get"&&a.size()==2)return reply(c,m,{QVariant::fromValue(QDBusVariant(values.value(key)))});
            if(method=="Set"&&a.size()==3&&a[2].canConvert<QDBusVariant>()){
                const auto v=qvariant_cast<QDBusVariant>(a[2]).variant();
                if(which==rootInterface&&key=="Fullscreen")return error(c,m,"NotSupported","Fullscreen control unavailable");
                if(which!=playerInterface)return error(c,m,"PropertyReadOnly","Read-only MPRIS property");
                if(key=="Volume"&&v.metaType().id()==QMetaType::Double&&std::isfinite(v.toDouble()))action("volume",std::clamp(v.toDouble(),0.0,1.0));
                else if(key=="Shuffle"&&v.metaType().id()==QMetaType::Bool)action("shuffle",v.toBool());
                else if(key=="LoopStatus"&&v.metaType().id()==QMetaType::QString&&(v.toString()=="None"||v.toString()=="Track"||v.toString()=="Playlist"))action("loop",v.toString());
                else if(key=="Rate"&&v.metaType().id()==QMetaType::Double&&std::isfinite(v.toDouble())){if(v.toDouble()==0&&can("CanPause"))action("pause");}
                else if(key=="Volume"||key=="Shuffle"||key=="LoopStatus"||key=="Rate")return invalid();
                else return error(c,m,"PropertyReadOnly","Read-only MPRIS property");
                update();return reply(c,m);
            }
            return invalid();
        }
        if(iface==rootInterface){
            if(!a.empty())return invalid();
            if(method=="Raise"){
                if(auto* w=qobject_cast<QWindow*>(root.data())){if(w->visibility()==QWindow::Minimized)w->setVisibility(QWindow::Windowed);w->show();w->raise();w->requestActivate();}
                return reply(c,m);
            }
            if(method=="Quit")return error(c,m,"NotSupported","Quit from the application");
            return false;
        }
        if(iface!=playerInterface)return false;
        if(method=="OpenUri")return error(c,m,"NotSupported","MPRIS cannot open files or remote URIs");
        if(method=="Seek"||method=="SetPosition"){
            const qint64 length=number(s,"durationMs")*1000,pos=number(s,"positionMs")*1000;
            if(method=="SetPosition"){
                if(a.size()!=2||!a[0].canConvert<QDBusObjectPath>()||a[1].metaType().id()!=QMetaType::LongLong)return invalid();
                const qint64 n=a[1].toLongLong();
                if(can("CanSeek")&&qvariant_cast<QDBusObjectPath>(a[0]).path()==trackId(s)&&n>=0&&n<=length)action("seek",double(n)/1000.0);
            }else{
                if(a.size()!=1||a[0].metaType().id()!=QMetaType::LongLong)return invalid();
                if(can("CanSeek")){
                    const qint64 delta=a[0].toLongLong();
                    if(delta>length-pos){if(can("CanGoNext"))action("next");else action("stop");}
                    else action("seek",double(delta < -pos ? 0 : pos+delta)/1000.0);
                }
            }
            update();return reply(c,m);
        }
        if(!a.empty())return invalid();
        const auto state=p.value("PlaybackStatus").toString();
        if(method=="Play"){if(can("CanPlay")&&state!="Playing")action("play");}
        else if(method=="Pause"){if(can("CanPause")&&state=="Playing")action("pause");}
        else if(method=="PlayPause"){
            if(state=="Playing"&&can("CanPause"))action("pause");
            else if(can("CanPlay"))action("play");
            else return error(c,m,"NotSupported","No loaded track");
        }else if(method=="Stop"){if(s.value("loaded").toBool()&&state!="Stopped")action("stop");}
        else if(method=="Next"){if(can("CanGoNext"))action("next");}
        else if(method=="Previous"){if(can("CanGoPrevious"))action("previous");}
        else return false;
        update();return reply(c,m);
    }
};

inline void install_wapititune_mpris(QObject* root){
    if(!root||qEnvironmentVariable("WAPITITUNE_MPRIS")=="0")return;
    const auto platform=QGuiApplication::platformName();
    const auto address=qEnvironmentVariable("DBUS_SESSION_BUS_ADDRESS");
    // Never connect to an explicitly remote/non-Unix session bus.
    if(!address.isEmpty())for(const auto& part:address.split(';',Qt::SkipEmptyParts))if(!part.startsWith("unix:"))return;
    // Normal offscreen regression jobs have no service. The dedicated smoke
    // explicitly supplies its own private Unix-address bus.
    if(platform!="xcb"&&!platform.startsWith("wayland")){
        if(platform!="offscreen"||qEnvironmentVariable("ROCKDOCK_QT_CAPTURE_MODE")!="mpris-smoke"||
           address.isEmpty()||qEnvironmentVariable("WAPITITUNE_MPRIS_TEST_BUS")!=address||!address.startsWith("unix:path=/tmp/"))return;
    }
    auto* adapter=new WapitituneMpris(root,QDBusConnection::sessionBus());
    if(!adapter->start())delete adapter;
}
#endif
