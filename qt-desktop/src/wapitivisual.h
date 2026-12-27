// SPDX-License-Identifier: AGPL-3.0-only
#ifndef WAPITITUNE_VISUAL_H
#define WAPITITUNE_VISUAL_H
#include <QtGlobal>
#if QT_VERSION >= QT_VERSION_CHECK(6,8,0)
#include <QAudioBuffer>
#include <QAudioBufferOutput>
#include <QMediaPlayer>
#include <QObject>
#include <QTimer>
#include <QElapsedTimer>
#include <QVariant>
#include <QWindow>
#include <QQuickItem>
#include <array>
#include <complex>
#include <cmath>
#include <algorithm>

// Playback-only PCM analysis. No recorder, file, device, network or audio sink.
class WapitiVisualTap final : public QObject {
    static constexpr int N=1024;
    static constexpr double PI=3.14159265358979323846;
    QMediaPlayer *player;
    QObject *view;
    QAudioBufferOutput *output;
    std::array<float,N> ring{};
    std::array<float,N> window{};
    std::array<std::complex<float>,N> fft{};
    int cursor=0,count=0,rate=0;
    int received=0;
    bool dirty=false;
    float bass=0,mid=0,high=0,energy=0,beat=0,baseline=0;
    float wantedBass=0,wantedMid=0,wantedHigh=0,wantedEnergy=0;
    QElapsedTimer fresh;
    QTimer timer;
    bool tapShown=false;
    bool visible() const {return view->property("visualActive").toBool();}
    bool playing() const {return player->playbackState()==QMediaPlayer::PlayingState;}
    void clear(){
        ring.fill(0);cursor=count=rate=0;dirty=false;
        bass=mid=high=energy=beat=baseline=0;
        wantedBass=wantedMid=wantedHigh=wantedEnergy=0;
        fresh.invalidate();
    }
    void input(const QAudioBuffer &b){
        if(!visible()||!playing())return;
        if(!b.isValid()||b.frameCount()==0){dirty=false;fresh.invalidate();return;}
        const auto f=b.format();
        const int channels=f.channelCount(), bytes=f.bytesPerSample(), stride=f.bytesPerFrame();
        if(!f.isValid()||channels<1||channels>32||bytes<1||stride!=channels*bytes||
           f.sampleRate()<8000||f.sampleRate()>384000)return;
        if(rate!=f.sampleRate()){clear();rate=f.sampleRate();}
        // Limit work per unusually large decoder buffer. Retain the last 1024
        // frames, and analyze on a bounded 30 Hz UI timer, not on audio threads.
        const auto *raw=b.constData<char>();
        const qsizetype n=b.frameCount(),start=std::max<qsizetype>(0,n-N);
        if(!raw||n*qsizetype(stride)>b.byteCount())return;
        for(qsizetype i=start;i<n;++i){
            // Dominant signed channel avoids cancellation of anti-phase stereo.
            float value=0;
            for(int c=0;c<channels;++c){
                const float v=f.normalizedSampleValue(raw+i*stride+c*bytes);
                if(std::isfinite(v)&&std::abs(v)>std::abs(value))value=v;
            }
            ring[cursor]=std::clamp(value,-1.f,1.f);cursor=(cursor+1)%N;count=std::min(N,count+1);
        }
        dirty=true;fresh.restart();received++;
    }
    static float squash(float v){return std::clamp(std::log1p(12.f*std::max(0.f,v))/std::log(13.f),0.f,1.f);}
    void analyze(){
        if(count<N||rate<=0)return;
        double rms=0,mean=0;
        for(int i=0;i<N;++i)mean+=ring[(cursor+i)%N]/double(N);
        for(int i=0;i<N;++i){
            float v=ring[(cursor+i)%N]-float(mean);rms+=double(v)*v;
            fft[i]={v*window[i],0.f};
        }
        for(int i=1,j=0;i<N;++i){int bit=N>>1;for(;j&bit;bit>>=1)j^=bit;j^=bit;if(i<j)std::swap(fft[i],fft[j]);}
        for(int len=2;len<=N;len*=2){
            std::complex<float> wlen(std::cos(-2*PI/len),std::sin(-2*PI/len));
            for(int i=0;i<N;i+=len){std::complex<float> w(1,0);for(int j=0;j<len/2;++j){auto a=fft[i+j],b=fft[i+j+len/2]*w;fft[i+j]=a+b;fft[i+j+len/2]=a-b;w*=wlen;}}
        }
        double bands[3]{};
        for(int i=1;i<N/2;++i){
            const float hz=i*float(rate)/N;
            if(hz<30||hz>18000)continue;
            int band=hz<260?0:hz<2600?1:2;
            bands[band]+=std::norm(fft[i]);
        }
        const double scale=2.0/(N*0.5);
        wantedBass=squash(float(std::sqrt(bands[0])*scale));
        wantedMid=squash(float(std::sqrt(bands[1])*scale));
        wantedHigh=squash(float(std::sqrt(bands[2])*scale));
        wantedEnergy=squash(float(std::sqrt(rms/N)));
        dirty=false;
    }
    static void smooth(float &x,float target){x+=(target-x)*(target>x?0.38f:0.13f);}
    void publish(){
        view->setProperty("vizBass",double(bass));view->setProperty("vizMid",double(mid));
        view->setProperty("vizTreble",double(high));view->setProperty("vizEnergy",double(energy));
        view->setProperty("vizBeat",double(beat));view->setProperty("vizFrames",received);
    }
    void setVisible(bool shown){
        if(shown==tapShown)return;tapShown=shown;clear();publish();
        if(shown){
            player->setAudioBufferOutput(output);view->setProperty("vizTapAvailable",true);timer.start();
        }else{timer.stop();player->setAudioBufferOutput(nullptr);}
    }
    void tick(){
        if(!visible())return;
        if(player->playbackState()==QMediaPlayer::PausedState)return; // Freeze the field, not the player.
        if(dirty&&playing())analyze();
        if(!playing()||!fresh.isValid()||fresh.elapsed()>500)wantedBass=wantedMid=wantedHigh=wantedEnergy=0;
        smooth(bass,wantedBass);smooth(mid,wantedMid);smooth(high,wantedHigh);smooth(energy,wantedEnergy);
        baseline+=(wantedBass-baseline)*0.055f;
        smooth(beat,std::clamp((wantedBass-baseline)*2.f,0.f,1.f));
        publish();
    }
public:
    WapitiVisualTap(QMediaPlayer *p,QObject *v):QObject(p),player(p),view(v),output(new QAudioBufferOutput(this)){
        for(int i=0;i<N;++i)window[i]=float(.5-.5*std::cos(2*PI*i/(N-1)));
        QObject::connect(output,&QAudioBufferOutput::audioBufferReceived,this,[this](const QAudioBuffer &b){input(b);});
        QObject::connect(player,&QMediaPlayer::sourceChanged,this,[this]{clear();if(visible())publish();});
        QObject::connect(view,&QObject::destroyed,this,[this]{timer.stop();player->setAudioBufferOutput(nullptr);});
        timer.setInterval(33);QObject::connect(&timer,&QTimer::timeout,this,[this]{tick();});
        if(auto *window=qobject_cast<QWindow*>(view)){
            QObject::connect(window,&QWindow::visibleChanged,this,[this](bool){setVisible(visible());});
            if(auto *stage=view->findChild<QQuickItem*>("wapitiVisualStage"))
                QObject::connect(stage,&QQuickItem::visibleChanged,this,[this]{setVisible(visible());});
            setVisible(visible());
        }
    }
};
inline void install_wapitivisual(QObject *root){
    auto *player=root->findChild<QMediaPlayer*>("wapitiPlaybackPlayer");
    auto *view=root->findChild<QObject*>("wapitiVisualWindow");
    if(player&&view)new WapitiVisualTap(player,view);
}
#else
#include <QObject>
inline void install_wapitivisual(QObject *) {} // Qt older than 6.8 has no playback PCM API.
#endif
#endif
