// SPDX-License-Identifier: AGPL-3.0-only
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// The album browser owns no catalogue data. A bounded PathView uses the
// same indexed facet windows and asynchronous thumbnail queue as the grid.
FocusScope {
    id: flow
    property int albumCount: 0
    property var rowProvider: function(index) { return null }
    property var thumbnailProvider: function(row) { return "" }
    property var thumbnailResolved: function(row) { return false }
    property var requestThumbnail: function(row) {}
    property int selectedIndex: -1
    signal openRequested(int index)
    signal selectionChanged()
    readonly property int visibleDelegateLimit: 11
    readonly property int cachedDelegateLimit: 2
    readonly property var selectedRow: selectedIndex>=0 ? rowProvider(selectedIndex) : null
    readonly property real coverSize: Math.max(66,Math.min(310,stage.width*.39,stage.height*.75))
    readonly property int delegateCount: carousel.count // logical count, not allocated delegates
    readonly property var centeredItem:carousel.currentItem
    property int instantiatedDelegates: 0

    function select(index,animate) {
        if(albumCount<=0){ selectedIndex=-1;return }
        const next=Math.max(0,Math.min(albumCount-1,Math.round(index)))
        const previous=selectedIndex
        carousel.highlightMoveDuration=animate&&previous>=0&&Math.abs(next-previous)<=4?230:0
        selectedIndex=next
        carousel.currentIndex=next
        if(previous!==next)selectionChanged()
    }
    function reset(index) { select(index,false) }
    function activate(index) {
        if(index>=0&&index<albumCount) {
            select(index,false)
            openRequested(index)
        }
    }
    function step(delta){select(selectedIndex+delta,true)}
    onAlbumCountChanged: {
        if(albumCount===0)selectedIndex=-1
        else if(selectedIndex<0||selectedIndex>=albumCount)select(Math.max(0,selectedIndex),false)
    }
    onVisibleChanged: if(visible&&albumCount>0){select(Math.max(0,selectedIndex),false);selectionChanged()}

    Keys.onPressed:function(event) {
        if(!visible||!albumCount)return
        switch(event.key){
        case Qt.Key_Left:case Qt.Key_Up:step(-1);break
        case Qt.Key_Right:case Qt.Key_Down:step(1);break
        case Qt.Key_Home:select(0,false);break
        case Qt.Key_End:select(albumCount-1,false);break
        case Qt.Key_PageUp:select(selectedIndex-10,false);break
        case Qt.Key_PageDown:select(selectedIndex+10,false);break
        case Qt.Key_Return:case Qt.Key_Enter:activate(selectedIndex);break
        default:return
        }
        event.accepted=true
    }

    Rectangle {
        anchors.fill:parent
        color:"#171d29";radius:6;clip:true
        ColumnLayout{
            anchors.fill:parent;spacing:0
            RowLayout {
                Layout.fillWidth:true;Layout.leftMargin:16;Layout.rightMargin:16;Layout.topMargin:10
                Label{text:qsTranslate("WapitituneUI", "WapitiFlow");color:"#dfe9ef";font.pixelSize:17;font.weight:Font.DemiBold;font.letterSpacing:0.6}
                Item{Layout.fillWidth:true}
                Label{text:flow.albumCount+qsTranslate("WapitituneUI", " albums");color:"#a5b5c4";font.pixelSize:12}
            }
            Item {
                id:stage
                Layout.fillHeight:true;Layout.fillWidth:true;Layout.minimumHeight:100
                clip:true
                Rectangle{
                    anchors.fill:parent
                    gradient:Gradient{
                        GradientStop{position:0;color:"#171d29"}
                        GradientStop{position:0.66;color:"#10151f"}
                        GradientStop{position:1;color:"#253545"}
                    }
                }
                Rectangle{
                    anchors.horizontalCenter:parent.horizontalCenter
                    y:stage.height*.52+flow.coverSize*.48
                    width:stage.width*.90;height:1;color:"#648094";opacity:.36
                }
                PathView {
                    id:carousel;anchors.fill:parent
                    model:flow.visible?flow.albumCount:0
                    // At most 11 path items and 2 off-path cached items.
                    pathItemCount:Math.min(flow.visibleDelegateLimit,flow.albumCount)
                    cacheItemCount:flow.cachedDelegateLimit
                    interactive:false
                    preferredHighlightBegin:0.5;preferredHighlightEnd:0.5
                    highlightRangeMode:PathView.StrictlyEnforceRange
                    currentIndex:Math.max(0,flow.selectedIndex)
                    highlightMoveDuration:230
                    path:Path{
                        startX:stage.width/2-flow.coverSize*2.85
                        startY:stage.height*.53+flow.coverSize*.12
                        PathAttribute{name:"cardTilt";value:62}
                        PathAttribute{name:"cardScale";value:0.63}
                        PathAttribute{name:"cardDepth";value:0}
                        PathAttribute{name:"cardOpacity";value:.15}
                        PathLine{x:stage.width/2-flow.coverSize*1.35;y:stage.height*.53+flow.coverSize*.06}
                        PathPercent{value:.30}
                        PathAttribute{name:"cardTilt";value:58}
                        PathAttribute{name:"cardScale";value:.76}
                        PathAttribute{name:"cardDepth";value:6}
                        PathAttribute{name:"cardOpacity";value:.8}
                        PathLine{x:stage.width/2;y:stage.height*.53}
                        PathPercent{value:.5}
                        PathAttribute{name:"cardTilt";value:0}
                        PathAttribute{name:"cardScale";value:1}
                        PathAttribute{name:"cardDepth";value:20}
                        PathAttribute{name:"cardOpacity";value:1}
                        PathLine{x:stage.width/2+flow.coverSize*1.35;y:stage.height*.53+flow.coverSize*.06}
                        PathPercent{value:.70}
                        PathAttribute{name:"cardTilt";value:-58}
                        PathAttribute{name:"cardScale";value:.76}
                        PathAttribute{name:"cardDepth";value:6}
                        PathAttribute{name:"cardOpacity";value:.8}
                        PathLine{x:stage.width/2+flow.coverSize*2.85;y:stage.height*.53+flow.coverSize*.12}
                        PathPercent{value:1}
                        PathAttribute{name:"cardTilt";value:-62}
                        PathAttribute{name:"cardScale";value:.63}
                        PathAttribute{name:"cardDepth";value:0}
                        PathAttribute{name:"cardOpacity";value:.15}
                    }
                    delegate:Item{
                        id:tile
                        required property int index
                        readonly property var album:flow.rowProvider(index)
                        readonly property string art:album?flow.thumbnailProvider(album):""
                        readonly property bool isCenter:index===flow.selectedIndex
                        width:flow.coverSize;height:width
                        z:PathView.cardDepth||0
                        scale:PathView.cardScale||.63
                        opacity:PathView.onPath?(PathView.cardOpacity||.15):0
                        // PathView is circular internally. Hide wrapped items
                        // at actual library boundaries rather than displaying end
                        // albums as if they preceded the first album.
                        visible:PathView.onPath && Math.abs(index-flow.selectedIndex)<=Math.ceil(flow.visibleDelegateLimit/2)
                            && (isCenter || carousel.count>flow.visibleDelegateLimit ||
                                (index<flow.selectedIndex ? x+width/2<stage.width/2 : x+width/2>stage.width/2))
                        transform:Rotation{
                            origin.x:tile.width/2;origin.y:tile.height/2
                            axis{x:0;y:1;z:0}
                            angle:tile.PathView.cardTilt||0
                        }
                        Accessible.role:Accessible.Button
                        Accessible.name:album?(album.name+" · "+(album.detail||qsTranslate("WapitituneUI", "Artiste inconnu"))):qsTranslate("WapitituneUI", "Album en chargement")
                        Component.onCompleted:flow.instantiatedDelegates++
                        Component.onDestruction:flow.instantiatedDelegates--
                        onAlbumChanged:if(album&&flow.visible&&PathView.onPath)flow.requestThumbnail(album)
                        onVisibleChanged:if(visible&&album&&flow.visible)flow.requestThumbnail(album)
                        Timer{interval:250;repeat:true;triggeredOnStart:true
                            running:flow.visible&&tile.visible&&!!tile.album&&!flow.thumbnailResolved(tile.album)
                            onTriggered:flow.requestThumbnail(tile.album)
                        }
                        Rectangle{
                            anchors.fill:parent;color:"#263649";radius:3
                            border.width:tile.isCenter?2:1;border.color:tile.isCenter?"#b8e0f2":"#677789"
                            clip:true
                            Image{
                                anchors.fill:parent;anchors.margins:tile.isCenter?2:1
                                source:tile.art;asynchronous:true;cache:false
                                sourceSize.width:384;sourceSize.height:384
                                fillMode:Image.PreserveAspectCrop
                            }
                            Label{
                                anchors.centerIn:parent;visible:!tile.art
                                text:"◉";font.pixelSize:flow.coverSize*.22;color:"#8497ad"
                            }
                        }
                        TapHandler{
                            acceptedButtons:Qt.LeftButton
                            // Side-card selection waits for Qt's double-tap
                            // decision; moving it on the first press would make
                            // a genuine second press land on another album.
                            exclusiveSignals:TapHandler.SingleTap|TapHandler.DoubleTap
                            onSingleTapped:{flow.forceActiveFocus();flow.select(tile.index,true)}
                            onDoubleTapped:if(tile.album){flow.forceActiveFocus();flow.activate(tile.index)}
                        }
                    }
                }
                WheelHandler{
                    id:wheel
                    acceptedDevices:PointerDevice.Mouse|PointerDevice.TouchPad
                    property real remainder:0
                    onWheel:function(event){
                        if(!flow.albumCount)return
                        flow.forceActiveFocus()
                        const angle=Math.abs(event.angleDelta.x)>Math.abs(event.angleDelta.y)?event.angleDelta.x:event.angleDelta.y
                        const px=Math.abs(event.pixelDelta.x)>Math.abs(event.pixelDelta.y)?event.pixelDelta.x:event.pixelDelta.y
                        remainder+=angle!==0?angle/120:px/60
                        const n=remainder>0?Math.floor(remainder):Math.ceil(remainder)
                        if(n!==0){flow.select(flow.selectedIndex-n,true);remainder-=n}
                        event.accepted=true
                    }
                }
                DragHandler{
                    id:drag
                    target:null
                    xAxis.enabled:true;yAxis.enabled:false
                    property int startIndex:0
                    onActiveChanged:if(active){startIndex=flow.selectedIndex;flow.forceActiveFocus()}
                    onActiveTranslationChanged:if(active)flow.select(startIndex-Math.round(activeTranslation.x/Math.max(40,flow.coverSize*.43)),true)
                }
                Label{
                    anchors.centerIn:parent;visible:flow.albumCount===0
                    text:qsTranslate("WapitituneUI", "Aucun album à afficher");color:"#a5b5c4";font.pixelSize:15
                }
            }
            ColumnLayout{
                Layout.fillWidth:true;Layout.leftMargin:12;Layout.rightMargin:12;Layout.bottomMargin:10;spacing:3
                Label{
                    Layout.fillWidth:true;horizontalAlignment:Text.AlignHCenter
                    text:flow.selectedRow?(flow.selectedRow.name||qsTranslate("WapitituneUI", "Album inconnu")):(flow.albumCount?qsTranslate("WapitituneUI", "Chargement…"):"")
                    color:"#edf4f8";font.pixelSize:21;font.weight:Font.DemiBold;elide:Text.ElideRight
                }
                Label{
                    Layout.fillWidth:true;horizontalAlignment:Text.AlignHCenter
                    text:flow.selectedRow?(flow.selectedRow.detail||qsTranslate("WapitituneUI", "Artiste inconnu")):""
                    color:"#adbfcd";font.pixelSize:13;elide:Text.ElideRight
                }
                RowLayout{
                    Layout.fillWidth:true
                    ToolButton{id:prevCover;text:"‹";enabled:flow.selectedIndex>0;Accessible.name:qsTranslate("WapitituneUI", "Album précédent");contentItem:Label{text:prevCover.text;color:prevCover.enabled?"#edf4f8":"#617382";font.pixelSize:24;horizontalAlignment:Text.AlignHCenter;verticalAlignment:Text.AlignVCenter} onClicked:{flow.forceActiveFocus();flow.step(-1)}}
                    Slider{
                        id:seek;Layout.fillWidth:true;from:0;to:Math.max(0,flow.albumCount-1)
                        enabled:flow.albumCount>1;stepSize:1;value:Math.max(0,flow.selectedIndex)
                        Accessible.name:qsTranslate("WapitituneUI", "Parcourir les albums");onMoved:flow.select(value,false)
                    }
                    ToolButton{id:nextCover;text:"›";enabled:flow.selectedIndex+1<flow.albumCount;Accessible.name:qsTranslate("WapitituneUI", "Album suivant");contentItem:Label{text:nextCover.text;color:nextCover.enabled?"#edf4f8":"#617382";font.pixelSize:24;horizontalAlignment:Text.AlignHCenter;verticalAlignment:Text.AlignVCenter} onClicked:{flow.forceActiveFocus();flow.step(1)}}
                    SpinBox{
                        from:1;to:Math.max(1,flow.albumCount);value:Math.max(1,flow.selectedIndex+1);editable:true
                        enabled:flow.albumCount>0;Accessible.name:qsTranslate("WapitituneUI", "Aller à l’album");onValueModified:flow.select(value-1,false)
                    }
                    Label{text:"/ "+flow.albumCount;color:"#adbfcd";font.pixelSize:12}
                    Button{text:qsTranslate("WapitituneUI", "Ouvrir");enabled:!!flow.selectedRow;onClicked:flow.activate(flow.selectedIndex)}
                }
                Label{
                    text:qsTranslate("WapitituneUI", "Double-cliquez sur une pochette pour ouvrir l’album.")
                    color:"#8ba0b2";font.pixelSize:11;horizontalAlignment:Text.AlignHCenter;Layout.fillWidth:true
                }
            }
        }
    }
}
