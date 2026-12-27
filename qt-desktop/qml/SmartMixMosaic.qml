// SPDX-License-Identifier: AGPL-3.0-only
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
Dialog {
    id: mosaic
    title: "Mix et listes intelligentes"
    modal: true
    property string catalogue: ""
    property var playlists: []
    property var thumbnails: ({})
    property var results: ({})
    property bool loading: false
    property bool allLists: false
    readonly property var eligible: playlists.filter(p=>!p.folder&&!p.system&&p.visible!==false&&(allLists||p.smart||!!p.recommendation))
    readonly property int cardCount:grid.count
    property var tileCache: ({})
    property var requested: []
    readonly property int cachedCount:Object.keys(tileCache).length
    signal requestPage(var ids)
    signal requestCover(string id)
    signal chooseMix(int ordinal,string name)
    function visibleCards(){
        const cols=Math.max(1,Math.floor(grid.width/Math.max(1,grid.cellWidth)))
        const offset=Math.max(0,grid.contentY-grid.originY)
        const first=Math.max(0,Math.floor(offset/grid.cellHeight)*cols)
        const last=Math.min(eligible.length,Math.ceil((offset+grid.height)/grid.cellHeight)*cols)
        // Visible area first; one neighbouring row either side. Cap at
        // 32 summaries independent of total playlist/library size.
        return eligible.slice(first,last).concat(eligible.slice(Math.max(0,first-cols),first),eligible.slice(last,last+cols)).slice(0,32)
    }
    function reset(){
        requested=[];tileCache={};requestPage([])
        if(visible)refreshTimer.restart()
    }
    function reload(){
        if(!visible)return
        const cards=visibleCards()
        const keep=new Set(cards.map(p=>String(p.ordinal)))
        const fresh={}
        for(const id of Object.keys(tileCache))if(keep.has(id))fresh[id]=tileCache[id]
        // Drop off-screen summaries, not playlist identities or members.
        if(Object.keys(fresh).length!==cachedCount)tileCache=fresh
        if(loading)return
        const batch=cards.filter(p=>!Object.prototype.hasOwnProperty.call(tileCache,String(p.ordinal))).slice(0,12).map(p=>Number(p.ordinal))
        if(batch.length){requested=batch;requestPage(batch)}
    }
    onOpened: {grid.positionViewAtBeginning();reset()}
    onClosed: reset()
    onEligibleChanged: if(visible)reset()
    onCatalogueChanged: if(visible){grid.positionViewAtBeginning();reset()}
    Timer{id:refreshTimer;interval:80;onTriggered:mosaic.reload()}
    function cardAt(index){return grid.itemAtIndex(index)}
    function scrollTo(index){grid.positionViewAtIndex(index,GridView.Contain);refreshTimer.restart()}
    function coverIds(p){return tileCache[String(p.ordinal)]?.cover_ids||[]}
    function requestVisible(){
        if(!visible)return
        for(const p of visibleCards())for(const id of coverIds(p)){
            if(!Object.prototype.hasOwnProperty.call(thumbnails,id))requestCover(String(id))
        }
    }
    onResultsChanged:{
        if(!visible)return
        const keep=new Set(visibleCards().map(p=>String(p.ordinal)))
        const next={}
        for(const id of Object.keys(tileCache))if(keep.has(id))next[id]=tileCache[id]
        for(const id of requested)if(keep.has(String(id))&&Object.prototype.hasOwnProperty.call(results,String(id)))next[String(id)]=results[String(id)]
        tileCache=next
        requestVisible()
    }
    onLoadingChanged:if(!loading&&visible){requested=[];refreshTimer.restart()}
    Timer{interval:250;repeat:true;running:mosaic.visible;onTriggered:{mosaic.reload();mosaic.requestVisible()}}
    ColumnLayout {
        anchors.fill: parent
        spacing: 10
        Label{Layout.fillWidth:true;text:"Parcourez les listes déjà présentes dans cette bibliothèque. Les pochettes proviennent uniquement de leurs morceaux.";wrapMode:Text.WordWrap}
        CheckBox {text:"Toutes les listes (y compris les mix enregistrés comme listes ordinaires)";checked:mosaic.allLists;onToggled:{mosaic.allLists=checked;grid.positionViewAtBeginning()}}
        Label{visible:mosaic.eligible.length===0;Layout.fillWidth:true;Layout.fillHeight:true;verticalAlignment:Text.AlignVCenter;horizontalAlignment:Text.AlignHCenter;wrapMode:Text.WordWrap;text:"Aucun mix identifié dans cette bibliothèque. Créez une liste de morceaux similaires, ou affichez toutes les listes."}
        GridView {
            id:grid;visible:mosaic.eligible.length>0
            Layout.fillWidth:true;Layout.fillHeight:true;clip:true
            model:mosaic.eligible
            cacheBuffer:0
            onContentYChanged:refreshTimer.restart()
            onHeightChanged:refreshTimer.restart()
            onWidthChanged:refreshTimer.restart()
            cellWidth:Math.floor(width/Math.max(1,Math.floor(width/180)))
            cellHeight:222
            delegate:ItemDelegate {
                id:card;required property var modelData
                width:grid.cellWidth-10;height:grid.cellHeight-8
                Accessible.name:modelData.name
                function readyCovers(){
                    let n=0
                    for(let i=0;i<tiles.count;i++)if(tiles.itemAt(i)?.imageReady)n++
                    return n
                }
                onClicked:{mosaic.close();mosaic.chooseMix(Number(modelData.ordinal),modelData.name)}
                contentItem:ColumnLayout {
                    spacing:4
                    Grid {
                        id:coverGrid
                        Layout.alignment:Qt.AlignHCenter
                        readonly property int edge:Math.max(48,Math.min(76,Math.floor((card.width-22)/2)))
                        columns:2;rows:2;spacing:1
                        Repeater {
                            id:tiles;model:4
                            delegate:Rectangle {
                                required property int index
                                width:coverGrid.edge;height:width;color:mosaic.palette.midlight
                                readonly property var ids:mosaic.coverIds(card.modelData)
                                readonly property string imageSource:index<ids.length?(mosaic.thumbnails[ids[index]]||""):""
                                // Distinct representative IDs already selected by
                                // album/artist; suppress identical artwork bytes.
                                readonly property bool imageReady:coverImage.status===Image.Ready
                                readonly property bool duplicate:index>0&&imageSource.length>0&&ids.slice(0,index).some(id=>mosaic.thumbnails[id]===imageSource)
                                Label{anchors.centerIn:parent;text:"♪";font.pixelSize:25;color:mosaic.palette.mid;visible:!coverImage.visible}
                                Image{id:coverImage;anchors.fill:parent;source:parent.duplicate?"":parent.imageSource;visible:status===Image.Ready;fillMode:Image.PreserveAspectCrop;asynchronous:true;cache:false}
                            }
                        }
                    }
                    Label{Layout.fillWidth:true;text:card.modelData.name;font.bold:true;elide:Text.ElideRight;textFormat:Text.PlainText}
                    Label{Layout.fillWidth:true;elide:Text.ElideRight;opacity:0.75;text:{
                        const v=mosaic.tileCache[String(card.modelData.ordinal)]
                        if(v?.error)return "Résumé indisponible"
                        const n=v?.member_count
                        return n===undefined?"Pochettes en préparation…":n+" morceau"+(n===1?"":"x")
                    }}
                    Item{Layout.fillHeight:true}
                }
            }
            ScrollBar.vertical:ScrollBar{}
        }
        RowLayout {
            Layout.fillWidth:true
            Label{text:mosaic.cardCount+" liste"+(mosaic.cardCount===1?"":"s")}
            Item{Layout.fillWidth:true}
            BusyIndicator{running:mosaic.loading;visible:running;Layout.preferredWidth:28;Layout.preferredHeight:28}
            Button{text:"Fermer";onClicked:mosaic.close()}
        }
    }
}
