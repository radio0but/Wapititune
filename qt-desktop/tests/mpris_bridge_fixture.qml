import QtQuick
import QtMultimedia
QtObject {
    id:root
    property string fixtureDirectory:""
    property int current:0
    property int epoch:0
    property int seekSerial:0
    property string loop:"None"
    property bool shuffle:false
    property real volume:0.65
    property bool loaded:fixtureDirectory.length>0
    property var output:AudioOutput{muted:true;volume:root.volume}
    property var player:MediaPlayer{audioOutput:root.output;source:root.loaded?("file://"+root.fixtureDirectory+"/"+(root.current===0?"a.wav":"b.wav")):""}
    readonly property string mprisStateJson:JSON.stringify({
        loaded:root.loaded,epoch:root.epoch,seekSerial:root.seekSerial,
        status:player.playbackState===MediaPlayer.PlayingState?"Playing":player.playbackState===MediaPlayer.PausedState?"Paused":"Stopped",
        title:root.current===0?"Fictional A":"Fictional B",artist:"Synthetic",album:"Silent",
        durationMs:player.duration||8000,positionMs:player.position,
        canPlay:root.loaded,canPause:root.loaded,canNext:root.current===0,canPrevious:root.current===1,
        canSeek:player.seekable,loop:root.loop,shuffle:root.shuffle,volume:root.volume})
    function mprisAction(key,value){
        switch(key){
        case "play":player.play();return true
        case "pause":player.pause();return true
        case "stop":player.stop();return true
        case "seek":player.position=value;seekSerial++;return true
        case "volume":root.volume=value;return true
        case "shuffle":root.shuffle=value;return true
        case "loop":root.loop=value;return true
        case "next":
        case "previous":
            const state=player.playbackState
            player.stop();root.current=key==="next"?1:0;root.epoch++
            if(state===MediaPlayer.PausedState)player.pause()
            else if(state===MediaPlayer.PlayingState)player.play()
            return true
        }
        return false
    }
}
