#include "../src/mpris.h"
#include <QQmlEngine>
#include <QQmlComponent>
#include <QUrl>
#include <QFile>
#include <QDebug>
int main(int argc,char** argv){
    QGuiApplication app(argc,argv);
    if(argc!=3)return 2;
    QQmlEngine engine;QQmlComponent component(&engine,QUrl::fromLocalFile(QString::fromLocal8Bit(argv[1])));
    QObject* root=component.create();
    if(!root){qWarning()<<component.errors();return 3;}
    root->setProperty("fixtureDirectory",QString::fromLocal8Bit(argv[2]));
    WapitituneMpris bridge(root,QDBusConnection::sessionBus());
    if(!bridge.start())return 4;
    return app.exec();
}
