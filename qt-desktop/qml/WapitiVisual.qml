// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Window

Window {
    id: visual
    objectName: "wapitiVisualWindow"
    title: qsTranslate("WapitituneUI", "WapitiVisual")
    width: 1000; height: 680
    minimumWidth: 520; minimumHeight: 320
    color: "#060915"
    visible: false
    property Item embeddedHost:null
    property bool embeddedActive:false
    readonly property bool visualActive:visible||embeddedActive
    readonly property bool stageInMain:embeddedActive&&stage.parent===embeddedHost
    signal closeRequested()
    property bool vizTapAvailable: false
    property real vizBass: 0
    property real vizMid: 0
    property real vizTreble: 0
    property real vizEnergy: 0
    property real vizBeat: 0
    property int vizFrames: 0
    property bool playing: false
    property bool paused: false
    property string trackTitle: ""
    property string trackArtist: ""
    property real volume: 0.8
    property int styleIndex: 0
    readonly property var styleNames: ["Aurore", "Nébuleuse", "Kaléidoscope", "Harmoniques"]
    property real phase: 0
    property bool hudVisible: visibility!==Window.FullScreen || hudTimer.running || !playing
    readonly property bool software: stage.GraphicsInfo.api===GraphicsInfo.Software
    signal togglePlayback()
    signal nextTrack()
    signal previousTrack()
    signal setVolume(real value)
    function toggleFullscreen(){
        if(visibility===Window.FullScreen){if(embeddedActive)hide();else showNormal()}else showFullScreen()
    }
    function nextStyle(){styleIndex=(styleIndex+1)%styleNames.length;hudTimer.restart()}
    onVisibleChanged:if(visible)hudTimer.restart()
    // QWindow’s accepted close hides the window and allows application quit.
    Shortcut{sequence:"Esc";enabled:visual.visible;context:Qt.WindowShortcut;onActivated:if(visual.visibility===Window.FullScreen)visual.toggleFullscreen();else visual.hide()}
    Shortcut{sequence:"F";enabled:visual.visible;context:Qt.WindowShortcut;onActivated:visual.toggleFullscreen()}
    Shortcut{sequence:"N";enabled:visual.visible;context:Qt.WindowShortcut;onActivated:visual.nextStyle()}
    Timer{id:hudTimer;interval:4000;repeat:false}
    // Paused freezes the same phase and audio bands. Silence remains calm;
    // no random simulated music or playback-source-independent pulses.
    Timer{interval:visual.software?33:16;repeat:true;running:visual.visualActive&&visual.playing;onTriggered:visual.phase+=(visual.software?1:0.5)*(0.012+0.028*visual.vizEnergy)}
    Item{
        id:stage;objectName:"wapitiVisualStage";parent:visual.embeddedActive&&!visual.visible&&visual.embeddedHost?visual.embeddedHost:visual.contentItem;anchors.fill:parent;visible:visual.visualActive
        ShaderEffect{
            anchors.fill:parent;visible:!visual.software
            property real motion:visual.phase
            property real low:visual.vizBass
            property real middle:visual.vizMid
            property real treble:visual.vizTreble
            property real amplitude:visual.vizEnergy
            property real pulse:visual.vizBeat
            property real style:visual.styleIndex
            property vector2d resolution:Qt.vector2d(width,height)
            fragmentShader:"qrc:/wapititune/shaders/wapitivisual.frag.qsb"
        }
        // Software scene graph fallback keeps the same PCM signal and controls;
        // this is explicitly not the GPU rendering path.
        Canvas{
            id:fallback;anchors.fill:parent;visible:visual.software
            Connections{target:visual;function onPhaseChanged(){if(fallback.visible)fallback.requestPaint()} function onStyleIndexChanged(){if(fallback.visible)fallback.requestPaint()} function onVizEnergyChanged(){if(fallback.visible)fallback.requestPaint()}}
            onPaint:{
                let c=getContext("2d"),w=width,h=height,s=Math.min(w,h);c.reset()
                c.fillStyle="#060915";c.fillRect(0,0,w,h);c.translate(w/2,h/2)
                for(let i=0;i<10;i++){
                    c.beginPath();c.strokeStyle="hsla("+((i*36+visual.phase*16+visual.styleIndex*60)%360)+",85%,65%,0.62)"
                    c.lineWidth=1.5+visual.vizTreble*2
                    for(let j=0;j<=180;j++){
                        let a=j*Math.PI*2/180,r=s*(.09+i*.025+visual.vizBass*.055*Math.sin(a*(3+visual.styleIndex)+visual.phase+i*.7))
                        let x=r*Math.cos(a),y=r*Math.sin(a)
                        if(visual.styleIndex===1)y*=.65+ .15*Math.cos(i)
                        if(visual.styleIndex===2){x*=Math.sin(a*3+visual.phase)*.35+.82;y*=Math.cos(a*3)*.35+.82}
                        if(visual.styleIndex===3){x=s*(j/180-.5)*1.5;y=s*(.025*(i-5)+(.025+visual.vizBass*.08)*Math.sin(x/s*10+visual.phase+i*.5))}
                        if(j===0)c.moveTo(x,y);else c.lineTo(x,y)
                    }
                    c.stroke()
                }
            }
        }
        HoverHandler{onPointChanged:hudTimer.restart()}
        Rectangle{
            visible:visual.hudVisible
            anchors{left:parent.left;right:parent.right;top:parent.top}
            height:92
            gradient:Gradient{GradientStop{position:0;color:"#e610152b"}GradientStop{position:1;color:"#0010152b"}}
            RowLayout{
                anchors{fill:parent;margins:16}
                spacing:14
                ColumnLayout{
                    Layout.fillWidth:true
                    Label{text:qsTranslate("WapitituneUI", "WAPITI / VISUAL");font.bold:true;font.letterSpacing:2.2;color:"#dceaff";font.pixelSize:15}
                    Label{Layout.fillWidth:true;text:visual.trackTitle||qsTranslate("WapitituneUI", "Aucun morceau");color:"#ffffff";font.pixelSize:19;font.bold:true;elide:Text.ElideRight}
                    Label{Layout.fillWidth:true;text:visual.trackArtist;color:"#a0afc8";elide:Text.ElideRight}
                }
                ComboBox{model:visual.styleNames;currentIndex:visual.styleIndex;onActivated:visual.styleIndex=currentIndex;Accessible.name:qsTranslate("WapitituneUI", "Style de visualisation")}
                Button{text:visual.visibility===Window.FullScreen?(visual.embeddedActive?qsTranslate("WapitituneUI", "Bibliothèque"):qsTranslate("WapitituneUI", "Fenêtre")):qsTranslate("WapitituneUI", "Plein écran");onClicked:visual.toggleFullscreen()}
                Button{text:qsTranslate("WapitituneUI", "Fermer");onClicked:{visual.hide();if(visual.embeddedActive)visual.closeRequested()}}
            }
        }
        Rectangle{
            visible:visual.hudVisible
            anchors{left:parent.left;right:parent.right;bottom:parent.bottom}
            height:102
            gradient:Gradient{GradientStop{position:0;color:"#0010152b"}GradientStop{position:1;color:"#e610152b"}}
            RowLayout{
                anchors{fill:parent;margins:16}
                spacing:10
                Button{icon.source:"qrc:/wapititune/icons/previous.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:qsTranslate("WapitituneUI", "Précédent");onClicked:visual.previousTrack()}
                Button{icon.source:"qrc:/wapititune/icons/"+(visual.playing?"pause":"play")+".svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:visual.playing?"Pause":qsTranslate("WapitituneUI", "Lecture");onClicked:visual.togglePlayback()}
                Button{icon.source:"qrc:/wapititune/icons/next.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:qsTranslate("WapitituneUI", "Suivant");onClicked:visual.nextTrack()}
                Label{text:qsTranslate("WapitituneUI", "Volume");color:"#c5d4e9"}
                Slider{Layout.preferredWidth:114;from:0;to:1;value:visual.volume;onMoved:visual.setVolume(value);Accessible.name:qsTranslate("WapitituneUI", "Volume")}
                Item{Layout.fillWidth:true}
                Label{text:!visual.vizTapAvailable?qsTranslate("WapitituneUI", "Signal indisponible"):visual.paused?"Pause":visual.playing?(visual.vizEnergy>.015?qsTranslate("WapitituneUI", "Signal audio en direct"):qsTranslate("WapitituneUI", "En attente du signal")):qsTranslate("WapitituneUI", "Lecture arrêtée");color:"#b8c9de";font.pixelSize:12}
                Label{text:visual.software?qsTranslate("WapitituneUI", "Mode logiciel"):qsTranslate("WapitituneUI", "Rendu shader");color:"#b8c9de";font.pixelSize:11}
            }
        }
    }
}
