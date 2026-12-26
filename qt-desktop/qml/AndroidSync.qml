// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
import life.rockdock.desktop

ColumnLayout {
    id:page
    required property string catalogPath
    property string loadedPath:""
    property string destination:""
    property bool allTracks:false
    property var selectedTracks:({})
    property var excludedTracks:({})
    property var selectedLists:({})
    property int offset:0
    property var trackPage:({})
    property var lists:controller.playlists.length?JSON.parse(controller.playlists):[]
    property var preview:controller.report.length?JSON.parse(controller.report):({})
    signal smokeResult(bool success,string message)
    function startSmoke(){androidSmoke.start()}
    Timer{
        id:androidSmoke;interval:120;repeat:true
        property int phase:0
        property int ticks:0
        function fail(message){stop();page.smokeResult(false,message+" · "+controller.status)}
        onTriggered:{
            if(++ticks>600){fail("Android smoke timeout");return}
            if(phase===0){
                if(controller.busy||page.trackPage.count!==3||page.lists.length!==1)return
                const target=controller.smokeTarget()
                if(!target.length||!controller.smokeTargetEmpty()){fail("Unsafe fixture path");return}
                page.destination=target
                if(!playlistSelection.itemAtIndex(0))return
                playlistSelection.itemAtIndex(0).click();phase=1
            }else if(phase===1){
                const a=songSelection.itemAtIndex(0),b=songSelection.itemAtIndex(1),c=songSelection.itemAtIndex(2)
                if(!a||!b||!c)return
                if(!a.checked||!b.checked||c.checked){fail("Playlist checkboxes not propagated");return}
                b.click();c.click()
                if(b.checked||!c.checked||Object.keys(page.excludedTracks).length!==1){fail("Individual exclusion failed");return}
                previewButton.click()
                if(!controller.busy){fail("Preview did not start");return}
                cancelButton.click();phase=2
            }else if(phase===2){
                if(controller.busy)return
                if(page.preview.token||!controller.status.includes("annul")||!controller.smokeTargetEmpty()){fail("Preview cancel failed");return}
                previewButton.click();phase=3
            }else if(phase===3){
                if(controller.busy)return
                if(!page.preview.token||page.preview.tracks!==2||page.preview.playlists!==1||page.preview.adds!==3||page.preview.removes!==0||page.preview.applied||!controller.smokeTargetEmpty()){fail("Wrong dry-run");return}
                applyButton.click();phase=4
            }else if(phase===4){
                if(!confirmSync.visible)return
                confirmSync.standardButton(Dialog.Cancel).click()
                if(controller.busy||!controller.smokeTargetEmpty()){fail("Confirmation cancellation wrote files");return}
                applyButton.click();phase=5
            }else if(phase===5){
                if(!confirmSync.visible)return
                confirmSync.standardButton(Dialog.Ok).click();phase=6
            }else if(phase===6){
                if(controller.busy)return
                if(!page.preview.applied||page.preview.tracks!==2||page.preview.playlists!==1||controller.smokeTargetEmpty()){fail("Confirmed folder copy failed");return}
                stop();page.smokeResult(true,"Android checkbox/playlist/exclusion, cancelled preview, dry-run, modal cancel/confirm, local copy PASS")
            }
        }
    }
    function reloadTracks(){
        trackPage=JSON.parse(controller.tracksPage(search.text,offset,JSON.stringify(Object.keys(selectedLists))))
    }
    function refreshCatalog(){
        if(!visible||controller.busy||loadedPath===catalogPath)return
        loadedPath=catalogPath;selectedTracks={};excludedTracks={};selectedLists={};allTracks=false;offset=0
        controller.loadCatalog(catalogPath)
    }
    function change(){
        controller.invalidate()
    }
    onVisibleChanged:refreshCatalog()
    onCatalogPathChanged:refreshCatalog()
    Component.onCompleted:refreshCatalog()
    AndroidFolderController{id:controller
        onRevisionChanged:page.reloadTracks()
        onBusyChanged:if(!busy)page.refreshCatalog()
    }
    Timer{interval:100;running:controller.busy;repeat:true;onTriggered:controller.poll()}
    Timer{id:searchDebounce;interval:160;onTriggered:page.reloadTracks()}
    FolderDialog{id:folderPicker;title:"Choisir le dossier Musique monté";onAccepted:{page.destination=selectedFolder.toString();page.change()}}
    Label{text:"Android · Musicolet";font.bold:true;font.pixelSize:22}
    Label{text:"Sélectionnez les morceaux et listes, puis le dossier Musique local ou monté. Seul le sous-dossier « Wapititune Sync » est géré. Ni votre bibliothèque ni les autres fichiers du téléphone ne sont modifiés.";wrapMode:Text.WordWrap;Layout.fillWidth:true}
    RowLayout{
        Layout.fillWidth:true
        Button{text:"Choisir le dossier…";enabled:!controller.busy;onClicked:folderPicker.open()}
        TextField{Layout.fillWidth:true;readOnly:true;text:page.destination;placeholderText:"Dossier cible non sélectionné"}
    }
    CheckBox{text:"Toute la bibliothèque musicale";enabled:!controller.busy;checked:page.allTracks;onToggled:{page.allTracks=checked;page.selectedTracks={};page.excludedTracks={};page.change()}}
    RowLayout{
        Layout.fillWidth:true
        GroupBox{
            title:"Morceaux";Layout.fillWidth:true;Layout.preferredHeight:320
            ColumnLayout{
                anchors.fill:parent
                TextField{id:search;Layout.fillWidth:true;placeholderText:"Rechercher un titre ou artiste…";onTextChanged:{page.offset=0;searchDebounce.restart()}}
                ListView{
                    id:songSelection
                    Layout.fillWidth:true;Layout.fillHeight:true;clip:true;model:page.trackPage.rows||[]
                    delegate:CheckBox{
                        required property var modelData
                        width:ListView.view.width
                        text:modelData.title+(modelData.artist?" · "+modelData.artist:"")
                        enabled:!controller.busy
                        checked:!page.excludedTracks[modelData.id]&&(page.allTracks||modelData.playlist_selected||!!page.selectedTracks[modelData.id])
                        onToggled:{
                            let inc=Object.assign({},page.selectedTracks),exc=Object.assign({},page.excludedTracks)
                            if(checked){inc[modelData.id]=true;delete exc[modelData.id]}
                            else{delete inc[modelData.id];exc[modelData.id]=true}
                            page.selectedTracks=inc;page.excludedTracks=exc;page.change()
                        }
                    }
                    ScrollBar.vertical:ScrollBar{}
                }
                RowLayout{
                    Button{text:"‹";enabled:page.offset>0;onClicked:{page.offset-=100;page.reloadTracks()}}
                    Label{Layout.fillWidth:true;text:(page.trackPage.count?String(page.offset+1)+"–"+Math.min(page.offset+100,page.trackPage.count):"0")+" / "+(page.trackPage.count||0)}
                    Button{text:"›";enabled:page.offset+100<(page.trackPage.count||0);onClicked:{page.offset+=100;page.reloadTracks()}}
                }
            }
        }
        GroupBox{
            title:"Listes de lecture";Layout.fillWidth:true;Layout.preferredHeight:320
            ListView{
                id:playlistSelection
                anchors.fill:parent;clip:true;model:page.lists
                delegate:CheckBox{
                    required property var modelData
                    width:ListView.view.width;enabled:!controller.busy
                    text:modelData.title+" ("+modelData.count+")";checked:!!page.selectedLists[modelData.id]
                    onToggled:{let n=Object.assign({},page.selectedLists);if(checked)n[modelData.id]=true;else delete n[modelData.id];page.selectedLists=n;page.reloadTracks();page.change()}
                }
                ScrollBar.vertical:ScrollBar{}
            }
        }
    }
    RowLayout{
        Layout.fillWidth:true
        Button{id:previewButton;text:"Calculer l’aperçu";enabled:!controller.busy&&page.destination.length>0&&page.catalogPath.length>0
            onClicked:controller.preparePreview(page.destination,JSON.stringify({all_tracks:page.allTracks,tracks:Object.keys(page.selectedTracks),excluded_tracks:Object.keys(page.excludedTracks),playlists:Object.keys(page.selectedLists)}))}
        Button{id:cancelButton;text:"Annuler";enabled:controller.busy;onClicked:controller.cancel()}
        Button{text:"Actualiser la bibliothèque";enabled:!controller.busy&&page.catalogPath.length>0;onClicked:{page.loadedPath="";page.refreshCatalog()}}
    }
    BusyIndicator{running:controller.busy;visible:running}
    Label{text:controller.status;Layout.fillWidth:true;wrapMode:Text.WordWrap}
    GroupBox{
        title:page.preview.applied?"Synchronisation terminée":"Aperçu à confirmer"
        visible:!!page.preview.token;Layout.fillWidth:true
        ColumnLayout{
            anchors.fill:parent
            Label{text:page.preview.tracks+" morceaux · "+page.preview.playlists+" listes M3U8"}
            Label{text:page.preview.adds+" ajouts · "+page.preview.updates+" modifications · "+page.preview.removes+" retraits gérés · "+page.preview.unchanged+" inchangés"}
            Label{text:"Taille de la sélection : "+(Number(page.preview.total_bytes||0)/1048576).toFixed(1)+" Mio";wrapMode:Text.WordWrap;Layout.fillWidth:true}
            ListView{
                clip:true;Layout.fillWidth:true;Layout.preferredHeight:120;model:page.preview.changes||[]
                delegate:Label{required property var modelData;width:ListView.view.width;elide:Text.ElideRight;text:({add:"Ajouter",update:"Modifier",remove:"Retirer"}[modelData.operation]||modelData.operation)+" · "+modelData.path}
                ScrollBar.vertical:ScrollBar{}
            }
            Label{visible:(page.preview.change_count||0)>150;text:"150 premières modifications affichées sur "+page.preview.change_count}
            Button{id:applyButton;text:"Appliquer…";visible:!page.preview.applied;enabled:!controller.busy&&!!page.preview.token;onClicked:confirmSync.open()}
        }
    }
    Dialog{
        id:confirmSync;title:"Confirmer la synchronisation Android";modal:true;standardButtons:Dialog.Ok|Dialog.Cancel
        onAccepted:controller.applyPreview(page.preview.token)
        contentItem:Label{width:390;wrapMode:Text.WordWrap;text:"Écrire "+(page.preview.tracks||0)+" morceaux dans « Wapititune Sync » et retirer les "+(page.preview.removes||0)+" fichiers gérés désélectionnés ? La copie temporaire nécessite de l’espace supplémentaire. Aucun autre fichier ne sera effacé."}
    }
    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;color:palette.mid;text:"Adaptateur local expérimental. Android physique, USB-MTP et accès directs aux appareils non validés. Les listes sont écrites en chemins relatifs ; importez-les avec Musicolet."}
}
