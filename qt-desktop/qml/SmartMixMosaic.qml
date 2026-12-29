// SPDX-License-Identifier: AGPL-3.0-only
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Central library browser. Playlist identities are the existing read-only
// projection; only the visible/neighboring rows request bounded cover summaries.
Pane {
    id: mosaic
    property string catalogue: ""
    property var playlists: []
    property var thumbnails: ({})
    property var results: ({})
    property bool loading: false
    property bool allLists: true
    property bool listMode: false
    property string folderPid: ""
    property string query: ""
    readonly property bool opened:visible
    readonly property var groupDefinitions:[{key:"mix",label:qsTranslate("WapitituneUI", "Genius et mix")},{key:"smart",label:qsTranslate("WapitituneUI", "Listes intelligentes")},{key:"ordinary",label:qsTranslate("WapitituneUI", "Listes ordinaires")},{key:"folder",label:qsTranslate("WapitituneUI", "Dossiers")}]
    function kind(p){if(p.folder)return "folder";if(p.smart_kind==="genius"||!!p.recommendation)return "mix";if(p.smart)return "smart";return "ordinary"}
    readonly property var folderMatches:folderPid?playlists.filter(p=>p.folder&&p.persistent_id===folderPid&&!p.system&&p.visible!==false):[]
    readonly property var grouped:{
        const groups={mix:[],smart:[],ordinary:[],folder:[]};const q=query.trim().toLocaleLowerCase()
        for(const p of playlists){
            if(p.system||p.visible===false||(!allLists&&!p.smart&&!p.recommendation)||folderPid&&(folderMatches.length!==1||p.parent_id!==folderPid))continue
            if(q&&!String(p.name||"").toLocaleLowerCase().includes(q))continue
            groups[kind(p)].push(p)
        }
        return groups
    }
    readonly property var eligible:{let rows=[];for(const g of groupDefinitions)rows=rows.concat(grouped[g.key]);return rows}
    readonly property int cardCount:eligible.length
    readonly property int columns:listMode?1:Math.max(1,Math.floor(list.width/180))
    readonly property var visualRows:{
        const out=[];let at=0
        for(const def of groupDefinitions){const cards=grouped[def.key];if(!cards.length)continue
            out.push({header:true,label:def.label,count:cards.length,start:-1,cards:[]})
            for(let i=0;i<cards.length;i+=columns){const members=cards.slice(i,i+columns);out.push({header:false,label:def.label,start:at,cards:members});at+=members.length}
        }
        return out
    }
    property var tileCache: ({})
    property var requested: []
    readonly property int cachedCount:Object.keys(tileCache).length
    signal requestPage(var ids)
    signal requestCover(string id)
    signal chooseMix(int ordinal,string name)
    signal chooseFolder(string pid)
    signal showRequested()
    signal leaveRequested()
    signal modeRequested(bool listMode)
    signal filterRequested(bool allLists)
    function open(){showRequested()}
    function close(){leaveRequested()}
    function visibleCards(){
        let first=list.indexAt(1,list.contentY+2)
        if(first<0)first=list.indexAt(1,list.contentY+Math.max(2,list.height/2))
        if(first<0)first=0
        const visible=[],before=[],after=[]
        for(let i=Math.max(0,first-2);i<Math.min(visualRows.length,first+40);i++){
            const row=visualRows[i];if(row.header)continue
            const item=list.itemAtIndex(i);if(!item)continue
            const dest=item.y+item.height<=list.contentY?before:item.y>=list.contentY+list.height?after:visible
            dest.push(...row.cards.filter(p=>!p.folder))
        }
        return visible.concat(before.slice(-columns),after.slice(0,columns)).slice(0,32)
    }
    function reset(){requested=[];tileCache={};requestPage([]);if(visible)refreshTimer.restart()}
    function reload(){
        if(!visible)return
        const cards=visibleCards();const keep=new Set(cards.map(p=>String(p.ordinal)));const fresh={}
        for(const id of Object.keys(tileCache))if(keep.has(id))fresh[id]=tileCache[id]
        if(Object.keys(fresh).length!==cachedCount)tileCache=fresh
        if(loading)return
        const batch=cards.filter(p=>!Object.prototype.hasOwnProperty.call(tileCache,String(p.ordinal))).slice(0,12).map(p=>Number(p.ordinal))
        if(batch.length){requested=batch;requestPage(batch)}
    }
    onVisibleChanged:{if(visible)list.positionViewAtBeginning();reset()}
    onEligibleChanged:if(visible){list.positionViewAtBeginning();reset()}
    onCatalogueChanged:if(visible){list.positionViewAtBeginning();reset()}
    Timer{id:refreshTimer;interval:80;onTriggered:mosaic.reload()}
    function rowIndex(index){return visualRows.findIndex(r=>!r.header&&index>=r.start&&index<r.start+r.cards.length)}
    function cardAt(index){let row=rowIndex(index);const item=list.itemAtIndex(row);return item?item.cardsRepeater.itemAt(index-visualRows[row].start):null}
    function scrollTo(index){const row=rowIndex(index);if(index===0)list.positionViewAtBeginning();else if(row>=0)list.positionViewAtIndex(row,ListView.Contain);refreshTimer.restart()}
    function coverIds(p){return tileCache[String(p.ordinal)]?.cover_ids||[]}
    function requestVisible(){if(visible)for(const p of visibleCards())for(const id of coverIds(p))if(!Object.prototype.hasOwnProperty.call(thumbnails,id))requestCover(String(id))}
    onResultsChanged:{
        if(!visible)return
        const keep=new Set(visibleCards().map(p=>String(p.ordinal)));const next={}
        for(const id of Object.keys(tileCache))if(keep.has(id))next[id]=tileCache[id]
        for(const id of requested)if(keep.has(String(id))&&Object.prototype.hasOwnProperty.call(results,String(id)))next[String(id)]=results[String(id)]
        tileCache=next;requestVisible()
    }
    onLoadingChanged:if(!loading&&visible){requested=[];refreshTimer.restart()}
    Timer{interval:250;repeat:true;running:mosaic.visible;onTriggered:{mosaic.reload();mosaic.requestVisible()}}
    ColumnLayout{
        anchors.fill:parent;spacing:8
        RowLayout{Layout.fillWidth:true
            Label{text:mosaic.allLists?qsTranslate("WapitituneUI", "Listes de lecture"):qsTranslate("WapitituneUI", "Genius et listes intelligentes");font.pixelSize:26;font.bold:true;Layout.fillWidth:true;elide:Text.ElideRight}
            ToolButton{icon.source:"qrc:/wapititune/icons/grid.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;checkable:true;checked:!mosaic.listMode;Accessible.name:qsTranslate("WapitituneUI", "Mosaïque des listes");onClicked:mosaic.modeRequested(false)}
            ToolButton{icon.source:"qrc:/wapititune/icons/list.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;checkable:true;checked:mosaic.listMode;Accessible.name:qsTranslate("WapitituneUI", "Vue en liste");onClicked:mosaic.modeRequested(true)}
        }
        RowLayout{Layout.fillWidth:true
            Button{visible:mosaic.folderPid.length>0;text:qsTranslate("WapitituneUI", "‹ Toutes les listes");onClicked:mosaic.chooseFolder("")}
            Label{visible:mosaic.folderPid.length>0;text:mosaic.folderMatches.length===1?mosaic.folderMatches[0].name:qsTranslate("WapitituneUI", "Dossier indéterminé");font.bold:true;Layout.fillWidth:true;elide:Text.ElideRight;textFormat:Text.PlainText}
            CheckBox{text:qsTranslate("WapitituneUI", "Toutes les listes");checked:mosaic.allLists;onToggled:mosaic.filterRequested(checked)}
            Item{Layout.fillWidth:true}
            Label{text:mosaic.cardCount+qsTranslate("WapitituneUI", " élément(s)");color:mosaic.palette.mid}
        }
        Label{visible:mosaic.eligible.length===0;Layout.fillWidth:true;Layout.fillHeight:true;horizontalAlignment:Text.AlignHCenter;verticalAlignment:Text.AlignVCenter;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Aucune liste dans cette vue.")}
        ListView{
            id:list;visible:mosaic.eligible.length>0;Layout.fillWidth:true;Layout.fillHeight:true;clip:true
            model:mosaic.visualRows;cacheBuffer:mosaic.listMode?160:240
            onContentYChanged:refreshTimer.restart();onHeightChanged:refreshTimer.restart();onWidthChanged:refreshTimer.restart()
            delegate:Item{
                id:groupRow;required property var modelData
                width:ListView.view.width;height:modelData.header?34:(mosaic.listMode?72:222)
                property alias cardsRepeater:cards
                Label{visible:groupRow.modelData.header;anchors.fill:parent;leftPadding:8;text:groupRow.modelData.label+" · "+groupRow.modelData.count;font.bold:true;font.pixelSize:14;verticalAlignment:Text.AlignVCenter}
                RowLayout{anchors.fill:parent;visible:!groupRow.modelData.header;spacing:8
                    Repeater{id:cards;model:groupRow.modelData.cards
                        delegate:ItemDelegate{
                            id:card;required property var modelData
                            Layout.preferredWidth:Math.floor(groupRow.width/mosaic.columns)-8;Layout.minimumWidth:Layout.preferredWidth;Layout.maximumWidth:Layout.preferredWidth;Layout.fillHeight:true
                            Accessible.name:modelData.name;enabled:!modelData.folder||!!modelData.persistent_id&&mosaic.playlists.filter(p=>p.folder&&p.persistent_id===modelData.persistent_id).length===1
                            function readyCovers(){let n=0;for(let i=0;i<tiles.count;i++)if(tiles.itemAt(i)?.imageReady)n++;return n}
                            onClicked:if(modelData.folder)mosaic.chooseFolder(modelData.persistent_id);else mosaic.chooseMix(Number(modelData.ordinal),modelData.name)
                            contentItem:GridLayout{
                                columns:mosaic.listMode?2:1;rows:mosaic.listMode?1:2;columnSpacing:10;rowSpacing:4
                                Grid{id:coverGrid;Layout.alignment:Qt.AlignHCenter;columns:2;rows:2;spacing:1
                                    readonly property int edge:mosaic.listMode?23:Math.max(48,Math.min(76,Math.floor((card.width-22)/2)))
                                    visible:!card.modelData.folder
                                    Repeater{id:tiles;model:card.modelData.folder?0:4;delegate:Rectangle{
                                        required property int index;width:coverGrid.edge;height:width;color:mosaic.palette.midlight
                                        readonly property var ids:mosaic.coverIds(card.modelData)
                                        readonly property string imageSource:index<ids.length?(mosaic.thumbnails[ids[index]]||""):""
                                        readonly property bool imageReady:coverImage.status===Image.Ready
                                        readonly property bool duplicate:index>0&&imageSource.length>0&&ids.slice(0,index).some(id=>mosaic.thumbnails[id]===imageSource)
                                        Image{anchors.centerIn:parent;source:"qrc:/wapititune/icons/placeholder-music.svg";width:mosaic.listMode?14:28;height:width;visible:!coverImage.visible}
                                        Image{id:coverImage;anchors.fill:parent;source:parent.duplicate?"":parent.imageSource;visible:status===Image.Ready;fillMode:Image.PreserveAspectCrop;asynchronous:true;cache:false}
                                    }}
                                }
                                Image{visible:card.modelData.folder;Layout.alignment:Qt.AlignHCenter;source:"qrc:/wapititune/icons/placeholder-folder.svg";Layout.preferredWidth:mosaic.listMode?34:72;Layout.preferredHeight:Layout.preferredWidth;sourceSize.width:72;sourceSize.height:72}
                                ColumnLayout{Layout.fillWidth:true;spacing:3
                                    Label{Layout.fillWidth:true;text:card.modelData.name;font.bold:true;elide:Text.ElideRight;textFormat:Text.PlainText}
                                    Label{Layout.fillWidth:true;elide:Text.ElideRight;opacity:.75;text:{
                                        if(card.modelData.folder)return "Dossier"
                                        const v=mosaic.tileCache[String(card.modelData.ordinal)];if(v?.error)return "Résumé indisponible"
                                        const n=v?.member_count;return n===undefined?"Pochettes en préparation…":n+" morceau"+(n===1?"":"x")
                                    }}
                                    Item{Layout.fillHeight:true;visible:!mosaic.listMode}
                                }
                            }
                        }
                    }
                    Item{Layout.fillWidth:true}
                }
            }
            ScrollBar.vertical:ScrollBar{}
        }
        RowLayout{Layout.fillWidth:true;Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;color:mosaic.palette.mid;text:qsTranslate("WapitituneUI", "Types reconnus uniquement : les anciennes listes sans marqueur restent ordinaires.")} BusyIndicator{running:mosaic.loading;visible:running;Layout.preferredWidth:28;Layout.preferredHeight:28}}
    }
}
