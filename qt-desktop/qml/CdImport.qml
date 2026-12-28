// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
import life.rockdock.desktop

ColumnLayout{
    id:page
    property string destination:""
    property var disc:({})
    property var selected:({})
    property var titleOverrides:({})
    property var artistOverrides:({})
    property var drives:controller.drives.length?JSON.parse(controller.drives):[]
    property var preview:controller.report.length?JSON.parse(controller.report):({})
    property var editions:controller.releaseCandidates.length?JSON.parse(controller.releaseCandidates):[]
    property int chosenEdition:-1
    onEditionsChanged:chosenEdition=-1
    property bool canAddToLibrary:false
    signal addToLibrary(string folder)
    signal smokeResult(bool success,string message)
    function startSmoke(){cdSmoke.start()}
    Timer{
        id:cdSmoke;interval:120;repeat:true
        property int phase:0
        property int ticks:0
        function fail(message){stop();page.smokeResult(false,message+" · "+controller.status)}
        onTriggered:{
            if(++ticks>600){fail("CD smoke timeout");return}
            if(phase===0){
                if(controller.busy||page.drives.length||controller.discData.length||controller.inspectedDevice.length){fail("CD automatically read a device");return}
                const target=controller.smokeTarget()
                if(!target.length||!controller.smokeTargetEmpty()){fail("Unsafe CD fixture path");return}
                page.destination=target;detectButton.click();phase=1
            }else if(phase===1){
                if(controller.busy)return
                if(page.drives.length!==1||!controller.encodeAvailable||controller.discData.length||!String(driveChoice.currentValue).includes("synthetic-cd-only")){fail("Mock discovery failed");return}
                readButton.click();phase=2
            }else if(phase===2){
                if(controller.busy)return
                if((page.disc.tracks||[]).length!==2||!controller.inspectedDevice.includes("synthetic-cd-only")){fail("Mock TOC failed");return}
                const second=cdTracksView.itemAtIndex(1)
                if(!second)return
                album.text="Manual CD";albumArtist.text="Manual Artist";genre.text="Test";year.text="1999"
                second.selectionBox.click()
                if(second.selectionBox.checked||Object.keys(page.selected).length!==1||controller.discId.length!==28){fail("CD checkbox/Disc ID failed");return}
                metadataLookup.click();phase=20
            }else if(phase===20){
                if(!confirmMetadata.visible)return
                confirmMetadata.standardButton(Dialog.Cancel).click()
                if(controller.busy||page.editions.length||album.text!=="Manual CD"){fail("Unconfirmed lookup altered metadata");return}
                metadataLookup.click();phase=21
            }else if(phase===21){
                if(!confirmMetadata.visible)return
                confirmMetadata.standardButton(Dialog.Ok).click();phase=22
            }else if(phase===22){
                if(controller.busy)return
                if(page.editions.length!==2||page.chosenEdition!==-1||album.text!=="Manual CD"||Object.keys(page.selected).length!==1){fail("Mock release preview auto-applied");return}
                page.chosenEdition=1;editionApply.click();phase=23
            }else if(phase===23){
                if(!confirmEdition.visible)return
                confirmEdition.standardButton(Dialog.Cancel).click()
                if(album.text!=="Manual CD"){fail("Cancelled edition applied");return}
                editionApply.click();phase=24
            }else if(phase===24){
                if(!confirmEdition.visible)return
                confirmEdition.standardButton(Dialog.Ok).click()
                if(album.text!=="Synthetic CD"||albumArtist.text!=="Fictif"||year.text!=="2001"||genre.text!=="Test"||page.titleOverrides[1]!=="Synthetic first"||Object.keys(page.selected).length!==1){fail("Confirmed edition metadata/selection mismatch");return}
                formatChoice.currentIndex=1;quality.currentIndex=5
                prepareButton.click()
                if(!page.preview.token||page.preview.tracks.length!==1||page.preview.total_pcm_bytes!==176400||!controller.smokeTargetEmpty()){fail("CD dry-run failed");return}
                importButton.click();phase=3
            }else if(phase===3){
                if(!confirmImport.visible)return
                confirmImport.standardButton(Dialog.Cancel).click()
                if(controller.busy||!controller.smokeTargetEmpty()){fail("CD modal cancellation wrote files");return}
                importButton.click();phase=4
            }else if(phase===4){
                if(!confirmImport.visible)return
                confirmImport.standardButton(Dialog.Ok).click()
                if(!controller.busy){fail("CD import did not start");return}
                cancelButton.click();phase=5
            }else if(phase===5){
                if(controller.busy)return
                if(page.preview.token||!controller.status.includes("annul")||!controller.smokeTargetEmpty()){fail("CD worker cancel failed");return}
                prepareButton.click()
                if(!page.preview.token){fail("CD repeated preview failed");return}
                importButton.click();phase=6
            }else if(phase===6){
                if(!confirmImport.visible)return
                confirmImport.standardButton(Dialog.Ok).click();phase=7
            }else if(phase===7){
                if(controller.busy)return
                if(!page.preview.applied||controller.completed!==1||controller.total!==1||controller.smokeTargetEmpty()){fail("CD mock encoded album failed");return}
                stop();page.smokeResult(true,"CD explicit mock TOC, checkbox/metadata/format, dry-run, modal + worker cancel, verified encoding PASS")
            }
        }
    }
    function change(){controller.invalidate()}
    function resetMetadata(){
        disc=controller.discData.length?JSON.parse(controller.discData):({})
        selected={};titleOverrides={};artistOverrides={}
        album.text=disc.album||"";albumArtist.text=disc.album_artist||""
        year.text=disc.year?String(disc.year):"";genre.text=disc.genre||""
        let n={};for(let t of disc.tracks||[])n[t.number]=true;selected=n
    }
    function editTrack(which,number,value){
        let n=Object.assign({},which==="title"?titleOverrides:artistOverrides);n[number]=value
        if(which==="title")titleOverrides=n;else artistOverrides=n
        change()
    }
    function metadata(){
        return {album:album.text,album_artist:albumArtist.text,year:year.text.length?Number(year.text):null,genre:genre.text,
            tracks:(disc.tracks||[]).map(t=>({number:t.number,title:titleOverrides[t.number]!==undefined?titleOverrides[t.number]:t.title,
              artist:artistOverrides[t.number]!==undefined?artistOverrides[t.number]:(t.artist||albumArtist.text),duration_seconds:t.duration_seconds}))}
    }
    function useEdition(){
        const result=controller.selectReleaseMetadata(chosenEdition,JSON.stringify(metadata()))
        if(!result.length)return
        const candidate=JSON.parse(result)
        album.text=candidate.album;albumArtist.text=candidate.album_artist
        year.text=candidate.year?String(candidate.year):"";genre.text=candidate.genre||""
        let titles={},artists={}
        for(let t of candidate.tracks){titles[t.number]=t.title;artists[t.number]=t.artist}
        titleOverrides=titles;artistOverrides=artists;change()
    }
    function chosenFormat(){
        if(formatChoice.currentIndex===0)return {Mp3:{kbps:Number(quality.currentText)}}
        if(formatChoice.currentIndex===1)return {Flac:{compression:Number(quality.currentText)}}
        return formatChoice.currentIndex===2?"Alac":"Wav"
    }
    CdImportController{id:controller;onDiscDataChanged:page.resetMetadata()}
    Timer{interval:80;repeat:true;running:controller.busy;onTriggered:controller.poll()}
    FolderDialog{id:targetPicker;title:qsTranslate("WapitituneUI", "Choisir le dossier de musique pour le nouvel album");onAccepted:{page.destination=selectedFolder.toString();page.change()}}
    Label{text:qsTranslate("WapitituneUI", "Importer un CD audio");font.pixelSize:22;font.bold:true}
    Label{text:qsTranslate("WapitituneUI", "Sélectionnez le lecteur et choisissez les pistes à importer. L’extraction ne joue aucun son, n’éjecte pas le CD et n’écrase jamais un album existant.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
    RowLayout{
        Layout.fillWidth:true
        Button{id:detectButton;text:qsTranslate("WapitituneUI", "Détecter les lecteurs");enabled:!controller.busy;onClicked:controller.discover()}
        ComboBox{id:driveChoice;Layout.fillWidth:true;model:page.drives;textRole:"device";valueRole:"device";enabled:!controller.busy;onActivated:controller.resetDisc()}
        Button{id:readButton;text:qsTranslate("WapitituneUI", "Lire les pistes");enabled:!controller.busy&&controller.readAvailable&&driveChoice.currentIndex>=0
            onClicked:controller.inspectDrive(String(driveChoice.currentValue))}
    }
    Label{visible:page.drives.length>0&&!controller.readAvailable;text:qsTranslate("WapitituneUI", "L’adaptateur CDDA libcdio/paranoia est indisponible.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
    Label{visible:page.drives.length>0&&!controller.encodeAvailable;text:qsTranslate("WapitituneUI", "FFmpeg et ffprobe sont requis pour l’encodage.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
    Label{visible:controller.inspectedDevice.length>0;text:qsTranslate("WapitituneUI", "CD lu : ")+controller.inspectedDevice;Layout.fillWidth:true;wrapMode:Text.WordWrap}
    RowLayout{
        Layout.fillWidth:true;visible:(page.disc.tracks||[]).length>0
        Button{id:metadataLookup;text:qsTranslate("WapitituneUI", "Chercher sur MusicBrainz…");enabled:!controller.busy&&controller.discId.length>0;onClicked:{confirmMetadata.confirmed=controller.discId;confirmMetadata.open()}}
        Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:controller.discId.length?qsTranslate("WapitituneUI", "Recherche facultative de l’identifiant du CD."):qsTranslate("WapitituneUI", "TOC non prise en charge pour la recherche; saisie manuelle disponible.")}
    }
    GroupBox{
        title:qsTranslate("WapitituneUI", "Éditions MusicBrainz compatibles");Layout.fillWidth:true;visible:page.editions.length>0
        ColumnLayout{
            anchors.fill:parent
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Vérifiez la pochette, le pays, la date et le numéro de catalogue de votre CD. Un même Disc ID peut correspondre à plusieurs éditions.")}
            ListView{
                Layout.fillWidth:true;Layout.preferredHeight:Math.min(220,page.editions.length*66);clip:true;model:page.editions
                delegate:ItemDelegate{
                    required property var modelData
                    required property int index
                    width:ListView.view.width;height:66;highlighted:page.chosenEdition===index
                    onClicked:page.chosenEdition=index
                    contentItem:ColumnLayout{
                        Label{Layout.fillWidth:true;font.bold:true;elide:Text.ElideRight;text:modelData.disc.album+" · "+modelData.disc.album_artist}
                        Label{Layout.fillWidth:true;elide:Text.ElideRight;text:[modelData.date,modelData.country,"CD "+modelData.medium_position+"/"+modelData.media_count,modelData.barcode].filter(x=>!!x).join(" · ")}
                        Label{Layout.fillWidth:true;elide:Text.ElideRight;text:modelData.labels.join(" · ")}
                    }
                }
                ScrollBar.vertical:ScrollBar{}
            }
            Label{visible:page.chosenEdition>=0;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Vérifiez les titres et artistes avant de remplacer les champs.")}
            ListView{
                Layout.fillWidth:true;Layout.preferredHeight:160;visible:page.chosenEdition>=0;clip:true
                model:page.chosenEdition>=0?page.editions[page.chosenEdition].disc.tracks:[]
                delegate:Label{required property var modelData;width:ListView.view.width;elide:Text.ElideRight;text:modelData.number+". "+modelData.title+" · "+modelData.artist}
                ScrollBar.vertical:ScrollBar{}
            }
            Button{id:editionApply;text:qsTranslate("WapitituneUI", "Utiliser cette édition et remplacer les champs");enabled:page.chosenEdition>=0&&!controller.busy;onClicked:confirmEdition.open()}
        }
    }
    Dialog{
        id:confirmMetadata;title:qsTranslate("WapitituneUI", "Consulter MusicBrainz");modal:true;standardButtons:Dialog.Ok|Dialog.Cancel;width:Math.min(500,page.width)
        property string confirmed:""
        onAccepted:controller.lookupDiscMetadata(confirmed)
        contentItem:Label{wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Envoyer seulement l’identifiant public calculé depuis la table de pistes du CD à MusicBrainz ? Aucun média, chemin local ou historique n’est envoyé. Aucun résultat n’est appliqué automatiquement.\n\n")+confirmMetadata.confirmed}
    }
    Dialog{
        id:confirmEdition;title:qsTranslate("WapitituneUI", "Utiliser les métadonnées de cette édition");modal:true;standardButtons:Dialog.Ok|Dialog.Cancel;width:Math.min(500,page.width)
        onAccepted:page.useEdition()
        contentItem:Label{wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Remplacer le titre de l’album, l’artiste de l’album, l’année disponible et les titres/artistes des pistes avec l’édition choisie ? Les durées physiques, pistes cochées et genre saisi restent inchangés.")}
    }
    GroupBox{
        title:qsTranslate("WapitituneUI", "Informations du CD");Layout.fillWidth:true;visible:(page.disc.tracks||[]).length>0;enabled:!controller.busy
        GridLayout{
            anchors.fill:parent;columns:2
            Label{text:qsTranslate("WapitituneUI", "Album")} TextField{id:album;Layout.fillWidth:true;onTextEdited:page.change()}
            Label{text:qsTranslate("WapitituneUI", "Artiste de l’album")} TextField{id:albumArtist;Layout.fillWidth:true;onTextEdited:page.change()}
            Label{text:qsTranslate("WapitituneUI", "Année")} TextField{id:year;Layout.fillWidth:true;validator:IntValidator{bottom:1;top:9999} onTextEdited:page.change()}
            Label{text:qsTranslate("WapitituneUI", "Genre")} TextField{id:genre;Layout.fillWidth:true;onTextEdited:page.change()}
            Button{text:qsTranslate("WapitituneUI", "Appliquer l’artiste à toutes les pistes");Layout.columnSpan:2
                onClicked:{let n={};for(let t of page.disc.tracks||[])n[t.number]=albumArtist.text;page.artistOverrides=n;page.change()}}
        }
    }
    GroupBox{
        title:qsTranslate("WapitituneUI", "Pistes audio");Layout.fillWidth:true;visible:(page.disc.tracks||[]).length>0;Layout.preferredHeight:250
        ColumnLayout{
            anchors.fill:parent
            RowLayout{
                Button{text:qsTranslate("WapitituneUI", "Tout cocher");enabled:!controller.busy;onClicked:{let n={};for(let t of page.disc.tracks||[])n[t.number]=true;page.selected=n;page.change()}}
                Button{text:qsTranslate("WapitituneUI", "Tout décocher");enabled:!controller.busy;onClicked:{page.selected={};page.change()}}
                Item{Layout.fillWidth:true}
                Label{text:Object.keys(page.selected).length+" / "+(page.disc.tracks||[]).length}
            }
            ListView{
                id:cdTracksView
                Layout.fillWidth:true;Layout.fillHeight:true;clip:true;model:page.disc.tracks||[]
                delegate:RowLayout{
                    required property var modelData
                    property alias selectionBox:trackSelection
                    width:ListView.view.width;enabled:!controller.busy;spacing:6
                    CheckBox{
                        id:trackSelection
                        text:String(modelData.number);checked:!!page.selected[modelData.number]
                        onToggled:{let n=Object.assign({},page.selected);if(checked)n[modelData.number]=true;else delete n[modelData.number];page.selected=n;page.change()}
                    }
                    TextField{Layout.fillWidth:true;placeholderText:qsTranslate("WapitituneUI", "Titre");text:page.titleOverrides[modelData.number]!==undefined?page.titleOverrides[modelData.number]:modelData.title
                        onTextEdited:page.editTrack("title",modelData.number,text)}
                    TextField{Layout.fillWidth:true;placeholderText:qsTranslate("WapitituneUI", "Artiste");text:page.artistOverrides[modelData.number]!==undefined?page.artistOverrides[modelData.number]:(modelData.artist||albumArtist.text)
                        onTextEdited:page.editTrack("artist",modelData.number,text)}
                    Label{text:Math.floor(modelData.duration_seconds/60)+":"+String(modelData.duration_seconds%60).padStart(2,"0")}
                }
                ScrollBar.vertical:ScrollBar{}
            }
        }
    }
    GroupBox{
        title:qsTranslate("WapitituneUI", "Réglages d’importation");Layout.fillWidth:true;visible:(page.disc.tracks||[]).length>0;enabled:!controller.busy
        GridLayout{
            anchors.fill:parent;columns:2
            Label{text:qsTranslate("WapitituneUI", "Encodeur")}
            RowLayout{
                ComboBox{id:formatChoice;model:["MP3",qsTranslate("WapitituneUI","FLAC (sans perte)"),"Apple Lossless (ALAC)","WAV (PCM)"];onActivated:page.change()}
                ComboBox{
                    id:quality;visible:formatChoice.currentIndex<2
                    model:formatChoice.currentIndex===0?["96","128","160","192","224","256","320"]:["0","1","2","3","4","5","6","7","8"]
                    currentIndex:formatChoice.currentIndex===0?6:5
                    onActivated:page.change()
                }
                Label{visible:formatChoice.currentIndex<2;text:formatChoice.currentIndex===0?"kb/s":"Compression"}
            }
            Label{text:qsTranslate("WapitituneUI", "Dossier musique")}
            RowLayout{Layout.fillWidth:true
                TextField{text:page.destination;readOnly:true;Layout.fillWidth:true;placeholderText:qsTranslate("WapitituneUI", "Choisir le dossier…")}
                Button{text:qsTranslate("WapitituneUI", "Choisir…");onClicked:targetPicker.open()}
            }
            Label{Layout.columnSpan:2;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Le nouvel album est créé dans son propre dossier Artiste – Album. Pour MP3, 320 kb/s est sélectionné par défaut.")}
        }
    }
    RowLayout{
        Layout.fillWidth:true
        Button{id:prepareButton;text:qsTranslate("WapitituneUI", "Préparer l’importation");enabled:!controller.busy&&controller.encodeAvailable&&page.destination.length>0&&Object.keys(page.selected).length>0
            onClicked:controller.preparePreview(JSON.stringify(page.metadata()),JSON.stringify(page.chosenFormat()),page.destination,JSON.stringify(Object.keys(page.selected).map(Number)))}
        Button{id:cancelButton;text:qsTranslate("WapitituneUI", "Annuler");enabled:controller.busy;onClicked:controller.cancel()}
    }
    ProgressBar{Layout.fillWidth:true;visible:controller.busy&&controller.total>0;from:0;to:controller.total;value:controller.completed}
    BusyIndicator{running:controller.busy;visible:running&&controller.total===0}
    Label{text:controller.statusPresentation;Layout.fillWidth:true;wrapMode:Text.WordWrap}
    GroupBox{
        title:page.preview.applied?qsTranslate("WapitituneUI", "Album extrait et vérifié"):qsTranslate("WapitituneUI", "Aperçu de l’importation");visible:!!page.preview.token;Layout.fillWidth:true
        ColumnLayout{
            anchors.fill:parent
            Label{text:page.preview.album_directory||"";Layout.fillWidth:true;wrapMode:Text.WrapAnywhere}
            Label{text:(page.preview.tracks||[]).length+qsTranslate("WapitituneUI", " piste(s) · PCM source : ")+(Number(page.preview.total_pcm_bytes||0)/1048576).toFixed(1)+qsTranslate("WapitituneUI", " Mio");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            ListView{
                Layout.fillWidth:true;Layout.preferredHeight:150;clip:true;model:page.preview.tracks||[]
                delegate:Label{required property var modelData;width:ListView.view.width;elide:Text.ElideRight;text:modelData.destination}
                ScrollBar.vertical:ScrollBar{}
            }
            Button{id:importButton;text:qsTranslate("WapitituneUI", "Importer le CD…");visible:!page.preview.applied;enabled:!controller.busy&&!!page.preview.token;onClicked:confirmImport.open()}
            Button{text:qsTranslate("WapitituneUI", "Ajouter l’album à la bibliothèque…");visible:!!page.preview.applied;enabled:page.canAddToLibrary&&!controller.busy;onClicked:page.addToLibrary(page.preview.album_directory)}
            Label{visible:!!page.preview.applied&&!page.canAddToLibrary;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "L’album est disponible sur disque. Ouvrez une bibliothèque modifiable pour l’ajouter.")}
        }
    }
    Dialog{
        id:confirmImport;title:qsTranslate("WapitituneUI", "Confirmer l’importation du CD");modal:true;standardButtons:Dialog.Ok|Dialog.Cancel;width:Math.min(500,page.width)
        onAccepted:controller.applyPreview(page.preview.token)
        contentItem:Label{wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Extraire ")+(page.preview.tracks||[]).length+qsTranslate("WapitituneUI", " piste(s) du lecteur sélectionné et créer un nouvel album ? Une copie temporaire et un décodage de vérification sont effectués. Aucun fichier existant ne sera remplacé. Ne retirez pas le disque pendant l’importation.")}
    }
    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;color:palette.mid;text:qsTranslate("WapitituneUI", "Import CDDA expérimental. Les encodeurs ont été testés sur silence synthétique ; aucun lecteur physique n’a encore été validé. Métadonnées manuelles ou recherche MusicBrainz facultative. Aucun téléchargement de musique ni éjection automatique.")}
}
