#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-only
# Isolated synthetic local codec smoke check. No physical audio/video output,
# no user media, no network, and no installation. Requires Qt >= 6.8.
set -euo pipefail
work="$(mktemp -d --tmpdir wapititune-codecs.XXXXXXXX)"
trap 'rm -rf -- "$work"' EXIT
cd "$work"
silence=("-f" "lavfi" "-i" "anullsrc=channel_layout=stereo:sample_rate=44100" "-t" "0.6")
for name in mp3 aac m4a m4b flac ogg opus wav aiff; do
  case "$name" in
    mp3) codec=libmp3lame;;
    aac|m4b) codec=aac;;
    m4a) codec=alac;;
    flac) codec=flac;;
    ogg) codec=libvorbis;;
    opus) codec=libopus;;
    wav) codec=pcm_s16le;;
    aiff) codec=pcm_s16be;;
  esac
  /usr/bin/ffmpeg -nostdin -loglevel error -threads 1 "${silence[@]}" -c:a "$codec" "silent.$name"
done
for name in mp4 m4v mkv webm mov avi; do
  case "$name" in
    mp4|m4v|mov) codec=libx264;;
    mkv|webm) codec=libvpx-vp9;;
    avi) codec=mpeg4;;
  esac
  flags=()
  [[ "$name" = m4v ]] && flags=(-f mp4)
  /usr/bin/ffmpeg -nostdin -loglevel error -filter_threads 1 -threads 1 -f lavfi -i color=c=blue:s=96x64:r=10 -t 0.6 -an -c:v "$codec" -threads 1 "${flags[@]}" "silent-video.$name"
done
cat > probe.cpp <<'CPP'
#include <QGuiApplication>
#include <QMediaPlayer>
#include <QVideoSink>
#include <QVideoFrame>
#include <QAudioBufferOutput>
#include <QAudioBuffer>
#include <QTimer>
#include <QFileInfo>
#include <QUrl>
#include <iostream>
int main(int argc,char**argv){
 QGuiApplication app(argc,argv);if(argc!=3)return 2;
 QMediaPlayer player;
 QVideoSink video;
 QAudioBufferOutput audio;
 bool expectedVideo=QString(argv[2])=="video";int frames=0,buffers=0;
 player.setVideoSink(&video);
 player.setAudioBufferOutput(&audio);
 // No QAudioOutput or window is ever created. Frames/buffers are counted
 // only in memory and then discarded.
 QObject::connect(&video,&QVideoSink::videoFrameChanged,&app,[&](const QVideoFrame& frame){if(frame.isValid())++frames;});
 QObject::connect(&audio,&QAudioBufferOutput::audioBufferReceived,&app,[&](const QAudioBuffer &buffer){if(buffer.isValid()&&buffer.frameCount()>0)++buffers;});
 QObject::connect(&player,&QMediaPlayer::errorOccurred,&app,[&](auto,const QString &msg){std::cerr<<msg.toStdString()<<"\n";app.exit(3);});
 QObject::connect(&player,&QMediaPlayer::mediaStatusChanged,&app,[&](auto status){if(status==QMediaPlayer::EndOfMedia){
    std::cout<<(expectedVideo?"video":"audio")<<" decoded frames="<<frames<<" buffers="<<buffers<<"\n";app.exit(expectedVideo?(frames>0?0:4):(buffers>0?0:5));
 }});
 QTimer::singleShot(10000,&app,[&](){std::cerr<<"Decoder timeout\n";app.exit(6);});
 player.setSource(QUrl::fromLocalFile(QFileInfo(argv[1]).absoluteFilePath()));
 player.play();
 return app.exec();
}
CPP
g++ -std=c++17 -fPIC -O1 probe.cpp -o probe $(pkg-config --cflags --libs Qt6Multimedia Qt6Gui Qt6Core)
export QT_QPA_PLATFORM=offscreen QT_MEDIA_BACKEND=ffmpeg QT_LOGGING_RULES="*.debug=false"
unset DISPLAY WAYLAND_DISPLAY
failed=0
for f in silent.*; do
  echo "Testing $f"; ./probe "$f" audio || failed=1
done
for f in silent-video.*; do
  echo "Testing $f"; ./probe "$f" video || failed=1
done
exit "$failed"
