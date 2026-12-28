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
    property string destinationError:""
    property bool exportOnly:false
    property bool allTracks:false
    property var selectedTracks:({})
    property var excludedTracks:({})
    property var selectedLists:({})
    property var trackWindows:({})
    property var trackPage:({})
    property var lists:controller.playlists.length?JSON.parse(controller.playlists):[]
    property var preview:controller.report.length?JSON.parse(controller.report):({})
    signal smokeResult(bool success,string message)
    property bool smokePortable:false
    function startSmoke(portable){smokePortable=!!portable;androidSmoke.start()}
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
                if(page.smokePortable&&!page.exportOnly)portableChoice.click()
                if(page.smokePortable!==page.exportOnly){fail("Wrong transfer mode");return}
                page.selectDestination("mtp:/Synthetic Phone/Music")
                if(page.destination.length||!page.destinationError.includes("Exporter localement")||previewButton.enabled||controller.busy||!controller.smokeTargetEmpty()){fail("MTP selection not blocked immediately");return}
                page.selectDestination("file://remote.invalid/music")
                if(page.destination.length||!page.destinationError.includes("distante")||previewButton.enabled||controller.busy||!controller.smokeTargetEmpty()){fail("Remote file URI not blocked immediately");return}
                const localUri="file://localhost"+encodeURI(target)
                page.selectDestination(localUri)
                if(page.destination!==localUri||page.destinationError.length){fail("Local file URL refused");return}
                page.selectDestination(target)
                if(page.destination!==target||page.destinationError.length){fail("Local selection refused");return}
                if(!playlistSelection.itemAtIndex(0))return
                playlistSelection.itemAtIndex(0).click();phase=1
            }else if(phase===1){
                const a=songSelection.itemAtIndex(0),b=songSelection.itemAtIndex(1),c=songSelection.itemAtIndex(2)
                if(!a||!b||!c)return
                if(!a.checked||!b.checked||c.checked){fail("Playlist checkboxes not propagated");return}
                b.click();c.click()
                if(b.checked||!c.checked||Object.keys(page.excludedTracks).length!==1){fail("Individual exclusion failed");return}
                const validTarget=page.destination, selectionBefore=JSON.stringify([page.selectedTracks,page.excludedTracks,page.selectedLists])
                page.selectDestination("MTP:/Synthetic Phone/Music")
                if(page.destination.length||JSON.stringify([page.selectedTracks,page.excludedTracks,page.selectedLists])!==selectionBefore){fail("Rejected destination changed selection");return}
                page.selectDestination("file://localhost"+encodeURI(validTarget))
                if(page.destinationError.length){fail("Local file URL conversion refused");return}
                previewButton.click()
                if(!controller.busy){fail("Preview did not start");return}
                cancelButton.click();phase=2
            }else if(phase===2){
                if(controller.busy)return
                if(page.preview.token||!controller.status.includes("annul")||!controller.smokeTargetEmpty()){fail("Preview cancel failed");return}
                previewButton.click();phase=3
            }else if(phase===3){
                if(controller.busy)return
                if(!page.preview.token||page.preview.tracks!==2||page.preview.playlists!==1||page.preview.adds!==3||page.preview.removes!==0||page.preview.applied||!!page.preview.export_only!==page.smokePortable||!controller.smokeTargetEmpty()){fail("Wrong dry-run");return}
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
                if(page.smokePortable&&(!page.preview.export_only||!page.preview.export_directory||page.preview.checksum_file!=="SHA256SUMS")){fail("Wrong portable receipt");return}
                stop();page.smokeResult(true,page.smokePortable?"Android portable local export checkbox/playlist/cancel/confirmation PASS":"Android checkbox/playlist/exclusion, cancelled preview, dry-run, modal cancel/confirm, local copy PASS")
            }
        }
    }
    function startVirtualSmoke(){androidVirtualSmoke.start()}
    Timer{id:androidVirtualSmoke;interval:120;repeat:true;property int phase:0;property int ticks:0
        function fail(msg){stop();page.smokeResult(false,msg)}
        onTriggered:{
            if(++ticks>200){fail("Android virtual timeout "+phase);return}
            if(controller.busy)return
            if(phase===0){
                if(Number(page.trackPage.count||0)!==220||page.lists.length!==1)return
                songSelection.positionViewAtIndex(219,ListView.End);androidWindowTimer.restart();phase=1
            }else if(phase===1){
                const item=songSelection.itemAtIndex(219);if(!item||!item.enabled)return
                if(page.trackAt(219).id!=="220"||Object.keys(page.trackWindows).length>5){fail("last Android window");return}
                item.click();if(!page.selectedTracks["220"]){fail("last select");return}
                playlistSelection.itemAtIndex(0).click();phase=2
            }else if(phase===2){
                if(!page.trackAt(219))return
                const item=songSelection.itemAtIndex(219);if(!item||!item.checked){fail("playlist reload selection");return}
                songSelection.positionViewAtIndex(0,ListView.Beginning);androidWindowTimer.restart();phase=3
            }else if(phase===3){
                const item=songSelection.itemAtIndex(0);if(!item||!item.enabled)return
                if(!item.checked){fail("playlist checkbox missing");return}
                item.click();if(!page.excludedTracks["1"]||!page.selectedTracks["220"]||Object.keys(page.selectedLists).length!==1||page.destination.length||page.preview.token){fail("selection or no-write gate");return}
                stop();page.smokeResult(true,"Android continuous rows and stable playlist/exclusion, no destination or transfer PASS")
            }
        }
    }
    function reloadTracks(reset){
        trackPage=JSON.parse(controller.tracksPage(search.text,0,JSON.stringify(Object.keys(selectedLists))))
        trackWindows={"0":trackPage.rows||[]}
        if(reset!==false)songSelection.positionViewAtBeginning()
        androidWindowTimer.restart()
    }
    function trackAt(index){const rows=trackWindows[String(Math.floor(index/100))];return rows?rows[index%100]||null:null}
    function prefetchTracks(){
        const count=Number(trackPage.count||0);if(!count||!visible)return
        const first=Math.floor(Math.max(0,songSelection.contentY-songSelection.originY)/32),last=Math.min(count-1,first+Math.ceil(songSelection.height/32)+2)
        const lo=Math.max(0,Math.floor(first/100)-1),hi=Math.min(Math.floor((count-1)/100),Math.floor(last/100)+1)
        let next={}
        for(let p=lo;p<=hi;p++)next[String(p)]=trackWindows[String(p)]||JSON.parse(controller.tracksPage(search.text,p*100,JSON.stringify(Object.keys(selectedLists)))).rows||[]
        trackWindows=next
    }
    Timer{id:androidWindowTimer;interval:12;onTriggered:page.prefetchTracks()}
    function refreshCatalog(){
        if(!visible||controller.busy||loadedPath===catalogPath)return
        loadedPath=catalogPath;selectedTracks={};excludedTracks={};selectedLists={};allTracks=false;trackWindows={}
        controller.loadCatalog(catalogPath)
    }
    function change(){
        controller.invalidate()
    }
    function selectDestination(value){
        // Only lexical URL/path validation: no device, KIO or filesystem I/O.
        destinationError=controller.destinationHelp(value)
        destination=destinationError.length?"":value
        change()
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
    FolderDialog{id:folderPicker;title:page.exportOnly?qsTranslate("WapitituneUI", "Choisir un dossier local pour l’export"):qsTranslate("WapitituneUI", "Choisir le dossier Musique monté");onAccepted:page.selectDestination(selectedFolder.toString())}
    Label{text:qsTranslate("WapitituneUI", "Android · Musicolet");font.bold:true;font.pixelSize:22}
    Label{text:qsTranslate("WapitituneUI", "Sélectionnez les morceaux et listes, puis choisissez comment les transférer. Le mode synchronisation exige un dossier Linux monté prenant en charge la publication atomique; il ne gère que « Wapititune Sync ».");wrapMode:Text.WordWrap;Layout.fillWidth:true}
    RadioButton{text:qsTranslate("WapitituneUI", "Synchroniser un dossier Linux monté (géré)");checked:!page.exportOnly;enabled:!controller.busy
        onClicked:{if(page.exportOnly){page.exportOnly=false;page.destination="";page.destinationError="";page.change()}}}
    RadioButton{id:portableChoice;text:qsTranslate("WapitituneUI", "Exporter localement (MTP / FAT / exFAT)");checked:page.exportOnly;enabled:!controller.busy
        onClicked:{if(!page.exportOnly){page.exportOnly=true;page.destination="";page.destinationError="";page.change()}}}
    Label{visible:page.exportOnly;text:qsTranslate("WapitituneUI", "Choisissez un dossier de l’ordinateur distinct de la bibliothèque. Un nouveau dossier d’export sera créé, sans lire ni modifier le téléphone ou une ancienne synchronisation.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
    RowLayout{
        Layout.fillWidth:true
        Button{text:page.exportOnly?qsTranslate("WapitituneUI", "Choisir le dossier local…"):qsTranslate("WapitituneUI", "Choisir le dossier…");enabled:!controller.busy;onClicked:folderPicker.open()}
        TextField{Layout.fillWidth:true;readOnly:true;text:page.destination;placeholderText:qsTranslate("WapitituneUI", "Dossier cible non sélectionné")}
    }
    Label{visible:page.destinationError.length>0;text:page.destinationError;wrapMode:Text.WordWrap;Layout.fillWidth:true;color:"#b24040"}
    CheckBox{text:qsTranslate("WapitituneUI", "Toute la bibliothèque musicale");enabled:!controller.busy;checked:page.allTracks;onToggled:{page.allTracks=checked;page.selectedTracks={};page.excludedTracks={};page.change()}}
    RowLayout{
        Layout.fillWidth:true
        GroupBox{
            title:qsTranslate("WapitituneUI", "Morceaux");Layout.fillWidth:true;Layout.preferredHeight:320
            ColumnLayout{
                anchors.fill:parent
                TextField{id:search;Layout.fillWidth:true;placeholderText:qsTranslate("WapitituneUI", "Rechercher un titre ou artiste…");onTextChanged:searchDebounce.restart()}
                ListView{
                    id:songSelection
                    Layout.fillWidth:true;Layout.fillHeight:true;clip:true;model:Number(page.trackPage.count||0)
                    cacheBuffer:64;onContentYChanged:androidWindowTimer.restart();onHeightChanged:androidWindowTimer.restart()
                    delegate:CheckBox{
                        required property var modelData;required property int index
                        readonly property var row:page.trackAt(index)||({})
                        width:ListView.view.width;height:32
                        text:(row.title||"")+(row.artist?" · "+row.artist:"")
                        enabled:!!row.id&&!controller.busy
                        checked:!page.excludedTracks[row.id]&&(page.allTracks||row.playlist_selected||!!page.selectedTracks[row.id])
                        onToggled:{
                            if(!row.id)return
                            let inc=Object.assign({},page.selectedTracks),exc=Object.assign({},page.excludedTracks)
                            if(checked){inc[row.id]=true;delete exc[row.id]}
                            else{delete inc[row.id];exc[row.id]=true}
                            page.selectedTracks=inc;page.excludedTracks=exc;page.change()
                        }
                    }
                    ScrollBar.vertical:ScrollBar{}
                }
                Label{Layout.fillWidth:true;text:(page.trackPage.count||0)+qsTranslate("WapitituneUI", " résultat(s)")}
            }
        }
        GroupBox{
            title:qsTranslate("WapitituneUI", "Listes de lecture");Layout.fillWidth:true;Layout.preferredHeight:320
            ListView{
                id:playlistSelection
                anchors.fill:parent;clip:true;model:page.lists
                delegate:CheckBox{
                    required property var modelData
                    width:ListView.view.width;enabled:!controller.busy
                    text:modelData.title+" ("+modelData.count+")";checked:!!page.selectedLists[modelData.id]
                    onToggled:{let n=Object.assign({},page.selectedLists);if(checked)n[modelData.id]=true;else delete n[modelData.id];page.selectedLists=n;page.reloadTracks(false);page.change()}
                }
                ScrollBar.vertical:ScrollBar{}
            }
        }
    }
    RowLayout{
        Layout.fillWidth:true
        Button{id:previewButton;text:qsTranslate("WapitituneUI", "Calculer l’aperçu");enabled:!controller.busy&&page.destination.length>0&&page.catalogPath.length>0
            onClicked:{
                const s=JSON.stringify({all_tracks:page.allTracks,tracks:Object.keys(page.selectedTracks),excluded_tracks:Object.keys(page.excludedTracks),playlists:Object.keys(page.selectedLists)})
                if(page.exportOnly)controller.preparePortableExport(page.destination,s)
                else controller.preparePreview(page.destination,s)
            }}
        Button{id:cancelButton;text:qsTranslate("WapitituneUI", "Annuler");enabled:controller.busy;onClicked:controller.cancel()}
        Button{text:qsTranslate("WapitituneUI", "Actualiser la bibliothèque");enabled:!controller.busy&&page.catalogPath.length>0;onClicked:{page.loadedPath="";page.refreshCatalog()}}
    }
    BusyIndicator{running:controller.busy;visible:running}
    Label{text:qsTranslate("WapitituneStatus",controller.status);Layout.fillWidth:true;wrapMode:Text.WordWrap}
    GroupBox{
        title:page.preview.export_only?(page.preview.applied?qsTranslate("WapitituneUI", "Export local prêt à copier"):qsTranslate("WapitituneUI", "Aperçu de l’export local")):page.preview.applied?qsTranslate("WapitituneUI", "Synchronisation terminée"):qsTranslate("WapitituneUI", "Aperçu à confirmer")
        visible:!!page.preview.token;Layout.fillWidth:true
        ColumnLayout{
            anchors.fill:parent
            Label{text:page.preview.tracks+qsTranslate("WapitituneUI", " morceaux · ")+page.preview.playlists+qsTranslate("WapitituneUI", " listes M3U8")}
            Label{text:page.preview.adds+qsTranslate("WapitituneUI", " ajouts · ")+page.preview.updates+qsTranslate("WapitituneUI", " modifications · ")+page.preview.removes+qsTranslate("WapitituneUI", " retraits gérés · ")+page.preview.unchanged+qsTranslate("WapitituneUI", " inchangés")}
            Label{text:qsTranslate("WapitituneUI", "Taille de la sélection : ")+(Number(page.preview.total_bytes||0)/1048576).toFixed(1)+qsTranslate("WapitituneUI", " Mio");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            Label{visible:!!page.preview.export_only;text:qsTranslate("WapitituneUI", "Nouveau dossier d’export");font.bold:true}
            TextField{visible:!!page.preview.export_only;text:page.preview.export_directory||"";readOnly:true;selectByMouse:true;Layout.fillWidth:true}
            Label{visible:(page.preview.fat32_oversized_files||0)>0;text:page.preview.fat32_oversized_files+qsTranslate("WapitituneUI", " fichier(s) dépassent la limite de 4 Gio par fichier de FAT32. Ne les copiez pas sur un volume FAT32.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            Label{visible:!!page.preview.export_only&&!!page.preview.applied;text:qsTranslate("WapitituneUI", "Ouvrez le dossier local dans Dolphin, puis copiez le dossier d’export complet vers Musique sur le téléphone. S’il existe déjà, annulez toute demande de fusion/remplacement. Importez les fichiers M3U8 dans Musicolet. SHA256SUMS permet de contrôler l’intégrité. Aucun ancien dossier n’a été supprimé et aucun transfert n’a été lancé par Wapititune.");Layout.fillWidth:true;wrapMode:Text.WordWrap}

            ListView{
                clip:true;Layout.fillWidth:true;Layout.preferredHeight:120;model:page.preview.changes||[]
                delegate:Label{required property var modelData;width:ListView.view.width;elide:Text.ElideRight;text:({add:"Ajouter",update:"Modifier",remove:qsTranslate("WapitituneUI", "Retirer")}[modelData.operation]||modelData.operation)+" · "+modelData.path}
                ScrollBar.vertical:ScrollBar{}
            }
            Label{visible:(page.preview.change_count||0)>150;text:qsTranslate("WapitituneUI", "150 premières modifications affichées sur ")+page.preview.change_count}
            Button{id:applyButton;text:page.preview.export_only?qsTranslate("WapitituneUI", "Créer l’export…"):qsTranslate("WapitituneUI", "Appliquer…");visible:!page.preview.applied;enabled:!controller.busy&&!!page.preview.token;onClicked:confirmSync.open()}
        }
    }
    Dialog{
        id:confirmSync;title:page.preview.export_only?qsTranslate("WapitituneUI", "Confirmer l’export portable"):qsTranslate("WapitituneUI", "Confirmer la synchronisation Android");modal:true;standardButtons:Dialog.Ok|Dialog.Cancel
        onAccepted:controller.applyPreview(page.preview.token)
        contentItem:Label{width:390;wrapMode:Text.WordWrap;text:page.preview.export_only?("Créer un nouveau dossier local avec "+(page.preview.tracks||0)+qsTranslate("WapitituneUI", " morceaux, les listes et les empreintes vérifiées ? Aucun appareil, ancien dossier ou fichier existant ne sera modifié. La copie vers le téléphone reste manuelle.")):("Écrire "+(page.preview.tracks||0)+qsTranslate("WapitituneUI", " morceaux dans « Wapititune Sync » et retirer les ")+(page.preview.removes||0)+qsTranslate("WapitituneUI", " fichiers gérés désélectionnés ? La copie temporaire nécessite de l’espace supplémentaire. Aucun autre fichier ne sera effacé."))}
    }
    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;color:palette.mid;text:qsTranslate("WapitituneUI", "Adaptateur local expérimental. Android physique, transferts MTP automatiques et import Musicolet non validés. L’export local est une alternative manuelle, pas une synchronisation du téléphone. Les listes utilisent des chemins relatifs.")}
}
