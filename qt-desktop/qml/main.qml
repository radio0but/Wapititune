// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import QtQuick.Window
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
import QtMultimedia
import life.rockdock.desktop

ApplicationWindow {
    id: root
    // Size a frameless window against available work area, not raw display.
    // Leave margins for compositor panels; maximizing remains native.
    width: Math.min(1360, Math.max(640, (Screen.desktopAvailableWidth||1360)-24))
    height: Math.min(790, Math.max(420, (Screen.desktopAvailableHeight||790)-32))
    visible: true
    flags:Qt.Window|Qt.FramelessWindowHint
    readonly property bool windowMaximized:visibility===Window.Maximized||visibility===Window.FullScreen
    readonly property bool windowResizeEnabled:visibility===Window.Windowed
    // Gentle transparent corners only for the normal frameless window.
    readonly property int windowCornerRadius:windowMaximized?0:8
    property bool nativeShadowReady:false
    // Retry once the compositor surface exists and refresh on state changes.
    Timer{id:shadowUpdate;interval:300;repeat:false;onTriggered:root.nativeShadowReady=backend.nativeWindowShadow()}
    onVisibilityChanged:shadowUpdate.restart()
    Component.onCompleted:shadowUpdate.restart()
    // In the absence of KDE's native shadow support, a one-pixel palette
    // outline provides separation without consuming any window space.
    Rectangle{
        parent:Overlay.overlay;anchors.fill:parent;enabled:false;z:1000
        visible:root.windowResizeEnabled&&!root.nativeShadowReady
        radius:root.windowCornerRadius;color:"transparent";border.width:1;border.color:root.palette.mid
        antialiasing:radius>0
    }
    // Compact transport is a view of the same window/player, not another
    // playback session. The compositor retains responsibility for position.
    property bool miniPlayer:false
    property bool miniTransition:false
    property bool miniWasMaximized:false
    property bool miniWasFullScreen:false
    property int miniSavedWidth:0
    property int miniSavedHeight:0
    property int miniQueueHeight:0
    function miniBlocked(){
        // The full device panel may own its own hardware/import transaction.
        if(backend.busy||root.deviceView||player.hasVideo||videoWindow.visible)return true
        return [
            refreshRecommendationConfirm,recommendationDialog,confirmRecommendationsOnline,mbidDialog,confirmMbSearch,confirmIosImport,iosDbPicker,
            iosWalPicker,iosTargetDbPicker,iosTargetWalPicker,locationDestinationPicker,locationReportPicker,undoLocationDialog,locationDialog,
            appendReportDialog,nativeMediaReviewDialog,nativeStaticDialog,smartDialog,folderEditDialog,folderDeleteDialog,viewOptions,sectionDisplayOptions,removeMembersDialog,
            tagPreviewDialog,tagCopyExport,coverPicker,fileArtworkPicker,fileArtworkConfirm,fileArtworkResult,coverExport,fileTextDialog,
            playlistNameDialog,selectionPlaylistDialog,addTrackDialog,deletePlaylistDialog,triageSave,triageDialog,trackRemovalDialog,trackRemovalUndoDialog,
            infoDialog,metadataSearchDialog,videoWindow,playbackError,liveImport,appendFilePicker,appendFolderPicker,appendConfirm,
            experimentalItlSource,experimentalItlWarning,firstImportConfirm,experimentalItlDest,folderPicker,mediaParentPicker,folderImportOptions,
            itlPicker,itlRootPicker,itlOptions,xmlPicker,libraryChooser,customItlDirectory,newLibraryDialog,
            catalogPicker,nativeItlCopyPicker,directItlPicker,directItlFolderPicker,directItlOptions,directItlFailure,saveCatalog,optimizeSearchDialog,
            importPlaylistPicker,importPlaylistReview,savePlaylistXml,saveXml,bridgeXml,bridgeJson,preferences,
            about,nativeUndoDialog,aiHelpDialog,siwcAccount,siwcPlaylist,siwcReviewDialog,remoteControl,remoteInbox
        ].some(p=>p&&p.visible)
    }
    function finishMiniEntry(){
        if(root.windowMaximized)return
        if(root.miniBlocked()){root.miniTransition=false;if(root.miniWasFullScreen)root.showFullScreen();else if(root.miniWasMaximized)root.showMaximized();root.miniWasMaximized=false;root.miniWasFullScreen=false;return}
        root.miniSavedWidth=root.width;root.miniSavedHeight=root.height
        root.miniPlayer=true
        const side=Math.min(320,Math.max(220,Math.min((Screen.desktopAvailableWidth||344)-24,(Screen.desktopAvailableHeight||352)-32)))
        root.width=side;root.height=side
        root.miniTransition=false
        if(miniPlay.enabled)miniPlay.forceActiveFocus();else miniReturn.forceActiveFocus()
    }
    function enterMini(){
        if(root.miniPlayer||root.miniTransition||root.miniBlocked())return
        queuePopup.close()
        root.miniWasMaximized=root.windowMaximized;root.miniWasFullScreen=root.visibility===Window.FullScreen
        if(root.miniWasMaximized){root.miniTransition=true;root.showNormal();miniGeometry.start()}
        else root.finishMiniEntry()
    }
    function restoreMini(){
        if(!root.miniPlayer)return
        queuePopup.close();root.miniQueueHeight=0
        root.miniPlayer=false
        root.width=Math.max(root.minimumWidth,root.miniSavedWidth)
        root.height=Math.max(root.minimumHeight,root.miniSavedHeight)
        if(root.miniWasFullScreen)root.showFullScreen()
        else if(root.miniWasMaximized)root.showMaximized()
        root.miniWasMaximized=false;root.miniWasFullScreen=false
        transportPlay.forceActiveFocus()
    }
    function toggleMini(){if(root.miniPlayer)root.restoreMini();else root.enterMini()}
    Timer{
        id:miniGeometry;interval:100;repeat:true
        property int tries:0
        onTriggered:{
            if(!root.windowMaximized){stop();tries=0;root.finishMiniEntry()}
            else if(++tries>20){stop();tries=0;root.miniTransition=false;root.miniWasMaximized=false;root.miniWasFullScreen=false}
        }
    }
    function toggleMaximized(){if(root.miniPlayer){root.restoreMini();return}if(windowMaximized)showNormal();else showMaximized()}

    // The compositor performs movement/resizing (especially Wayland); no
    // manual global coordinates or X11-only window positioning.
    component ResizeGrip:MouseArea{
        required property int resizeEdges
        visible:root.windowResizeEnabled;enabled:visible;z:20
        hoverEnabled:true;acceptedButtons:Qt.LeftButton
        onPressed:root.startSystemResize(resizeEdges)
    }
    // Palette-aware vector glyphs with consistent stroke and target geometry.
    component ChromeButton:ToolButton{
        id:chromeButton
        required property string glyph
        property int targetSize:34
        property bool emphasis:false
        property color glyphColor:root.palette.buttonText
        Layout.preferredWidth:targetSize;Layout.minimumWidth:targetSize;Layout.maximumWidth:targetSize
        Layout.preferredHeight:targetSize;Layout.minimumHeight:targetSize;Layout.maximumHeight:targetSize
        Layout.alignment:Qt.AlignVCenter
        padding:0;hoverEnabled:true
        background:Rectangle{
            radius:6
            color:chromeButton.down?root.palette.mid:chromeButton.hovered?root.palette.alternateBase:"transparent"
            border.width:chromeButton.visualFocus?1:0;border.color:root.palette.highlight
        }
        display:AbstractButton.IconOnly
        icon.source:"qrc:/wapititune/icons/"+glyph+".svg"
        icon.width:emphasis?22:18
        icon.height:icon.width
        icon.color:glyphColor
        opacity:enabled?1:0.43
    }
    property int smokeTransportDrags:0
    property int smokeCloseClicks:0
    property bool startupModifierProbe:true
    property int startupModifierTicks:0
    function probeStartupLibraryModifier(){
        if(!startupModifierProbe)return
        if(backend.libraryChooserRequested||libraryChooser.visible){startupModifierProbe=false;return}
        if(!root.active)return
        if(backend.startupLibraryModifier()){
            startupModifierProbe=false;libraryChooser.open()
        }else if(++startupModifierTicks>=12)startupModifierProbe=false
    }
    Timer{interval:80;repeat:true;running:root.startupModifierProbe&&backend.smokeCapture.length===0;onTriggered:root.probeStartupLibraryModifier()}
    minimumWidth: root.miniPlayer?220:Math.min(840,Math.max(640,(Screen.desktopAvailableWidth||840)-24))
    minimumHeight: root.miniPlayer?220:Math.min(540,Math.max(420,(Screen.desktopAvailableHeight||540)-32))
    readonly property string displayStatus:backend.statusPresentation
    title: qsTranslate("WapitituneUI", "Wapititune · ")+(backend.libraryName||qsTranslate("WapitituneUI", "Bibliothèque musicale"))
    color: "transparent"
    background:Rectangle{
        color:root.palette.window
        radius:root.windowCornerRadius
        antialiasing:radius>0
    }
    onClosing:{backend.remoteStop();wapitiVisual.hide();root.rememberCurrentPosition()}
    property var remoteLease:({active:false})
    property var remoteDrafts:[]
    function refreshRemoteDrafts(){
        if(!backend.nativeEditable){remoteDrafts=[];return}
        const result=JSON.parse(backend.remoteQueueList())
        if(result.drafts&&JSON.stringify(result.drafts)!==JSON.stringify(remoteDrafts))remoteDrafts=result.drafts
    }
    Timer{interval:1200;repeat:true;running:backend.nativeEditable;onTriggered:root.refreshRemoteDrafts()}
    Timer{interval:200;repeat:true;running:!!root.remoteLease.active;onTriggered:root.remoteLease=JSON.parse(backend.remotePoll())}
    // Auto only suppresses the local menu after Qt has actually exported it.
    property string menuPreference:"auto"
    property bool menuHostAvailable:false
    property bool nativeMenuReady:false
    readonly property bool localMenuVisible:menuPreference==="window"||(menuPreference==="auto"&&!nativeMenuReady)
    function toggleLocalMenu(){menuPreference=localMenuVisible?"hidden":"window"}
    function updateGlobalMenu(){
        menuHostAvailable=backend.nativeMenuHost()
        const exported=menuHostAvailable&&globalMenuLoader.status===Loader.Ready&&backend.nativeMenuExported()
        if(exported&&!globalMenuLoader.item.mirrored)globalMenuLoader.item.initialize()
        nativeMenuReady=exported&&globalMenuLoader.item.mirrored
    }
    Timer{interval:1500;running:true;repeat:true;triggeredOnStart:true;onTriggered:root.updateGlobalMenu()}
    Loader{
        id:globalMenuLoader;active:root.menuHostAvailable;visible:false;source:"GlobalMenuBridge.qml"
        onLoaded:{item.localBar=mainMenus;item.hostWindow=root;Qt.callLater(root.updateGlobalMenu)}
    }
    Shortcut{sequence:"Ctrl+M";context:Qt.ApplicationShortcut;onActivated:root.toggleLocalMenu()}
    Shortcut{sequence:"Ctrl+Shift+M";context:Qt.ApplicationShortcut;enabled:!root.miniTransition;onActivated:root.toggleMini()}
    property var recommendations:backend.recommendationReport.length?JSON.parse(backend.recommendationReport):({})
    property string recommendationSeed:""
    property bool recommendationSmokeStarted:false
    property var recordingCandidates:backend.recordingCandidates.length?JSON.parse(backend.recordingCandidates):[]
    readonly property var currentRecommendation: {
        if(!backend.selectedPlaylist)return null
        const row=root.playlistRows.find(p=>Number(p.ordinal)===backend.selectedOrdinal)
        return row&&row.recommendation?row.recommendation:null
    }
    function directRecommendations(){
        if(root.currentRow&&root.canOrganizePlaylists)backend.generateRecommendationPlaylist(root.currentRow.track_id)
    }
    function openRecommendations(){
        if(!root.currentRow||backend.busy)return
        root.recommendationSeed=root.currentRow.track_id
        recommendationName.text="À partir de "+root.currentRow.title
        recommendationDialog.open()
        backend.previewRecommendations(root.recommendationSeed,false)
    }
    Dialog{
        id:refreshRecommendationConfirm;anchors.centerIn:parent;modal:true
        title:qsTranslate("WapitituneUI", "Actualiser cette liste similaire")
        ColumnLayout{
            width:refreshRecommendationConfirm.availableWidth
            Label{text:qsTranslate("WapitituneUI", "Remplacer les morceaux de cette liste par les suggestions actuelles ? Les fichiers ne sont pas modifiés, et la modification reste annulable.");wrapMode:Text.WordWrap;Layout.preferredWidth:440}
            RowLayout{Layout.fillWidth:true;Item{Layout.fillWidth:true} Button{text:qsTranslate("WapitituneUI", "Annuler");onClicked:refreshRecommendationConfirm.close()} Button{text:qsTranslate("WapitituneUI", "Actualiser");onClicked:{
                if(root.currentRecommendation)backend.refreshRecommendationPlaylist(backend.selectedOrdinal,root.currentRecommendation.seed_id,recommendationSize.currentValue)
                refreshRecommendationConfirm.close()
            }}}
        }
    }
    Dialog{
        id:recommendationDialog;anchors.centerIn:parent;modal:true
        title:qsTranslate("WapitituneUI", "Créer une liste de morceaux similaires")
        width:Math.min(710,root.width-34);height:Math.min(610,root.height-45)
        property bool committing:false
        onOpened:committing=false
        onClosed:if(backend.busy&&!committing)backend.cancel()
        ColumnLayout{
            anchors.fill:parent;spacing:8
            Label{font.bold:true;font.pixelSize:17;text:root.recommendations.seed_title||qsTranslate("WapitituneUI", "Morceau sélectionné");elide:Text.ElideRight;Layout.fillWidth:true}
            Label{text:root.recommendations.seed_artist||"";Layout.fillWidth:true;elide:Text.ElideRight}
            Label{
                text:root.recommendations.source==="listenbrainz"?qsTranslate("WapitituneUI", "ListenBrainz · similitudes de la communauté"):
                    root.recommendations.source==="cache"?"ListenBrainz · cache du "+new Date(root.recommendations.cached_at*1000).toLocaleDateString():
                    "Suggestions par genre, artiste et époque · hors ligne"
                font.bold:true;Layout.fillWidth:true;wrapMode:Text.WordWrap
            }
            Label{
                text:root.recommendations.note||(backend.busy?qsTranslate("WapitituneUI", "Aucune donnée envoyée automatiquement."):root.displayStatus)
                Layout.fillWidth:true;wrapMode:Text.WordWrap;color:root.palette.text;opacity:0.87
            }
            Label{
                text:(root.recommendations.tagged_tracks!==undefined?root.recommendations.tagged_tracks+qsTranslate("WapitituneUI", " pistes identifiées par MBID. "):"")+
                    (root.recommendations.ambiguous?"Versions ambiguës ignorées : "+root.recommendations.ambiguous+". ":"")+
                    (root.recommendations.unmatched?"Pistes non disponibles localement : "+root.recommendations.unmatched+".":"")
                Layout.fillWidth:true;wrapMode:Text.WordWrap;font.pixelSize:11
            }
            RowLayout{
                Layout.fillWidth:true
                Button{id:recommendationOnlineButton;text:qsTranslate("WapitituneUI", "Utiliser ListenBrainz…");enabled:!backend.busy&&!!root.recommendations.seed_mbid;onClicked:confirmRecommendationsOnline.open()}
                Button{id:recommendationAssociateButton;text:qsTranslate("WapitituneUI", "Associer un MBID…");enabled:(!backend.directReadonly||backend.nativeEditable)&&!backend.busy&&root.recommendationSeed.length>0;onClicked:{recordingMbid.text=root.recommendations.seed_mbid||"";verifiedMbid.checked=false;mbidDialog.open()}}
                Item{Layout.fillWidth:true}
                BusyIndicator{running:backend.busy;visible:running;Layout.preferredWidth:30;Layout.preferredHeight:30}
            }
            Frame{
                Layout.fillWidth:true;Layout.fillHeight:true;padding:0
                ListView{
                    anchors.fill:parent;clip:true;model:root.recommendations.items||[]
                    delegate:ItemDelegate{
                        required property var modelData
                        required property int index
                        width:ListView.view.width;height:48
                        enabled:false
                        contentItem:RowLayout{
                            Label{text:String(index+1);Layout.preferredWidth:24;color:root.palette.text}
                            ColumnLayout{
                                Layout.fillWidth:true;spacing:1
                                Label{text:modelData.title;font.bold:index===0;elide:Text.ElideRight;Layout.fillWidth:true;color:root.palette.text}
                                Label{text:[modelData.artist,modelData.album].filter(Boolean).join(" · ");elide:Text.ElideRight;Layout.fillWidth:true;color:root.palette.text;opacity:.7;font.pixelSize:11}
                            }
                            Label{text:modelData.reason;elide:Text.ElideRight;Layout.maximumWidth:190;font.pixelSize:11;color:root.palette.text;opacity:.75}
                        }
                    }
                    ScrollBar.vertical:ScrollBar{}
                }
            }
            Label{text:qsTranslate("WapitituneUI", "Nom de la nouvelle liste");Layout.fillWidth:true}
            TextField{id:recommendationName;Layout.fillWidth:true;maximumLength:250}
            Label{visible:!backend.busy&&(root.recommendations.items||[]).length<2;text:qsTranslate("WapitituneUI", "Aucune autre piste locale ne correspond pour l’instant.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{id:recommendationReadonlyNotice;visible:backend.directReadonly&&!backend.nativeEditable;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Bibliothèque ITL en lecture seule : les suggestions sont consultables, mais aucune liste ne peut y être enregistrée. Pour l’essayer, créez une nouvelle copie ITL modifiable ; votre fichier d’origine reste intact.")}
            Button{id:recommendationEditableCopy;visible:recommendationReadonlyNotice.visible;enabled:!backend.busy;Layout.alignment:Qt.AlignLeft;text:qsTranslate("WapitituneUI", "Créer une copie ITL modifiable…");onClicked:{recommendationDialog.close();nativeItlCopyPicker.open()}}
            RowLayout{
                Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Fermer");onClicked:recommendationDialog.close()}
                Button{id:recommendationSaveButton;text:qsTranslate("WapitituneUI", "Créer la liste");enabled:!backend.busy&&(!backend.directReadonly||backend.nativeEditable)&&(root.recommendations.items||[]).length>1&&recommendationName.text.trim().length>0;onClicked:{
                    recommendationDialog.committing=true
                    if(backend.createRecommendationPlaylist(recommendationName.text.trim()))recommendationDialog.close()
                    else recommendationDialog.committing=false
                }}
            }
        }
    }
    Dialog{
        id:confirmRecommendationsOnline;anchors.centerIn:parent;modal:true
        title:qsTranslate("WapitituneUI", "Consulter ListenBrainz");width:Math.min(550,root.width-30)
        ColumnLayout{
            width:confirmRecommendationsOnline.availableWidth
            Label{text:qsTranslate("WapitituneUI", "Wapititune envoie uniquement l’identifiant public de cet enregistrement à ListenBrainz Labs. Aucun fichier audio, historique d’écoute, nom de bibliothèque ou autre morceau ne sera envoyé.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            Label{text:root.recommendations.seed_mbid||"";font.family:"monospace";wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
            RowLayout{Layout.fillWidth:true;Item{Layout.fillWidth:true} Button{id:recommendationOnlineCancel;text:qsTranslate("WapitituneUI", "Annuler");onClicked:confirmRecommendationsOnline.close()} Button{id:recommendationOnlineConfirm;text:qsTranslate("WapitituneUI", "Consulter");onClicked:{confirmRecommendationsOnline.close();backend.previewRecommendations(root.recommendationSeed,true)}}}
        }
    }
    Dialog{
        id:mbidDialog;anchors.centerIn:parent;modal:true
        title:qsTranslate("WapitituneUI", "Associer un enregistrement MusicBrainz");width:Math.min(620,root.width-30);height:Math.min(535,root.height-55)
        ColumnLayout{
            anchors.fill:parent
            Label{text:qsTranslate("WapitituneUI", "Identifiant de l’enregistrement exact (pas celui de l’album ni de la piste d’une édition). Vérifiez la version dans MusicBrainz ou Picard. Cette association reste dans Wapititune. Sur une copie ITL éditable, elle est conservée dans un registre privé distinct, sans modifier le fichier ITL ni le média.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Button{
                text:qsTranslate("WapitituneUI", "Rechercher cet enregistrement sur MusicBrainz…")
                enabled:!backend.busy&&!!root.recommendations.seed_title&&!!root.recommendations.seed_artist
                onClicked:confirmMbSearch.open()
            }
            Label{text:backend.busy?qsTranslate("WapitituneUI", "Recherche en cours…"):(backend.recordingCandidates.length?root.recordingCandidates.length+qsTranslate("WapitituneUI", " candidat(s) à vérifier"):root.displayStatus);Layout.fillWidth:true;wrapMode:Text.WordWrap;font.pixelSize:11}
            Frame{
                Layout.fillWidth:true;Layout.fillHeight:true;padding:0
                ListView{
                    anchors.fill:parent;clip:true;model:root.recordingCandidates
                    delegate:ItemDelegate{
                        required property var modelData
                        width:ListView.view.width;height:65
                        highlighted:recordingMbid.text===modelData.mbid
                        onClicked:{recordingMbid.text=modelData.mbid;verifiedMbid.checked=false}
                        contentItem:ColumnLayout{
                            spacing:2
                            Label{text:modelData.title+" · "+modelData.artist;Layout.fillWidth:true;font.bold:true;elide:Text.ElideRight}
                            Label{text:(modelData.duration_ms?Math.round(modelData.duration_ms/1000)+qsTranslate("WapitituneUI", " s · "):"")+(modelData.disambiguation||"");Layout.fillWidth:true;elide:Text.ElideRight}
                            Label{text:modelData.releases.join(" / ");Layout.fillWidth:true;elide:Text.ElideRight;font.pixelSize:10}
                        }
                    }
                    ScrollBar.vertical:ScrollBar{}
                }
            }
            TextField{id:recordingMbid;placeholderText:qsTranslate("WapitituneUI", "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx");Layout.fillWidth:true;maximumLength:36}
            CheckBox{id:verifiedMbid;text:qsTranslate("WapitituneUI", "J’ai vérifié l’identité de cet enregistrement.");Layout.fillWidth:true}
            RowLayout{Layout.fillWidth:true;Item{Layout.fillWidth:true} Button{text:qsTranslate("WapitituneUI", "Annuler");onClicked:mbidDialog.close()} Button{id:recommendationMbidApply;text:qsTranslate("WapitituneUI", "Associer");enabled:!backend.busy&&verifiedMbid.checked&&recordingMbid.text.length===36;onClicked:{
                if(backend.associateRecordingMbid(root.recommendationSeed,recordingMbid.text)){mbidDialog.close();backend.previewRecommendations(root.recommendationSeed,false)}
            }}}
        }
    }
    Dialog{
        id:confirmMbSearch;anchors.centerIn:parent;modal:true;width:Math.min(550,root.width-30)
        title:qsTranslate("WapitituneUI", "Rechercher dans MusicBrainz")
        ColumnLayout{
            width:confirmMbSearch.availableWidth
            Label{text:qsTranslate("WapitituneUI", "Une seule recherche envoie les trois champs ci-dessous. Aucun fichier, historique, chemin ni autre morceau n’est envoyé. Il faudra confirmer manuellement la bonne version.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            Label{text:qsTranslate("WapitituneUI", "Titre : ")+(root.recommendations.seed_title||"");wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
            Label{text:qsTranslate("WapitituneUI", "Artiste : ")+(root.recommendations.seed_artist||"");wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
            Label{text:qsTranslate("WapitituneUI", "Album : ")+(root.recommendations.seed_album||"");wrapMode:Text.WrapAnywhere;Layout.fillWidth:true}
            RowLayout{
                Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Annuler");onClicked:confirmMbSearch.close()}
                Button{text:qsTranslate("WapitituneUI", "Rechercher");onClicked:{confirmMbSearch.close();backend.searchRecordingCandidates(root.recommendationSeed)}}
            }
        }
    }
    property string operation: ""
    property string chosenSource: ""
    property string browsedSource: ""
    property string folderSourceError:""
    property string appendBrowsedSource:""
    property string appendSourceError:""
    property bool folderChoiceSmokeStarted:false
    property bool externalDropSmokeStarted:false
    property string bridgeSource: ""
    property string bridgeSnapshot: ""
    property string iosDbPath:""
    property string iosWalPath:""
    property var iosReport:backend.iosSnapshotReport.length?JSON.parse(backend.iosSnapshotReport):({})
    property int iosSmokePhase:0
    property var iosReview:backend.iosReviewReport.length?JSON.parse(backend.iosReviewReport):({})
    property bool iosReviewCurrent:false
    property string iosTargetDbPath:""
    property string iosTargetWalPath:""
    property string iosExaminedSource:""
    property bool iosRouteCurrent:false
    property var iosRoute:backend.iosRouteReport.length?JSON.parse(backend.iosRouteReport):({})
    onIosDbPathChanged: {iosExaminedSource="";iosRouteCurrent=false;iosReviewCurrent=false}
    onIosWalPathChanged: {iosExaminedSource="";iosRouteCurrent=false;iosReviewCurrent=false}
    onIosTargetDbPathChanged: iosRouteCurrent=false
    onIosTargetWalPathChanged: iosRouteCurrent=false

    Dialog{
        id:confirmIosImport;anchors.centerIn:parent;modal:true;width:Math.min(600,root.width-30);title:root.iosReview.host_owned_itl?qsTranslate("WapitituneUI", "Créer la liste dans la copie ITL"):qsTranslate("WapitituneUI", "Créer une copie locale de la liste")
        ColumnLayout{
            width:confirmIosImport.availableWidth
            Label{text:root.iosReview.host_owned_itl?qsTranslate("WapitituneUI", "Je compare chaque identité et l’ordre avec les appareils et la bibliothèque d’origine. La copie ITL éditable recevra seulement la nouvelle liste ; sa révision précédente sera sauvegardée. Aucun appareil synchronisé."):qsTranslate("WapitituneUI", "Je compare la liste originale dans l’application Music de l’iPad à la bibliothèque iTunes d’origine. Ceci ne synchronise aucun appareil.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            TextField{id:importIosName;Layout.fillWidth:true;readOnly:root.iosReview.host_owned_itl===true}
            CheckBox{id:confirmIosChecked;text:qsTranslate("WapitituneUI", "J’ai vérifié indépendamment les identités et l’ordre.");Layout.fillWidth:true}
            RowLayout{
                Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Annuler");onClicked:confirmIosImport.close()}
                Button{text:root.iosReview.host_owned_itl?qsTranslate("WapitituneUI", "Enregistrer dans la copie ITL"):qsTranslate("WapitituneUI", "Créer la copie locale");enabled:confirmIosChecked.checked&&importIosName.text.length>0&&!backend.busy&&(root.iosReview.host_owned_itl?backend.nativeEditable:!backend.directReadonly)&&root.iosReviewCurrent;onClicked:{
                    if(root.iosReview.host_owned_itl)
                        backend.importReviewedOwnedIos(root.iosDbPath,root.iosWalPath,iosCheckpoint.checked,root.iosReview.native_playlist.native_container_pid,root.iosReview.review_token,importIosName.text,true)
                    else
                        backend.importReviewedIos(root.iosDbPath,root.iosWalPath,iosCheckpoint.checked,root.iosReview.native_playlist.native_container_pid,root.iosReview.review_token,importIosName.text,true)
                    confirmIosImport.close();root.deviceView=false
                }}
            }
        }
        onOpened:{confirmIosChecked.checked=false;importIosName.text=root.iosReview.host_owned_itl?root.iosReview.requested_name:(root.iosReview.native_playlist||{}).name||""}
    }
    FileDialog {id:iosDbPicker;title:qsTranslate("WapitituneUI", "Choisir une copie de MediaLibrary.sqlitedb");onAccepted:{root.iosDbPath=selectedFile.toString();root.iosWalPath="";iosCheckpoint.checked=false;root.iosReviewCurrent=false}}
    FileDialog {id:iosWalPicker;title:qsTranslate("WapitituneUI", "Choisir la copie WAL correspondante");onAccepted:{root.iosWalPath=selectedFile.toString();iosCheckpoint.checked=false;root.iosReviewCurrent=false}}
    FileDialog {id:iosTargetDbPicker;title:qsTranslate("WapitituneUI", "Choisir une copie Music du deuxième appareil");onAccepted:{root.iosTargetDbPath=selectedFile.toString();root.iosTargetWalPath="";iosTargetCheckpoint.checked=false}}
    FileDialog {id:iosTargetWalPicker;title:qsTranslate("WapitituneUI", "Choisir la copie WAL correspondante du deuxième appareil");onAccepted:{root.iosTargetWalPath=selectedFile.toString();iosTargetCheckpoint.checked=false}}
    property bool deviceView: false
    property string deviceSection: "summary"
    property var labReport: backend.labReport.length ? JSON.parse(backend.labReport) : ({})
    property var usbReport:backend.usbReport.length?JSON.parse(backend.usbReport):({})
    property var usbModel:backend.usbModel.length?JSON.parse(backend.usbModel):({})
    property string usbStatus:usbReport.status==="detected"?usbReport.count+" appareil(s) USB repéré(s)":usbReport.status==="none"?"Aucun appareil USB détecté":usbReport.status==="unavailable"?"Service USB inaccessible":"Détection USB non lancée"
    property bool labCapturePending: false
    property var selectedSyncPlaylists: ({})
    property bool syncAll: true
    property var selectedSyncFacets: ({})
    property var syncPreview:backend.selectionReport.length?JSON.parse(backend.selectionReport):({})
    property bool syncDirty:true
    function previewSyncSelection(){
        root.syncDirty=false
        backend.previewMusic(JSON.stringify({all:root.syncAll,playlists:Object.keys(root.selectedSyncPlaylists).map(Number),facets:Object.values(root.selectedSyncFacets)}))
    }
    Connections {
        target:backend
        function onCatalogChanged(){
            root.columnBrowser=false;root.columnFilters={};root.selectedSyncPlaylists={};root.selectedSyncFacets={};root.syncDirty=true
            root.resetPlayback();root.navBack=[];root.navForward=[];root.collapsedPlaylistFolders={};root.centralView="library";root.currentPlaylistFolder="";siwcPlaylist.reset()
        }
    }
    property bool locationReviewAfterOpen:false
    property bool locationDirty:true
    property int locationRuleIndex:-1
    property int locationRulesVersion:0
    property var locationPreview:backend.locationReport.length?JSON.parse(backend.locationReport):({})
    property var locationResult:backend.locationResult.length?JSON.parse(backend.locationResult):({})
    property var locationUndo:backend.locationUndo.length?(JSON.parse(backend.locationUndo)||{}):({})
    property string locationUndoBatch:""
    ListModel{id:locationRulesModel}
    function locationRulesJson(){
        let rules=[];for(let i=0;i<locationRulesModel.count;i++){const r=locationRulesModel.get(i);rules.push({source:r.sourcePrefix,destination:r.destinationPath})}
        return JSON.stringify(rules)
    }
    function locationRulesValid(){
        if(root.locationRulesVersion<0)return false
        for(let i=0;i<locationRulesModel.count;i++){const r=locationRulesModel.get(i);if(!r.sourcePrefix.trim()||!r.destinationPath.trim())return false}
        return true
    }
    function openLocationReview(rules){
        locationRulesModel.clear()
        if(rules)for(const r of rules)locationRulesModel.append({sourcePrefix:r.source,destinationPath:r.destination})
        root.locationRulesVersion++;root.locationDirty=true;locationDialog.open();root.previewLocations()
    }
    function previewLocations(){
        root.locationDirty=true;locationConfirmed.checked=false;replaceLocationConfirmed.checked=false;backend.previewLocations(root.locationRulesJson())
    }
    function locationStatus(status){
        const labels={mapped_exists:qsTranslate("WapitituneUI", "Proposé · fichier présent"),already_associated:qsTranslate("WapitituneUI", "Déjà associé"),local_exists:qsTranslate("WapitituneUI", "Référence locale valide"),local_missing:qsTranslate("WapitituneUI", "Référence locale absente"),
            mapped_missing:qsTranslate("WapitituneUI", "Fichier proposé absent"),unmapped_legacy:qsTranslate("WapitituneUI", "Ancien chemin non associé"),ambiguous_rule:qsTranslate("WapitituneUI", "Règles ambiguës"),target_collision:qsTranslate("WapitituneUI", "Collision de chemins"),
            mapped_not_regular:qsTranslate("WapitituneUI", "Lien ou fichier non régulier"),mapped_size_mismatch:qsTranslate("WapitituneUI", "Taille différente · association exclue"),already_associated_size_mismatch:qsTranslate("WapitituneUI", "Déjà associé · taille différente"),mapped_symlink_or_noncanonical:qsTranslate("WapitituneUI", "Chemin lié/non canonique"),mapped_inaccessible:qsTranslate("WapitituneUI", "Accès impossible"),
            local_not_regular:qsTranslate("WapitituneUI", "Référence non régulière"),local_symlink_or_noncanonical:qsTranslate("WapitituneUI", "Chemin local lié/non canonique"),local_inaccessible:qsTranslate("WapitituneUI", "Accès local impossible"),
            protected_managed_copy:qsTranslate("WapitituneUI", "Copie organisée protégée"),protected_removed_track:qsTranslate("WapitituneUI", "Morceau retiré · référence réservée"),invalid_or_remote:qsTranslate("WapitituneUI", "Chemin non local ou invalide"),no_location:qsTranslate("WapitituneUI", "Aucun emplacement")}
        return labels[status]||status
    }
    function openSelectedMediaDirectory(){
        const rows=root.selectedRows()
        if(rows.length!==1)return
        if(!backend.revealMedia(rows[0].track_id)){playbackError.text=root.displayStatus;playbackError.open()}
    }
    Connections{
        target:backend
        function onLocationReportChanged(){
            root.locationDirty=!backend.locationReport.length
            locationConfirmed.checked=false;replaceLocationConfirmed.checked=false
        }
        function onLocationResultChanged(){
            if(backend.locationResult.length){root.locationDirty=true;locationConfirmed.checked=false;replaceLocationConfirmed.checked=false}
        }
        function onCatalogChanged(){
            if(root.locationReviewAfterOpen){
                root.locationReviewAfterOpen=false
                Qt.callLater(function(){if(!backend.busy&&backend.catalog.length)root.openLocationReview([])})
            }
        }
        function onBusyChanged(){
            if(!backend.busy&&root.locationReviewAfterOpen)Qt.callLater(function(){if(root.locationReviewAfterOpen)root.locationReviewAfterOpen=false})
        }
    }
    FolderDialog{
        id:locationDestinationPicker;title:qsTranslate("WapitituneUI", "Choisir le dossier Linux correspondant")
        onAccepted:{
            if(root.locationRuleIndex>=0&&root.locationRuleIndex<locationRulesModel.count){
                locationRulesModel.setProperty(root.locationRuleIndex,"destinationPath",selectedFolder.toString());root.locationRulesVersion++;root.locationDirty=true
            }
        }
    }
    FileDialog{
        id:locationReportPicker;title:qsTranslate("WapitituneUI", "Enregistrer un nouveau rapport local des emplacements")
        fileMode:FileDialog.SaveFile;defaultSuffix:"json";nameFilters:[qsTranslate("WapitituneUI","Rapport JSON (*.json)")]
        onAccepted:backend.exportLocationReport(root.locationRulesJson(),root.locationPreview.token,selectedFile.toString())
    }
    Dialog{
        id:undoLocationDialog;title:qsTranslate("WapitituneUI", "Annuler la dernière association");anchors.centerIn:parent;modal:true;popupType:Popup.Item
        width:Math.min(535,root.width-30);standardButtons:Dialog.Ok|Dialog.Cancel
        onOpened:{standardButton(Dialog.Ok).text=qsTranslate("WapitituneUI", "Restaurer les références");standardButton(Dialog.Cancel).text=qsTranslate("WapitituneUI", "Annuler")}
        Label{width:undoLocationDialog.availableWidth;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Restaurer les ")+(root.locationUndo.count||0)+qsTranslate("WapitituneUI", " anciens emplacements de la dernière association, même s’ils sont absents. Les titres, notes, listes et médias ne seront pas modifiés. Toute référence modifiée après cette association bloque l’annulation.")}
        onAccepted:{root.rememberCurrentPosition();root.resetPlayback();root.locationDirty=true;backend.undoLocations(root.locationUndoBatch)}
    }
    Dialog{
        id:locationDialog;anchors.centerIn:parent;popupType:Popup.Item
        modal:true;closePolicy:backend.busy?Popup.NoAutoClose:Popup.CloseOnEscape;width:Math.min(root.width-30,900);height:Math.min(root.height-85,650)
        title:backend.directReadonly&&!backend.nativeEditable?qsTranslate("WapitituneUI", "Migration ITL historique — lecture seule"):qsTranslate("WapitituneUI", "Associer les emplacements des morceaux")
        ColumnLayout{
            anchors.fill:parent;spacing:6
            Label{text:qsTranslate("WapitituneUI", "Indiquez les anciens préfixes (C:/…, D:/…, //serveur/partage) et les dossiers Linux correspondants. Pour des chemins relatifs, utilisez « . » et choisissez le dossier iTunes original comme racine (pas le nouveau dossier Wapititune). Aucune recherche récursive ni lecture audio.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{visible:backend.directReadonly;text:qsTranslate("WapitituneUI", "La source reste intacte. Seul un nouvel index de consultation peut être ouvert. Si une règle contient un fichier manquant ou dangereux, précisez un préfixe plus étroit ou fermez pour continuer sans association.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{visible:backend.directReadonly&&(root.locationPreview.historical_blocked||0)>0;text:(root.locationPreview.historical_blocked||0)+qsTranslate("WapitituneUI", " correspondance(s) bloquent ces règles. Les chemins non associés restent inchangés.");Layout.fillWidth:true;wrapMode:Text.WordWrap;color:"#b24040"}
            Label{text:qsTranslate("WapitituneUI", "Origines détectées : ")+Object.keys(root.locationPreview.groups||{}).map(k=>k+" ("+root.locationPreview.groups[k]+")").join(" · ")+((root.locationPreview.group_count||0)>64?qsTranslate("WapitituneUI", " · autres dans le rapport"):"");visible:Object.keys(root.locationPreview.groups||{}).length>0;Layout.fillWidth:true;elide:Text.ElideRight;font.bold:true}
            RowLayout{Layout.fillWidth:true
                Label{text:qsTranslate("WapitituneUI", "Ancien préfixe");font.bold:true;Layout.preferredWidth:235}
                Label{text:qsTranslate("WapitituneUI", "Dossier Linux");font.bold:true;Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "+ Ajouter une règle");enabled:!backend.busy&&locationRulesModel.count<32;onClicked:{
                    const known=Object.keys(root.locationPreview.groups||{}),used=[];for(let i=0;i<locationRulesModel.count;i++)used.push(locationRulesModel.get(i).sourcePrefix)
                    locationRulesModel.append({sourcePrefix:known.find(g=>!used.includes(g))||"",destinationPath:""});root.locationRulesVersion++;root.locationDirty=true
                }}
            }
            ListView{
                id:locationRuleList;Layout.fillWidth:true;Layout.preferredHeight:Math.min(root.height<620?86:126,locationRulesModel.count*36);visible:locationRulesModel.count>0;clip:true;model:locationRulesModel
                delegate:RowLayout{
                    required property int index;required property string sourcePrefix;required property string destinationPath
                    property alias sourceInput:sourcePrefixField;property alias destinationInput:destinationPathField
                    width:ListView.view.width;height:34;enabled:!backend.busy
                    TextField{id:sourcePrefixField;Accessible.name:qsTranslate("WapitituneUI", "Ancien préfixe, règle ")+(index+1);Layout.preferredWidth:235;text:sourcePrefix;placeholderText:qsTranslate("WapitituneUI", "C:/Users/…/Music ou .");onTextEdited:{locationRulesModel.setProperty(index,"sourcePrefix",text);root.locationRulesVersion++;root.locationDirty=true}}
                    TextField{id:destinationPathField;Accessible.name:qsTranslate("WapitituneUI", "Dossier ou fichier Linux, règle ")+(index+1);Layout.fillWidth:true;text:destinationPath;placeholderText:qsTranslate("WapitituneUI", "/home/…/Musique");onTextEdited:{locationRulesModel.setProperty(index,"destinationPath",text);root.locationRulesVersion++;root.locationDirty=true}}
                    Button{text:qsTranslate("WapitituneUI", "Choisir…");Accessible.name:qsTranslate("WapitituneUI", "Choisir le dossier Linux pour la règle ")+(index+1);onClicked:{root.locationRuleIndex=index;locationDestinationPicker.open()}}
                    ToolButton{icon.source:"qrc:/wapititune/icons/close.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:qsTranslate("WapitituneUI", "Supprimer la règle ")+(index+1);ToolTip.text:Accessible.name;onClicked:{locationRulesModel.remove(index);root.locationRulesVersion++;root.locationDirty=true}}
                }
                ScrollBar.vertical:ScrollBar{}
            }
            RowLayout{
                Layout.fillWidth:true
                Button{id:previewLocationButton;text:qsTranslate("WapitituneUI", "Prévisualiser");enabled:!backend.busy&&root.locationRulesValid();onClicked:root.previewLocations()}
                Label{id:locationStatusLabel;text:backend.busy?root.displayStatus:root.locationDirty?(qsTranslate("WapitituneUI","Aperçu à actualiser · ")+root.displayStatus):(root.locationPreview.track_count||0)+qsTranslate("WapitituneUI", " références examinées · ")+root.displayStatus;Layout.fillWidth:true;elide:Text.ElideRight;ToolTip.visible:locationStatusHover.hovered;ToolTip.text:text
                    HoverHandler{id:locationStatusHover}}
                Button{text:qsTranslate("WapitituneUI", "Annuler le travail");visible:backend.busy;onClicked:backend.cancel()}
            }
            Label{visible:root.locationResult.updated!==undefined||root.locationResult.restored!==undefined;text:root.locationResult.restored!==undefined?(root.locationResult.restored+qsTranslate("WapitituneUI", " ancienne(s) référence(s) restaurée(s).")):(root.locationResult.updated||0)+qsTranslate("WapitituneUI", " référence(s) associée(s), ")+(root.locationResult.untouched||0)+qsTranslate("WapitituneUI", " inchangée(s).");font.bold:true;Layout.fillWidth:true;wrapMode:Text.WordWrap}
            GridLayout{
                columns:2;Layout.fillWidth:true;visible:!!root.locationPreview.token
                Label{text:(root.locationPreview.eligible||0)+qsTranslate("WapitituneUI", " association(s) prête(s)");font.bold:true;Layout.fillWidth:true}
                Label{text:(root.locationPreview.blocked||0)+qsTranslate("WapitituneUI", " ambiguïté(s)/collision(s) bloquante(s)");font.bold:true;color:(root.locationPreview.blocked||0)>0?"#b24040":root.palette.text;Layout.fillWidth:true}
                Label{text:((root.locationPreview.counts||{}).mapped_missing||0)+qsTranslate("WapitituneUI", " fichier(s) proposé(s) absent(s)");Layout.fillWidth:true}
                Label{text:((root.locationPreview.counts||{}).unmapped_legacy||0)+qsTranslate("WapitituneUI", " ancien(s) chemin(s) non associé(s)");Layout.fillWidth:true}
                Label{text:((root.locationPreview.counts||{}).already_associated||0)+qsTranslate("WapitituneUI", " déjà associé(s)");Layout.fillWidth:true}
                Label{text:((root.locationPreview.counts||{}).local_exists||0)+qsTranslate("WapitituneUI", " référence(s) locale(s) valide(s)");Layout.fillWidth:true}
            }
            Label{visible:!!root.locationPreview.token;text:((root.locationPreview.counts||{}).mapped_size_mismatch||0)+qsTranslate("WapitituneUI", " taille(s) divergente(s) · ")+((root.locationPreview.counts||{}).protected_managed_copy||0)+qsTranslate("WapitituneUI", " copie(s) organisée(s) protégée(s)");Layout.fillWidth:true;elide:Text.ElideRight;opacity:0.85}
            ListView{
                id:locationRowsView;Layout.fillWidth:true;Layout.fillHeight:true;Layout.minimumHeight:root.height<620?45:85;clip:true;activeFocusOnTab:true;keyNavigationEnabled:true;Accessible.name:qsTranslate("WapitituneUI", "Résultats de l’association");opacity:root.locationDirty?0.6:1;model:root.locationPreview.samples||[]
                delegate:ColumnLayout{
                    required property var modelData;required property int index;width:ListView.view.width;spacing:1
                    property alias sourceCopy:copySourceButton
                    Accessible.role:Accessible.ListItem;Accessible.name:root.locationStatus(modelData.status)+" "+(modelData.source_display||modelData.source||"")
                    RowLayout{Layout.fillWidth:true;spacing:2
                        Label{text:root.locationStatus(modelData.status)+qsTranslate("WapitituneUI", " · ID ")+modelData.id+(modelData.current_exists?qsTranslate("WapitituneUI", " · référence actuelle présente"):"");font.bold:true;Layout.fillWidth:true;elide:Text.ElideRight}
                        ToolButton{id:copySourceButton;text:qsTranslate("WapitituneUI", "Copier source");font.pixelSize:11;Accessible.name:qsTranslate("WapitituneUI", "Copier le chemin d’origine du morceau ")+modelData.id;enabled:!!modelData.source;onClicked:backend.copyLocationText(modelData.source_display||modelData.source)}
                        ToolButton{text:qsTranslate("WapitituneUI", "Copier cible");font.pixelSize:11;Accessible.name:qsTranslate("WapitituneUI", "Copier le chemin proposé du morceau ")+modelData.id;visible:!!modelData.target_display;enabled:!!modelData.target_display;onClicked:backend.copyLocationText(modelData.target_display)}
                    }
                    Label{text:modelData.source_display||modelData.source||"—";Layout.fillWidth:true;elide:Text.ElideMiddle;opacity:0.85}
                    Label{visible:!!modelData.proposed||modelData.candidates.length>0;text:modelData.proposed?("→ "+(modelData.target_display||modelData.proposed)):modelData.candidates.join("  /  ");Layout.fillWidth:true;elide:Text.ElideMiddle}
                    Label{visible:modelData.status.includes("size_mismatch");text:qsTranslate("WapitituneUI", "Taille catalogue : ")+modelData.expected_size+qsTranslate("WapitituneUI", " octets · fichier : ")+modelData.candidate_size+qsTranslate("WapitituneUI", " octets");Layout.fillWidth:true;elide:Text.ElideRight}
                    Rectangle{Layout.fillWidth:true;Layout.preferredHeight:1;color:root.palette.mid;opacity:0.35}
                }
                ScrollBar.vertical:ScrollBar{}
            }
            Label{visible:(root.locationPreview.track_count||0)>200;text:qsTranslate("WapitituneUI", "Aperçu limité à 200 lignes (problèmes en premier) · le rapport JSON contient toutes les références.");Layout.fillWidth:true;wrapMode:Text.WordWrap;opacity:0.75}
            CheckBox{id:locationConfirmed;text:qsTranslate("WapitituneUI", "J’ai vérifié les dossiers proposés. La présence ne garantit pas le contenu.");checked:false;enabled:!backend.busy&&!root.locationDirty&&root.locationPreview.can_apply===true;Layout.fillWidth:true}
            CheckBox{id:replaceLocationConfirmed;visible:(root.locationPreview.replacing_existing||0)>0;text:qsTranslate("WapitituneUI", "Autoriser le changement de ")+(root.locationPreview.replacing_existing||0)+qsTranslate("WapitituneUI", " référence(s) déjà accessible(s).");checked:false;enabled:locationConfirmed.enabled;Layout.fillWidth:true}
            RowLayout{
                Layout.fillWidth:true
                Button{id:exportLocationsButton;text:qsTranslate("WapitituneUI", "Exporter le rapport…");enabled:!backend.busy&&!root.locationDirty&&!!root.locationPreview.token;onClicked:locationReportPicker.open()}
                Button{id:undoLocationsButton;text:qsTranslate("WapitituneUI", "Annuler dernière association…");visible:!backend.directReadonly;enabled:!backend.busy&&!!root.locationUndo.batch;onClicked:{root.locationUndoBatch=root.locationUndo.batch;undoLocationDialog.open()}}
                Item{Layout.fillWidth:true}
                Button{text:backend.directReadonly?qsTranslate("WapitituneUI", "Continuer sans association"):qsTranslate("WapitituneUI", "Fermer");enabled:!backend.busy;onClicked:locationDialog.close()}
                Button{id:applyLocationsButton;text:backend.directReadonly?qsTranslate("WapitituneUI", "Ouvrir l’index associé"):qsTranslate("WapitituneUI", "Associer les fichiers présents");enabled:locationConfirmed.enabled&&locationConfirmed.checked&&(!replaceLocationConfirmed.visible||replaceLocationConfirmed.checked);onClicked:{
                    root.rememberCurrentPosition();root.resetPlayback()
                    const rules=root.locationRulesJson(),token=root.locationPreview.token,replace=replaceLocationConfirmed.checked
                    root.locationDirty=true;if(backend.directReadonly)locationDialog.close();backend.applyLocations(rules,token,replace)
                }}
            }
        }
    }
    property var nativeUndoReview:backend.nativeUndoReview.length?JSON.parse(backend.nativeUndoReview):({})
    property var nativeUndoResult:backend.nativeUndoResult.length?JSON.parse(backend.nativeUndoResult):({})
    Dialog{
        id:nativeUndoDialog;anchors.centerIn:parent;modal:true;popupType:Popup.Item
        title:qsTranslate("WapitituneUI", "Annuler la dernière modification ITL");width:Math.min(650,root.width-30)
        height:Math.min(500,root.height-34)
        closePolicy:Popup.NoAutoClose
        onOpened:{nativeUndoConfirm.checked=false;backend.previewNativeUndo()}
        ColumnLayout{
            anchors.fill:parent;spacing:8
            ScrollView{
                id:nativeUndoScroll;Layout.fillWidth:true;Layout.fillHeight:true;clip:true
                contentWidth:availableWidth
                ColumnLayout{
                    width:nativeUndoScroll.availableWidth;spacing:8
                    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Une seule modification récente de liste ou de métadonnées peut être annulée, si Wapititune possède et vérifie les deux révisions exactes. Aucun appareil ni fichier média n’est supprimé, déplacé ou restauré.")}
                    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;visible:backend.busy;text:qsTranslate("WapitituneUI", "Vérification en cours…");font.bold:true}
                    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;visible:!!root.nativeUndoResult.error;text:root.nativeUndoResult.error||"";color:root.palette.text;font.bold:true}
                    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;visible:!!root.nativeUndoReview.review_token;text:root.nativeUndoReview.detail||"";font.bold:true}
                    Label{Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;visible:!!root.nativeUndoReview.review_token;text:qsTranslate("WapitituneUI", "Bibliothèque : ")+(root.nativeUndoReview.library_path||"")}
                    Label{Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;visible:!!root.nativeUndoReview.review_token;text:qsTranslate("WapitituneUI", "Révision actuelle (SHA-256) : ")+(root.nativeUndoReview.sha256||"")}
                    Label{Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;visible:!!root.nativeUndoReview.review_token;text:qsTranslate("WapitituneUI", "Sauvegarde précédente vérifiée (SHA-256) : ")+(root.nativeUndoReview.previous_sha256||"")}
                    Label{Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;visible:!!root.nativeUndoReview.previous_backup;text:qsTranslate("WapitituneUI", "Sauvegarde : ")+(root.nativeUndoReview.previous_backup||"")}
                    Label{Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;visible:!!root.nativeUndoReview.previous_marker_backup;text:qsTranslate("WapitituneUI", "Marqueur de la sauvegarde : ")+(root.nativeUndoReview.previous_marker_backup||"")}
                    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;visible:!!root.nativeUndoReview.review_token;text:(root.nativeUndoReview.tracks||0)+qsTranslate("WapitituneUI", " morceaux · listes actuelles : ")+(root.nativeUndoReview.current_playlists||0)+qsTranslate("WapitituneUI", " · listes après restauration : ")+(root.nativeUndoReview.previous_playlists||0)}
                    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;visible:!!root.nativeUndoReview.review_token;text:qsTranslate("WapitituneUI", "La révision remplacée restera également sauvegardée. Pas d’annulation en chaîne ni de rétablissement automatique.");font.bold:true}
                    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;visible:root.nativeUndoResult.media_unchanged===true;text:qsTranslate("WapitituneUI", "Révision restaurée. Les médias restent intacts. La révision remplacée est conservée, sans rétablissement automatique.");font.bold:true}
                    Label{Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;visible:!!root.nativeUndoResult.redo_backup;text:qsTranslate("WapitituneUI", "Révision remplacée : ")+(root.nativeUndoResult.redo_backup||"")}
                    Label{Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;visible:!!root.nativeUndoResult.redo_marker_backup;text:qsTranslate("WapitituneUI", "Marqueur remplacé : ")+(root.nativeUndoResult.redo_marker_backup||"")}
                    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;visible:!!root.nativeUndoResult.index_warning;text:qsTranslate("WapitituneUI", "Index indisponible : rouvrez la bibliothèque. ")+(root.nativeUndoResult.index_warning||"")}
                    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;visible:!!root.nativeUndoResult.durability_warning;text:root.nativeUndoResult.durability_warning||""}
                }
            }
            CheckBox{id:nativeUndoConfirm;visible:!!root.nativeUndoReview.review_token;text:qsTranslate("WapitituneUI", "Je confirme la restauration de cette révision exacte");enabled:!backend.busy}
            RowLayout{
                Layout.fillWidth:true
                Button{id:nativeUndoCancel;text:backend.busy?"Interrompre":root.nativeUndoResult.media_unchanged?qsTranslate("WapitituneUI", "Fermer"):qsTranslate("WapitituneUI", "Annuler");onClicked:if(backend.busy)backend.cancel();else nativeUndoDialog.close()}
                Button{text:qsTranslate("WapitituneUI", "Recalculer l’aperçu");visible:!!root.nativeUndoResult.error;enabled:!backend.busy;onClicked:{nativeUndoConfirm.checked=false;backend.previewNativeUndo()}}
                Item{Layout.fillWidth:true}
                Button{id:nativeUndoApply;text:qsTranslate("WapitituneUI", "Restaurer la révision");highlighted:true;enabled:!backend.busy&&nativeUndoConfirm.checked&&!!root.nativeUndoReview.review_token;onClicked:{nativeUndoConfirm.checked=false;backend.applyNativeUndo(root.nativeUndoReview.review_token,true)}}
            }
        }
    }
    property var appendSummary:backend.appendReport.length?JSON.parse(backend.appendReport):({})
    property int appendSmokePhase:0
    Connections{
        target:backend
        function onAppendReportChanged(){
            const r=root.appendSummary
            if(r.mode==="copy-organized"||r.mode==="native-copy-organized"||r.mode==="native-reference"||(r.changed||0)>0||(r.unverified||0)>0||(r.warning_count||0)>0)appendReportDialog.open()
        }
    }
    Dialog{
        id:appendReportDialog;anchors.centerIn:parent;modal:true;width:Math.min(610,root.width-30);height:Math.min(490,root.height-35)
        title:root.appendSummary.initial_import?qsTranslate("WapitituneUI", "Résultat de l’importation initiale"):qsTranslate("WapitituneUI", "Résultat de l’ajout à la bibliothèque")
        standardButtons:Dialog.Ok
        ColumnLayout{
            anchors.fill:parent
            Label{text:(root.appendSummary.added||0)+((root.appendSummary.mode==="copy-organized"||root.appendSummary.mode==="native-copy-organized")?qsTranslate("WapitituneUI", " copie(s) vérifiée(s)"):qsTranslate("WapitituneUI", " nouvelle(s) référence(s)"));font.bold:true;font.pixelSize:20}
            Label{visible:!!root.appendSummary.batch;text:qsTranslate("WapitituneUI", "Lot : ")+(root.appendSummary.batch||"");Layout.fillWidth:true;wrapMode:Text.WrapAnywhere}
            Label{visible:(root.appendSummary.mode==="copy-organized"||root.appendSummary.mode==="native-copy-organized");text:(root.appendSummary.copied_bytes||0).toLocaleString(Qt.locale(),"f",0)+qsTranslate("WapitituneUI", " octets copiés · originaux conservés");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{text:(root.appendSummary.unchanged||0)+qsTranslate("WapitituneUI", " fichier(s) déjà référencé(s) dont taille, identité et dates concordent");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{text:(root.appendSummary.changed||0)+qsTranslate("WapitituneUI", " fichier(s) référencé(s) modifié(s) · métadonnées locales conservées");Layout.fillWidth:true;wrapMode:Text.WordWrap;font.bold:root.appendSummary.changed>0}
            Label{text:(root.appendSummary.unverified||0)+qsTranslate("WapitituneUI", " ancienne(s) référence(s) sans empreinte suffisante · non certifiées inchangées");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{visible:root.appendSummary.mode==="native-copy-organized";text:(root.appendSummary.managed_duplicates_verified||0)+qsTranslate("WapitituneUI", " copie(s) identique(s) vérifiée(s) · ignorées. ")+(root.appendSummary.no_op?qsTranslate("WapitituneUI", "Aucun changement ITL."):qsTranslate("WapitituneUI", "ITL enregistré · révision précédente sauvegardée."));Layout.fillWidth:true;wrapMode:Text.WordWrap;font.bold:true}
            Label{visible:root.appendSummary.mode==="native-reference";text:root.appendSummary.no_op?qsTranslate("WapitituneUI", "Aucun changement ITL (déjà référencé ou aucun fichier pris en charge)."):root.appendSummary.initial_import?qsTranslate("WapitituneUI", "ITL initial créé · fichiers audio à leur place."):qsTranslate("WapitituneUI", "ITL éditable enregistré · révision précédente sauvegardée · fichiers audio à leur place.");Layout.fillWidth:true;wrapMode:Text.WordWrap;font.bold:true}
            Label{visible:(root.appendSummary.mode==="native-reference"||root.appendSummary.mode==="native-copy-organized")&&Object.keys(root.appendSummary.omitted_metadata_fields||{}).length>0;text:qsTranslate("WapitituneUI", "Métadonnées non représentées dans cet ITL expérimental : ")+Object.keys(root.appendSummary.omitted_metadata_fields||{}).join(", ");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{text:qsTranslate("WapitituneUI", "L’ajout ne réécrit jamais les tags ni les fichiers audio existants. Il ne remplace pas une référence déjà présente.");Layout.fillWidth:true;wrapMode:Text.WordWrap;color:root.palette.text;opacity:0.8}
            Label{visible:root.appendSummary.ignored_entries!==undefined;text:(root.appendSummary.ignored_entries||0)+qsTranslate("WapitituneUI", " élément(s) ignoré(s), dont ")+(root.appendSummary.other_unscanned_files||0)+qsTranslate("WapitituneUI", " fichier(s) d’autres types non examinés.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{text:(root.appendSummary.warning_count||0)+qsTranslate("WapitituneUI", " avertissement(s) · fichiers non ajoutés ou à vérifier · jusqu’à 100 affichés");font.bold:true;Layout.fillWidth:true;wrapMode:Text.WordWrap}
            ListView{
                Layout.fillWidth:true;Layout.fillHeight:true;clip:true;model:root.appendSummary.warnings||[]
                delegate:ColumnLayout{required property var modelData;width:ListView.view.width
                    Label{text:modelData.path||"";Layout.fillWidth:true;elide:Text.ElideMiddle;font.bold:true}
                    Label{text:modelData.reason||"";Layout.fillWidth:true;wrapMode:Text.WordWrap;opacity:0.8}}
                ScrollBar.vertical:ScrollBar{}
            }
        }
    }
    property bool importCopy: false
    property string importMediaParent: ""
    property string importMediaName: "RockDock Media"
    property bool prefCopy: false
    property string prefParent: ""
    property string prefName: "RockDock Media"
    property string prefLibraryName:"Bibliothèque musicale"
    property real prefVolume:0.65
    property bool prefRememberPlayback:false
    property var prefTableLayout:({})
    property string prefError:""

    property string mediaPickerContext: "import"
    property string itlOldPrefix: ""
    property string itlNewRoot: ""
    property var trackRows: backend.rows.length ? JSON.parse(backend.rows) : []
    property var playlistRows: backend.playlists.length ? JSON.parse(backend.playlists) : []
    property var localPlaylists: playlistRows.filter(p=>p.local)
    property var sectionViews:backend.sectionViewSettings.length?JSON.parse(backend.sectionViewSettings):({})
    function sectionView(section){return Object.assign({mode:"standard",cover_size:186,spacing:24,sort:"title",group:"none",descending:false},root.sectionViews[section]||{})}
    function setSectionView(section,patch){return backend.saveSectionView(section,JSON.stringify(Object.assign({},root.sectionView(section),patch)))}
    readonly property var albumViewSettings:sectionView("albums")
    readonly property bool canGroupArtwork:root.libraryContentActive&&!backend.selectedPlaylist&&!root.facetView&&!root.deviceView&&["music","tracks","recent"].includes(backend.mediaCategory)
    readonly property bool groupedArtworkMode:root.canGroupArtwork&&root.sectionView(backend.mediaCategory).mode==="artwork-list"
    readonly property bool artworkListMode:root.playlistArtworkMode||root.groupedArtworkMode
    function trackAlbumGroup(row){return row&&row.track_id?JSON.stringify([row.album_artist||row.artist||"",row.album||""]):""}
    function groupStarts(index,row){if(index===0)return true;const prev=root.continuousTracks?root.virtualRow(index-1):root.trackRows[index-1];return !prev||root.trackAlbumGroup(prev)!==root.trackAlbumGroup(row)}
    property string centralView:"library"
    function openCentralPane(key){
        if(root.centralView!==key||root.deviceView)rememberNavigation()
        root.deviceView=false;root.centralView=key
        searchBox.text="";debounce.stop()
    }
    function openAiPreferences(){preferences.showAiSettings(0)}
    onCentralViewChanged:if(centralView!=="visual"&&wapitiVisual&&wapitiVisual.visible)wapitiVisual.hide()
    readonly property bool libraryContentActive:centralView==="library"&&!root.deviceView
    property string currentPlaylistFolder:""
    property bool centralAllPlaylists:true
    function openPlaylistBrowser(all){
        if(!backend.catalog.length)return
        if(root.centralView!=="playlists"||root.deviceView||root.centralAllPlaylists!==all)rememberNavigation()
        root.deviceView=false;root.centralView="playlists";root.centralAllPlaylists=all;root.currentPlaylistFolder=""
        root.columnBrowser=false;root.columnFilters={};searchBox.text="";debounce.stop()
        backend.browseMedia("tracks","Tous les médias")
    }
    function openPlaylistFolder(pid){
        if(root.currentPlaylistFolder===pid)return
        rememberNavigation();root.currentPlaylistFolder=pid
    }
    function closeCentralView(){if(root.centralView!=="library"){rememberNavigation();root.centralView="library";wapitiVisual.hide();searchBox.text="";debounce.stop()}}
    function toggleVisualView(){
        if(root.centralView==="visual"){root.closeCentralView();return}
        rememberNavigation();root.deviceView=false;root.centralView="visual";root.applySelection([]);debounce.stop()
    }
    Timer{interval:90;repeat:true;running:backend.mixTilesPending;onTriggered:backend.pollMixTiles()}

    property bool playlistArtworkMode:backend.selectedPlaylist&&backend.playlistArtworkMode
    property var playlistTotals:backend.playlistSummary.length?JSON.parse(backend.playlistSummary):({})
    property var playlistCoverIds:playlistTotals.cover_ids||[]
    property var playlistRealCovers:playlistCoverIds.map(id=>root.albumThumbs[id]||"").filter(src=>src.length>0)
    function choosePlaylistPresentation(mode){
        if(!root.libraryContentActive)root.openLibrary()
        backend.savePlaylistPresentation(mode==="songs")
    }
    function requestPlaylistCovers(){if(root.playlistArtworkMode)root.scheduleAlbumPrefetch()}
    onPlaylistTotalsChanged:root.requestPlaylistCovers()
    onPlaylistArtworkModeChanged:{root.requestPlaylistCovers();root.scheduleAlbumPrefetch()}
    onGroupedArtworkModeChanged:root.scheduleAlbumPrefetch()
    Connections{target:backend;function onThumbEpochChanged(){root.requestPlaylistCovers()}}
    function playlistDurationText(ms){
        let sec=Math.round(Number(ms||0)/1000);let h=Math.floor(sec/3600),m=Math.floor(sec%3600/60),s=sec%60
        if(h>0)return h+" h "+m+" min"
        if(m>0)return m+" min "+s+" s"
        return s+" s"
    }
    function playlistSubtitle(){
        const t=root.playlistTotals
        if(t.error)return "Résumé indisponible"
        if(t.member_count===undefined)return "Calcul du nombre et de la durée…"
        return t.member_count+" morceau"+(t.member_count===1?"":"x")+" · "+(t.unknown_duration_count?"durée connue ":"")+root.playlistDurationText(t.known_duration_ms)+(t.unknown_duration_count?" · "+t.unknown_duration_count+" durée(s) inconnue(s)":"")+(t.missing_count?" · "+t.missing_count+" absent(s)":"")
    }

    function smartPlaylistNotice(row){
        if(!row||!row.smart||row.folder||row.system)return ""
        if(row.smart_kind==="local_calculated")return "Liste intelligente locale · membres recalculés selon les règles Wapititune."
        if(row.smart_kind==="genius")return "Genius importé · membres enregistrés. Données d’origine conservées ; recommandations et actualisation non reproduites."
        if(backend.nativeEditable)return "Liste intelligente figée · ne s’actualise pas automatiquement."
        if(row.smart_kind==="local_snapshot")return "Liste intelligente importée · instantané des membres. Règles d’origine protégées, non recalculées ici."
        return "Liste intelligente historique · membres enregistrés. Les règles Apple restent protégées et ne sont ni interprétées ni recalculées."
    }
    readonly property var currentSmartEntry:backend.selectedPlaylist?root.playlistRows.find(p=>Number(p.ordinal)===backend.selectedOrdinal):null
    readonly property string currentSmartNotice:root.smartPlaylistNotice(root.currentSmartEntry)
    readonly property bool hasSmartExportLists:root.playlistRows.some(p=>p.smart&&!p.system&&!p.folder)
    property var editablePlaylists:playlistRows.filter(p=>p.editable&&!p.folder&&!p.smart&&!p.system&&p.visible!==false)
    // Window-level drag source: delegates are clipped/recycled by the song list.
    // Snapshot the ordered selection before moving the current row. Consume it
    // once, only at a valid target, against the same catalogue and revision.
    property int playlistDragSerial:0
    function canDropTracks(row){
        return root.canOrganizePlaylists&&row&&row.editable&&!row.system&&!row.folder&&!row.smart&&row.visible!==false&&
            playlistDrag.catalog===backend.catalog&&playlistDrag.revision===backend.playlistRevision&&playlistDrag.trackIds.length>0&&
            !playlistDrag.consumed&&playlistDrag.sourceOrdinal!==Number(row.ordinal)
    }
    function beginPlaylistDrag(row,index,pos){
        if(!root.canOrganizePlaylists||!row.track_id||!root.editablePlaylists.length)return 0
        if(playlistDrag.Drag.active)playlistDrag.Drag.cancel()
        const rows=root.isRowSelected(row,index)?root.selectedRows():[row]
        const ids=rows.map(r=>String(r.track_id))
        if(!ids.length||ids.some(id=>!id.length))return 0
        playlistDrag.trackIds=ids;playlistDrag.title=String(row.title||"")
        playlistDrag.catalog=backend.catalog;playlistDrag.revision=backend.playlistRevision
        playlistDrag.sourceOrdinal=backend.selectedPlaylist?backend.selectedOrdinal:-1
        playlistDrag.consumed=false
        playlistDrag.x=pos.x-10;playlistDrag.y=pos.y-10
        const serial=++root.playlistDragSerial
        playlistDrag.Drag.active=true
        return serial
    }
    function movePlaylistDrag(serial,pos){
        if(serial!==root.playlistDragSerial||!playlistDrag.Drag.active)return
        playlistDrag.x=pos.x-10;playlistDrag.y=pos.y-10
    }
    function finishPlaylistDrag(serial,cancel){
        if(!serial||serial!==root.playlistDragSerial||!playlistDrag.Drag.active)return
        if(cancel||playlistDrag.catalog!==backend.catalog||playlistDrag.revision!==backend.playlistRevision)playlistDrag.Drag.cancel()
        else playlistDrag.Drag.drop()
        playlistDrag.Drag.active=false;playlistDrag.trackIds=[]
    }
    function dropTracks(row,event){
        if(event.source!==playlistDrag||!root.canDropTracks(row))return false
        // Re-resolve the current target rather than trust the delegate snapshot.
        const target=root.playlistRows.find(p=>Number(p.ordinal)===Number(row.ordinal)&&p.persistent_id===row.persistent_id)
        if(!root.canDropTracks(target))return false
        playlistDrag.consumed=true
        const ids=JSON.stringify(playlistDrag.trackIds)
        event.accept(Qt.CopyAction)
        backend.appendTracks(Number(target.ordinal),ids)
        return true
    }
    Rectangle{
        id:playlistDrag;parent:root.contentItem;z:9999;visible:Drag.active
        width:184;height:30;radius:6;color:root.palette.highlight
        property var trackIds:[]
        property string title:""
        property string catalog:""
        property string revision:""
        property int sourceOrdinal:-1
        property bool consumed:false
        Drag.active:false;Drag.keys:["rockdock-track"];Drag.source:playlistDrag
        Drag.supportedActions:Qt.CopyAction;Drag.proposedAction:Qt.CopyAction
        Drag.hotSpot.x:10;Drag.hotSpot.y:10
        Label{anchors.fill:parent;anchors.margins:5;verticalAlignment:Text.AlignVCenter;horizontalAlignment:Text.AlignHCenter
            text:(playlistDrag.trackIds.length===1?"＋  "+playlistDrag.title:"＋  "+playlistDrag.trackIds.length+qsTranslate("WapitituneUI", " morceaux"));color:root.palette.highlightedText;elide:Text.ElideRight}
    }
    Shortcut{sequence:"Escape";enabled:playlistDrag.Drag.active;onActivated:root.finishPlaylistDrag(root.playlistDragSerial,true)}
    property bool showSystemLists:false
    property var collapsedPlaylistFolders:({})
    function playlistTree(source,collapsed,showSystem){
        const rows=source.filter(p=>showSystem||p.visible!==false)
        let folderCounts={},folderByPid={},children={},roots=[],visits={},flat=[]
        for(const p of rows)if(p.folder&&p.persistent_id){
            const key="p:"+p.persistent_id
            folderCounts[key]=(folderCounts[key]||0)+1;folderByPid[key]=p
        }
        for(const p of rows){
            const key="p:"+p.parent_id
            if(p.parent_id&&folderCounts[key]===1&&folderByPid[key].ordinal!==p.ordinal){
                const id="o:"+folderByPid[key].ordinal
                if(!children[id])children[id]=[]
                children[id].push(p)
            }else roots.push(p)
        }
        function walk(start){
            let stack=[{row:start,depth:0,hidden:false}]
            while(stack.length){
                const item=stack.pop(),p=item.row,id="o:"+p.ordinal
                if(visits[id])continue
                visits[id]=true
                if(!item.hidden)flat.push(Object.assign({},p,{depth:item.depth}))
                const next=children[id]||[]
                const hidden=item.hidden||!!collapsed[root.folderCollapseKey(p)]
                for(let i=next.length-1;i>=0;i--)stack.push({row:next[i],depth:Math.min(64,item.depth+1),hidden:hidden})
            }
        }
        for(const r of roots)walk(r)
        // Cyclic or malformed imported parent links stay visible, never recurse forever.
        for(const row of rows)if(!visits["o:"+row.ordinal])walk(row)
        return flat
    }
    function folderCollapseKey(row){return backend.nativeEditable&&row.persistent_id?"p:"+row.persistent_id:"o:"+row.ordinal}
    function togglePlaylistFolder(row){
        const key=root.folderCollapseKey(row);let collapsed=Object.assign({},root.collapsedPlaylistFolders)
        if(collapsed[key])delete collapsed[key];else collapsed[key]=true
        root.collapsedPlaylistFolders=collapsed
    }
    property var sidebarPlaylistRows:playlistTree(root.playlistRows,root.collapsedPlaylistFolders,root.showSystemLists)
    property bool canOrganizePlaylists:backend.catalog.length>0&&!backend.busy&&(!backend.directReadonly||backend.nativeEditable)
    property var folderTargets:[{pid:"",label:qsTranslate("WapitituneUI", "Racine de la bibliothèque")}].concat(playlistTree(root.playlistRows,{},false).filter(p=>p.folder&&!p.system&&(!p.smart||backend.nativeEditable)).map(p=>({pid:p.persistent_id,label:"    ".repeat(Math.min(5,p.depth))+"📁 "+p.name})))
    property var playlistContextRow:null
    property var folderEntry:null
    property string folderOperation:"createFolder"
    property string folderParent:""
    function canOrganizeRow(row){return root.canOrganizePlaylists&&!!row&&!row.system&&(row.editable||(backend.nativeEditable&&row.folder))}
    function allowedFolderTarget(target){
        if(root.folderOperation!=="move"||!root.folderEntry)return true
        let pid=target.pid,seen={}
        while(pid){
            if(pid===root.folderEntry.persistent_id||seen[pid])return false
            seen[pid]=true
            const parent=root.playlistRows.find(p=>p.persistent_id===pid)
            pid=parent?parent.parent_id:""
        }
        return true
    }
    function openFolderDialog(mode,row,parentPid){
        if(!root.canOrganizePlaylists||(row&&!root.canOrganizeRow(row))||(mode==="createPlaylist"&&backend.nativeEditable))return
        root.folderOperation=mode;root.folderEntry=row;root.folderParent=parentPid||""
        folderEditDialog.open()
    }
    Menu{
        id:newEntryMenu
        Action{text:qsTranslate("WapitituneUI", "Nouvelle liste de lecture…");enabled:root.canOrganizePlaylists;onTriggered:root.playlistName("new")}
        Action{text:qsTranslate("WapitituneUI", "Nouvelle liste à partir de la sélection…");enabled:root.selectionPlaylistAvailable;onTriggered:root.openSelectionPlaylist()}
        Action{text:qsTranslate("WapitituneUI", "Nouvelle liste intelligente…");enabled:root.canOrganizePlaylists&&!backend.directReadonly;onTriggered:root.openSmartDialog(null,"")}
        Action{text:qsTranslate("WapitituneUI", "Nouvelle liste intelligente figée (ITL)…");enabled:root.canOrganizePlaylists&&backend.nativeEditable;onTriggered:root.openNativeStaticDialog()}
        Action{text:qsTranslate("WapitituneUI", "Nouveau dossier de listes…");enabled:root.canOrganizePlaylists;onTriggered:root.openFolderDialog("createFolder",null,"")}
    }
    Menu{
        id:playlistContextMenu
        Action{text:qsTranslate("WapitituneUI", "Nouvelle liste dans ce dossier…");enabled:root.canOrganizePlaylists&&!backend.directReadonly&&!!root.playlistContextRow&&root.playlistContextRow.folder&&!root.playlistContextRow.system;onTriggered:root.openFolderDialog("createPlaylist",null,root.playlistContextRow.persistent_id)}
        Action{text:qsTranslate("WapitituneUI", "Nouveau sous-dossier…");enabled:root.canOrganizeRow(root.playlistContextRow)&&root.playlistContextRow.folder;onTriggered:root.openFolderDialog("createFolder",null,root.playlistContextRow.persistent_id)}
        MenuSeparator{}
        Action{text:qsTranslate("WapitituneUI", "Modifier les règles…");enabled:root.canOrganizePlaylists&&!backend.directReadonly&&!!root.playlistContextRow&&root.playlistContextRow.local&&root.playlistContextRow.smart;onTriggered:root.openSmartDialog(root.playlistContextRow,root.playlistContextRow.parent_id)}
        Action{text:qsTranslate("WapitituneUI", "Nouvelle liste intelligente dans ce dossier…");enabled:root.canOrganizePlaylists&&!backend.directReadonly&&!!root.playlistContextRow&&root.playlistContextRow.folder&&!root.playlistContextRow.system;onTriggered:root.openSmartDialog(null,root.playlistContextRow.persistent_id)}
        Action{text:qsTranslate("WapitituneUI", "Renommer…");enabled:root.canOrganizeRow(root.playlistContextRow);onTriggered:root.openFolderDialog("rename",root.playlistContextRow,root.playlistContextRow.parent_id)}
        Action{text:qsTranslate("WapitituneUI", "Déplacer vers…");enabled:root.canOrganizeRow(root.playlistContextRow);onTriggered:root.openFolderDialog("move",root.playlistContextRow,root.playlistContextRow.parent_id)}
        Action{text:qsTranslate("WapitituneUI", "Exporter la liste XML…");enabled:!!root.playlistContextRow&&!root.playlistContextRow.folder&&!root.playlistContextRow.system&&!backend.busy;onTriggered:root.exportPlaylist(Number(root.playlistContextRow.ordinal))}
        Action{text:qsTranslate("WapitituneUI", "Retirer du catalogue…");enabled:root.canOrganizeRow(root.playlistContextRow)&&root.playlistContextRow.editable&&!(backend.nativeEditable&&root.playlistContextRow.folder);onTriggered:{root.folderEntry=root.playlistContextRow;folderDeleteDialog.open()}}
        MenuSeparator{}
        Action{text:qsTranslate("WapitituneUI", "Annuler la dernière modification");enabled:backend.canUndoPlaylist;onTriggered:backend.undoPlaylistEdit()}
    }
    function openNativeStaticDialog(){if(root.canOrganizePlaylists&&backend.nativeEditable)nativeStaticDialog.open()}
    Dialog{
        id:nativeStaticDialog;popupType:Popup.Item;anchors.centerIn:parent;modal:true;width:Math.min(540,root.width-30)
        title:qsTranslate("WapitituneUI", "Liste intelligente figée")
        property bool requested:false
        property var review:requested&&backend.nativeStaticReview.length?JSON.parse(backend.nativeStaticReview):({})
        property string field:nativeStaticField.currentIndex===0?"genre_is":"year_greater_than"
        property bool validInput:nativeStaticName.text.trim().length>0&&(field==="genre_is"?nativeStaticValue.text.trim().length>0:/^[0-9]{1,4}$/.test(nativeStaticValue.text.trim())&&Number(nativeStaticValue.text.trim())>0)
        property bool verified:requested&&!!review.review_token&&review.name===nativeStaticName.text.trim()&&review.rule&&review.rule.field===field&&(field==="genre_is"?review.rule.value===nativeStaticValue.text.trim():Number(review.rule.value)===Number(nativeStaticValue.text.trim()))
        function invalidate(){requested=false;nativeStaticConfirm.checked=false}
        onOpened:{nativeStaticName.text="Nouvelle liste intelligente figée";nativeStaticField.currentIndex=0;nativeStaticValue.text="";invalidate()}
        ColumnLayout{
            width:nativeStaticDialog.availableWidth;spacing:10
            Label{text:qsTranslate("WapitituneUI", "Liste intelligente figée : ne s’actualise pas automatiquement. Aucun appareil ni fichier audio n’est modifié.");Layout.fillWidth:true;wrapMode:Text.WordWrap;font.bold:true}
            Label{text:qsTranslate("WapitituneUI", "Nom")}TextField{id:nativeStaticName;Layout.fillWidth:true;maximumLength:512;onTextEdited:nativeStaticDialog.invalidate()}
            Label{text:qsTranslate("WapitituneUI", "Une règle vérifiée (musique uniquement)")}
            RowLayout{Layout.fillWidth:true
                ComboBox{id:nativeStaticField;model:[qsTranslate("WapitituneUI","Genre est"),qsTranslate("WapitituneUI","Année supérieure à")];Layout.preferredWidth:215;onActivated:nativeStaticDialog.invalidate()}
                TextField{id:nativeStaticValue;Layout.fillWidth:true;maximumLength:128;placeholderText:nativeStaticDialog.field==="genre_is"?"Rock":"1990";onTextEdited:nativeStaticDialog.invalidate()}
            }
            Label{text:nativeStaticDialog.field==="genre_is"?qsTranslate("WapitituneUI", "Genre ASCII, égalité sans tenir compte de la casse; les genres Unicode ne sont pas encore vérifiés."):qsTranslate("WapitituneUI", "Année strictement supérieure à la valeur saisie.");Layout.fillWidth:true;wrapMode:Text.WordWrap;opacity:0.8}
            Button{id:nativeStaticPreview;text:qsTranslate("WapitituneUI", "Vérifier le nombre de morceaux");enabled:root.canOrganizePlaylists&&backend.nativeEditable&&nativeStaticDialog.validInput
                onClicked:{nativeStaticDialog.invalidate();nativeStaticDialog.requested=true;if(!backend.previewNativeStaticSmart(nativeStaticName.text.trim(),nativeStaticDialog.field,nativeStaticValue.text.trim()))nativeStaticDialog.requested=false}}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:nativeStaticDialog.verified?nativeStaticDialog.review.member_count+qsTranslate("WapitituneUI", " morceau(x) correspondant(s). Aperçu sans écriture."):nativeStaticDialog.requested?(backend.busy?qsTranslate("WapitituneUI", "Calcul en cours…"):root.displayStatus):qsTranslate("WapitituneUI", "Faites d’abord un aperçu avant de créer la liste.")}
            CheckBox{id:nativeStaticConfirm;text:qsTranslate("WapitituneUI", "Je comprends : la liste ne s’actualise pas automatiquement.");enabled:nativeStaticDialog.verified&&!backend.busy;Layout.fillWidth:true}
            RowLayout{Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Annuler");onClicked:nativeStaticDialog.close()}
                Button{id:nativeStaticCreate;text:qsTranslate("WapitituneUI", "Créer la liste figée");enabled:root.canOrganizePlaylists&&backend.nativeEditable&&nativeStaticDialog.verified&&nativeStaticConfirm.checked
                    onClicked:{if(backend.applyNativeStaticSmart(nativeStaticName.text.trim(),nativeStaticDialog.field,nativeStaticValue.text.trim(),nativeStaticDialog.review.review_token,true))nativeStaticDialog.close()}}
            }
        }
    }
    property var smartEntry:null
    property string smartParent:""
    property var smartFields:[{id:"title",label:qsTranslate("WapitituneUI", "Titre")},{id:"artist",label:qsTranslate("WapitituneUI", "Artiste")},{id:"album",label:qsTranslate("WapitituneUI", "Album")},{id:"genre",label:qsTranslate("WapitituneUI", "Genre")},{id:"composer",label:qsTranslate("WapitituneUI", "Compositeur")},{id:"year",label:qsTranslate("WapitituneUI", "Année")},{id:"rating",label:qsTranslate("WapitituneUI", "Note (0–100)")},{id:"plays",label:qsTranslate("WapitituneUI", "Lectures")}]
    function numericRule(field){return ["year","rating","plays"].indexOf(field)>=0}
    function ruleOps(field){return numericRule(field)?[{id:"equals",label:qsTranslate("WapitituneUI", "est")},{id:"at_least",label:qsTranslate("WapitituneUI", "au moins")},{id:"at_most",label:qsTranslate("WapitituneUI", "au plus")}]:[{id:"contains",label:qsTranslate("WapitituneUI", "contient")},{id:"equals",label:qsTranslate("WapitituneUI", "est")}]}
    function openSmartDialog(entry,parentPid){
        root.smartEntry=entry;root.smartParent=parentPid||""
        smartRuleModel.clear()
        if(entry&&entry.rules){
            for(const r of entry.rules.rules)smartRuleModel.append({ruleField:r.field,ruleOp:r.operator,ruleValue:String(r.value)})
        }else smartRuleModel.append({ruleField:"artist",ruleOp:"contains",ruleValue:""})
        smartDialog.open()
    }
    ListModel{id:smartRuleModel}
    Dialog{
        id:smartDialog;anchors.centerIn:parent;modal:true;width:Math.min(680,root.width-30)
        title:root.smartEntry?qsTranslate("WapitituneUI", "Modifier la liste intelligente"):qsTranslate("WapitituneUI", "Nouvelle liste intelligente")
        onOpened:{
            smartName.text=root.smartEntry?root.smartEntry.name:"Nouvelle liste intelligente"
            smartMode.currentIndex=root.smartEntry&&root.smartEntry.rules&&!root.smartEntry.rules.match_all?1:0
            smartFolder.currentIndex=Math.max(0,root.folderTargets.findIndex(p=>p.pid===root.smartParent));smartError.text=""
        }
        ColumnLayout{
            width:smartDialog.availableWidth;spacing:10
            RowLayout{Layout.fillWidth:true
                Label{text:qsTranslate("WapitituneUI", "Nom")}
                TextField{id:smartName;Layout.fillWidth:true;enabled:!root.smartEntry;maximumLength:512}
            }
            RowLayout{Layout.fillWidth:true;visible:!root.smartEntry
                Label{text:qsTranslate("WapitituneUI", "Dossier")}
                ComboBox{id:smartFolder;Layout.fillWidth:true;model:root.folderTargets;textRole:"label";valueRole:"pid"}
            }
            RowLayout{
                Label{text:qsTranslate("WapitituneUI", "Satisfaire")}
                ComboBox{id:smartMode;model:[qsTranslate("WapitituneUI", "toutes les règles"),qsTranslate("WapitituneUI", "au moins une règle")]}
                Label{text:qsTranslate("WapitituneUI", "suivantes :")}
            }
            ListView{
                id:smartRuleList;Layout.fillWidth:true;Layout.preferredHeight:Math.min(contentHeight,250);clip:true;model:smartRuleModel;spacing:4
                delegate:RowLayout{
                    required property int index
                    required property string ruleField
                    required property string ruleOp
                    required property string ruleValue
                    width:smartRuleList.width;implicitHeight:38
                    ComboBox{id:ruleFieldBox;Layout.preferredWidth:144;textRole:"label";valueRole:"id";model:root.smartFields;currentIndex:Math.max(0,root.smartFields.findIndex(f=>f.id===ruleField))
                        onActivated:{smartRuleModel.setProperty(index,"ruleField",currentValue);smartRuleModel.setProperty(index,"ruleOp",root.ruleOps(currentValue)[0].id);smartRuleModel.setProperty(index,"ruleValue","")}
                    }
                    ComboBox{id:ruleOpBox;Layout.preferredWidth:118;textRole:"label";valueRole:"id";model:root.ruleOps(ruleField);currentIndex:Math.max(0,model.findIndex(o=>o.id===ruleOp))
                        onActivated:smartRuleModel.setProperty(index,"ruleOp",currentValue)
                    }
                    TextField{Layout.fillWidth:true;text:ruleValue;maximumLength:256;placeholderText:root.numericRule(ruleField)?qsTranslate("WapitituneUI", "Nombre entier"):qsTranslate("WapitituneUI", "Texte");onTextEdited:smartRuleModel.setProperty(index,"ruleValue",text)}
                    ToolButton{icon.source:"qrc:/wapititune/icons/minus.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:qsTranslate("WapitituneUI", "Supprimer la règle ")+(index+1);enabled:smartRuleModel.count>1;onClicked:smartRuleModel.remove(index)}
                }
                ScrollBar.vertical:ScrollBar{}
            }
            Button{text:qsTranslate("WapitituneUI", "+ Ajouter une règle");enabled:smartRuleModel.count<20;onClicked:smartRuleModel.append({ruleField:"artist",ruleOp:"contains",ruleValue:""})}
            Label{text:qsTranslate("WapitituneUI", "Les morceaux correspondent automatiquement aux métadonnées locales. L’export XML contient une liste calculée et des règles Wapititune, pas des critères iTunes natifs.");Layout.fillWidth:true;wrapMode:Text.WordWrap;opacity:0.8}
            Label{id:smartError;Layout.fillWidth:true;wrapMode:Text.WordWrap;color:"#bb5544";visible:text.length>0}
            RowLayout{
                Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Annuler");onClicked:smartDialog.close()}
                Button{id:smartSave;text:qsTranslate("WapitituneUI", "OK");enabled:smartName.text.trim().length>0
                    onClicked:{
                        let rules=[]
                        for(let i=0;i<smartRuleModel.count;i++){
                            const r=smartRuleModel.get(i),v=r.ruleValue.trim()
                            if(!v.length||(root.numericRule(r.ruleField)&&!/^\d+$/.test(v))){smartError.text=qsTranslate("WapitituneUI","Vérifiez la valeur de chaque règle.");return}
                            rules.push({field:r.ruleField,operator:r.ruleOp,value:root.numericRule(r.ruleField)?Number(v):v})
                        }
                        if(backend.saveSmartPlaylist(root.smartEntry?Number(root.smartEntry.ordinal):-1,smartName.text.trim(),smartFolder.currentValue||"",JSON.stringify({match_all:smartMode.currentIndex===0,rules:rules})))smartDialog.close()
                        else smartError.text=root.displayStatus
                    }}
            }
        }
    }

    Dialog{
        id:folderEditDialog;popupType:Popup.Item;anchors.centerIn:parent;modal:true;focus:true;width:Math.min(495,root.width-30)
        title:root.folderOperation==="createFolder"?qsTranslate("WapitituneUI", "Nouveau dossier de listes"):root.folderOperation==="createPlaylist"?qsTranslate("WapitituneUI", "Nouvelle liste dans un dossier"):root.folderOperation==="rename"?"Renommer":qsTranslate("WapitituneUI", "Déplacer vers un dossier")
        onOpened:{
            folderEditName.text=root.folderEntry?root.folderEntry.name:(root.folderOperation==="createFolder"?"Nouveau dossier":"Nouvelle liste")
            folderEditName.selectAll()
            const i=folderDestination.model.findIndex(p=>p.pid===root.folderParent);folderDestination.currentIndex=Math.max(0,i)
        }
        ColumnLayout{
            width:folderEditDialog.availableWidth;spacing:9
            Label{visible:root.folderOperation==="move";text:root.folderEntry?root.folderEntry.name:"";font.bold:true;Layout.fillWidth:true}
            Label{visible:root.folderOperation!=="move";text:qsTranslate("WapitituneUI", "Nom")}
            TextField{id:folderEditName;visible:root.folderOperation!=="move";Layout.fillWidth:true;maximumLength:512;selectByMouse:true}
            Label{visible:root.folderOperation!=="rename";text:qsTranslate("WapitituneUI", "Dossier parent")}
            ComboBox{id:folderDestination;visible:root.folderOperation!=="rename";Layout.fillWidth:true;textRole:"label";valueRole:"pid"
                model:root.folderTargets.filter(p=>root.allowedFolderTarget(p))}
            Label{text:backend.nativeEditable?qsTranslate("WapitituneUI", "Le dossier est enregistré dans la copie ITL d’essai, avec sauvegarde de la révision précédente. Aucun média ou appareil modifié."):qsTranslate("WapitituneUI", "L’organisation change uniquement dans le catalogue Wapititune. Aucun fichier audio n’est déplacé. Les cycles de dossiers sont refusés.");Layout.fillWidth:true;wrapMode:Text.WordWrap;opacity:0.8}
            RowLayout{
                Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Annuler");onClicked:folderEditDialog.close()}
                Button{id:folderEditOk;text:root.folderOperation==="move"?qsTranslate("WapitituneUI", "Déplacer"):qsTranslate("WapitituneUI", "OK");enabled:root.canOrganizePlaylists&&(root.folderOperation==="move"?folderDestination.currentIndex>=0&&folderDestination.currentValue!==root.folderParent:folderEditName.text.trim().length>0)
                    onClicked:{
                        const name=folderEditName.text.trim(),parent=folderDestination.currentValue||""
                        if(root.folderOperation==="createFolder")backend.createPlaylistFolder(name,parent)
                        else if(root.folderOperation==="createPlaylist")backend.createPlaylistInFolder(name,parent)
                        else if(backend.nativeEditable)backend.organizeNativePlaylist(root.folderEntry.persistent_id,root.folderEntry.parent_id||"",root.folderEntry.name,root.folderOperation,root.folderOperation==="rename"?name:parent)
                        else if(root.folderOperation==="rename")backend.editPlaylistEntry(Number(root.folderEntry.ordinal),"rename",name)
                        else backend.editPlaylistEntry(Number(root.folderEntry.ordinal),"move",parent)
                        folderEditDialog.close()
                    }}
            }
        }
    }
    Dialog{
        id:folderDeleteDialog;anchors.centerIn:parent;modal:true;title:qsTranslate("WapitituneUI", "Retirer du catalogue");standardButtons:Dialog.Yes|Dialog.No
        Label{width:360;wrapMode:Text.WordWrap;text:root.folderEntry?(root.folderEntry.folder?qsTranslate("WapitituneUI", "Le dossier doit être vide. "):"")+qsTranslate("WapitituneUI", "Retirer « ")+root.folderEntry.name+qsTranslate("WapitituneUI", " » du catalogue local ? Les fichiers audio ne seront pas supprimés."):""}
        onAccepted:if(root.folderEntry)backend.editPlaylistEntry(Number(root.folderEntry.ordinal),"delete","")
    }

    property var albumThumbs:backend.albumThumbs.length?JSON.parse(backend.albumThumbs):({})
    property var facetRows: backend.facetRows.length ? JSON.parse(backend.facetRows) : []
    readonly property bool continuousFacets:backend.facetCount>100&&root.facetView
    property var facetWindows:({})
    // The persisted section mode is supplied by the shared view-settings
    // feature. The smoke override permits isolated pre-integration testing.
    readonly property bool flowActive:root.libraryContentActive&&backend.mediaCategory==="albums"&&
        (typeof root.sectionView==="function"?root.sectionView("albums").mode==="flow":
         backend.smokeCaptureMode==="wapitiflow")
    property int lastFlowIndex:0
    Timer{id:flowFacetPrefetch;interval:35;onTriggered:root.prefetchFlowFacets()}
    function prefetchFlowFacets(){
        if(!root.continuousFacets||!root.flowActive||!wapitiFlow.visible)return
        const index=Math.max(0,wapitiFlow.selectedIndex)
        const low=Math.floor(Math.max(0,index-6)/100)
        const high=Math.floor(Math.min(backend.facetCount-1,index+6)/100)
        let next={}
        // Retain at most one already-loaded adjoining page on either side.
        // Do not fill a whole-library model while scrubbing the seek bar.
        for(let p=Math.max(0,low-1);p<=Math.min(Math.floor((backend.facetCount-1)/100),high+1);p++){
            const rows=p>=low&&p<=high?loadFacetPage(p):facetWindows[String(p)]
            if(rows&&rows.length)next[String(p)]=rows
        }
        const keys=Object.keys(next)
        if(keys.length!==Object.keys(facetWindows).length||keys.some(k=>facetWindows[k]!==next[k]))facetWindows=next
    }
    onFlowActiveChanged:Qt.callLater(function(){
        if(root.flowActive){
            wapitiFlow.reset(Math.max(0,facetGrid.currentIndex,backend.pageIndex*100))
            flowFacetPrefetch.restart()
        }else if(backend.mediaCategory==="albums"&&backend.facetCount>0){
            const index=Math.min(root.lastFlowIndex,backend.facetCount-1)
            facetGrid.currentIndex=index;facetGrid.positionViewAtIndex(index,GridView.Contain);facetPrefetch.restart()
        }
    })
    function facetRow(index){
        if(!continuousFacets)return facetRows[index]||null
        const page=facetWindows[String(Math.floor(index/100))]
        return page?page[index%100]||null:null
    }
    function loadFacetPage(page){
        if(page<0||page*100>=backend.facetCount)return []
        let rows=facetWindows[String(page)]
        if(rows)return rows
        rows=JSON.parse(backend.facetWindow(page*100))
        if(!rows.length)return []
        let next=Object.assign({},facetWindows);next[String(page)]=rows;facetWindows=next
        return rows
    }
    function facetRowSync(index){return root.continuousFacets?(loadFacetPage(Math.floor(index/100))[index%100]||null):facetRow(index)}
    function prefetchFacets(){
        if(!continuousFacets)return
        if(root.flowActive){root.prefetchFlowFacets();return}
        const view=root.artistView?artistNames:facetGrid
        if(!view.visible)return
        const cols=root.artistView?1:Math.max(1,Math.floor(view.width/facetGrid.cellWidth))
        const h=root.artistView?48:facetGrid.cellHeight
        const top=Math.max(0,view.contentY-view.originY-(root.artistView?34:0))
        const found=view.indexAt(1,view.contentY+2)
        const first=Math.max(0,Math.min(backend.facetCount-1,found>=0?found:Math.floor(top/h)*cols))
        const last=Math.min(backend.facetCount-1,first+(Math.ceil(view.height/h)+2)*cols)
        const low=Math.max(0,Math.floor(first/100)-1),high=Math.min(Math.floor((backend.facetCount-1)/100),Math.floor(last/100)+1)
        // Don't invalidate every delegate for a thumbnail poll within the same
        // already-loaded metadata window.
        if(Object.keys(facetWindows).length===high-low+1){let complete=true;for(let p=low;p<=high;p++)if(!facetWindows[String(p)]?.length){complete=false;break}if(complete)return}
        let next={};for(let p=low;p<=high;p++)next[String(p)]=loadFacetPage(p)
        facetWindows=next
    }
    Timer{id:facetPrefetch;interval:12;onTriggered:{root.prefetchFacets();root.scheduleAlbumPrefetch()}}
    property int albumScrollDirection:1
    property int artistScrollDirection:1
    property real previousAlbumY:0
    property real previousArtistY:0
    function scheduleAlbumPrefetch(){if(!albumPrefetch.running)albumPrefetch.start()}
    property int trackScrollDirection:1
    property real previousTrackY:0
    function updateAlbumPrefetch(){
        if(root.artworkListMode&&root.libraryContentActive&&songTable.visible&&!root.artistView){root.updateTrackArtworkPrefetch();return}
        const ids=[],seen=new Set()
        function add(row){const id=row&&row.representative;if(id&&!seen.has(id)&&ids.length<192){seen.add(id);ids.push(String(id))}}
        if(root.flowActive&&wapitiFlow.visible&&backend.facetCount>0){
            root.prefetchFlowFacets()
            const selected=Math.max(0,wapitiFlow.selectedIndex)
            add(root.facetRow(selected))
            for(let k=1;k<=7;k++){
                if(selected+k<backend.facetCount)add(root.facetRow(selected+k))
                if(selected-k>=0)add(root.facetRow(selected-k))
            }
        }else if(root.facetView&&!root.artistView&&facetGrid.visible&&facetGrid.albumMode&&facetGrid.count>0){
            root.prefetchFacets()
            const cols=Math.max(1,Math.floor(facetGrid.width/facetGrid.cellWidth)), h=facetGrid.cellHeight
            const top=Math.max(0,facetGrid.contentY-facetGrid.originY)
            const first=Math.max(0,Math.floor(top/h)),last=Math.ceil((top+facetGrid.height)/h)-1
            const visibleRows=Math.max(1,last-first+1),ahead=Math.max(2,Math.min(8,visibleRows)),behind=Math.max(1,Math.min(4,Math.ceil(visibleRows/2)))
            function row(n){if(n<0)return;for(let i=n*cols;i<Math.min((n+1)*cols,facetGrid.count);i++)add(root.facetRow(i))}
            for(let n=first;n<=last;n++)row(n)
            for(let k=1;k<=ahead;k++)row(root.albumScrollDirection>0?last+k:first-k)
            for(let k=1;k<=behind;k++)row(root.albumScrollDirection>0?first-k:last+k)
        }else if(root.artistView&&artistList.visible&&!root.largeArtist&&artistList.count>0){
            const first=artistList.indexAt(1,artistList.contentY+2),top=artistList.contentY,bottom=top+artistList.height,buffer=Math.min(1600,artistList.height)
            const forward=[],backward=[]
            if(first>=0)for(let i=Math.max(0,first-80);i<Math.min(artistList.count,first+180);i++){
                const tile=artistList.itemAtIndex(i),entry=root.artistEntries[i]
                if(!tile||!entry||entry.kind!=="album")continue
                if(tile.y+tile.height>top&&tile.y<bottom)add(entry)
                else if(tile.y>=bottom&&tile.y<bottom+buffer)forward.push(entry)
                else if(tile.y+tile.height<=top&&tile.y+tile.height>top-buffer)backward.unshift(entry)
            }
            const ahead=root.artistScrollDirection>0?forward:backward,behind=root.artistScrollDirection>0?backward:forward
            ahead.forEach(add);behind.forEach(add)
        }
        backend.prioritizeAlbumThumbnails(JSON.stringify(ids))
    }
    function updateTrackArtworkPrefetch(){
        const count=songTable.count;if(!count){backend.prioritizeTrackThumbnails("[]");return}
        const h=54,top=Math.max(0,songTable.contentY-songTable.originY)
        const first=Math.max(0,Math.min(count-1,Math.floor(top/h))),last=Math.min(count-1,Math.ceil((top+songTable.height)/h))
        const visible=Math.max(1,last-first+1),ids=[],seen=new Set()
        function addId(key){if(key&&!seen.has(key)&&ids.length<192){seen.add(key);ids.push(key)}}
        function add(i){if(i<0||i>=count)return;let row=root.continuousTracks?root.virtualRow(i):root.trackRows[i];if(!row||!row.track_id)return;if(root.groupedArtworkMode){if(root.groupStarts(i,row))addId("album:"+String(row.track_id))}else addId(String(row.track_id))}
        // Always resolve visible rows first. Then two viewport heights ahead
        // and one behind, proportional to the actual window size.
        for(let i=first;i<=last;i++)add(i)
        for(let k=1;k<=2*visible;k++)add(root.trackScrollDirection>0?last+k:first-k)
        for(let k=1;k<=visible;k++)add(root.trackScrollDirection>0?first-k:last+k)
        if(root.playlistArtworkMode)for(const id of root.playlistCoverIds)addId(String(id))
        backend.prioritizeTrackThumbnails(JSON.stringify(ids))
    }
    Timer{id:albumPrefetch;interval:24;onTriggered:root.updateAlbumPrefetch()}
    onAlbumThumbsChanged:scheduleAlbumPrefetch()
    onArtistEntriesChanged:scheduleAlbumPrefetch()
    Connections{target:backend;function onThumbEpochChanged(){root.scheduleAlbumPrefetch()}}
    function activateFacet(index){
        const row=facetRowSync(index);if(!row)return
        if(root.artistView){artistNames.currentIndex=index;artistNames.forceActiveFocus();root.chooseArtist(row.key,0)}
        else{facetGrid.currentIndex=index;root.openFacet(backend.mediaCategory,row.key,row.secondary,row.name)}
    }
    property bool artistView:backend.mediaCategory==="artists"
    property var artistDetail:backend.artistDetail.length?JSON.parse(backend.artistDetail):({})
    property var artistTracks:artistDetail.rows||[]
    property string selectedArtistKey:""
    property int artistSelectedIndex:0
    property var artistEntries: {
        let items=[];let prev=null
        if(root.largeArtist)return items
        for(let i=0;i<artistTracks.length;i++){
            const row=artistTracks[i]
            if(i===0||row.album!==prev){
                const group=(artistDetail.albums||[]).find(v=>v.album===row.album)||{}
                items.push({kind:"album",album:row.album,year:row.year,genre:row.genre,representative:group.representative||row.track_id,count:group.count||0})
                prev=row.album
            }
            items.push({kind:"track",row:row,index:i})
        }
        return items
    }
    function chooseArtist(key,offset){
        root.selectedArtistKey=key;root.artistSelectedIndex=0;root.selectedTrackIds=[]
        backend.selectArtist(key,offset||0)
    }
    onFacetRowsChanged:{
        root.scheduleAlbumPrefetch()
        if(root.artistView&&root.facetRows.length>0&&!backend.artistDetail.length){
            let first=root.facetRows.find(r=>r.key.length>0)||root.facetRows[0]
            Qt.callLater(function(){if(root.artistView&&!backend.artistDetail.length)root.chooseArtist(first.key,0)})
        }
    }
    // Large track scopes use a numeric ListView model: Qt creates only
    // viewport delegates. JSON rows are fetched in bounded 100-row windows.
    readonly property bool continuousTracks:backend.trackCount>100&&!root.artistView&&!root.facetView
    readonly property bool largeArtist:root.artistView&&Number(root.artistDetail.library_count||0)>500
    readonly property bool virtualTrackScope:root.continuousTracks||root.largeArtist
    readonly property var virtualTrackView:root.largeArtist?artistVirtualList:songTable
    readonly property int virtualTrackCount:root.largeArtist?Number(root.artistDetail.library_count||0):backend.trackCount
    property var trackWindows:({})
    property var virtualSelected:({})
    property var focusedVirtualRow:null
    property int focusedVirtualIndex:-1
    readonly property int activeCount:!root.libraryContentActive?0:root.virtualTrackScope?root.virtualTrackCount:root.activeTracks.length
    function virtualPage(index){return Math.floor(index/100)}
    function virtualRow(index){
        const items=trackWindows[String(virtualPage(index))]
        return (items?items[index%100]:null)||virtualSelected[String(index)]||(index===focusedVirtualIndex?focusedVirtualRow:null)
    }
    function loadVirtualPage(page){
        if(page<0||page*100>=root.virtualTrackCount)return []
        let loaded=trackWindows[String(page)]
        if(loaded)return loaded
        loaded=JSON.parse(root.largeArtist?backend.artistWindow(root.selectedArtistKey,page*100):backend.trackWindow(page*100))
        if(!loaded.length)return []
        let next=Object.assign({},trackWindows);next[String(page)]=loaded
        trackWindows=next
        return loaded
    }
    function virtualRowSync(index){
        if(index<0||index>=root.virtualTrackCount)return null
        return loadVirtualPage(virtualPage(index))[index%100]||null
    }
    function prefetchTrackViewport(){
        const view=root.virtualTrackView
        if(!virtualTrackScope||!view.visible)return
        const h=root.largeArtist?32:root.artworkListMode?54:Number(root.tableLayout.row_height||22)
        const first=Math.max(0,Math.floor(Math.max(0,view.contentY-view.originY)/h))
        const last=Math.min(root.virtualTrackCount-1,first+Math.ceil(view.height/h)+2)
        const low=Math.max(0,virtualPage(first)-1),high=Math.min(virtualPage(root.virtualTrackCount-1),virtualPage(last)+1)
        let next={}
        for(let p=low;p<=high;p++)next[String(p)]=loadVirtualPage(p)
        trackWindows=next
        if(root.artworkListMode)root.scheduleAlbumPrefetch()
    }
    Timer{id:virtualPrefetch;interval:12;repeat:false;onTriggered:root.prefetchTrackViewport()}
    Connections{target:backend;function onBrowseEpochChanged(){
        root.facetWindows={}
        if(root.flowActive&&!root.continuousFacets)wapitiFlow.reset(0)
        if(root.continuousFacets){
            let p=backend.pageIndex, next={};next[String(p)]=root.facetRows;root.facetWindows=next
            if(root.flowActive)wapitiFlow.reset(p*100)
            else{
                const view=root.artistView?artistNames:facetGrid
                view.currentIndex=p*100;view.positionViewAtIndex(p*100,ListView.Beginning)
            }
            facetPrefetch.restart()
        }
        root.trackWindows={};root.virtualSelected={};root.focusedVirtualRow=null;root.focusedVirtualIndex=-1;root.selectedTrackIds=[];root.selectedOccurrenceKeys=[];root.selectionExplicit=false;root.selectionAnchor=-1
        if(root.continuousTracks){
            let p=backend.pageIndex
            let next={};next[String(p)]=root.trackRows;root.trackWindows=next
            songTable.positionViewAtIndex(p*100,ListView.Beginning)
            songTable.currentIndex=p*100
            virtualPrefetch.restart()
        }
    }}
    // Integrated test through the real Qt window. Fixture is generated
    // with 36,000 fictional tracks / 6,000 albums, without local media.
    Timer{
        id:wapitiFlowSmoke;interval:100;repeat:true
        running:backend.smokeCaptureMode==="wapitiflow"&&backend.catalog.length>0
        property int phase:0
        property bool inTick:false
        property int ticks:0
        property real startedAt:0
        property int expectedIndex:0
        property string expectedAlbum:""
        function fail(detail){
            backend.smokeLog("WapitiFlow smoke failure: "+detail+" index="+wapitiFlow.selectedIndex+" delegates="+wapitiFlow.instantiatedDelegates+" pages="+JSON.stringify(Object.keys(root.facetWindows)))
            stop();Qt.exit(218)
        }
        function bounded(){return wapitiFlow.instantiatedDelegates>0&&wapitiFlow.instantiatedDelegates<=15&&Object.keys(root.facetWindows).length<=4}
        onTriggered:{
            if(inTick)return
            inTick=true
            try{
            ticks++;if(ticks>250){fail("timeout phase "+phase);return}
            if(phase===0){
                if(backend.busy)return
                startedAt=backend.smokeMonotonicMs();root.browse("albums","Albums")
                if(typeof root.setSectionView==="function"&&!root.setSectionView("albums",{mode:"flow"})){fail("persisted flow mode");return}
                phase=1
            }else if(phase===1){
                if(!root.flowActive||!wapitiFlow.visible||!wapitiFlow.selectedRow)return
                if(wapitiFlow.albumCount!==6000||!bounded()){fail("initial count");return}
                backend.smokeLog("WapitiFlow first album visible (poll inclusive): "+(backend.smokeMonotonicMs()-startedAt).toFixed(2)+" ms; 6000 albums, "+wapitiFlow.instantiatedDelegates+" allocated delegates")
                wapitiFlow.forceActiveFocus();startedAt=backend.smokeMonotonicMs()
                if(!backend.smokeKey(Qt.Key_End,0,"")){fail("End event");return}
                phase=2
            }else if(phase===2){
                if(wapitiFlow.selectedIndex!==5999){fail("End index");return}
                if(!wapitiFlow.selectedRow)return
                if(wapitiFlow.selectedRow.name!=="Album 05999"||!bounded()){fail("End metadata/cache");return}
                backend.smokeLog("WapitiFlow last album loaded (poll inclusive): "+(backend.smokeMonotonicMs()-startedAt).toFixed(2)+" ms")
                if(!backend.smokeKey(Qt.Key_Home,0,"")){fail("Home event");return}
                phase=3
            }else if(phase===3){
                if(wapitiFlow.selectedIndex!==0){fail("Home index");return}
                if(!wapitiFlow.selectedRow)return
                startedAt=backend.smokeMonotonicMs()
                for(let i=0;i<30;i++)wapitiFlow.select((i*211)%6000,false)
                wapitiFlow.select(3000,false);phase=4
            }else if(phase===4){
                if(wapitiFlow.selectedIndex!==3000){fail("rapid seek target");return}
                if(!wapitiFlow.selectedRow)return
                if(wapitiFlow.selectedRow.name!=="Album 03000"||!bounded()){fail("rapid seek metadata/cache");return}
                backend.smokeLog("WapitiFlow 31 rapid cursor jumps and final row (poll inclusive): "+(backend.smokeMonotonicMs()-startedAt).toFixed(2)+" ms")
                if(!backend.smokeKey(Qt.Key_Right,0,"")||!backend.smokeKey(Qt.Key_PageDown,0,"")){fail("Right/PageDown event");return}
                root.width=900;root.height=600;phase=5
            }else if(phase===5){
                if(wapitiFlow.selectedIndex!==3011){fail("key cursor");return}
                if(!wapitiFlow.selectedRow||!wapitiFlow.centeredItem)return
                if(wapitiFlow.selectedRow.name!=="Album 03011"||!bounded()){fail("resize metadata/cache");return}
                expectedIndex=wapitiFlow.selectedIndex;expectedAlbum=wapitiFlow.selectedRow.name
                if(!backend.smokeKey(Qt.Key_Return,0,"")){fail("Enter event");return}
                phase=6
            }else if(phase===6){
                if(root.flowActive||root.facetView||backend.heading!==expectedAlbum||backend.trackCount!==6){fail("album open");return}
                root.navStep(true);phase=7
            }else if(phase===7){
                if(!root.flowActive||!wapitiFlow.selectedRow)return
                if(wapitiFlow.selectedIndex!==expectedIndex||wapitiFlow.selectedRow.name!==expectedAlbum||!bounded()){fail("return cursor");return}
                if(typeof root.setSectionView==="function"){
                    if(!root.setSectionView("albums",{mode:"standard"})){fail("standard mode");return}
                    phase=8
                }else{backend.smokeLog("WAPITIFLOW_GUI_OK — keyboard, rapid seek, resize, album open/back and bounded windows");stop();root.endSmoke()}
            }else if(phase===8){
                if(root.flowActive||!facetGrid.visible){fail("standard grid visibility");return}
                if(!root.setSectionView("albums",{mode:"flow"})){fail("flow mode reselect");return}
                phase=9
            }else if(phase===9){
                if(!root.flowActive||!wapitiFlow.selectedRow)return
                if(!bounded()){fail("mode round trip cache");return}
                backend.smokeLog("WAPITIFLOW_GUI_OK — persisted view switch, keyboard, rapid seek, resize, album open/back and bounded windows")
                stop();root.endSmoke()
            }
            }finally{inTick=false}
        }
    }
    property var activeTracks:!root.libraryContentActive?[]:root.artistView?root.artistTracks:root.trackRows
    property int activeIndex:root.largeArtist?artistVirtualList.currentIndex:root.artistView?root.artistSelectedIndex:songTable.currentIndex

    property bool columnBrowser:false
    property var columnDimensions:[{key:"genre",name:qsTranslate("WapitituneUI", "Genres")},{key:"grouping",name:qsTranslate("WapitituneUI", "Groupements")},{key:"composer",name:qsTranslate("WapitituneUI", "Compositeurs")},{key:"artist",name:qsTranslate("WapitituneUI", "Artistes")},{key:"album",name:qsTranslate("WapitituneUI", "Albums")}]
    property var columnFilters:({})
    property int columnRefresh:0
    function earlierColumns(dimension){
        let result={};for(let d of columnDimensions){if(d.key===dimension)break;if(columnFilters.hasOwnProperty(d.key)) result[d.key]=columnFilters[d.key]}
        return result
    }
    function pickColumn(dimension,row){
        let result=earlierColumns(dimension)
        if(row!==null){result[dimension]=row.key;if(dimension==="album")result.album_artist=row.secondary}
        root.columnFilters=result;backend.filterColumns(JSON.stringify(result));root.columnRefresh++
    }
    function toggleColumnBrowser(){
        if(root.columnBrowser){root.columnBrowser=false;root.columnFilters={};backend.filterColumns("{}")}
        else {
            // Keep the explicit category when browsing its columns. Facets,
            // recent items and device/playlist views return to Music rows as
            // before, without relabelling an unfiltered library as Morceaux.
            const kind=backend.mediaCategory
            if(root.deviceView||backend.selectedPlaylist||root.facetView||kind==="recent")root.browse("music","Morceaux")
            else if(kind==="tracks")root.browse("tracks","Tous les médias")
            else if(kind==="music")root.browse("music","Morceaux")
            else root.browse(kind,backend.heading)
            root.columnBrowser=true;root.columnFilters={};root.columnRefresh++
        }
    }
    property var baseTableColumns:[
        {key:"title",label:qsTranslate("WapitituneUI", "Titre")},{key:"duration",label:qsTranslate("WapitituneUI", "Durée")},{key:"artist",label:qsTranslate("WapitituneUI", "Artiste")},{key:"album",label:qsTranslate("WapitituneUI", "Album")},
        {key:"genre",label:qsTranslate("WapitituneUI", "Genre")},{key:"year",label:qsTranslate("WapitituneUI", "Année")},{key:"rating",label:qsTranslate("WapitituneUI", "Note")},{key:"plays",label:qsTranslate("WapitituneUI", "Écoutes")},
        {key:"track",label:qsTranslate("WapitituneUI", "Piste")},{key:"disc",label:qsTranslate("WapitituneUI", "Disque")},{key:"album_artist",label:qsTranslate("WapitituneUI", "Artiste de l’album")},{key:"composer",label:qsTranslate("WapitituneUI", "Compositeur")},
        {key:"grouping",label:qsTranslate("WapitituneUI", "Groupement")},{key:"comments",label:qsTranslate("WapitituneUI", "Commentaire")},{key:"bpm",label:qsTranslate("WapitituneUI", "BPM")},{key:"date_added",label:qsTranslate("WapitituneUI", "Date d’ajout")},
        {key:"last_played",label:qsTranslate("WapitituneUI", "Dernière écoute")},{key:"kind",label:qsTranslate("WapitituneUI", "Type")},{key:"size",label:qsTranslate("WapitituneUI", "Taille")},{key:"bit_rate",label:qsTranslate("WapitituneUI", "Débit")},{key:"sample_rate",label:qsTranslate("WapitituneUI", "Fréquence")}
    ]
    function orderedColumns(layout){
        const order=layout.order||root.baseTableColumns.map(c=>c.key)
        return order.map(k=>root.baseTableColumns.find(c=>c.key===k)).filter(c=>!!c)
    }
    property var tableColumns:orderedColumns(root.tableLayout)
    property var visibleTableColumns:root.tableColumns.filter(c=>root.columnVisible(c.key))
    function defaultTableLayout(){return {
        widths:{title:280,duration:55,artist:160,album:150,genre:80,year:60,rating:75,plays:65,track:65,disc:65,album_artist:160,composer:160,grouping:140,comments:210,bpm:65,date_added:110,last_played:110,kind:150,size:85,bit_rate:90,sample_rate:95},
        hidden:root.baseTableColumns.slice(8).map(c=>c.key),row_height:22,order:root.baseTableColumns.map(c=>c.key)
    }}
    property var tableLayout:backend.tableLayout.length?JSON.parse(backend.tableLayout):root.defaultTableLayout()
    function columnWidth(key){return Number(root.tableLayout.widths[key]||root.defaultTableLayout().widths[key])}
    function columnVisible(key){return key==="title"||root.tableLayout.hidden.indexOf(key)<0}
    function adjustColumn(key,width){
        let p=JSON.parse(JSON.stringify(root.tableLayout))
        p.widths[key]=Math.max(40,Math.min(600,Math.round(width)));root.tableLayout=p
    }
    function saveTable(){backend.saveTableLayout(JSON.stringify(root.tableLayout))}
    property real tableContentWidth:{
        let w=24;for(let c of root.tableColumns)if(root.columnVisible(c.key))w+=root.columnWidth(c.key)+5
        return Math.max(songTable.width,w)
    }
    Connections{target:backend;function onTableLayoutChanged(){if(backend.tableLayout.length)root.tableLayout=JSON.parse(backend.tableLayout)}}
    property var proposedTableLayout:({})
    function moveProposedColumn(key,delta){
        let p=JSON.parse(JSON.stringify(root.proposedTableLayout)),i=p.order.indexOf(key),other=i+delta
        if(i<0||other<0||other>=p.order.length)return
        const value=p.order[i];p.order[i]=p.order[other];p.order[other]=value;root.proposedTableLayout=p
    }
    Dialog{
        id:sectionDisplayOptions;anchors.centerIn:parent;modal:true;width:Math.min(510,root.width-30);title:qsTranslate("WapitituneUI", "Présentation de la section");standardButtons:Dialog.Ok|Dialog.Cancel
        property string section:"albums"
        property var draft:({})
        onOpened:{section=root.centralView==="playlists"?"playlists":backend.mediaCategory;draft=root.sectionView(section);standardButton(Dialog.Cancel).text=qsTranslate("WapitituneUI", "Annuler")}
        onAccepted:root.setSectionView(section,draft)
        function update(patch){draft=Object.assign({},draft,patch)}
        ColumnLayout{width:sectionDisplayOptions.availableWidth;spacing:10
            Label{text:qsTranslate("WapitituneUI", "Ces préférences sont mémorisées pour cette section uniquement.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            RowLayout{Layout.fillWidth:true;Label{text:qsTranslate("WapitituneUI", "Présentation");Layout.preferredWidth:150}
                ComboBox{Layout.fillWidth:true;id:sectionModeCombo;model:sectionDisplayOptions.section==="albums"?[{key:"standard",label:qsTranslate("WapitituneUI", "Mosaïque")},{key:"flow",label:qsTranslate("WapitituneUI", "WapitiFlow")}]:sectionDisplayOptions.section==="playlists"?[{key:"standard",label:qsTranslate("WapitituneUI", "Mosaïque des listes")},{key:"artwork-list",label:qsTranslate("WapitituneUI", "Liste avec pochettes")}]:[{key:"standard",label:qsTranslate("WapitituneUI", "Morceaux")},{key:"artwork-list",label:qsTranslate("WapitituneUI", "Liste groupée avec pochettes")}];textRole:"label";currentIndex:Math.max(0,model.findIndex(v=>v.key===sectionDisplayOptions.draft.mode));onActivated:sectionDisplayOptions.update({mode:model[currentIndex].key})}}
            RowLayout{visible:sectionDisplayOptions.section==="albums";Layout.fillWidth:true;Label{text:qsTranslate("WapitituneUI", "Taille de la pochette");Layout.preferredWidth:150} Slider{id:coverSizeSlider;Layout.fillWidth:true;from:80;to:320;stepSize:2;value:Number(sectionDisplayOptions.draft.cover_size||186);onMoved:sectionDisplayOptions.update({cover_size:Math.round(value)})} Label{text:Math.round(coverSizeSlider.value)+qsTranslate("WapitituneUI", " px")}}
            RowLayout{visible:sectionDisplayOptions.section==="albums";Layout.fillWidth:true;Label{text:qsTranslate("WapitituneUI", "Espacement");Layout.preferredWidth:150} Slider{id:coverSpacingSlider;Layout.fillWidth:true;from:8;to:48;stepSize:2;value:Number(sectionDisplayOptions.draft.spacing||24);onMoved:sectionDisplayOptions.update({spacing:Math.round(value)})} Label{text:Math.round(coverSpacingSlider.value)+qsTranslate("WapitituneUI", " px")}}
            RowLayout{visible:sectionDisplayOptions.section==="albums";Layout.fillWidth:true;Label{text:qsTranslate("WapitituneUI", "Trier par");Layout.preferredWidth:150} ComboBox{id:albumSortCombo;Layout.fillWidth:true;textRole:"label";model:[{key:"title",label:qsTranslate("WapitituneUI", "Titre")},{key:"artist",label:qsTranslate("WapitituneUI", "Artiste de l’album")},{key:"year",label:qsTranslate("WapitituneUI", "Année")},{key:"count",label:qsTranslate("WapitituneUI", "Nombre de morceaux")}];currentIndex:Math.max(0,model.findIndex(v=>v.key===sectionDisplayOptions.draft.sort));onActivated:sectionDisplayOptions.update({sort:model[currentIndex].key})}}
            RowLayout{visible:sectionDisplayOptions.section==="albums";Layout.fillWidth:true;Label{text:qsTranslate("WapitituneUI", "Regrouper par");Layout.preferredWidth:150} ComboBox{id:albumGroupCombo;Layout.fillWidth:true;textRole:"label";model:[{key:"none",label:qsTranslate("WapitituneUI", "Aucun")},{key:"artist",label:qsTranslate("WapitituneUI", "Artiste de l’album")},{key:"year",label:qsTranslate("WapitituneUI", "Année")}];currentIndex:Math.max(0,model.findIndex(v=>v.key===sectionDisplayOptions.draft.group));onActivated:sectionDisplayOptions.update({group:model[currentIndex].key})}}
            CheckBox{visible:sectionDisplayOptions.section==="albums";text:qsTranslate("WapitituneUI", "Ordre décroissant");checked:!!sectionDisplayOptions.draft.descending;onClicked:sectionDisplayOptions.update({descending:checked})}
            Label{visible:sectionDisplayOptions.section!=="albums"&&sectionDisplayOptions.section!=="playlists"&&sectionDisplayOptions.draft.mode==="artwork-list";text:qsTranslate("WapitituneUI", "Les morceaux sont regroupés par artiste de l’album et album. Les listes de lecture conservent leur ordre.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            Button{text:qsTranslate("WapitituneUI", "Options des colonnes…");visible:sectionDisplayOptions.section!=="albums"&&sectionDisplayOptions.section!=="playlists"&&sectionDisplayOptions.draft.mode!=="artwork-list";onClicked:{sectionDisplayOptions.close();viewOptions.open()}}
            Button{text:qsTranslate("WapitituneUI", "Réinitialiser cette présentation");onClicked:sectionDisplayOptions.draft={mode:"standard",cover_size:186,spacing:24,sort:"title",group:"none",descending:false}}
        }
    }
    Dialog{
        id:viewOptions;anchors.centerIn:parent;modal:true;width:Math.min(630,root.width-35);height:Math.min(540,root.height-35);title:qsTranslate("WapitituneUI", "Options d’affichage des morceaux")
        standardButtons:Dialog.Ok|Dialog.Cancel
        onOpened:{root.proposedTableLayout=JSON.parse(JSON.stringify(root.tableLayout));standardButton(Dialog.Cancel).text=qsTranslate("WapitituneUI", "Annuler")}
        ColumnLayout{
            anchors.fill:parent
            Label{text:qsTranslate("WapitituneUI", "Choisir les colonnes, leur ordre et leur largeur. Vous pouvez aussi tirer les séparateurs à la souris.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            ScrollView{
                id:columnOptionScroll
                Layout.fillWidth:true;Layout.fillHeight:true;clip:true;contentWidth:availableWidth
                ColumnLayout{width:viewOptions.availableWidth-16;spacing:4
                    Repeater{
                        id:columnOptionRepeater
                        model:root.orderedColumns(root.proposedTableLayout)
                        delegate:RowLayout{
                            required property var modelData;required property int index;Layout.fillWidth:true
                            property alias checkbox:columnOptionCheck
                            property alias moveUpButton:columnOptionUp
                            CheckBox{id:columnOptionCheck;text:modelData.label;Layout.fillWidth:true;enabled:modelData.key!=="title";checked:modelData.key==="title"||(root.proposedTableLayout.hidden||[]).indexOf(modelData.key)<0
                                onClicked:{let p=JSON.parse(JSON.stringify(root.proposedTableLayout));p.hidden=p.hidden.filter(k=>k!==modelData.key);if(!checked)p.hidden.push(modelData.key);root.proposedTableLayout=p}}
                            SpinBox{from:40;to:600;editable:true;value:Number((root.proposedTableLayout.widths||{})[modelData.key]||100)
                                onValueModified:{let p=JSON.parse(JSON.stringify(root.proposedTableLayout));p.widths[modelData.key]=value;root.proposedTableLayout=p}}
                            Label{text:qsTranslate("WapitituneUI", "px");color:root.palette.mid}
                            ToolButton{id:columnOptionUp;icon.source:"qrc:/wapititune/icons/up.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:ToolTip.text;enabled:index>0;ToolTip.text:qsTranslate("WapitituneUI", "Déplacer la colonne à gauche");onClicked:root.moveProposedColumn(modelData.key,-1)}
                            ToolButton{icon.source:"qrc:/wapititune/icons/down.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:ToolTip.text;enabled:index<root.baseTableColumns.length-1;ToolTip.text:qsTranslate("WapitituneUI", "Déplacer la colonne à droite");onClicked:root.moveProposedColumn(modelData.key,1)}
                        }
                    }
                }
            }
            RowLayout{Label{text:qsTranslate("WapitituneUI", "Hauteur des lignes");Layout.preferredWidth:190}
                SpinBox{from:18;to:38;editable:true;value:Number(root.proposedTableLayout.row_height||22);onValueModified:{let p=JSON.parse(JSON.stringify(root.proposedTableLayout));p.row_height=value;root.proposedTableLayout=p}}
                Item{Layout.fillWidth:true}
            }
            Button{text:qsTranslate("WapitituneUI", "Rétablir les valeurs par défaut");onClicked:root.proposedTableLayout=root.defaultTableLayout()}
        }
        onAccepted:{root.tableLayout=root.proposedTableLayout;root.saveTable()}
    }
    component SortHeader:ToolButton {
        id:sortableColumn
        required property string label
        required property string key
        text:label+(backend.sortKey===key?(backend.sortDescending?" ▾":" ▴"):"")
        visible:root.columnVisible(key)
        Layout.preferredWidth:root.columnWidth(key);Layout.minimumWidth:root.columnWidth(key);Layout.maximumWidth:root.columnWidth(key)
        Layout.fillHeight:true;font.bold:true;flat:true;Layout.alignment:Qt.AlignLeft
        contentItem:Label {text:sortableColumn.text;font.bold:true;elide:Text.ElideRight;horizontalAlignment:Text.AlignLeft;verticalAlignment:Text.AlignVCenter;rightPadding:8}
        onClicked:backend.sortTracks(key)
        Rectangle{anchors.right:parent.right;anchors.top:parent.top;anchors.bottom:parent.bottom;width:1;color:root.palette.mid;opacity:0.65}
        MouseArea{
            anchors.right:parent.right;anchors.top:parent.top;anchors.bottom:parent.bottom;width:9
            hoverEnabled:true;cursorShape:Qt.SplitHCursor;preventStealing:true
            property real firstX:0;property real firstWidth:0
            onPressed:function(mouse){firstX=mapToItem(root.contentItem,mouse.x,mouse.y).x;firstWidth=root.columnWidth(sortableColumn.key)}
            onPositionChanged:function(mouse){if(pressed)root.adjustColumn(sortableColumn.key,firstWidth+mapToItem(root.contentItem,mouse.x,mouse.y).x-firstX)}
            onReleased:root.saveTable()
        }
    }
    property bool facetView: ["artists","albums","genres","composers"].indexOf(backend.mediaCategory)>=0
    property var navBack:[]
    property var navForward:[]
    function navigationState(){
        if(debounce.running){debounce.stop();if(root.libraryContentActive)backend.search(searchBox.text)}
        return {backend:backend.navigationSnapshot(),device:root.deviceView,section:root.deviceSection,search:searchBox.text,central:root.centralView,folder:root.currentPlaylistFolder,allPlaylists:root.centralAllPlaylists,
            artist:root.selectedArtistKey,artistOffset:root.artistDetail.offset||0,columnBrowser:root.columnBrowser,columnFilters:root.columnFilters,flowIndex:root.flowActive?wapitiFlow.selectedIndex:-1}
    }
    function rememberNavigation(){
        if(backend.catalog.length===0)return
        root.navBack=root.navBack.concat([navigationState()]).slice(-100);root.navForward=[]
    }
    function restoreNavigation(v){
        if(!backend.restoreNavigation(v.backend))return false
        root.deviceView=v.device;root.deviceSection=v.section;root.centralView=v.central||"library";root.currentPlaylistFolder=v.folder||"";root.centralAllPlaylists=v.allPlaylists!==false
        searchBox.text=v.search;debounce.stop()
        root.columnBrowser=v.columnBrowser;root.columnFilters=v.columnFilters
        if(root.columnBrowser)root.columnRefresh++
        if(root.artistView&&v.artist.length)root.chooseArtist(v.artist,v.artistOffset)
        // Restore the carousel cursor only for the same restored album scope;
        // the backend remains authoritative for album navigation and filters.
        if(root.flowActive&&v.flowIndex>=0)Qt.callLater(function(){
            if(root.flowActive){wapitiFlow.reset(v.flowIndex);facetPrefetch.restart()}
        })
        return true
    }
    function navStep(back){
        const source=back?root.navBack:root.navForward
        if(!source.length)return
        const current=navigationState()
        if(!restoreNavigation(source[source.length-1]))return
        if(back){root.navBack=source.slice(0,-1);root.navForward=root.navForward.concat([current]).slice(-100)}
        else {root.navForward=source.slice(0,-1);root.navBack=root.navBack.concat([current]).slice(-100)}
    }
    function openDevice(){
        if(!root.deviceView){rememberNavigation();root.centralView="library";root.deviceView=true}
    }
    function openLibrary(){
        if(root.deviceView||root.centralView!=="library"){rememberNavigation();root.centralView="library";root.deviceView=false;searchBox.text="";debounce.stop()}
    }
    function browse(kind,title) {
        if(root.deviceView||root.centralView!=="library"||backend.heading!==title||backend.selectedPlaylist||backend.mediaCategory!==kind)rememberNavigation()
        root.centralView="library";root.deviceView=false
        root.columnBrowser=false;root.columnFilters={}
        searchBox.text="";debounce.stop()
        backend.browseMedia(kind,title)
    }
    function openFacet(kind,key,secondary,title){
        rememberNavigation();root.centralView="library";searchBox.text="";debounce.stop()
        backend.chooseFacet(kind,key,secondary,title)
    }
    function openPlaylist(ordinal,title){
        rememberNavigation();root.centralView="library";root.deviceView=false;root.columnBrowser=false;root.columnFilters={}
        searchBox.text="";debounce.stop();backend.selectPlaylist(ordinal,title)
    }
    property var selectedTrackIds:[]
    property var selectedOccurrenceKeys:[]
    property bool synchronizingSelection:false
    property bool selectionExplicit:false
    property int selectionAnchor:-1
    onSelectedTrackIdsChanged:if(!root.synchronizingSelection){root.selectedOccurrenceKeys=[];root.selectionExplicit=false}
    property bool directFirstData:false
    property bool directFirstFrame:false
    Connections{
        target:root
        function onFrameSwapped(){
            if(backend.smokeCaptureMode.indexOf("direct-itl")===0&&root.trackRows.length&&!root.directFirstFrame){
                root.directFirstFrame=true
                backend.smokeLog("Direct ITL first rendered frame: "+backend.smokeMonotonicMs().toFixed(2)+" ms since backend initialization")
            }
        }
    }
    onTrackRowsChanged:{
        if(root.artworkListMode)root.scheduleAlbumPrefetch()
        root.selectedTrackIds=[];root.selectedOccurrenceKeys=[];root.selectionAnchor=-1;root.selectionExplicit=false
        if(backend.smokeCaptureMode.indexOf("direct-itl")===0&&root.trackRows.length&&!root.directFirstData){
            root.directFirstData=true
            backend.smokeLog("Direct ITL first page data: "+backend.smokeMonotonicMs().toFixed(2)+" ms since backend initialization")
        }
        if((backend.smokeCaptureMode==="large-library"||backend.smokeCaptureMode==="large-library-optimize"||backend.smokeCaptureMode==="large-library-page400")&&root.trackRows.length&&!largeLibrarySmoke.firstReady){
            largeLibrarySmoke.firstReady=true;backend.smokeLog("First page data ready: "+backend.smokeMonotonicMs().toFixed(2)+" ms since backend initialization")
        }
    }
    onArtistTracksChanged:{root.selectedTrackIds=[];root.selectedOccurrenceKeys=[];root.selectionAnchor=-1;root.selectionExplicit=false
        if(root.artistView){
            root.virtualSelected={};root.focusedVirtualRow=null;root.focusedVirtualIndex=-1;root.trackWindows={}
            if(root.largeArtist){root.trackWindows={"0":root.artistTracks.slice(0,100)};artistVirtualList.currentIndex=0;artistVirtualList.positionViewAtBeginning();virtualPrefetch.restart()}
        }
    }
    function rowKey(row){
        return backend.selectedPlaylist&&row.position!==undefined&&row.position!==null?"p:"+String(row.position)+":"+row.track_id:"t:"+row.track_id
    }
    function selectedRows(){
        if(!root.libraryContentActive)return []
        if(root.virtualTrackScope&&root.selectionExplicit)return Object.keys(root.virtualSelected).map(Number).sort((a,b)=>a-b).map(i=>root.virtualSelected[String(i)])
        if(root.selectionExplicit)return root.activeTracks.filter(r=>root.selectedOccurrenceKeys.indexOf(root.rowKey(r))>=0)
        if(root.selectedTrackIds.length)return root.activeTracks.filter(r=>root.selectedTrackIds.indexOf(r.track_id)>=0)
        return root.currentRow?[root.currentRow]:[]
    }
    function isRowSelected(row,index){
        if(!row)return false
        if(root.selectionExplicit)return root.selectedOccurrenceKeys.indexOf(root.rowKey(row))>=0
        if(root.selectedTrackIds.length)return root.selectedTrackIds.indexOf(row.track_id)>=0
        return root.activeIndex===index
    }
    function applySelection(keys){
        root.synchronizingSelection=true
        root.selectionExplicit=true
        root.selectedOccurrenceKeys=keys
        root.selectedTrackIds=Array.from(new Set(root.activeTracks.filter(r=>keys.indexOf(root.rowKey(r))>=0).map(r=>r.track_id)))
        root.synchronizingSelection=false
    }
    function applyVirtualSelection(entries){
        root.synchronizingSelection=true;root.selectionExplicit=true
        root.virtualSelected=entries
        const rows=Object.keys(entries).map(Number).sort((a,b)=>a-b).map(i=>entries[String(i)])
        root.selectedOccurrenceKeys=rows.map(r=>root.rowKey(r))
        root.selectedTrackIds=Array.from(new Set(rows.map(r=>r.track_id)))
        root.synchronizingSelection=false
    }
    Dialog{id:virtualSelectionNotice;anchors.centerIn:parent;modal:true;title:qsTranslate("WapitituneUI", "Sélection");standardButtons:Dialog.Ok
        Label{width:Math.min(460,root.width-100);wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "La sélection explicite est limitée à 1 000 occurrences. Utilisez des filtres ou une sélection plus courte ; la sélection précédente est conservée.")}
    }
    function selectTracks(index,mode){
        if(root.virtualTrackScope){
            const row=root.virtualRowSync(index);if(!row)return
            const prior=root.virtualTrackView.currentIndex
            const anchor=root.selectionAnchor<0?(prior<0?index:prior):root.selectionAnchor
            let entries={}
            if(mode==="range"){
                if(Math.abs(anchor-index)>=1000){virtualSelectionNotice.open();return} // bounded explicit edit selection
                for(let i=Math.min(anchor,index);i<=Math.max(anchor,index);i++){const r=root.virtualRowSync(i);if(!r)return;entries[String(i)]=r}
                root.selectionAnchor=anchor
            }else if(mode==="toggle"){
                entries=Object.assign({},root.virtualSelected)
                if(entries[String(index)])delete entries[String(index)]
                else if(Object.keys(entries).length<1000)entries[String(index)]=row
                else{virtualSelectionNotice.open();return}
                root.selectionAnchor=index
            }else{entries[String(index)]=row;root.selectionAnchor=index}
            root.applyVirtualSelection(entries)
            root.focusedVirtualRow=row;root.focusedVirtualIndex=index
            root.virtualTrackView.currentIndex=index;root.virtualTrackView.forceActiveFocus();root.virtualTrackView.positionViewAtIndex(index,ListView.Contain);virtualPrefetch.restart()
            return
        }
        if(index<0||index>=root.activeTracks.length)return
        const priorIndex=root.activeIndex
        const priorSelection=root.selectedRows().map(r=>root.rowKey(r))
        if(root.artistView)root.artistSelectedIndex=index;else{songTable.currentIndex=index;songTable.forceActiveFocus();songTable.positionViewAtIndex(index,ListView.Contain)}
        const key=root.rowKey(root.activeTracks[index])
        if(mode==="range"){
            const first=root.selectionAnchor<0?(priorIndex<0?index:priorIndex):root.selectionAnchor
            if(root.selectionAnchor<0)root.selectionAnchor=first
            root.applySelection(root.activeTracks.slice(Math.min(first,index),Math.max(first,index)+1).map(r=>root.rowKey(r)))
        }else if(mode==="toggle"){
            let current=priorSelection.slice();let i=current.indexOf(key);if(i<0)current.push(key);else current.splice(i,1)
            root.applySelection(current);root.selectionAnchor=index
        }else{root.applySelection([key]);root.selectionAnchor=index}
    }
    function selectDisplayed(){
        if(root.virtualTrackScope){
            const view=root.virtualTrackView,h=root.largeArtist?32:root.artworkListMode?54:Number(root.tableLayout.row_height||22)
            const first=Math.max(0,Math.floor(Math.max(0,view.contentY-view.originY)/h))
            const last=Math.min(root.virtualTrackCount-1,first+Math.ceil(view.height/h)-1),entries={}
            for(let i=first;i<=last;i++){const row=root.virtualRowSync(i);if(row)entries[String(i)]=row}
            root.applyVirtualSelection(entries);root.selectionAnchor=first;virtualPrefetch.restart();return
        }
        if(root.activeTracks.length){root.applySelection(root.activeTracks.map(r=>root.rowKey(r)));root.selectionAnchor=0}
    }
    Shortcut{sequence:"Ctrl+A";enabled:(songTable.activeFocus||artistVirtualList.activeFocus)&&!root.deviceView;onActivated:root.selectDisplayed()}
    Shortcut{sequence:"Ctrl+F";enabled:!root.miniPlayer&&backend.catalog.length>0&&!root.deviceView;onActivated:{searchBox.forceActiveFocus();searchBox.selectAll()}}
    function handleSongKey(event){
        const view=root.largeArtist?artistVirtualList:songTable
        const n=root.virtualTrackScope?root.virtualTrackCount:root.trackRows.length
        const ctrl=(event.modifiers&Qt.ControlModifier)!==0,shift=(event.modifiers&Qt.ShiftModifier)!==0
        let cur=Math.max(0,view.currentIndex),next=cur
        if(event.key===Qt.Key_Escape){if(root.virtualTrackScope)root.applyVirtualSelection({});else root.applySelection([]);root.selectionAnchor=-1;event.accepted=true;return}
        if(!n)return
        if(event.key===Qt.Key_Return||event.key===Qt.Key_Enter){root.chooseAndPlay(cur);event.accepted=true;return}
        if(event.key===Qt.Key_Space){if(ctrl)root.selectTracks(cur,"toggle");else root.togglePlay();event.accepted=true;return}
        if(event.key===Qt.Key_Delete){
            if(backend.localEditable&&!ctrl&&!shift)root.removeSelectedMembers();else if(!backend.directReadonly&&(!backend.selectedPlaylist||shift))root.openTrackRemoval()
            event.accepted=true;return
        }
        const step=Math.max(1,Math.floor(view.height/(root.largeArtist?32:root.artworkListMode?54:Number(root.tableLayout.row_height||22)))-1)
        if(root.virtualTrackScope){
            if(event.key===Qt.Key_Up)next=cur-1
            else if(event.key===Qt.Key_Down)next=cur+1
            else if(event.key===Qt.Key_PageUp)next=cur-step
            else if(event.key===Qt.Key_PageDown)next=cur+step
            else if(event.key===Qt.Key_Home)next=0
            else if(event.key===Qt.Key_End)next=n-1
            else return
            next=Math.max(0,Math.min(n-1,next))
            if(ctrl&&!shift&&event.key!==Qt.Key_Home&&event.key!==Qt.Key_End){if(!root.selectionExplicit){let e={};const r=root.virtualRowSync(cur);if(r)e[String(cur)]=r;root.applyVirtualSelection(e)}root.focusedVirtualRow=root.virtualRowSync(next);root.focusedVirtualIndex=next;view.currentIndex=next;view.positionViewAtIndex(next,ListView.Contain);virtualPrefetch.restart()}
            else root.selectTracks(next,shift?"range":"single")
            event.accepted=true;return
        }
        if(event.key===Qt.Key_Up)next=cur-1
        else if(event.key===Qt.Key_Down)next=cur+1
        else if(event.key===Qt.Key_PageUp)next=cur-step
        else if(event.key===Qt.Key_PageDown)next=cur+step
        else if(event.key===Qt.Key_Home){if(ctrl&&!shift){backend.goToPage(0);root.selectTracks(0,"single");event.accepted=true;return}next=0}
        else if(event.key===Qt.Key_End){if(ctrl&&!shift){backend.goToPage(Math.max(0,backend.pageCount-1));root.selectTracks(root.trackRows.length-1,"single");event.accepted=true;return}next=n-1}
        else return
        if(!shift&&!ctrl&&next<0&&cur===0&&backend.canPrevious){backend.previous();root.selectTracks(root.trackRows.length-1,"single")}
        else if(!shift&&!ctrl&&next>=n&&cur===n-1&&backend.canNext){backend.next();root.selectTracks(0,"single")}
        else{
            next=Math.max(0,Math.min(n-1,next))
            if(ctrl&&!shift){
                if(!root.selectionExplicit)root.applySelection(root.selectedRows().map(r=>root.rowKey(r)))
                songTable.currentIndex=next;songTable.positionViewAtIndex(next,ListView.Contain)
            }else root.selectTracks(next,shift?"range":"single")
        }
        event.accepted=true
    }
    property var stagedRemoval:({})
    function selectedMembers(){
        return root.selectedRows().filter(r=>r.position!==undefined&&r.position!==null).map(r=>({position:Number(r.position),expected_track:r.track_id}))
    }
    property var removalIds:[]
    property var removalPreview:backend.removalPreview.length?JSON.parse(backend.removalPreview):({})
    property var removalUndo:backend.removalUndo.length?(JSON.parse(backend.removalUndo)||{}):({})
    property string stagedUndoRemoval:""
    function openTrackRemoval(){
        if(backend.busy||root.deviceView||backend.directReadonly)return
        root.openTrackRemovalIds(root.selectedRows().map(row=>String(row.track_id)))
    }
    function openTrackRemovalIds(values){
        if(backend.busy||root.deviceView||backend.directReadonly)return
        const ids=Array.from(new Set(values))
        if(!ids.length||ids.length>1000)return
        root.removalIds=ids;trackRemovalConfirmed.checked=false
        backend.previewTrackRemoval(JSON.stringify(ids));trackRemovalDialog.open()
    }
    function openTrackRemovalUndo(){
        if(!root.removalUndo.batch||backend.busy)return
        root.stagedUndoRemoval=root.removalUndo.batch;trackRemovalUndoDialog.open()
    }
    Connections{
        target:backend
        function onRemovalResultChanged(){
            if(!backend.removalResult.length)return
            root.resetPlayback();root.syncDirty=true;root.iosReviewCurrent=false;root.iosRouteCurrent=false
            root.selectedTrackIds=[];root.selectedOccurrenceKeys=[];root.selectionExplicit=false;root.selectionAnchor=-1
            trackRemovalDialog.close();trackRemovalUndoDialog.close()
        }
    }
    function removeSelectedMembers(){
        const members=selectedMembers()
        if(!members.length||!backend.localEditable||!backend.playlistRevision.length)return
        if(members.length===1){backend.removePlaylistMembers(JSON.stringify(members),backend.playlistRevision);return}
        root.stagedRemoval={members:members,revision:backend.playlistRevision,ordinal:backend.selectedOrdinal}
        removeMembersDialog.open()
    }
    function moveSelectedMembers(direction){
        const members=selectedMembers()
        if(members.length&&backend.localEditable&&backend.playlistRevision.length)backend.movePlaylistMembers(JSON.stringify(members),backend.playlistRevision,direction)
    }
    Dialog{
        id:removeMembersDialog;anchors.centerIn:parent;modal:true;title:qsTranslate("WapitituneUI", "Retirer les entrées sélectionnées")
        standardButtons:Dialog.Yes|Dialog.No
        Label{text:(root.stagedRemoval.members||[]).length+qsTranslate("WapitituneUI", " entrées seront retirées de cette liste uniquement. Les fichiers audio restent intacts; les autres occurrences sont conservées.");width:370;wrapMode:Text.WordWrap}
        onAccepted:if(root.stagedRemoval.ordinal===backend.selectedOrdinal)backend.removePlaylistMembers(JSON.stringify(root.stagedRemoval.members),root.stagedRemoval.revision)
    }
    property var infoIds: []
    property var infoData: ({})
    property var infoMixed:[]
    function isMixed(key){return !root.infoPatch.hasOwnProperty(key)&&root.infoMixed.indexOf(key)>=0}
    property var infoPatch: ({})
    property string infoError:""
    function setInfoValue(key,value){let p=Object.assign({},root.infoPatch);p[key]=value;root.infoPatch=p;root.infoError=""}
    function infoValue(key){return root.infoPatch.hasOwnProperty(key)?root.infoPatch[key]:root.infoData[key]}
    function timeText(ms){if(ms===null||ms===undefined)return "";let sec=Math.round(ms/1000);return Math.floor(sec/60)+":"+("0"+sec%60).slice(-2)}
    function parseTime(text){if(text==="")return null;const parts=text.split(":");let sec=parts.length===2?Number(parts[0])*60+Number(parts[1]):Number(text);return Number.isFinite(sec)&&sec>=0?Math.round(sec*1000):text}
    function nativeMetadataFieldEditable(key){return ["Name","Artist","Album","Album Artist","Composer","Genre","Comments","Rating","Play Count","Year","Track Number","Track Count","Disc Number","Disc Count"].includes(key)}
    function canClearBatchField(key){return root.infoIds.length>1&&key!=="Name"&&(!backend.directReadonly||(backend.nativeEditable&&root.nativeMetadataFieldEditable(key)))}
    component InfoInput:TextField {
        required property string fieldKey
        property bool numeric:false
        readOnly:backend.directReadonly&&(!backend.nativeEditable||!root.nativeMetadataFieldEditable(fieldKey))
        selectByMouse:true
        text:String(root.infoValue(fieldKey)??"")
        placeholderText:root.isMixed(fieldKey)?qsTranslate("WapitituneUI", "Valeurs différentes"):(root.infoIds.length>1?qsTranslate("WapitituneUI", "Non défini"):"")
        onTextEdited:root.setInfoValue(fieldKey,text===""?null:(numeric&&/^\d+$/.test(text)?Number(text):text))
    }
    component InfoLine:RowLayout {
        required property string fieldKey
        required property string label
        property bool numeric:false
        Layout.fillWidth:true
        Label{text:parent.label+(root.infoPatch.hasOwnProperty(parent.fieldKey)?" *":"");Layout.preferredWidth:160;horizontalAlignment:Text.AlignRight;elide:Text.ElideRight;font.bold:root.infoPatch.hasOwnProperty(parent.fieldKey)}
        InfoInput{fieldKey:parent.fieldKey;numeric:parent.numeric;Layout.fillWidth:true}
        property alias clearButton:clearFieldButton
        ToolButton{id:clearFieldButton;visible:root.canClearBatchField(parent.fieldKey);enabled:visible;icon.source:"qrc:/wapititune/icons/close.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:qsTranslate("WapitituneUI", "Effacer ")+parent.label;ToolTip.text:qsTranslate("WapitituneUI", "Effacer ce champ pour les morceaux sélectionnés");ToolTip.visible:hovered
            onClicked:if(root.canClearBatchField(parent.fieldKey))root.setInfoValue(parent.fieldKey,null)}

    }

    readonly property bool canEditLocalArtwork:root.infoIds.length===1&&(!backend.directReadonly||backend.nativeEditable)&&!backend.busy
    property string coverData:""
    property string fileArtworkId:""
    property string fileArtworkImage:""
    property bool fileArtworkWaiting:false
    property bool fileArtworkApplying:false
    property var fileArtworkPlan:({})
    property var fileArtworkAnswer:({})
    readonly property bool fileArtworkSupported:root.infoIds.length===1&&[".mp3",".flac"].some(ext=>String(root.infoData.Location||"").toLowerCase().endsWith(ext))&&root.infoData.Protected!==true
    readonly property bool canEmbedArtwork:root.fileArtworkSupported&&root.fileArtworkNotPlaying&&(!backend.directReadonly||backend.nativeEditable)&&!backend.busy
    function saveDisplayedCover(){
        if(!root.canEmbedArtwork||!root.coverData.length)return
        root.fileArtworkId=String(root.infoIds[0]);root.fileArtworkImage="";root.fileArtworkWaiting=true;root.infoError="";root.fileArtworkPlan={}
        backend.previewCurrentFileArtwork(root.fileArtworkId)
    }
    readonly property bool fileArtworkNotPlaying:root.infoIds.length===1&&(root.playingTrackId!==root.infoIds[0]||player.playbackState===MediaPlayer.StoppedState)

    property bool fileTextEligible:false
    readonly property bool fileTextAvailable:root.fileTextEligible&&root.infoIds.length===1&&!backend.directReadonly&&root.fileArtworkNotPlaying&&Object.keys(root.infoPatch).length===0
    readonly property var fileTextPlan:backend.fileTextReview.length?JSON.parse(backend.fileTextReview):({})
    readonly property var fileTextResult:backend.fileTextResult.length?JSON.parse(backend.fileTextResult):({})
    function openFileText(){
        if(!root.fileTextAvailable||backend.busy)return
        fileTextDialog.sourceCatalog=backend.catalog;fileTextDialog.trackId=String(root.infoIds[0])
        let initial={}
        for(const f of fileTextDialog.definitions) initial[f.key]=String(root.infoData[f.key]??"")
        fileTextDialog.draft=initial;fileTextDialog.chosen={}
        backend.discardFileTextReview();fileTextConfirm.checked=false
        fileTextDialog.open()
    }
    Dialog{
        id:fileTextDialog;anchors.centerIn:parent;modal:true;popupType:Popup.Item
        title:qsTranslate("WapitituneUI", "Balises du fichier original (expérimental)")
        width:Math.min(670,root.width-30);height:Math.min(600,root.height-32)
        closePolicy:backend.busy?Popup.NoAutoClose:Popup.CloseOnEscape
        property string sourceCatalog:""
        property string trackId:""
        property var definitions:[
            {key:"Name",label:qsTranslate("WapitituneUI", "Titre")},{key:"Artist",label:qsTranslate("WapitituneUI", "Artiste")},{key:"Album",label:qsTranslate("WapitituneUI", "Album")},
            {key:"Album Artist",label:qsTranslate("WapitituneUI", "Artiste de l’album")},{key:"Genre",label:qsTranslate("WapitituneUI", "Genre")},
            {key:"Track Number",label:qsTranslate("WapitituneUI", "N° de piste"),numeric:true},{key:"Year",label:qsTranslate("WapitituneUI", "Année"),numeric:true}
        ]
        property var draft:({})
        property var chosen:({})
        readonly property bool scopeCurrent:infoDialog.opened&&root.fileTextAvailable&&root.infoIds[0]===trackId&&sourceCatalog===backend.catalog
        readonly property var proposal:makeProposal()
        readonly property bool reviewCurrent:scopeCurrent&&!!root.fileTextPlan.token&&samePatch(proposal,root.fileTextPlan.requested_patch)
        function invalidate(){fileTextConfirm.checked=false;backend.discardFileTextReview()}
        function setChosen(key,on){let next=Object.assign({},chosen);next[key]=on;chosen=next;invalidate()}
        function setDraft(key,value){let next=Object.assign({},draft);next[key]=value;draft=next;invalidate()}
        function makeProposal(){
            let result={}
            for(const f of definitions){
                if(!chosen[f.key])continue
                const v=String(draft[f.key]??"")
                if(f.numeric){
                    if(!/^\d{1,5}$/.test(v))return null
                    const n=Number(v)
                    if(f.key==="Year"?(n<1000||n>9999):(n<1||n>65535))return null
                    result[f.key]=n
                }else{
                    if(!v.trim().length||/[\u0000-\u001f\u007f-\u009f]/.test(v))return null
                    result[f.key]=v
                }
            }
            return Object.keys(result).length?result:null
        }
        function samePatch(a,b){
            return !!a&&!!b&&Object.keys(a).length===Object.keys(b).length&&Object.keys(a).every(k=>a[k]===b[k])
        }
        onClosed:backend.discardFileTextReview()
        ColumnLayout{
            anchors.fill:parent;spacing:7
            ScrollView{
                id:fileTextScroll;Layout.fillWidth:true;Layout.fillHeight:true;clip:true;contentWidth:availableWidth
                ColumnLayout{
                    width:fileTextScroll.availableWidth;spacing:6
                    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;font.bold:true;text:qsTranslate("WapitituneUI", "Cette commande modifie le fichier original uniquement, pas les informations de la bibliothèque. FLAC ou MP3 local ordinaire uniquement ; MP3 ID3v2.3/2.4 simple, sans ambiguïté. ITL et copies organisées exclus.")}
                    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Les valeurs proposées ci-dessous viennent du catalogue. Cochez explicitement chaque balise à écrire et modifiez sa valeur au besoin. L’aperçu lira les vraies valeurs du fichier et expliquera un profil refusé.")}
                    Repeater{
                        id:fileTextFields;model:fileTextDialog.definitions
                        delegate:RowLayout{
                            required property var modelData
                            property alias fieldCheck:fieldOptIn
                            property alias fieldInput:fieldValue
                            Layout.fillWidth:true
                            CheckBox{id:fieldOptIn;Layout.preferredWidth:155;text:modelData.label;checked:!!fileTextDialog.chosen[modelData.key];enabled:!backend.busy;onClicked:fileTextDialog.setChosen(modelData.key,checked)}
                            TextField{id:fieldValue;Layout.fillWidth:true;enabled:fieldOptIn.checked&&!backend.busy;text:String(fileTextDialog.draft[modelData.key]??"");maximumLength:modelData.numeric?5:4096;selectByMouse:true;inputMethodHints:modelData.numeric?Qt.ImhDigitsOnly:Qt.ImhNone;onTextEdited:fileTextDialog.setDraft(modelData.key,text)}
                        }
                    }
                    Label{visible:!fileTextDialog.scopeCurrent;Layout.fillWidth:true;wrapMode:Text.WordWrap;font.bold:true;text:qsTranslate("WapitituneUI", "La sélection, la bibliothèque ou les informations du catalogue ont changé, ou ce morceau est en lecture. Fermez et recommencez.")}
                    Label{visible:backend.busy;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Vérification ou préparation du fichier en cours…")}
                    Label{visible:!!root.fileTextResult.error;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:root.fileTextResult.error||"";font.bold:true}
                    Label{visible:fileTextDialog.reviewCurrent;Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;text:qsTranslate("WapitituneUI", "Fichier original : ")+(root.fileTextPlan.source||"")+" · "+(root.fileTextPlan.format||"")}
                    Label{visible:fileTextDialog.reviewCurrent;Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;text:qsTranslate("WapitituneUI", "Sauvegarde vérifiée prévue : ")+(root.fileTextPlan.backup||"")}
                    Label{visible:fileTextDialog.reviewCurrent;Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;text:qsTranslate("WapitituneUI", "SHA-256 du fichier original : ")+(root.fileTextPlan.source_sha256||"")}
                    Repeater{
                        model:fileTextDialog.reviewCurrent?Object.keys(root.fileTextPlan.fields||{}):[]
                        delegate:Label{required property string modelData;Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;text:modelData+" : "+String(root.fileTextPlan.fields[modelData].previous??"(absente)")+" → "+String(root.fileTextPlan.fields[modelData].proposed??"")}
                    }
                    Label{visible:fileTextDialog.reviewCurrent&&root.fileTextPlan.changes_required===false;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Ces valeurs sont déjà présentes. Aucune modification nécessaire.")}
                    Label{visible:fileTextDialog.reviewCurrent;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Les autres balises, les pochettes et la totalité des données audio seront conservées. Une date complète, un numéro avec total ou des valeurs multiples ambiguës sont refusés.");font.bold:true}
                    Label{visible:root.fileTextResult.changed===true;Layout.fillWidth:true;wrapMode:Text.WordWrap;font.bold:true;text:qsTranslate("WapitituneUI", "Balises du fichier modifiées et audio vérifié. La bibliothèque n’a pas changé. Les autres applications pourront relire les balises du fichier.")}
                    Label{visible:!!root.fileTextResult.backup;Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;text:qsTranslate("WapitituneUI", "Sauvegarde originale conservée : ")+(root.fileTextResult.backup||"")}
                }
            }
            CheckBox{id:fileTextConfirm;visible:fileTextDialog.reviewCurrent&&root.fileTextPlan.changes_required===true;enabled:visible&&!backend.busy;text:qsTranslate("WapitituneUI", "Je confirme l’écriture des balises dans ce fichier original")}
            RowLayout{
                Layout.fillWidth:true
                Button{id:fileTextCancel;text:backend.busy?"Interrompre":root.fileTextResult.changed===true?qsTranslate("WapitituneUI", "Fermer"):qsTranslate("WapitituneUI", "Annuler");onClicked:if(backend.busy)backend.cancel();else fileTextDialog.close()}
                Item{Layout.fillWidth:true}
                Button{id:fileTextPreview;text:qsTranslate("WapitituneUI", "Vérifier le fichier");enabled:fileTextDialog.scopeCurrent&&!!fileTextDialog.proposal&&!backend.busy;onClicked:{fileTextConfirm.checked=false;backend.previewFileText(fileTextDialog.trackId,JSON.stringify(fileTextDialog.proposal),fileTextDialog.sourceCatalog)}}
                Button{id:fileTextApply;text:qsTranslate("WapitituneUI", "Modifier le fichier");highlighted:true;enabled:fileTextDialog.reviewCurrent&&fileTextConfirm.checked&&root.fileTextPlan.changes_required===true&&!backend.busy;onClicked:{fileTextConfirm.checked=false;backend.applyFileText(fileTextDialog.trackId,JSON.stringify(fileTextDialog.proposal),fileTextDialog.sourceCatalog,root.fileTextPlan.token,true)}}
            }
        }
    }

    property var tagProposal: ({})
    property string tagExtension:""
    function showTaggedCopy() {
        root.tagProposal=JSON.parse(backend.tagPreview(root.infoIds[0]))
        if(!root.tagProposal.format)return
        root.tagExtension=({Wav:"wav",Flac:"flac",Mpeg:"mp3",Mp4:"m4a"})[root.tagProposal.format]||""
        root.coverData=backend.coverUri(root.infoIds[0])
        tagWithCover.checked=false
        tagPreviewDialog.open()
    }
    Dialog {
        id:tagPreviewDialog;anchors.centerIn:parent;modal:true;width:Math.min(590,root.width-40)
        title:qsTranslate("WapitituneUI", "Créer une copie avec métadonnées")
        ColumnLayout {
            width:tagPreviewDialog.availableWidth
            Label{text:qsTranslate("WapitituneUI", "Wapititune va créer un nouveau fichier. L’original n’est jamais modifié.");font.bold:true;Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{text:qsTranslate("WapitituneUI", "Format : ")+(root.tagProposal.format||"");Layout.fillWidth:true}
            Repeater {
                model:Object.keys(root.tagProposal.fields||{})
                delegate:Label {required property string modelData;Layout.fillWidth:true;elide:Text.ElideRight;text:modelData+" : "+String(root.tagProposal.fields[modelData])}
            }
            CheckBox{id:tagWithCover;text:qsTranslate("WapitituneUI", "Inclure la pochette sélectionnée");enabled:root.coverData.length>0}
            Label{text:qsTranslate("WapitituneUI", "Les notes restent dans la bibliothèque. Vérification des tags et données audio avant publication.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            RowLayout{
                Layout.fillWidth:true
                Item{Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Annuler");onClicked:tagPreviewDialog.close()}
                Button{text:qsTranslate("WapitituneUI", "Choisir le nouveau fichier…");onClicked:{tagPreviewDialog.close();tagCopyExport.open()}}
            }
        }
    }
    FileDialog {
        id:tagCopyExport;title:qsTranslate("WapitituneUI", "Créer la copie audio étiquetée");fileMode:FileDialog.SaveFile
        nameFilters:["Audio (*."+root.tagExtension+")"];defaultSuffix:root.tagExtension
        onAccepted:backend.exportTaggedCopy(root.infoIds[0],selectedFile.toString(),tagWithCover.checked)
    }
    FileDialog {
        id:coverPicker;title:qsTranslate("WapitituneUI", "Choisir une pochette locale");nameFilters:[qsTranslate("WapitituneUI","Images (*.png *.jpg *.jpeg)")]
        onAccepted:if(root.infoIds.length===1 && backend.setCover(root.infoIds[0],selectedFile.toString()))root.coverData=backend.coverUri(root.infoIds[0])
    }
    // Explicit, separate operation: normal artwork controls above remain
    // library-only. Never apply across an album or while this track plays.
    FileDialog {
        id:fileArtworkPicker;title:qsTranslate("WapitituneUI", "Choisir la pochette à incorporer au fichier original");nameFilters:[qsTranslate("WapitituneUI","Images (*.png *.jpg *.jpeg)")]
        onAccepted:{
            if(!root.fileArtworkSupported||!root.fileArtworkNotPlaying||backend.busy||root.infoIds[0]!==root.fileArtworkId)return
            root.fileArtworkImage=selectedFile.toString();root.fileArtworkWaiting=true;root.infoError="";root.fileArtworkPlan={}
            backend.previewFileArtwork(root.fileArtworkId,root.fileArtworkImage)
        }
    }
    Connections {
        target:backend
        function onFileArtworkReviewChanged(){
            if(!root.fileArtworkWaiting||!backend.fileArtworkReview.length)return
            const p=JSON.parse(backend.fileArtworkReview);root.fileArtworkWaiting=false
            if(!infoDialog.opened||root.infoIds.length!==1||root.infoIds[0]!==p.track_id||root.fileArtworkId!==p.track_id){backend.discardFileArtworkReview();return}
            root.fileArtworkImage=String(p.new_cover?.path||root.fileArtworkImage);root.fileArtworkPlan=p;fileArtworkConfirmed.checked=false;fileArtworkConfirm.open()
        }
        function onFileArtworkResultChanged(){
            if(!root.fileArtworkApplying||!backend.fileArtworkResult.length)return
            root.fileArtworkApplying=false;root.fileArtworkAnswer=JSON.parse(backend.fileArtworkResult)
            if(infoDialog.opened&&root.infoIds.length===1&&root.infoIds[0]===root.fileArtworkId)root.coverData=backend.coverUri(root.fileArtworkId)
            fileArtworkResult.open()
        }
        function onStatusChanged(){
            if(!backend.busy&&root.fileArtworkWaiting&&!backend.fileArtworkReview.length){root.fileArtworkWaiting=false;root.infoError=root.displayStatus}
            if(!backend.busy&&root.fileArtworkApplying&&!backend.fileArtworkResult.length){root.fileArtworkApplying=false;root.infoError=root.displayStatus}
        }
    }
    Dialog {
        id:fileArtworkConfirm;anchors.centerIn:parent;modal:true;width:Math.min(root.width-30,620)
        title:qsTranslate("WapitituneUI", "Modifier la pochette du fichier original")
        onRejected:backend.discardFileArtworkReview()
        onClosed:if(!root.fileArtworkApplying&&!backend.busy)backend.discardFileArtworkReview()
        ColumnLayout{
            width:fileArtworkConfirm.availableWidth;spacing:8
            Label{text:qsTranslate("WapitituneUI", "Attention : cette action modifie le véritable fichier audio utilisé aussi par Elisa, Picard et les autres lecteurs. Elle est différente d’un changement de pochette dans la bibliothèque Wapititune.");font.bold:true;wrapMode:Text.WordWrap;Layout.fillWidth:true}
            Label{text:qsTranslate("WapitituneUI", "Morceau réel : ")+(root.fileArtworkPlan.source_tag_title||root.fileArtworkPlan.name||"")+(root.fileArtworkPlan.source_tag_artist?" · "+root.fileArtworkPlan.source_tag_artist:"");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            Label{text:qsTranslate("WapitituneUI", "Fichier original");font.bold:true}
            TextArea{text:root.fileArtworkPlan.source||"";readOnly:true;selectByMouse:true;wrapMode:TextEdit.WrapAnywhere;Layout.fillWidth:true;Layout.preferredHeight:Math.min(75,contentHeight+15)}
            Label{text:qsTranslate("WapitituneUI", "Sauvegarde intégrale avant modification (aucun écrasement)");font.bold:true;wrapMode:Text.WordWrap;Layout.fillWidth:true}
            TextArea{text:root.fileArtworkPlan.backup||"";readOnly:true;selectByMouse:true;wrapMode:TextEdit.WrapAnywhere;Layout.fillWidth:true;Layout.preferredHeight:Math.min(85,contentHeight+15)}
            Label{text:qsTranslate("WapitituneUI", "Nouvelle image : ")+(root.fileArtworkPlan.new_cover?.mime||"")+" · "+(root.fileArtworkPlan.new_cover?.width||0)+" × "+(root.fileArtworkPlan.new_cover?.height||0)+" · "+(root.fileArtworkPlan.new_cover?.size||0)+qsTranslate("WapitituneUI", " octets · décodage vérifié");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            Label{text:qsTranslate("WapitituneUI", "Seule la pochette avant est remplacée. L’audio, les autres métadonnées et la bibliothèque ITL restent intacts. Les modifications externes détectées bloquent ou annulent l’opération.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            Label{visible:root.fileArtworkPlan.changes_required===false;text:qsTranslate("WapitituneUI", "Cette image est déjà incorporée. Aucun fichier ne sera modifié.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            CheckBox{id:fileArtworkConfirmed;enabled:root.fileArtworkPlan.changes_required===true;Layout.fillWidth:true;text:qsTranslate("WapitituneUI", "Je confirme la modification de ce fichier original uniquement")}
            RowLayout{
                Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Annuler");onClicked:fileArtworkConfirm.reject()}
                Button{id:fileArtworkApplyButton;text:qsTranslate("WapitituneUI", "Modifier l’original");highlighted:true;enabled:fileArtworkConfirmed.checked&&root.fileArtworkPlan.changes_required===true&&root.fileArtworkNotPlaying&&!backend.busy
                    onClicked:{root.fileArtworkApplying=true;root.infoError="";backend.applyFileArtwork(root.fileArtworkId,root.fileArtworkImage,root.fileArtworkPlan.token,true);fileArtworkConfirm.close()}}
            }
        }
    }
    Dialog {
        id:fileArtworkResult;anchors.centerIn:parent;modal:true;width:Math.min(root.width-30,580);title:qsTranslate("WapitituneUI", "Pochette du fichier original");standardButtons:Dialog.Ok
        ColumnLayout{
            width:fileArtworkResult.availableWidth
            Label{text:root.fileArtworkAnswer.changed?qsTranslate("WapitituneUI", "Pochette incorporée et données audio vérifiées. Le fichier original a été remplacé après sauvegarde."):qsTranslate("WapitituneUI", "Aucune modification nécessaire.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            TextArea{visible:!!root.fileArtworkAnswer.backup;text:qsTranslate("WapitituneUI", "Sauvegarde : ")+(root.fileArtworkAnswer.backup||"");readOnly:true;selectByMouse:true;wrapMode:TextEdit.WrapAnywhere;Layout.fillWidth:true;Layout.preferredHeight:Math.min(90,contentHeight+15)}
            Label{text:qsTranslate("WapitituneUI", "Une pochette personnalisée dans Wapititune peut rester prioritaire. Utilisez « Rétablir automatique » pour voir la pochette incorporée.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
        }
    }
    FileDialog {
        id:coverExport;title:qsTranslate("WapitituneUI", "Exporter la pochette");fileMode:FileDialog.SaveFile
        nameFilters:root.coverData.startsWith("data:image/png")?[qsTranslate("WapitituneUI","PNG (*.png)")]:[qsTranslate("WapitituneUI","JPEG (*.jpg *.jpeg)")]
        defaultSuffix:root.coverData.startsWith("data:image/png")?"png":"jpg"
        onAccepted:if(root.infoIds.length===1)backend.exportCover(root.infoIds[0],selectedFile.toString())
    }
    property bool localAudioRequested:false
    readonly property var localAudioObservation: {
        if(!root.localAudioRequested||!backend.localAudioDetails.length||root.infoIds.length!==1)return ({})
        const result=JSON.parse(backend.localAudioDetails)
        return String(result.track_id)===String(root.infoIds[0])?result:({})
    }
    function openTrackInfo() {
        const chosen=root.selectedRows()
        if(!chosen.length)return
        root.infoIds=Array.from(new Set(chosen.map(r=>r.track_id)))
        root.infoPatch={};root.infoError="";root.infoMixed=[];root.localAudioRequested=false
        if(root.infoIds.length>1){
            const summary=JSON.parse(backend.metadataSummary(JSON.stringify(root.infoIds)))
            if(!summary.common)return
            root.infoData=summary.common;root.infoMixed=summary.mixed||[]
        }else root.infoData=JSON.parse(backend.trackInfo(root.infoIds[0]))
        root.fileTextEligible=root.infoIds.length===1&&!backend.directReadonly&&backend.fileTextEligible(String(root.infoIds[0]))
        root.coverData="";if(root.infoIds.length===1)backend.requestThumbnail(root.infoIds[0])
        infoTabs.currentIndex=0;infoDialog.open()
    }
    property var currentRow: root.virtualTrackScope?root.virtualRow(activeIndex):((activeIndex>=0 && activeIndex<activeTracks.length) ? activeTracks[activeIndex] : null)
    property string playlistOperation: "new"
    function playlistName(mode) {
        playlistOperation=mode
        nameField.text = mode==="rename" ? backend.heading : mode==="copy" ? backend.heading+" (copie)" : ""
        playlistNameDialog.open()
    }
    readonly property bool selectionPlaylistAvailable:!root.miniPlayer&&!root.deviceView&&root.canOrganizePlaylists&&root.selectedRows().length>0
    function openSelectionPlaylist(){
        if(!root.selectionPlaylistAvailable)return
        const rows=root.selectedRows()
        selectionPlaylistDialog.sourceCatalog=backend.catalog
        selectionPlaylistDialog.sourceOrdinal=backend.selectedOrdinal
        selectionPlaylistDialog.sourceRevision=backend.playlistRevision
        selectionPlaylistDialog.keys=JSON.stringify(rows.map(row=>root.rowKey(row)))
        selectionPlaylistDialog.ids=rows.map(row=>String(row.track_id))
        selectionPlaylistDialog.titles=rows.slice(0,6).map(row=>row.title||"Titre inconnu")
        selectionPlaylistName.text="";selectionPlaylistDialog.error=""
        selectionPlaylistDialog.open()
    }
    Dialog{
        id:siwcReviewDialog;objectName:"aiPlaylistConfirmation";anchors.centerIn:parent;modal:true;focus:true;popupType:Popup.Item
        width:Math.min(600,root.width-32);title:qsTranslate("WapitituneUI", "Confirmer la liste de lecture")
        closePolicy:Popup.CloseOnEscape
        onClosed:if(siwcPlaylist.proposed){siwcPlaylist.clearProposal();siwcPlaylist.message=qsTranslate("WapitituneUI","Proposition annulée. Aucune liste créée.")}
        ColumnLayout{
            width:siwcReviewDialog.availableWidth;spacing:10
            Label{Layout.fillWidth:true;font.pixelSize:19;font.bold:true;wrapMode:Text.WordWrap;textFormat:Text.PlainText;text:siwcPlaylist.review.name||""}
            Label{Layout.fillWidth:true;text:(siwcPlaylist.review.tracks||[]).length+qsTranslate("WapitituneUI", " morceaux · dans l’ordre proposé");font.bold:true}
            ListView{Layout.fillWidth:true;Layout.preferredHeight:Math.min(300,Math.max(65,model.length*30),Math.max(65,root.height-260));clip:true;model:siwcPlaylist.review.tracks||[]
                delegate:Label{required property var modelData;required property int index;width:ListView.view.width;height:30;verticalAlignment:Text.AlignVCenter;text:(index+1)+". "+modelData.title+" — "+modelData.artist;elide:Text.ElideRight;textFormat:Text.PlainText}
                ScrollBar.vertical:ScrollBar{}
            }
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Seuls ces morceaux de votre collection seront ajoutés à une nouvelle liste. La musique et les listes existantes restent intactes.")}
            RowLayout{Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Annuler");onClicked:siwcReviewDialog.close()}
                Button{id:siwcCreate;objectName:"aiPlaylistCreate";text:qsTranslate("WapitituneUI", "Ajouter la playlist");highlighted:true;enabled:siwcPlaylist.opened&&siwcPlaylist.authorized&&siwcPlaylist.proposed&&!backend.busy&&(!backend.directReadonly||backend.nativeEditable);onClicked:{
                    const ok=backend.aiHelpApply(true);siwcPlaylist.review=({});siwcReviewDialog.close()
                    siwcPlaylist.message=ok?qsTranslate("WapitituneUI","Création demandée. Consultez l’état de la bibliothèque."):root.displayStatus
                }}
            }
        }
    }
    Dialog{
        id:selectionPlaylistDialog;anchors.centerIn:parent;modal:true;popupType:Popup.Item;width:Math.min(550,root.width-30)
        title:qsTranslate("WapitituneUI", "Liste de lecture à partir de la sélection")
        property string sourceCatalog:""
        property int sourceOrdinal:-1
        property string sourceRevision:""
        property string keys:""
        property var ids:[]
        property var titles:[]
        property string error:""
        readonly property bool selectionCurrent:root.selectionPlaylistAvailable&&sourceCatalog===backend.catalog&&sourceOrdinal===backend.selectedOrdinal&&sourceRevision===backend.playlistRevision&&keys===JSON.stringify(root.selectedRows().map(row=>root.rowKey(row)))
        readonly property bool nameValid:selectionPlaylistName.text.trim().length>0&&!/[\u0000-\u001f\u007f-\u009f]/.test(selectionPlaylistName.text)
        onOpened:selectionPlaylistName.forceActiveFocus()
        ColumnLayout{
            width:selectionPlaylistDialog.availableWidth;spacing:8
            Label{text:selectionPlaylistDialog.ids.length+qsTranslate("WapitituneUI", " occurrence(s) sélectionnée(s) · ordre affiché conservé, répétitions incluses");font.bold:true;Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{text:selectionPlaylistDialog.titles.join("\n")+(selectionPlaylistDialog.ids.length>selectionPlaylistDialog.titles.length?qsTranslate("WapitituneUI", "\n…"):"");Layout.fillWidth:true;wrapMode:Text.WrapAnywhere}
            Label{text:qsTranslate("WapitituneUI", "Nom de la liste");Layout.fillWidth:true}
            TextField{id:selectionPlaylistName;Layout.fillWidth:true;maximumLength:512;placeholderText:qsTranslate("WapitituneUI", "Nouvelle liste de lecture");selectByMouse:true
                onAccepted:if(selectionPlaylistCreate.enabled)selectionPlaylistCreate.clicked()}
            Label{text:qsTranslate("WapitituneUI", "Une seule liste sera créée dans la bibliothèque actuelle. Aucun fichier média ni appareil n’est modifié.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{visible:!selectionPlaylistDialog.selectionCurrent;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "La sélection ou la bibliothèque a changé. Fermez et recommencez pour confirmer la nouvelle sélection.");font.bold:true}
            Label{visible:selectionPlaylistDialog.error.length>0;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:selectionPlaylistDialog.error}
            RowLayout{
                Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{id:selectionPlaylistCancel;text:qsTranslate("WapitituneUI", "Annuler");onClicked:selectionPlaylistDialog.close()}
                Button{id:selectionPlaylistCreate;text:qsTranslate("WapitituneUI", "Créer la liste");highlighted:true;enabled:selectionPlaylistDialog.selectionCurrent&&selectionPlaylistDialog.nameValid&&!backend.busy;onClicked:{
                    if(backend.createSelectionPlaylist(selectionPlaylistName.text,JSON.stringify(selectionPlaylistDialog.ids),selectionPlaylistDialog.sourceCatalog,selectionPlaylistDialog.sourceOrdinal,selectionPlaylistDialog.sourceRevision))selectionPlaylistDialog.close()
                    else selectionPlaylistDialog.error=root.displayStatus
                }}
            }
        }
    }
    Dialog {
        id: playlistNameDialog; anchors.centerIn:parent; modal:true
        title: root.playlistOperation==="rename" ? qsTranslate("WapitituneUI", "Renommer la liste") : root.playlistOperation==="copy" ? qsTranslate("WapitituneUI", "Copier en liste locale") : qsTranslate("WapitituneUI", "Nouvelle liste de lecture")
        standardButtons: Dialog.Ok | Dialog.Cancel
        TextField { id:nameField; width:320; placeholderText:qsTranslate("WapitituneUI", "Nom de la liste"); selectByMouse:true }
        onAccepted: {
            if (root.playlistOperation==="new") backend.createLocalPlaylist(nameField.text)
            else if (root.playlistOperation==="copy") backend.copyCurrentPlaylist(nameField.text)
            else backend.renameLocalPlaylist(nameField.text)
            root.deviceView=false
        }
    }
    Dialog {
        id: addTrackDialog; anchors.centerIn:parent; modal:true; title:qsTranslate("WapitituneUI", "Ajouter à une liste de lecture")
        standardButtons:Dialog.Ok | Dialog.Cancel
        ComboBox { id:targetPlaylist; width:320; model:root.editablePlaylists; textRole:"name"; valueRole:"ordinal" }
        onAccepted: if (root.currentRow && targetPlaylist.currentValue) backend.appendTracks(Number(targetPlaylist.currentValue),JSON.stringify(root.selectedRows().map(r=>r.track_id)))
    }
    Dialog {
        id: deletePlaylistDialog; anchors.centerIn:parent; modal:true; title:qsTranslate("WapitituneUI", "Retirer cette liste du catalogue?")
        standardButtons:Dialog.Yes | Dialog.No
        Label { text:qsTranslate("WapitituneUI", "La liste de lecture sera masquée. Aucun fichier audio ni bibliothèque iTunes d’origine ne sera modifié. Cette action est réversible dans Wapititune."); width:350; wrapMode:Text.WordWrap }
        onAccepted:backend.deleteLocalPlaylist()
    }
    property string triageMode:"duplicates"
    property string triageCategory:"same_pid"
    property var triageWindows:({})
    property var triageData:({})
    property var triageSummary:backend.triageSummary.length?JSON.parse(backend.triageSummary):({})
    property var triageSelected:({})
    function triageReload(){
        root.triageData=backend.triageSummary.length?JSON.parse(backend.triagePage(root.triageCategory,0,triageSearch.text)):({})
        root.triageWindows={"0":root.triageData.rows||[]};triageList.positionViewAtBeginning();triageWindowTimer.restart()
    }
    function triageRow(index){const rows=triageWindows[String(Math.floor(index/100))];return rows?rows[index%100]||null:null}
    function triagePrefetch(){
        const count=Number(root.triageData.count||0);if(!count||!triageDialog.opened)return
        const first=Math.floor(Math.max(0,triageList.contentY-triageList.originY)/58),last=Math.min(count-1,first+Math.ceil(triageList.height/58)+2)
        const lo=Math.max(0,Math.floor(first/100)-1),hi=Math.min(Math.floor((count-1)/100),Math.floor(last/100)+1)
        let next={};for(let p=lo;p<=hi;p++)next[String(p)]=triageWindows[String(p)]||JSON.parse(backend.triagePage(root.triageCategory,p*100,triageSearch.text)).rows||[]
        triageWindows=next
    }
    Timer{id:triageWindowTimer;interval:12;onTriggered:root.triagePrefetch()}
    function openTriage(mode){
        if(backend.busy||!backend.catalog.length)return
        root.triageMode=mode;root.triageCategory=mode==="duplicates"?"same_pid":"locations";triageSearch.text="";triageDebounce.stop();root.triageData={};root.triageSelected={}
        backend.reviewTriage(mode);triageDialog.open()
    }
    function triageChoose(category){root.triageCategory=category;root.triageReload()}
    function triageReason(reason){
        return ({same_pid:qsTranslate("WapitituneUI", "Même ID persistant · conflit"),same_path:qsTranslate("WapitituneUI", "Même chemin de référence"),possible:qsTranslate("WapitituneUI", "Titre / artiste / durée proches"),missing:qsTranslate("WapitituneUI", "Fichier introuvable"),inaccessible:qsTranslate("WapitituneUI", "Accès impossible"),no_location:qsTranslate("WapitituneUI", "Aucun chemin"),legacy_path:qsTranslate("WapitituneUI", "Ancien chemin à associer"),unsupported_or_remote:qsTranslate("WapitituneUI", "URI non locale / non prise en charge"),not_regular:qsTranslate("WapitituneUI", "Lien ou fichier non régulier"),symlink_or_noncanonical:qsTranslate("WapitituneUI", "Chemin lié / non canonique"),size_mismatch:qsTranslate("WapitituneUI", "Taille différente")})[reason]||reason
    }
    Timer{id:triageDebounce;interval:120;onTriggered:{root.triageReload()}}
    Connections{target:backend;function onTriageSummaryChanged(){root.triageReload()}}
    FileDialog{id:triageSave;title:qsTranslate("WapitituneUI", "Exporter un rapport privé de diagnostic");fileMode:FileDialog.SaveFile;nameFilters:[qsTranslate("WapitituneUI","Rapport JSON (*.json)")];onAccepted:backend.exportTriage(selectedFile.toString())}
    Dialog{
        id:triageDialog;anchors.centerIn:parent;modal:true;title:root.triageMode==="duplicates"?qsTranslate("WapitituneUI", "Afficher les doublons"):qsTranslate("WapitituneUI", "Références introuvables / à examiner")
        width:Math.min(root.width-32,1000);height:Math.min(root.height-100,Math.min(650,250+Math.min(7,Math.max(2,Number(root.triageData.count||0)))*58));closePolicy:backend.busy?Popup.NoAutoClose:Popup.CloseOnEscape
        onClosed:if(!backend.busy){backend.clearTriage();root.triageSelected={}}
        ColumnLayout{
            anchors.fill:parent;spacing:6
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:root.triageMode==="duplicates"?qsTranslate("WapitituneUI", "Indices basés sur les métadonnées seulement. Un même titre ou une même durée ne prouve pas que les enregistrements sont identiques. Aucun fichier audio lu."):qsTranslate("WapitituneUI", "Présence et taille vérifiées par les références existantes uniquement. Aucun dossier parcouru, aucun fichier audio ouvert; les anciens chemins et URI distantes ne sont pas suivis.")}
            RowLayout{
                Layout.fillWidth:true;visible:root.triageMode==="duplicates"
                TabBar{id:triageTabs;Layout.fillWidth:true;currentIndex:root.triageCategory==="same_pid"?0:root.triageCategory==="same_path"?1:2
                    TabButton{text:qsTranslate("WapitituneUI", "Même ID (")+Number(((root.triageSummary.categories||{}).same_pid||{}).rows||0)+")";onClicked:root.triageChoose("same_pid")}
                    TabButton{text:qsTranslate("WapitituneUI", "Même chemin (")+Number(((root.triageSummary.categories||{}).same_path||{}).rows||0)+")";onClicked:root.triageChoose("same_path")}
                    TabButton{text:qsTranslate("WapitituneUI", "Possibles (")+Number(((root.triageSummary.categories||{}).possible||{}).rows||0)+")";onClicked:root.triageChoose("possible")}
                }
            }
            RowLayout{Layout.fillWidth:true;visible:backend.triageSummary.length>0
                Label{Layout.fillWidth:true;font.bold:true;text:Number(root.triageSummary.checked_tracks||0)+qsTranslate("WapitituneUI", " morceau(x) · ")+Number(root.triageData.count||0)+" / "+Number(root.triageData.total_count||0)+qsTranslate("WapitituneUI", " résultat(s)");elide:Text.ElideRight}
                TextField{id:triageSearch;Layout.preferredWidth:root.width<1000?175:250;placeholderText:qsTranslate("WapitituneUI", "Filtrer le diagnostic…");Accessible.name:qsTranslate("WapitituneUI", "Filtrer les résultats du diagnostic");maximumLength:512;onTextChanged:triageDebounce.restart();onAccepted:{triageDebounce.stop();root.triageReload()}}
                Button{text:qsTranslate("WapitituneUI", "Actualiser");enabled:!backend.busy;onClicked:{root.triageSelected={};backend.reviewTriage(root.triageMode)}}
            }
            Label{Layout.fillWidth:true;visible:root.triageMode==="duplicates"&&root.triageCategory==="possible";wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Titre et artiste normalisés, durées connues dans une fenêtre de 2 secondes. Différents albums ou versions peuvent être légitimes.")}
            Label{Layout.fillWidth:true;visible:root.triageMode==="locations"&&backend.triageSummary.length>0;wrapMode:Text.WordWrap;text:Object.entries(root.triageSummary.counts||{}).map(([k,n])=>(k==="exists"?qsTranslate("WapitituneUI", "Présents"):root.triageReason(k))+": "+n).join(" · ")}
            Rectangle{Layout.fillWidth:true;Layout.fillHeight:true;color:root.palette.base;border.color:root.palette.mid;clip:true
                ListView{id:triageList;anchors.fill:parent;anchors.margins:1;clip:true;model:Number(root.triageData.count||0);cacheBuffer:116;onContentYChanged:triageWindowTimer.restart();onHeightChanged:triageWindowTimer.restart();boundsBehavior:Flickable.StopAtBounds
                    delegate:Rectangle{
                        id:triageEntry;property alias checkButton:triageRowCheck;required property var modelData;required property int index;readonly property var row:root.triageRow(index)||({});width:ListView.view.width;height:58;color:index%2?root.palette.alternateBase:root.palette.base
                        RowLayout{anchors.fill:parent;anchors.margins:4;spacing:7
                            CheckBox{id:triageRowCheck;checked:!!root.triageSelected[row.id];enabled:row.id!==undefined&&(checked||Object.keys(root.triageSelected).length<1000);Accessible.name:qsTranslate("WapitituneUI", "Sélectionner ")+(row.title||qsTranslate("WapitituneUI", "Titre inconnu"));onToggled:{if(row.id===undefined)return;let selected=Object.assign({},root.triageSelected);if(checked&&Object.keys(selected).length<1000)selected[row.id]=true;else delete selected[row.id];root.triageSelected=selected}}
                            ColumnLayout{Layout.fillWidth:true;spacing:1
                                Label{Layout.fillWidth:true;font.bold:true;elide:Text.ElideRight;text:(row.group?qsTranslate("WapitituneUI", "Groupe ")+row.group+" · ":"")+(row.title||qsTranslate("WapitituneUI", "Titre inconnu"))+" · "+(row.artist||qsTranslate("WapitituneUI", "Artiste inconnu"))+" · "+(row.album||qsTranslate("WapitituneUI", "Album inconnu"))}
                                Label{Layout.fillWidth:true;elide:Text.ElideRight;text:root.triageReason(row.reason)+(row.duration_ms?" · "+root.timeText(row.duration_ms):"")+qsTranslate("WapitituneUI", " · ID ")+row.id+" / "+(row.pid||qsTranslate("WapitituneUI", "sans PID"))}
                                Label{Layout.fillWidth:true;elide:Text.ElideMiddle;opacity:0.75;text:row.location||qsTranslate("WapitituneUI", "Aucun chemin");ToolTip.visible:triagePathHover.hovered;ToolTip.text:text;HoverHandler{id:triagePathHover}}
                            }
                        }
                    }
                    ScrollBar.vertical:ScrollBar{}
                    Label{anchors.centerIn:parent;visible:!backend.busy&&backend.triageSummary.length>0&&triageList.count===0;text:qsTranslate("WapitituneUI", "Aucun résultat pour ce critère.")}
                }
            }
            RowLayout{Layout.fillWidth:true
                Item{Layout.fillWidth:true}
                Label{text:Object.keys(root.triageSelected).length+qsTranslate("WapitituneUI", " sélectionné(s)")}
                Button{text:qsTranslate("WapitituneUI", "Désélectionner");enabled:Object.keys(root.triageSelected).length>0;onClicked:root.triageSelected={}}
            }
            Label{Layout.fillWidth:true;text:root.displayStatus;elide:Text.ElideRight;opacity:0.8}
            RowLayout{Layout.fillWidth:true
                BusyIndicator{running:backend.busy;visible:running;Layout.preferredHeight:24;Layout.preferredWidth:24}
                Button{id:triageExportButton;text:qsTranslate("WapitituneUI", "Exporter le rapport…");enabled:backend.triageSummary.length>0&&!backend.busy;ToolTip.visible:hovered;ToolTip.text:qsTranslate("WapitituneUI", "Le rapport privé contient les références et chemins locaux.");onClicked:triageSave.open()}
                Button{text:qsTranslate("WapitituneUI", "Associer les emplacements…");visible:root.triageMode==="locations";enabled:!backend.busy;onClicked:{triageDialog.close();root.openLocationReview([])}}
                Item{Layout.fillWidth:true}
                Button{id:triageRemoveButton;text:qsTranslate("WapitituneUI", "Retirer la sélection…");enabled:!backend.directReadonly&&Object.keys(root.triageSelected).length>0&&!backend.busy;onClicked:{let ids=Object.keys(root.triageSelected);triageDialog.close();root.openTrackRemovalIds(ids)}}
                Button{id:triageCloseButton;text:backend.busy?"Interrompre":qsTranslate("WapitituneUI", "Fermer");onClicked:if(backend.busy)backend.cancel();else triageDialog.close()}
            }
        }
    }
    Dialog{
        id:trackRemovalDialog;anchors.centerIn:parent;modal:true;title:qsTranslate("WapitituneUI", "Supprimer de la bibliothèque ?")
        width:Math.min(root.width-28,540);height:Math.min(root.height-24,Math.min(510,340+Math.min(Number(root.removalPreview.count||root.removalIds.length),20)*22))
        closePolicy:backend.busy?Popup.NoAutoClose:Popup.CloseOnEscape
        ColumnLayout{
            anchors.fill:parent;spacing:10
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Retirer de Wapititune seulement. Les fichiers originaux et les copies organisées restent sur le disque. La bibliothèque iTunes d’origine et les appareils ne sont jamais modifiés.")}
            Label{Layout.fillWidth:true;font.bold:true;wrapMode:Text.WordWrap;text:root.removalPreview.token?(root.removalPreview.count+(root.removalPreview.count===1?qsTranslate("WapitituneUI", " morceau"):qsTranslate("WapitituneUI", " morceaux"))+" · "+root.removalPreview.affected_occurrences+(root.removalPreview.affected_occurrences===1?qsTranslate("WapitituneUI", " occurrence dans "):qsTranslate("WapitituneUI", " occurrences dans "))+root.removalPreview.affected_lists+(root.removalPreview.affected_lists===1?qsTranslate("WapitituneUI", " liste"):qsTranslate("WapitituneUI", " listes"))+qsTranslate("WapitituneUI", " (système et intelligentes incluses le cas échéant).")):root.removalIds.length+qsTranslate("WapitituneUI", " morceau(x) sélectionné(s)")}
            ListView{
                Layout.fillWidth:true;Layout.fillHeight:true;clip:true;model:root.removalPreview.tracks||[];boundsBehavior:Flickable.StopAtBounds
                delegate:Label{required property var modelData;width:ListView.view.width;text:(modelData.title||qsTranslate("WapitituneUI", "Titre inconnu"))+(modelData.artist?" · "+modelData.artist:"");elide:Text.ElideRight;padding:4}
                ScrollBar.vertical:ScrollBar{}
            }
            Label{Layout.fillWidth:true;visible:Number(root.removalPreview.count||0)>20;text:qsTranslate("WapitituneUI", "Les 20 premiers titres sont affichés.");font.italic:true}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Retrait réversible par Édition → Annuler le dernier retrait. Toutes les occurrences des titres sont temporairement masquées. La lecture en cours et la file d’attente seront réinitialisées.")}
            CheckBox{id:trackRemovalConfirmed;Layout.fillWidth:true;text:qsTranslate("WapitituneUI", "Je confirme le retrait local de ces titres.");enabled:!!root.removalPreview.token&&!backend.busy}
            BusyIndicator{Layout.alignment:Qt.AlignHCenter;running:backend.busy;visible:running;Layout.preferredHeight:24}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:root.displayStatus;opacity:0.8;maximumLineCount:2;elide:Text.ElideRight}
            RowLayout{
                Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{id:trackRemovalCancel;text:backend.busy?"Interrompre":qsTranslate("WapitituneUI", "Annuler");onClicked:if(backend.busy)backend.cancel();else trackRemovalDialog.close()}
                Button{id:trackRemovalApply;text:qsTranslate("WapitituneUI", "Retirer du catalogue");enabled:!backend.directReadonly&&!!root.removalPreview.token&&trackRemovalConfirmed.checked&&!backend.busy;onClicked:backend.applyTrackRemoval(JSON.stringify(root.removalIds),root.removalPreview.token)}
            }
        }
    }
    Dialog{
        id:trackRemovalUndoDialog;anchors.centerIn:parent;modal:true;title:qsTranslate("WapitituneUI", "Annuler le dernier retrait ?");width:Math.min(root.width-28,430)
        closePolicy:backend.busy?Popup.NoAutoClose:Popup.CloseOnEscape
        ColumnLayout{
            width:parent.width;spacing:9
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Rétablir ")+(root.removalUndo.count||0)+qsTranslate("WapitituneUI", " morceau(x) et leurs occurrences conservées dans les listes. Les modifications de métadonnées et de listes effectuées depuis sont préservées. La lecture et la file seront réinitialisées.")}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:root.displayStatus;opacity:0.8}
            RowLayout{Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{text:backend.busy?"Interrompre":qsTranslate("WapitituneUI", "Annuler");onClicked:if(backend.busy)backend.cancel();else trackRemovalUndoDialog.close()}
                Button{id:trackRemovalUndoApply;text:qsTranslate("WapitituneUI", "Rétablir");enabled:!backend.busy&&root.stagedUndoRemoval===root.removalUndo.batch;onClicked:backend.undoTrackRemoval(root.stagedUndoRemoval)}
            }
        }
    }
    Dialog {
        id:infoDialog; parent:Overlay.overlay; anchors.centerIn:parent; modal:true; width:Math.min(parent.width-28,620);height:Math.min(parent.height-42,700)
        title:root.infoIds.length>1?qsTranslate("WapitituneUI", "Informations · ")+root.infoIds.length+qsTranslate("WapitituneUI", " morceaux"):qsTranslate("WapitituneUI", "Informations sur le morceau")
        ColumnLayout {
            anchors.fill:parent;spacing:6;clip:true
            RowLayout {
                Layout.fillWidth:true;Layout.preferredHeight:76;Layout.minimumHeight:62;spacing:14
                Rectangle{
                    Layout.preferredWidth:72;Layout.preferredHeight:72;color:root.palette.alternateBase;clip:true
                    Image{id:infoHeaderArt;anchors.fill:parent;source:root.infoIds.length===1?(root.coverData||root.albumThumbs[root.infoIds[0]]||""):"";fillMode:Image.PreserveAspectCrop;cache:false}
                    Image{anchors.centerIn:parent;source:"qrc:/wapititune/icons/placeholder-music.svg";width:28;height:width;visible:infoHeaderArt.status!==Image.Ready}
                }
                ColumnLayout{
                    Layout.fillWidth:true
                    Label{text:root.infoIds.length>1?root.infoIds.length+qsTranslate("WapitituneUI", " morceaux"):root.infoData.Name||qsTranslate("WapitituneUI", "Titre inconnu");font.bold:true;font.pixelSize:18;Layout.fillWidth:true;elide:Text.ElideRight}
                    Label{text:root.infoIds.length>1?qsTranslate("WapitituneUI", "Modification par lot"):root.infoData.Artist||"";Layout.fillWidth:true;elide:Text.ElideRight}
                    Label{text:root.infoIds.length>1?qsTranslate("WapitituneUI", "Seuls les champs modifiés changent"):root.infoData.Album||"";Layout.fillWidth:true;elide:Text.ElideRight;color:root.palette.text;opacity:0.75}
                }
            }
            TabBar {id:infoTabs;Layout.fillWidth:true
                TabButton{text:qsTranslate("WapitituneUI", "Détails")} TabButton{text:qsTranslate("WapitituneUI", "Pochette")} TabButton{text:qsTranslate("WapitituneUI", "Paroles")}
                TabButton{text:qsTranslate("WapitituneUI", "Options")} TabButton{text:qsTranslate("WapitituneUI", "Tri")} TabButton{text:qsTranslate("WapitituneUI", "Fichier")}
                onCurrentIndexChanged:if(currentIndex===1&&root.infoIds.length===1)root.coverData=backend.coverUri(root.infoIds[0])
            }
            Item {
                Layout.fillWidth:true;Layout.fillHeight:true;Layout.minimumHeight:0;clip:true
                StackLayout {
                anchors.fill:parent;currentIndex:infoTabs.currentIndex;clip:true
                ScrollView{
                    Layout.fillWidth:true;Layout.fillHeight:true;contentWidth:availableWidth
                    ColumnLayout{
                        width:infoDialog.availableWidth-18;spacing:3
                        Label{visible:root.infoIds.length>1;text:qsTranslate("WapitituneUI", "Valeurs communes affichées. Les champs différents restent inchangés sauf modification explicite (*). × efface un champ pour tous.");wrapMode:Text.WordWrap;Layout.fillWidth:true;color:root.palette.text;opacity:0.78}
                        RowLayout{Layout.fillWidth:true;visible:root.infoIds.length===1&&(!backend.directReadonly||backend.nativeEditable)
                            Button{id:metadataSearchButton;text:qsTranslate("WapitituneUI", "Rechercher sur MusicBrainz…");enabled:!backend.busy&&String(root.infoValue("Name")||"").trim().length>0&&String(root.infoValue("Artist")||"").trim().length>0;onClicked:metadataSearchDialog.begin()}
                            Item{Layout.fillWidth:true}
                        }
                        InfoLine{id:infoNameLine;fieldKey:"Name";label:qsTranslate("WapitituneUI", "Titre")}
                        InfoLine{id:infoArtistLine;fieldKey:"Artist";label:qsTranslate("WapitituneUI", "Artiste")}
                        InfoLine{fieldKey:"Album";label:qsTranslate("WapitituneUI", "Album")}
                        InfoLine{fieldKey:"Album Artist";label:qsTranslate("WapitituneUI", "Artiste de l’album")}
                        InfoLine{fieldKey:"Composer";label:qsTranslate("WapitituneUI", "Compositeur")}
                        InfoLine{id:infoGroupingLine;fieldKey:"Grouping";label:qsTranslate("WapitituneUI", "Groupement")}
                        InfoLine{fieldKey:"Genre";label:qsTranslate("WapitituneUI", "Genre")}
                        InfoLine{fieldKey:"Year";label:qsTranslate("WapitituneUI", "Année");numeric:true}
                        RowLayout{
                            Layout.fillWidth:true
                            Label{text:qsTranslate("WapitituneUI", "Piste");Layout.preferredWidth:160;horizontalAlignment:Text.AlignRight}
                            InfoInput{fieldKey:"Track Number";numeric:true;Layout.preferredWidth:64}
                            Label{text:qsTranslate("WapitituneUI", "sur")}
                            InfoInput{fieldKey:"Track Count";numeric:true;Layout.preferredWidth:64}
                            Item{Layout.fillWidth:true}
                        }
                        RowLayout{
                            Layout.fillWidth:true
                            Label{text:qsTranslate("WapitituneUI", "Disque");Layout.preferredWidth:160;horizontalAlignment:Text.AlignRight}
                            InfoInput{fieldKey:"Disc Number";numeric:true;Layout.preferredWidth:64}
                            Label{text:qsTranslate("WapitituneUI", "sur")}
                            InfoInput{fieldKey:"Disc Count";numeric:true;Layout.preferredWidth:64}
                            Item{Layout.fillWidth:true}
                        }
                        RowLayout{
                            Layout.fillWidth:true
                            Label{text:qsTranslate("WapitituneUI", "Compilation");Layout.preferredWidth:160;horizontalAlignment:Text.AlignRight}
                            CheckBox{text:qsTranslate("WapitituneUI", "Album de plusieurs artistes");tristate:root.infoIds.length>1;checkState:root.isMixed("Compilation")?Qt.PartiallyChecked:(root.infoValue("Compilation")===true?Qt.Checked:Qt.Unchecked)
                                enabled:!backend.directReadonly;onClicked:if(checkState!==Qt.PartiallyChecked)root.setInfoValue("Compilation",checkState===Qt.Checked)}
                        }
                        RowLayout{
                            Layout.fillWidth:true
                            Label{text:qsTranslate("WapitituneUI", "Note");Layout.preferredWidth:160;horizontalAlignment:Text.AlignRight}
                            Label{visible:root.isMixed("Rating");text:qsTranslate("WapitituneUI", "Différentes");color:root.palette.mid;font.pixelSize:11}
                            Repeater{
                                model:5
                                delegate:ToolButton{required property int index;text:(Number(root.infoValue("Rating")||0)>index*20)?"★":"☆";font.pixelSize:20;enabled:!backend.directReadonly||backend.nativeEditable;onClicked:root.setInfoValue("Rating",(index+1)*20)}
                            }
                            ToolButton{text:qsTranslate("WapitituneUI", "Effacer");enabled:!backend.directReadonly||backend.nativeEditable;onClicked:root.setInfoValue("Rating",0)}
                            Item{Layout.fillWidth:true}
                        }
                        InfoLine{fieldKey:"BPM";label:qsTranslate("WapitituneUI", "BPM");numeric:true}
                        RowLayout{
                            Layout.fillWidth:true
                            Label{text:qsTranslate("WapitituneUI", "Écoutes");Layout.preferredWidth:160;horizontalAlignment:Text.AlignRight}
                            Label{text:root.isMixed("Play Count")?qsTranslate("WapitituneUI", "Différentes"):String(root.infoValue("Play Count")||0)}
                            Item{Layout.fillWidth:true}
                            Button{text:qsTranslate("WapitituneUI", "Remettre à zéro");enabled:!backend.directReadonly||backend.nativeEditable;onClicked:root.setInfoValue("Play Count",0)}
                        }
                        InfoLine{fieldKey:"Comments";label:qsTranslate("WapitituneUI", "Commentaires")}
                    }
                }
                ScrollView {
                    id:artworkScroll;Layout.fillWidth:true;Layout.fillHeight:true;clip:true;contentWidth:availableWidth
                    ColumnLayout {
                        width:artworkScroll.availableWidth;spacing:10
                        Label{Layout.fillWidth:true;text:qsTranslate("WapitituneUI", "Pochette de l’album");font.bold:true;wrapMode:Text.WordWrap}
                        Rectangle {
                            id:artworkWell;Layout.alignment:Qt.AlignHCenter;Layout.preferredWidth:Math.max(80,Math.min(artworkScroll.availableWidth-12,artworkScroll.availableHeight-140,320));Layout.preferredHeight:Layout.preferredWidth
                            color:root.palette.alternateBase;border.color:root.palette.mid
                            Image {id:coverImage;anchors.fill:parent;anchors.margins:3;source:root.coverData;fillMode:Image.PreserveAspectFit;cache:false;sourceSize.width:640;sourceSize.height:640}
                            Label{anchors.centerIn:parent;text:root.coverData.length?qsTranslate("WapitituneUI", "Image non affichable"):qsTranslate("WapitituneUI", "Aucune pochette");visible:coverImage.status!==Image.Ready}
                            DropArea{anchors.fill:parent;onDropped:drop=>{if(!root.canEditLocalArtwork||!drop.hasUrls||drop.urls.length!==1)return;let url=drop.urls[0].toString();if(!url.startsWith("file:"))return;if(backend.setCover(root.infoIds[0],url)){root.coverData=backend.coverUri(root.infoIds[0]);drop.acceptProposedAction()}else root.infoError=root.displayStatus}}
                        }
                        Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;horizontalAlignment:Text.AlignHCenter;color:root.palette.text;opacity:.75;text:root.infoIds.length===1?(root.canEditLocalArtwork?qsTranslate("WapitituneUI", "Glissez une image ici ou choisissez un fichier."):qsTranslate("WapitituneUI", "Pochette en lecture seule")):qsTranslate("WapitituneUI", "Sélectionnez un seul morceau pour gérer sa pochette.")}
                        RowLayout{Layout.fillWidth:true;Item{Layout.fillWidth:true}
                            Button{id:embedDisplayedCoverButton;text:qsTranslate("WapitituneUI", "Enregistrer dans le fichier audio…");enabled:root.canEmbedArtwork&&root.coverData.length>0;highlighted:true;onClicked:root.saveDisplayedCover()}
                            Item{Layout.fillWidth:true}
                        }
                        Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;horizontalAlignment:Text.AlignHCenter;font.pixelSize:11;text:root.fileArtworkSupported?qsTranslate("WapitituneUI", "La pochette suit le fichier MP3 ou FLAC une fois incorporée. Une sauvegarde et une confirmation sont requises."):qsTranslate("WapitituneUI", "Incorporation physique disponible pour les fichiers MP3 et FLAC compatibles.")}

                    }
                }
                ColumnLayout{
                    Layout.fillWidth:true;Layout.fillHeight:true
                    Label{text:qsTranslate("WapitituneUI", "Paroles locales · aucun service externe");font.bold:true}
                    ScrollView{
                        Layout.fillWidth:true;Layout.fillHeight:true
                        TextArea{id:lyricsEditor;enabled:root.infoIds.length===1&&!backend.directReadonly;text:root.infoIds.length===1?String(root.infoData.Lyrics??""):"";placeholderText:root.infoIds.length===1?qsTranslate("WapitituneUI", "Saisir ou modifier les paroles"):qsTranslate("WapitituneUI", "Sélectionnez un seul morceau");wrapMode:TextEdit.Wrap;selectByMouse:true
                            onTextChanged:if(activeFocus)root.setInfoValue("Lyrics",text===""?null:text)}
                    }
                    Label{text:qsTranslate("WapitituneUI", "Seules les paroles du catalogue sont modifiées. Aucun fichier audio réécrit.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
                }
                ColumnLayout{
                    Layout.fillWidth:true;Layout.fillHeight:true;spacing:9
                    Label{text:qsTranslate("WapitituneUI", "Réglages de lecture locaux");font.bold:true}
                    RowLayout{
                        Layout.fillWidth:true
                        Label{text:qsTranslate("WapitituneUI", "Début");Layout.preferredWidth:160;horizontalAlignment:Text.AlignRight}
                        TextField{readOnly:backend.directReadonly;text:root.timeText(root.infoValue("Start Time"));placeholderText:root.isMixed("Start Time")?qsTranslate("WapitituneUI", "Différentes"):"0:00";Layout.preferredWidth:100;onTextEdited:root.setInfoValue("Start Time",root.parseTime(text))}
                        Label{text:qsTranslate("WapitituneUI", "Laisser vide pour le début normal");color:root.palette.mid;Layout.fillWidth:true;wrapMode:Text.WordWrap}
                    }
                    RowLayout{
                        Layout.fillWidth:true
                        Label{text:qsTranslate("WapitituneUI", "Fin");Layout.preferredWidth:160;horizontalAlignment:Text.AlignRight}
                        TextField{readOnly:backend.directReadonly;text:root.timeText(root.infoValue("Stop Time"));placeholderText:root.isMixed("Stop Time")?qsTranslate("WapitituneUI", "Différentes"):qsTranslate("WapitituneUI", "Fin du morceau");Layout.preferredWidth:100;onTextEdited:root.setInfoValue("Stop Time",root.parseTime(text))}
                        Label{text:qsTranslate("WapitituneUI", "Laisser vide pour la durée complète");color:root.palette.mid;Layout.fillWidth:true;wrapMode:Text.WordWrap}
                    }
                    RowLayout{
                        Layout.fillWidth:true;Label{text:qsTranslate("WapitituneUI", "Ajustement du volume");Layout.preferredWidth:160;horizontalAlignment:Text.AlignRight;wrapMode:Text.WordWrap}
                        SpinBox{from:-100;to:100;editable:true;value:Number(root.infoValue("Volume Adjustment")||0);onValueModified:root.setInfoValue("Volume Adjustment",value)}
                        Label{text:root.isMixed("Volume Adjustment")?qsTranslate("WapitituneUI", "% · valeurs différentes"):"%";color:root.palette.mid}
                    }
                    CheckBox{text:qsTranslate("WapitituneUI", "Conserver la position de lecture");enabled:false}
                    CheckBox{text:qsTranslate("WapitituneUI", "Ignorer lors de la lecture aléatoire");enabled:false}
                    Label{text:qsTranslate("WapitituneUI", "Les réglages non disponibles ne sont pas appliqués.");color:root.palette.mid;wrapMode:Text.WordWrap}
                    Item{Layout.fillHeight:true}
                }
                ScrollView{
                    Layout.fillWidth:true;Layout.fillHeight:true;contentWidth:availableWidth
                    ColumnLayout{
                        width:infoDialog.availableWidth-18
                        Label{text:qsTranslate("WapitituneUI", "Les trois premiers champs modifient le tri dans les vues de morceaux.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
                        InfoLine{fieldKey:"Sort Name";label:qsTranslate("WapitituneUI", "Trier le titre comme")}
                        InfoLine{fieldKey:"Sort Artist";label:qsTranslate("WapitituneUI", "Trier l’artiste comme")}
                        InfoLine{fieldKey:"Sort Album";label:qsTranslate("WapitituneUI", "Trier l’album comme")}
                        InfoLine{fieldKey:"Sort Album Artist";label:qsTranslate("WapitituneUI", "Tri artiste album")}
                        InfoLine{fieldKey:"Sort Composer";label:qsTranslate("WapitituneUI", "Tri compositeur")}
                        Label{text:qsTranslate("WapitituneUI", "Les deux derniers sont conservés dans les métadonnées; leur application aux regroupements est en cours.");wrapMode:Text.WordWrap;Layout.fillWidth:true;color:root.palette.mid}
                    }
                }
                ScrollView{
                    id:fileInfoScroll
                    Layout.fillWidth:true;Layout.fillHeight:true;contentWidth:availableWidth
                    ColumnLayout{
                        width:infoDialog.availableWidth-18
                        Label{text:qsTranslate("WapitituneUI", "Informations conservées dans la bibliothèque");font.bold:true;Layout.fillWidth:true}
                        Repeater{
                            model:[{k:"Kind",l:"Type"},{k:"Total Time",l:"Durée",time:true},{k:"Size",l:"Taille",size:true},{k:"Bit Rate",l:"Débit",suffix:" kb/s"},{k:"Sample Rate",l:"Fréquence",suffix:" Hz"},{k:"Channels",l:"Canaux"},{k:"Bit Depth",l:"Profondeur",suffix:" bits"},{k:"Date Modified",l:"Modifié",date:true},{k:"Date Added",l:"Ajouté",date:true}]
                            delegate:RowLayout{
                                required property var modelData;Layout.fillWidth:true
                                Label{text:modelData.l;Layout.preferredWidth:160;horizontalAlignment:Text.AlignRight}
                                Label{Layout.fillWidth:true;text:{let v=root.infoIds.length===1?root.infoData[modelData.k]:null;if(v===null||v===undefined)return "—";if(modelData.time)return root.timeText(v);if(modelData.size)return (Number(v)/1048576).toFixed(2)+qsTranslate("WapitituneUI", " Mio");if(modelData.date)return v.value||String(v);return String(v)+(modelData.suffix||"")}}
                            }
                        }
                        Label{text:qsTranslate("WapitituneUI", "Emplacement du fichier");font.bold:true}
                        TextField{Layout.fillWidth:true;readOnly:true;selectByMouse:true;text:root.infoIds.length===1?String(root.infoData.Location||""):""}
                        Label{visible:root.infoIds.length===1&&root.infoData["RockDock Original Location"]!==undefined;text:qsTranslate("WapitituneUI", "Emplacement d’origine");font.bold:true}
                        TextField{visible:root.infoIds.length===1&&root.infoData["RockDock Original Location"]!==undefined;Layout.fillWidth:true;readOnly:true;selectByMouse:true;text:String(root.infoData["RockDock Original Location"]||"")}
                        Label{visible:root.infoData["RockDock Metadata Duration Verified"]===false;text:qsTranslate("WapitituneUI", "Durée estimée par le lecteur de secours MP3");wrapMode:Text.WordWrap;color:root.palette.mid}
                        Label{text:qsTranslate("WapitituneUI", "Gestion avancée du fichier");font.bold:true;Layout.fillWidth:true}
                        Button{id:fileTextOriginalButton;text:qsTranslate("WapitituneUI", "Balises physiques du fichier…");Layout.fillWidth:true;enabled:root.fileTextAvailable&&!backend.busy;onClicked:root.openFileText()}
                        Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;opacity:.7;font.pixelSize:11;text:qsTranslate("WapitituneUI", "Expérimental : fichier original FLAC ou MP3 ID3v2 simple, hors ITL et copies organisées.")}
                        Button{id:fileArtworkOriginalButton;text:qsTranslate("WapitituneUI", "Incorporer une pochette au fichier original…");Layout.fillWidth:true
                            enabled:root.fileArtworkSupported&&root.fileArtworkNotPlaying&&(!backend.directReadonly||backend.nativeEditable)&&!backend.busy
                            onClicked:{root.fileArtworkId=root.infoIds[0];fileArtworkPicker.open()}}
                        Label{text:qsTranslate("WapitituneUI", "Option séparée MP3/FLAC : une confirmation et une sauvegarde sont requises.");wrapMode:Text.WordWrap;Layout.fillWidth:true;color:root.palette.mid;font.pixelSize:11}
                        Button{text:qsTranslate("WapitituneUI", "Copie avec tags…");Layout.fillWidth:true;enabled:root.infoIds.length===1&&Object.keys(root.infoPatch).length===0&&!backend.busy;onClicked:root.showTaggedCopy()}
                        Button{text:root.infoIds.length>1?qsTranslate("WapitituneUI", "Annuler le lot"):qsTranslate("WapitituneUI", "Annuler modification");Layout.fillWidth:true;enabled:!backend.directReadonly&&root.infoIds.length>0&&Object.keys(root.infoPatch).length===0;onClicked:{const ok=root.infoIds.length>1?backend.undoTrackBatch(JSON.stringify(root.infoIds)):backend.undoTrackInfo(root.infoIds[0]);if(ok)infoDialog.close();else root.infoError=root.displayStatus}}
                        Label{text:qsTranslate("WapitituneUI", "Fichier audio actuel · lecture seule");font.bold:true;Layout.fillWidth:true}
                        Label{text:qsTranslate("WapitituneUI", "Vérifier les propriétés techniques directement dans un fichier local. Les valeurs de la bibliothèque et le fichier ITL restent inchangés.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
                        Button{id:inspectLocalAudioButton;text:qsTranslate("WapitituneUI", "Inspecter le fichier audio…");enabled:root.infoIds.length===1&&!backend.busy;onClicked:{root.localAudioRequested=true;backend.inspectLocalAudio(String(root.infoIds[0]))}}
                        Label{visible:root.localAudioRequested&&backend.busy&&!root.localAudioObservation.read_only&&!root.localAudioObservation.error;text:qsTranslate("WapitituneUI", "Inspection en cours…");wrapMode:Text.WordWrap;Layout.fillWidth:true}
                        Label{visible:!!root.localAudioObservation.error;text:root.localAudioObservation.error||"";wrapMode:Text.WordWrap;Layout.fillWidth:true;color:root.palette.mid}
                        Repeater{
                            model:root.localAudioObservation.read_only?[{k:"container",l:"Conteneur"},{k:"codec",l:"Codec"},{k:"duration_ms",l:"Durée",time:true},{k:"size",l:"Taille",size:true},{k:"audio_bitrate",l:"Débit audio",suffix:" kb/s"},{k:"sample_rate",l:"Fréquence",suffix:" Hz"},{k:"channels",l:"Canaux"},{k:"bit_depth",l:"Profondeur",suffix:" bits"}]:[]
                            delegate:RowLayout{
                                required property var modelData;Layout.fillWidth:true
                                Label{text:modelData.l;Layout.preferredWidth:160;horizontalAlignment:Text.AlignRight}
                                Label{Layout.fillWidth:true;text:{const v=root.localAudioObservation[modelData.k];if(v===null||v===undefined)return "—";if(modelData.time)return root.timeText(v);if(modelData.size)return (Number(v)/1048576).toFixed(2)+qsTranslate("WapitituneUI", " Mio");return String(v)+(modelData.suffix||"")}}
                            }
                        }

                    }
                }
            }
            }
            Label{visible:root.infoError.length>0;text:root.infoError;color:"#b03030";Layout.fillWidth:true;wrapMode:Text.WordWrap;maximumLineCount:2;elide:Text.ElideRight}
            Label{text:(root.infoIds.length>1?Object.keys(root.infoPatch).length+qsTranslate("WapitituneUI", " champ(s) préparé(s) pour ")+root.infoIds.length+qsTranslate("WapitituneUI", " morceaux · "):"")+(backend.nativeEditable?qsTranslate("WapitituneUI", "Copie ITL d’essai uniquement · fichiers audio intacts"):backend.directReadonly?qsTranslate("WapitituneUI", "ITL source en consultation; créer une copie d’essai pour modifier"):qsTranslate("WapitituneUI", "Catalogue local uniquement · fichiers originaux intacts"));color:root.palette.text;opacity:0.78;font.pixelSize:12;Layout.fillWidth:true;wrapMode:Text.WordWrap;maximumLineCount:2;elide:Text.ElideRight;Layout.maximumHeight:36}
        }
        footer: Item {
            id:infoFooter;implicitHeight:54
            Rectangle{anchors.top:parent.top;anchors.left:parent.left;anchors.right:parent.right;height:1;color:root.palette.mid;opacity:.45}
            RowLayout {
                anchors.fill:parent;anchors.margins:10;spacing:6
                Button{id:addCoverButton;visible:infoTabs.currentIndex===1;text:qsTranslate("WapitituneUI", "Ajouter une pochette…");enabled:root.canEditLocalArtwork;Layout.preferredHeight:32;onClicked:coverPicker.open()}
                ToolButton{id:coverMore;visible:infoTabs.currentIndex===1;icon.source:"qrc:/wapititune/icons/more.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Layout.preferredWidth:36;Layout.preferredHeight:32;Accessible.name:qsTranslate("WapitituneUI", "Options de pochette");onClicked:coverActions.open();Menu{id:coverActions;MenuItem{text:qsTranslate("WapitituneUI", "Retirer");enabled:root.coverData.length>0&&root.canEditLocalArtwork;onTriggered:if(backend.removeCover(root.infoIds[0]))root.coverData=""}MenuItem{text:qsTranslate("WapitituneUI", "Exporter…");enabled:root.coverData.length>0;onTriggered:coverExport.open()}MenuItem{text:qsTranslate("WapitituneUI", "Rétablir automatique");enabled:root.canEditLocalArtwork;onTriggered:if(backend.restoreCoverDefault(root.infoIds[0]))root.coverData=backend.coverUri(root.infoIds[0])}}}
                Item{Layout.fillWidth:true;Layout.minimumWidth:0}
                Button {id:infoCancelButton;text:qsTranslate("WapitituneUI", "Annuler");Layout.preferredWidth:88;Layout.preferredHeight:32;onClicked:infoDialog.close()}
                Button {id:infoApplyButton;text:qsTranslate("WapitituneUI", "OK");Layout.preferredWidth:88;Layout.preferredHeight:32;onClicked:{if(Object.keys(root.infoPatch).length===0||backend.editTrackInfo(JSON.stringify(root.infoIds),JSON.stringify(root.infoPatch)))infoDialog.close();else root.infoError=root.displayStatus}}
            }
        }
    }
    Dialog {
        id:metadataSearchDialog;parent:Overlay.overlay;anchors.centerIn:parent;modal:true;width:Math.min(parent.width-32,640);height:Math.min(parent.height-42,510)
        title:qsTranslate("WapitituneUI", "Choisir une édition MusicBrainz")
        property var fields:[];property string trackId:"";property string sourceCatalog:"";property bool requested:false;property int selected:-1
        readonly property var response:backend.metadataCandidates.length?JSON.parse(backend.metadataCandidates):({})
        readonly property var choices:{
            if(!requested||response.track_id!==trackId||sourceCatalog!==backend.catalog)return []
            let out=[];for(const recording of (response.candidates||[])){
                const releases=recording.release_choices||[]
                if(releases.length===0)out.push({recording:recording,release:null})
                else for(const release of releases)out.push({recording:recording,release:release})
            }return out
        }
        function begin(){
            trackId=String(root.infoIds[0]);sourceCatalog=backend.catalog;fields=[String(root.infoValue("Name")||""),String(root.infoValue("Artist")||""),String(root.infoValue("Album")||"")];requested=false;selected=-1;open()
        }
        function request(){if(requested||backend.busy||sourceCatalog!==backend.catalog||root.infoIds.length!==1||String(root.infoIds[0])!==trackId)return;requested=true;selected=-1;backend.searchMetadataCandidates(trackId,JSON.stringify(fields))}
        function prepare(){
            if(backend.busy||selected<0||selected>=choices.length||!infoDialog.opened||sourceCatalog!==backend.catalog||root.infoIds.length!==1||String(root.infoIds[0])!==trackId)return
            let v=choices[selected],r=v.release,rec=v.recording
            let patch={"Name":r&&r.track_title?r.track_title:rec.title,"Artist":r&&r.track_artist?r.track_artist:rec.artist}
            if(r){patch.Album=r.title;if(r.artist)patch["Album Artist"]=r.artist;if(/^\d{4}/.test(r.date))patch.Year=Number(r.date.slice(0,4));if(r.track_number)patch["Track Number"]=r.track_number;if(r.track_count)patch["Track Count"]=r.track_count;if(r.disc_number)patch["Disc Number"]=r.disc_number;if(r.disc_count)patch["Disc Count"]=r.disc_count}
            for(const key of Object.keys(patch)){if(patch[key]!==root.infoValue(key))root.setInfoValue(key,patch[key])}
            close()
        }
        ColumnLayout{anchors.fill:parent;spacing:10;clip:true
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Seuls le titre, l’artiste et l’album sont transmis à MusicBrainz. Aucun fichier audio n’est envoyé.")}
            GridLayout{visible:!metadataSearchDialog.requested;Layout.fillWidth:true;columns:2;columnSpacing:8
                Label{text:qsTranslate("WapitituneUI", "Titre")}TextField{Layout.fillWidth:true;text:metadataSearchDialog.fields[0]||"";onTextEdited:{let f=metadataSearchDialog.fields.slice();f[0]=text;metadataSearchDialog.fields=f}}
                Label{text:qsTranslate("WapitituneUI", "Artiste")}TextField{Layout.fillWidth:true;text:metadataSearchDialog.fields[1]||"";onTextEdited:{let f=metadataSearchDialog.fields.slice();f[1]=text;metadataSearchDialog.fields=f}}
                Label{text:qsTranslate("WapitituneUI", "Album")}TextField{Layout.fillWidth:true;text:metadataSearchDialog.fields[2]||"";placeholderText:qsTranslate("WapitituneUI", "Facultatif");onTextEdited:{let f=metadataSearchDialog.fields.slice();f[2]=text;metadataSearchDialog.fields=f}}
            }
            Label{visible:metadataSearchDialog.requested;Layout.fillWidth:true;wrapMode:Text.WordWrap;textFormat:Text.PlainText;text:metadataSearchDialog.fields.join(" · ");font.bold:true;maximumLineCount:2;elide:Text.ElideRight}
            Button{id:metadataSearchConfirm;text:qsTranslate("WapitituneUI", "Rechercher");visible:!metadataSearchDialog.requested;enabled:!backend.busy&&String(metadataSearchDialog.fields[0]||"").trim().length>0&&String(metadataSearchDialog.fields[1]||"").trim().length>0;Layout.alignment:Qt.AlignLeft;onClicked:metadataSearchDialog.request()}
            BusyIndicator{visible:backend.busy&&metadataSearchDialog.requested;running:visible;Layout.alignment:Qt.AlignHCenter;Layout.preferredHeight:28}
            Label{Layout.fillWidth:true;text:backend.busy?qsTranslate("WapitituneUI", "Recherche en cours…"):metadataSearchDialog.choices.length?qsTranslate("WapitituneUI", "Choisissez la bonne édition du disque."):metadataSearchDialog.requested?root.displayStatus:qsTranslate("WapitituneUI", "Aucune recherche lancée");wrapMode:Text.WordWrap;maximumLineCount:2;elide:Text.ElideRight}
            ListView{id:metadataEditionList;Layout.fillWidth:true;Layout.fillHeight:true;Layout.minimumHeight:0;clip:true;model:metadataSearchDialog.choices;spacing:4
                delegate:Rectangle{required property var modelData;required property int index;width:ListView.view.width;height:editionRow.implicitHeight+16;color:metadataSearchDialog.selected===index?root.palette.highlight:root.palette.alternateBase;radius:5
                    ColumnLayout{id:editionRow;anchors.left:parent.left;anchors.right:parent.right;anchors.top:parent.top;anchors.margins:8;spacing:3
                        Label{Layout.fillWidth:true;font.bold:true;elide:Text.ElideRight;textFormat:Text.PlainText;color:metadataSearchDialog.selected===index?root.palette.highlightedText:root.palette.text;text:(modelData.release?modelData.release.title:qsTranslate("WapitituneUI", "Édition non précisée"))+" · "+modelData.recording.artist}
                        Label{Layout.fillWidth:true;elide:Text.ElideRight;textFormat:Text.PlainText;color:metadataSearchDialog.selected===index?root.palette.highlightedText:root.palette.text;text:modelData.recording.title+(modelData.recording.duration_ms?" · "+root.timeText(modelData.recording.duration_ms):"")+(modelData.recording.disambiguation?" · "+modelData.recording.disambiguation:"")}
                        Label{Layout.fillWidth:true;visible:!!modelData.release;wrapMode:Text.WordWrap;maximumLineCount:2;elide:Text.ElideRight;textFormat:Text.PlainText;color:metadataSearchDialog.selected===index?root.palette.highlightedText:root.palette.text;opacity:.8;text:modelData.release?[modelData.release.date,modelData.release.country,modelData.release.format,modelData.release.disambiguation,modelData.release.barcode,modelData.release.disc_number?qsTranslate("WapitituneUI", "Disque")+" "+modelData.release.disc_number:"",modelData.release.track_number?qsTranslate("WapitituneUI", "Piste")+" "+modelData.release.track_number:""].filter(Boolean).join(" · "):""}
                    }
                    TapHandler{onTapped:metadataSearchDialog.selected=index}
                }
                ScrollBar.vertical:ScrollBar{}
            }
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "La sélection prépare les champs. Vérifiez-les puis cliquez OK dans Informations pour enregistrer.");font.pixelSize:11}
        }
        footer: Item{implicitHeight:54;RowLayout{anchors.fill:parent;anchors.margins:10;Item{Layout.fillWidth:true}Button{text:qsTranslate("WapitituneUI", "Annuler");Layout.preferredHeight:32;onClicked:{if(backend.busy&&metadataSearchDialog.requested)backend.cancel();metadataSearchDialog.close()}}Button{id:prepareMetadataButton;text:qsTranslate("WapitituneUI", "Préparer les champs");Layout.preferredHeight:32;enabled:metadataSearchDialog.selected>=0&&!backend.busy;onClicked:metadataSearchDialog.prepare()}}}
    }
    Menu {
        id: trackMenu
        Action{text:qsTranslate("WapitituneUI", "Créer une liste de morceaux similaires");enabled:root.currentRow!==null&&root.canOrganizePlaylists;onTriggered:root.directRecommendations()}
        Action{text:qsTranslate("WapitituneUI", "Options des recommandations…");enabled:root.currentRow!==null&&!backend.busy;onTriggered:root.openRecommendations()}
        Action { text:qsTranslate("WapitituneUI", "Obtenir des informations…");enabled:root.currentRow!==null;onTriggered:root.openTrackInfo() }
        Action { text:qsTranslate("WapitituneUI", "Lire"); enabled:root.currentRow!==null; onTriggered:root.chooseAndPlay(root.activeIndex) }
        Action{text:qsTranslate("WapitituneUI", "Afficher dans l’explorateur de fichiers");enabled:root.selectedRows().length===1;onTriggered:root.openSelectedMediaDirectory()}
        Action{text:qsTranslate("WapitituneUI", "Lire ensuite");enabled:root.currentRow!==null;onTriggered:root.enqueueSelected(true)}
        Action{text:qsTranslate("WapitituneUI", "Ajouter à la file d’attente");enabled:root.currentRow!==null;onTriggered:root.enqueueSelected(false)}
        Action { text:qsTranslate("WapitituneUI", "Ajouter à une liste de lecture…"); enabled:root.currentRow!==null && root.editablePlaylists.length>0; onTriggered:addTrackDialog.open() }
        Action{text:qsTranslate("WapitituneUI", "Nouvelle liste à partir de la sélection…");enabled:root.selectionPlaylistAvailable;onTriggered:root.openSelectionPlaylist()}
        Action { text:qsTranslate("WapitituneUI", "Retirer de la liste"); enabled:backend.localEditable&&root.currentRow!==null; onTriggered:root.removeSelectedMembers() }
        Action { text:qsTranslate("WapitituneUI", "Supprimer de la bibliothèque…");enabled:!backend.directReadonly&&root.selectedRows().length>0&&!backend.busy;onTriggered:root.openTrackRemoval() }
        Action { text:qsTranslate("WapitituneUI", "Monter dans la liste"); enabled:backend.localEditable&&root.currentRow!==null&&searchBox.text.length===0&&(backend.sortKey==="default"||backend.sortKey==="position"); onTriggered:root.moveSelectedMembers(-1) }
        Action { text:qsTranslate("WapitituneUI", "Descendre dans la liste"); enabled:backend.localEditable&&root.currentRow!==null&&searchBox.text.length===0&&(backend.sortKey==="default"||backend.sortKey==="position"); onTriggered:root.moveSelectedMembers(1) }
    }
    property var preview: backend.bridgeReport.length ? JSON.parse(backend.bridgeReport) : ({})
    property var pendingQueue:[]
    property var playedHistory:[]
    property var playbackContext:[]
    property int contextOffset:0
    property int contextLimit:100
    property int contextIndex:-1
    property var nowPlayingRow:null
    property string repeatMode:"off"
    property bool shuffleMode:false
    property bool shuffleActive:false
    property var shufflePreview:[]
    property int shuffleRemaining:0
    property var lastShuffleRow:null
    function beginShuffleAt(index,row){
        const r=JSON.parse(backend.beginShuffle(index,row.track_id,row.position===undefined?"":String(row.position)))
        root.shuffleActive=!!r.ok;root.shufflePreview=r.preview||[];root.shuffleRemaining=r.remaining||0
        root.lastShuffleRow=root.shuffleActive?Object.assign({},row,{scope_index:index}):null
        if(!root.shuffleActive){root.shuffleMode=false;playbackError.text=r.error||"Sélection modifiée";playbackError.open()}
    }
    function setShuffle(on){
        if(root.shuffleMode===on)return
        root.shuffleMode=on
        if(on){
            if(root.contextIndex>=0&&root.playbackContext[root.contextIndex])
                root.beginShuffleAt(root.contextOffset+root.contextIndex,root.playbackContext[root.contextIndex])
        }else{
            if(root.shuffleActive&&root.lastShuffleRow){
                const index=root.lastShuffleRow.scope_index,offset=Math.floor(index/root.contextLimit)*root.contextLimit
                const page=JSON.parse(backend.playbackPage(offset)),rows=page.rows||[],i=index-offset
                if(rows[i]&&rows[i].track_id===root.lastShuffleRow.track_id&&String(rows[i].position)===String(root.lastShuffleRow.position)){
                    root.playbackContext=rows;root.contextOffset=offset;root.contextIndex=i
                }else{
                    // The visible selection was edited; do not guess where
                    // sequential playback should resume.
                    root.contextIndex=-1;root.playbackContext=[]
                }
            }
            backend.clearShuffle();root.shuffleActive=false;root.shufflePreview=[];root.shuffleRemaining=0;root.lastShuffleRow=null
        }
    }
    function advanceShuffle(){
        const r=JSON.parse(backend.takeShuffle(root.repeatMode==="all"))
        if(!r.ok){playbackError.text=r.error||"Lecture aléatoire indisponible";playbackError.open();return}
        root.shufflePreview=r.preview||[];root.shuffleRemaining=r.remaining||0
        if(!r.row)return
        if(playRow(r.row,true))root.lastShuffleRow=r.row
    }
    // A read-only snapshot for the local MPRIS session-bus facade. The
    // catalogue, selection, history and media URI are deliberately absent.
    // MPRIS can only control a track the user has already explicitly loaded.
    property int mprisTrackEpoch:0
    property int mprisSeekSerial:0
    property string mprisNavigationState:""
    readonly property bool mprisLoaded:!!root.nowPlayingRow&&player.source.toString().length>0
    readonly property bool mprisReady:mprisLoaded&&!backend.busy&&!root.playbackTransition
    readonly property bool mprisNext:mprisReady&&(root.pendingQueue.length>0||
        (root.contextIndex>=0&&(root.shuffleMode&&root.shuffleActive?
          root.shuffleRemaining>0||root.repeatMode==="all":
          root.contextIndex+1<root.playbackContext.length||root.playbackContext.length>=root.contextLimit||root.repeatMode==="all")))
    readonly property bool mprisPrevious:mprisReady&&root.playedHistory.length>0
    readonly property bool mprisCanSeek:mprisReady&&player.seekable&&player.duration>0&&!root.rangeEnded
    readonly property string mprisStateJson:JSON.stringify({
        loaded:root.mprisLoaded,epoch:root.mprisTrackEpoch,seekSerial:root.mprisSeekSerial,
        status:player.playbackState===MediaPlayer.PlayingState?"Playing":player.playbackState===MediaPlayer.PausedState?"Paused":"Stopped",
        title:root.mprisLoaded?root.playingTitle:"",artist:root.mprisLoaded?root.playingArtist:"",
        album:root.mprisLoaded?(root.nowPlayingRow.album||""):"",
        durationMs:root.mprisLoaded?Math.max(0,player.duration||Number(root.nowPlayingRow.duration_ms||0)):0,
        positionMs:root.mprisLoaded?Math.max(0,player.position):0,
        canPlay:root.mprisReady,canPause:root.mprisLoaded&&!root.playbackTransition,
        canNext:root.mprisNext,canPrevious:root.mprisPrevious,canSeek:root.mprisCanSeek,
        loop:root.repeatMode==="one"?"Track":root.repeatMode==="all"?"Playlist":"None",
        shuffle:root.shuffleMode,volume:root.masterVolume
    })
    function mprisSeekPosition(value){
        if(!root.mprisCanSeek||!Number.isFinite(Number(value)))return false
        const end=root.rangeStop>0?Math.min(root.rangeStop,player.duration):player.duration
        player.position=Math.max(root.rangeStart,Math.min(Number(value),Math.max(root.rangeStart,end-1)))
        root.mprisSeekSerial++
        return true
    }
    function mprisAction(action,value){
        switch(action){
        case "play":
            if(!root.mprisReady)return false
            if(player.playbackState!==MediaPlayer.PlayingState){
                if(root.rangeEnded)root.playRow(root.nowPlayingRow,false)
                else player.play()
            }
            return true
        case "pause":
            if(!root.mprisLoaded||root.playbackTransition)return false
            if(player.playbackState===MediaPlayer.PlayingState)player.pause()
            return true
        case "stop":
            if(!root.mprisLoaded||root.playbackTransition)return false
            root.rememberCurrentPosition();root.rangeEnded=true;player.stop()
            return true
        case "next":
        case "previous":
            if(action==="next"?!root.mprisNext:!root.mprisPrevious)return false
            // Preserve the transport state even when navigation loads another
            // source. Never play a paused/stopped track just to change it.
            root.mprisNavigationState=player.playbackState===MediaPlayer.PausedState?"Paused":
                player.playbackState===MediaPlayer.StoppedState?"Stopped":"Playing"
            try{root.stepTrack(action==="next"?1:-1)}
            finally{root.mprisNavigationState=""}
            return true
        case "seek":return root.mprisSeekPosition(value)
        case "volume":
            if(!Number.isFinite(Number(value)))return false
            root.masterVolume=Math.max(0,Math.min(1,Number(value)));volumeSave.restart();return true
        case "shuffle":
            if(backend.busy)return false
            root.setShuffle(!!value);return true
        case "loop":
            if(backend.busy)return false
            root.repeatMode=value==="Track"?"one":value==="Playlist"?"all":"off";return true
        }
        return false
    }
    // Only the dedicated private-bus smoke can request a synthetic
    // selection. No automatic playback exists on ordinary startup.
    property bool mprisSmokeLoaded:false
    Timer{
        interval:100;repeat:true
        running:backend.smokeCaptureMode==="mpris-smoke"&&!root.mprisSmokeLoaded
        onTriggered:{
            if(!backend.busy&&root.activeTracks.length>0&&backend.smokeMprisLoadRequested()){
                root.mprisSmokeLoaded=true;root.chooseAndPlay(0)
            }
        }
    }
    property bool playbackTransition:false
    property int pendingResumePosition:-1
    function rememberCurrentPosition(){
        if(backend.rememberPlayback&&!root.playbackTransition&&!root.rangeEnded&&root.pendingResumePosition<0&&root.nowPlayingRow&&player.source.toString().length&&player.position>0&&player.duration>player.position)
            backend.rememberPosition(root.nowPlayingRow.track_id,root.nowPlayingRow.persistent_id||"",Math.floor(player.position))
    }
    function applyResumePosition(){
        if(root.pendingResumePosition>=0&&player.seekable&&player.duration>0){
            const end=root.rangeStop>0?Math.min(root.rangeStop,player.duration):player.duration
            player.position=Math.max(root.rangeStart,Math.min(root.pendingResumePosition,Math.max(root.rangeStart,end-200)))
            root.pendingResumePosition=-1;root.rangePending=false
        }
    }
    function resumeBookmarked(){
        if(!backend.resumeAvailable)return
        const candidate=JSON.parse(backend.resumeCandidate())
        if(!candidate.row)return
        root.resetPlayback()
        if(playRow(candidate.row,false)){
            root.pendingResumePosition=candidate.position;root.applyResumePosition()
        }
    }
    function resetPlayback(){
        root.playbackTransition=true;root.pendingResumePosition=-1;player.stop();player.source="";root.pendingQueue=[];root.playedHistory=[];root.playbackContext=[]
        root.rangePending=false;root.rangeEnded=false
        backend.clearShuffle();root.shuffleActive=false;root.shufflePreview=[];root.shuffleRemaining=0;root.lastShuffleRow=null
        root.contextIndex=-1;root.nowPlayingRow=null;root.playingTrackId="";root.playingTitle="";root.playingArtist="";root.mprisTrackEpoch++;root.playbackTransition=false
    }
    function enqueueSelected(next){
        const rows=root.selectedRows()
        if(!rows.length)return
        root.pendingQueue=next?rows.concat(root.pendingQueue):root.pendingQueue.concat(rows)
    }
    function moveQueue(index,delta){
        const other=index+delta
        if(other<0||other>=root.pendingQueue.length)return
        let rows=root.pendingQueue.slice();let v=rows[index];rows[index]=rows[other];rows[other]=v;root.pendingQueue=rows
    }
    function removeQueue(index){let rows=root.pendingQueue.slice();rows.splice(index,1);root.pendingQueue=rows}
    property int playingIndex: -1
    property string playingTrackId: ""
    property string playingTitle: ""
    property string playingArtist: ""
    property double masterVolume:backend.preferredVolume
    property double trackVolumeFactor:1
    property int rangeStart:0
    property int rangeStop:0
    property bool rangePending:false
    property bool rangeEnded:false
    property bool rangeTest:false
    property bool rangeTestSawStart:false
    property bool playbackTest: false
    property bool queueAutoTest:false
    property int playbackTestPhase: 0
    property int playbackTestTicks: 0
    function endSmoke() {
        if (backend.captureSmoke()) { console.log("ROCKDOCK_QT_CAPTURE_OK"); Qt.quit() }
        else { console.error("Native window capture unavailable"); Qt.exit(3) }
    }
    function isVideoRow(row){return row&&["movies","tv","music-videos","videos"].indexOf(row.media_category)>=0}
    function showPlaybackFailure(row,reason,referenceProblem){
        playbackError.failedTrack=row||null
        playbackError.referenceProblem=!!referenceProblem&&["Local media file unavailable","No local media path","Only local file URIs are supported","Remote or invalid media path refused"].indexOf(reason)>=0
        const explanations={"Local media file unavailable":qsTranslate("WapitituneUI", "Le fichier référencé est introuvable ou inaccessible."),"No local media path":qsTranslate("WapitituneUI", "Ce morceau ne possède pas d’emplacement local."),"Only local file URIs are supported":qsTranslate("WapitituneUI", "L’ancien emplacement doit être associé à un dossier local."),"Remote or invalid media path refused":qsTranslate("WapitituneUI", "Cet emplacement distant ou invalide ne peut pas être ouvert."),"Protected media: playback and opening not supported":qsTranslate("WapitituneUI", "Ce média protégé n’est pas pris en charge.")}
        playbackError.text=explanations[reason]||reason||qsTranslate("WapitituneUI","Le morceau ne peut pas être lu.")
        playbackError.open()
    }
    function playRow(row,recordHistory,checkedUri) {
        if(!row)return false
        const uri=checkedUri===undefined?backend.mediaUri(row.track_id):checkedUri
        if(!uri.length){if(root.playbackTest)backend.smokeLog("Media URI denied: "+backend.status);root.showPlaybackFailure(row,backend.status,true);return false}
        if(recordHistory&&root.nowPlayingRow)root.playedHistory=root.playedHistory.concat([root.nowPlayingRow]).slice(-500)
        const sameSource=player.source.toString()===uri
        root.playbackTransition=true;root.pendingResumePosition=-1
        player.stop()
        root.nowPlayingRow=row
        if(!root.isVideoRow(row)&&videoWindow.opened)videoWindow.close()
        root.playingTrackId=row.track_id
        root.mprisTrackEpoch++
        backend.requestThumbnail(row.track_id)
        root.playingTitle=row.title;root.playingArtist=row.artist
        const opts=JSON.parse(backend.trackInfo(row.track_id))
        root.rangeStart=Math.max(0,Number(opts["Start Time"]||0));root.rangeStop=Math.max(0,Number(opts["Stop Time"]||0))
        root.rangePending=root.rangeStart>0;root.rangeEnded=false
        root.trackVolumeFactor=Math.max(0,Math.min(2,1+Number(opts["Volume Adjustment"]||0)/100))
        player.source=uri
        if(sameSource&&player.seekable&&player.duration>0){player.position=Math.min(root.rangeStart,Math.max(0,player.duration-1));root.rangePending=false}
        root.playbackTransition=false
        if(root.mprisNavigationState==="Paused")player.pause()
        else if(root.mprisNavigationState!=="Stopped")player.play()
        if(root.isVideoRow(row)&&player.hasVideo&&!root.playbackTest)videoWindow.open()
        return true
    }
    function chooseAndPlay(index) {
        if(index<0||index>=root.activeCount)return
        const row=root.virtualTrackScope?root.virtualRowSync(index):root.activeTracks[index]
        if(!row)return
        if(row.media_category==="books"){
            const book=backend.bookUri(row.track_id)
            if(book.length&&!Qt.openUrlExternally(book)){playbackError.text="Aucun lecteur PDF/EPUB disponible.";playbackError.open()}
            else if(!book.length){playbackError.text=root.displayStatus;playbackError.open()}
            return
        }
        // A missing selected file must not destroy the currently playing
        // scope, shuffle state or queue. Resolve first, commit navigation only
        // once a local URI is available.
        const uri=backend.mediaUri(row.track_id)
        if(!uri.length){root.showPlaybackFailure(row,backend.status,true);return}
        const start=root.virtualTrackScope?root.virtualPage(index)*100:(root.artistView?(root.artistDetail.offset||0):-1)
        const scope=JSON.parse(backend.capturePlaybackScope(root.artistView,root.selectedArtistKey,start))
        root.playbackContext=root.virtualTrackScope?root.loadVirtualPage(root.virtualPage(index)).slice():root.activeTracks.slice();root.contextOffset=scope.offset||0;root.contextLimit=scope.limit||100;root.contextIndex=root.virtualTrackScope?index-start:index
        if(root.largeArtist)artistVirtualList.currentIndex=index;else if(root.artistView)root.artistSelectedIndex=index;else songTable.currentIndex=index
        root.playingIndex=index
        backend.clearShuffle();root.shuffleActive=false;root.shufflePreview=[];root.lastShuffleRow=null;root.shuffleRemaining=0
        if(playRow(row,true,uri)&&root.shuffleMode)root.beginShuffleAt(root.contextOffset+root.contextIndex,row)
    }
    function togglePlay() {
        if(player.playbackState===MediaPlayer.PlayingState)player.pause()
        else if(!root.rangeEnded&&root.nowPlayingRow&&player.source.toString().length)player.play()
        else if(root.nowPlayingRow)playRow(root.nowPlayingRow,false)
        else if(root.pendingQueue.length)advancePlayback(false)
        else chooseAndPlay(Math.max(0,root.activeIndex))
    }
    function advancePlayback(automatic) {
        if(root.playbackTransition)return
        if(automatic&&root.repeatMode==="one"&&root.nowPlayingRow){playRow(root.nowPlayingRow,false);return}
        if(root.pendingQueue.length){
            if(playRow(root.pendingQueue[0],true))root.pendingQueue=root.pendingQueue.slice(1)
            return
        }
        if(root.contextIndex<0){if(!root.nowPlayingRow&&root.activeTracks.length)chooseAndPlay(Math.max(0,root.activeIndex));return}
        if(root.shuffleMode&&root.shuffleActive){root.advanceShuffle();return}
        let next=root.contextIndex+1
        if(next>=root.playbackContext.length){
            let newOffset=root.contextOffset+root.contextLimit
            let page=JSON.parse(backend.playbackPage(newOffset));let rows=page.rows||[]
            if(!rows.length&&root.repeatMode==="all"){
                newOffset=0;page=JSON.parse(backend.playbackPage(0));rows=page.rows||[]
            }
            if(!rows.length)return
            // Do not swap the captured page until its first item is actually
            // available; retrying must not skip a page or lose the old index.
            if(playRow(rows[0],true)){root.playbackContext=rows;root.contextOffset=newOffset;root.contextIndex=0}
            return
        }
        if(playRow(root.playbackContext[next],true))root.contextIndex=next
    }
    function stepTrack(delta) {
        if(delta>0){advancePlayback(false);return}
        if(root.playedHistory.length){
            const previous=root.playedHistory[root.playedHistory.length-1];const current=root.nowPlayingRow
            if(playRow(previous,false)){
                root.playedHistory=root.playedHistory.slice(0,-1)
                if(current)root.pendingQueue=[current].concat(root.pendingQueue)
            }
        }else if(root.nowPlayingRow)playRow(root.nowPlayingRow,false)
        else if(root.activeTracks.length)chooseAndPlay(Math.max(0,root.activeIndex))
    }
    Popup{
        id:queuePopup;parent:Overlay.overlay;popupType:Popup.Item;x:Math.max(0,root.width-width-220);y:55;width:Math.min(425,root.width-20);height:Math.min(420,root.height-65)
        modal:false;closePolicy:Popup.CloseOnEscape|Popup.CloseOnPressOutside
        onAboutToShow:if(root.miniPlayer){
            root.miniQueueHeight=root.height
            root.height=Math.max(root.height,Math.min(480,(Screen.desktopAvailableHeight||480)-32))
        }
        onClosed:if(root.miniPlayer&&root.miniQueueHeight>0){root.height=root.miniQueueHeight;root.miniQueueHeight=0}
        ColumnLayout{
            anchors.fill:parent
            RowLayout{Layout.fillWidth:true;Label{text:qsTranslate("WapitituneUI", "À suivre");font.bold:true;font.pixelSize:20;Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Effacer");enabled:root.pendingQueue.length>0;onClicked:root.pendingQueue=[]}}
            Label{Layout.fillWidth:true;elide:Text.ElideRight;text:root.nowPlayingRow?qsTranslate("WapitituneUI", "En lecture : ")+root.nowPlayingRow.title:qsTranslate("WapitituneUI", "Aucune lecture active");font.bold:true}
            Label{visible:root.pendingQueue.length>0;Layout.fillWidth:true;text:qsTranslate("WapitituneUI", "Ajoutés manuellement");font.bold:true;opacity:0.75}
            ListView{
                Layout.fillWidth:true;Layout.fillHeight:false;Layout.preferredHeight:Math.min(135,root.pendingQueue.length*40);Layout.maximumHeight:135;clip:true;model:root.pendingQueue;visible:root.pendingQueue.length>0
                delegate:RowLayout{
                    required property var modelData;required property int index;width:ListView.view.width
                    Label{text:(index+1)+".";Layout.preferredWidth:25}
                    ColumnLayout{Layout.fillWidth:true;spacing:0
                        Label{text:modelData.title;Layout.fillWidth:true;elide:Text.ElideRight}
                        Label{text:modelData.artist;Layout.fillWidth:true;elide:Text.ElideRight;opacity:0.7;font.pixelSize:12}}
                    ToolButton{icon.source:"qrc:/wapititune/icons/up.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:qsTranslate("WapitituneUI", "Monter");enabled:index>0;onClicked:root.moveQueue(index,-1)}
                    ToolButton{icon.source:"qrc:/wapititune/icons/down.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:qsTranslate("WapitituneUI", "Descendre");enabled:index+1<root.pendingQueue.length;onClicked:root.moveQueue(index,1)}
                    ToolButton{icon.source:"qrc:/wapititune/icons/close.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:qsTranslate("WapitituneUI", "Retirer");onClicked:root.removeQueue(index)}
                }
            }
            Label{visible:root.pendingQueue.length===0;text:qsTranslate("WapitituneUI", "Aucun ajout manuel.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{text:root.shuffleActive?qsTranslate("WapitituneUI", "Suite aléatoire · ")+root.shuffleRemaining+qsTranslate("WapitituneUI", " restant(s)"):qsTranslate("WapitituneUI", "Suite de la sélection d’origine");font.bold:true;opacity:0.75;Layout.fillWidth:true}
            ListView{
                id:upcomingList;Layout.fillWidth:true;Layout.fillHeight:true;Layout.minimumHeight:50;clip:true;model:root.shuffleActive?root.shufflePreview:root.contextIndex>=0?root.playbackContext.slice(root.contextIndex+1,root.contextIndex+13):[]
                delegate:RowLayout{
                    required property var modelData;width:ListView.view.width
                    Label{text:"♫";opacity:0.6}
                    ColumnLayout{Layout.fillWidth:true;spacing:0
                        Label{text:modelData.title;Layout.fillWidth:true;elide:Text.ElideRight}
                        Label{text:modelData.artist;Layout.fillWidth:true;elide:Text.ElideRight;opacity:0.7;font.pixelSize:12}}
                    Label{text:root.timeText(modelData.duration_ms)}
                }
                ScrollBar.vertical:ScrollBar{}
            }
            Label{text:root.shuffleActive?qsTranslate("WapitituneUI", "Chaque occurrence de la sélection est jouée une fois par cycle. Les ajouts manuels restent prioritaires."):root.contextIndex<0?qsTranslate("WapitituneUI", "Aucune sélection en cours."):qsTranslate("WapitituneUI", "La lecture suit les pages de cette sélection; l’aperçu est limité aux prochains morceaux chargés.");Layout.fillWidth:true;wrapMode:Text.WordWrap;opacity:0.7}
        }
    }
    AudioOutput { id: audio; volume:Math.min(1,root.masterVolume*root.trackVolumeFactor); muted:root.playbackTest||(backend.smokeCapture.length>0&&["media-categories","mini-player","mpris-smoke","wapitivisual-smoke","wapitivisual-central"].includes(backend.smokeCaptureMode)) }
    Timer {id:volumeSave;interval:500;onTriggered:backend.saveVolume(root.masterVolume)}
    Timer{interval:20000;repeat:true;running:backend.rememberPlayback&&player.playbackState===MediaPlayer.PlayingState;onTriggered:root.rememberCurrentPosition()}
    MediaPlayer {
        id: player
        objectName:"wapitiPlaybackPlayer"
        audioOutput: audio
        videoOutput: mediaVideoOutput
        onHasVideoChanged: if(hasVideo&&root.isVideoRow(root.nowPlayingRow)&&!root.playbackTest)videoWindow.open()
        onErrorOccurred: function(error, errorString) { root.showPlaybackFailure(root.nowPlayingRow,errorString,false) }
        onPlaybackStateChanged:if(playbackState===MediaPlayer.PausedState)root.rememberCurrentPosition()
        onMediaStatusChanged: {
            if ((mediaStatus===MediaPlayer.LoadedMedia||mediaStatus===MediaPlayer.BufferedMedia)&&root.rangePending&&seekable&&duration>0){root.rangePending=false;position=Math.min(root.rangeStart,Math.max(0,duration-1))}
            root.applyResumePosition()
            if(mediaStatus===MediaPlayer.EndOfMedia&&(!root.playbackTest||root.queueAutoTest)&&!root.rangeEnded&&!root.playbackTransition){backend.clearResume();root.advancePlayback(true)}
        }
        onSeekableChanged:{root.applyResumePosition();if(seekable&&root.rangePending&&duration>0){root.rangePending=false;position=Math.min(root.rangeStart,Math.max(0,duration-1))}}
        onDurationChanged:{root.applyResumePosition();if(seekable&&root.rangePending&&duration>0){root.rangePending=false;position=Math.min(root.rangeStart,Math.max(0,duration-1))}}
        onPositionChanged:if((!root.playbackTest||root.rangeTest)&&!root.rangeEnded&&root.rangeStop>0&&position>=root.rangeStop&&playbackState===MediaPlayer.PlayingState){root.rangeEnded=true;pause();backend.clearResume();root.advancePlayback(true)}
    }
    WapitiVisual{
        id:wapitiVisual
        embeddedHost:centralVisualHost;embeddedActive:root.centralView==="visual"&&!root.deviceView&&!root.miniPlayer
        onCloseRequested:root.closeCentralView()
        playing:player.playbackState===MediaPlayer.PlayingState
        paused:player.playbackState===MediaPlayer.PausedState
        trackTitle:root.playingTitle
        trackArtist:root.nowPlayingRow?(root.nowPlayingRow.artist||""):""
        volume:root.masterVolume
        onTogglePlayback:root.togglePlay()
        onNextTrack:root.stepTrack(1)
        onPreviousTrack:root.stepTrack(-1)
        onSetVolume:function(value){root.masterVolume=value;volumeSave.restart()}
    }
    Shortcut{sequence:"Ctrl+T";enabled:!root.miniPlayer;onActivated:root.toggleVisualView()}
    Timer{
        id:visualSmoke;interval:100;repeat:true
        running:backend.smokeCapture.length>0&&["wapitivisual-smoke","wapitivisual-central"].includes(backend.smokeCaptureMode)
        readonly property bool central:backend.smokeCaptureMode==="wapitivisual-central"
        property int phase:0
        property int tries:0
        property int captureStyle:0
        property bool capturing:false
        property real frozenPhase:0
        property real frozenBass:0
        function fail(msg){stop();backend.smokeLog("WapitiVisual smoke: "+msg+" · "+backend.status);Qt.exit(241)}
        onTriggered:{
            if(++tries>240){fail("timeout phase "+phase+" frames="+wapitiVisual.vizFrames);return}
            if(phase===0&&!backend.busy&&root.activeCount>0){
                if(central){root.chooseAndPlay(0);root.toggleVisualView()}else wapitiVisual.show();phase=1
            }else if(phase===1&&wapitiVisual.vizTapAvailable){
                if(central){if(!wapitiVisual.stageInMain||wapitiVisual.visible){fail("not embedded in main pane");return}}else root.chooseAndPlay(0);phase=2
            }else if(phase===2&&player.playbackState===MediaPlayer.PlayingState&&player.position>900){
                if(wapitiVisual.vizFrames<2||wapitiVisual.vizEnergy<.03||wapitiVisual.vizBass<wapitiVisual.vizMid+.08){fail("bass PCM discrimination");return}
                player.pause();phase=21
            }else if(phase===21&&player.playbackState===MediaPlayer.PausedState){
                frozenPhase=wapitiVisual.phase;frozenBass=wapitiVisual.vizBass;phase=3
            }else if(phase===3&&player.playbackState===MediaPlayer.PausedState){
                if(Math.abs(wapitiVisual.phase-frozenPhase)>.001||Math.abs(wapitiVisual.vizBass-frozenBass)>.001){fail("pause not frozen");return}
                if(capturing)return
                if(captureStyle>=4){player.play();phase=4;return}
                wapitiVisual.styleIndex=captureStyle;capturing=true
                const style=captureStyle
                Qt.callLater(function(){(central?centralVisualHost:wapitiVisual.contentItem).grabToImage(function(result){
                    if(!result.saveToFile(backend.smokeCapture+".style"+style+".png")){fail("capture failed");return}
                    captureStyle++;capturing=false
                })})
            }else if(phase===4&&player.position>2900&&player.position<4500){
                if(wapitiVisual.vizMid>wapitiVisual.vizBass+.10&&wapitiVisual.vizMid>.15){phase=5;wapitiVisual.toggleFullscreen()}
            }else if(phase===5&&player.position>5500&&player.position<7000){
                if(wapitiVisual.vizTreble>wapitiVisual.vizMid+.10&&wapitiVisual.vizTreble>.15){phase=6;wapitiVisual.toggleFullscreen();if(central){if(!wapitiVisual.stageInMain){fail("fullscreen did not return to main pane");return}root.closeCentralView()}else wapitiVisual.close()}
            }else if(phase===6){
                if(wapitiVisual.visible||player.playbackState!==MediaPlayer.PlayingState){fail("closing visual stopped playback");return}
                if(central)root.toggleVisualView();else wapitiVisual.show();phase=7
            }else if(phase===7){
                if(!(central?wapitiVisual.stageInMain:wapitiVisual.visible)||player.playbackState!==MediaPlayer.PlayingState){fail("reopening visual stopped playback");return}
                if(central){root.closeCentralView();backend.smokeLog("WAPITIVISUAL_CENTRAL_OK main pane/fullscreen/return, playback uninterrupted")}else wapitiVisual.hide()
                backend.smokeLog("WapitiVisual actual playback: bass/mid/treble distinguished, pause frozen, four captures, hide preserves playback; renderer="+(wapitiVisual.software?"software":"shader/RHI"))
                stop();root.endSmoke()
            }
        }
    }
    Dialog {
        id:videoWindow
        anchors.centerIn:parent
        width:Math.min(root.width-40,850);height:Math.min(root.height-40,620)
        title:root.playingTitle;modal:false;standardButtons:Dialog.Close
        onAboutToShow:root.restoreMini()
        onClosed:if(player.hasVideo)player.pause()
        ColumnLayout {
            anchors.fill:parent
            VideoOutput {id:mediaVideoOutput;Layout.fillWidth:true;Layout.fillHeight:true;fillMode:VideoOutput.PreserveAspectFit}
            RowLayout {
                Layout.fillWidth:true
                Button{text:player.playbackState===MediaPlayer.PlayingState?"Pause":qsTranslate("WapitituneUI", "Lire");onClicked:root.togglePlay()}
                Slider{Layout.fillWidth:true;from:0;to:Math.max(1,player.duration);value:player.position;enabled:player.seekable;onMoved:{player.position=value;root.mprisSeekSerial++}}
                Label{text:root.timeText(player.duration)}
            }
        }
    }
    Dialog {
        id: playbackError
        anchors.centerIn: parent
        modal: true
        title: qsTranslate("WapitituneUI", "Lecture indisponible")
        onAboutToShow:root.restoreMini()
        standardButtons: Dialog.Ok
        property alias text: errorMessage.text
        property var failedTrack:null
        property bool referenceProblem:false
        width:Math.min(490,root.width-30)
        onClosed:{failedTrack=null;referenceProblem=false}
        ColumnLayout{
            width:playbackError.availableWidth;spacing:10
            Label{visible:!!playbackError.failedTrack;Layout.fillWidth:true;wrapMode:Text.WordWrap;font.bold:true;text:playbackError.failedTrack?(playbackError.failedTrack.title||qsTranslate("WapitituneUI", "Morceau inconnu"))+(playbackError.failedTrack.artist?" · "+playbackError.failedTrack.artist:""):""}
            Label{id:errorMessage;Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{visible:playbackError.referenceProblem;Layout.fillWidth:true;wrapMode:Text.WordWrap;opacity:0.8;text:backend.directReadonly?qsTranslate("WapitituneUI", "Vérifiez le disque ou rouvrez l’ITL avec une association de chemins. Aucune référence n’a été modifiée."):qsTranslate("WapitituneUI", "Vérifiez le disque ou associez les anciens emplacements. Aucune référence n’a été modifiée.")}
            RowLayout{Layout.fillWidth:true
                Button{id:playbackFailureLocations;visible:playbackError.referenceProblem;enabled:!backend.busy&&backend.catalog.length>0;Layout.fillWidth:true;text:backend.directReadonly?qsTranslate("WapitituneUI", "Examiner les références…"):qsTranslate("WapitituneUI", "Associer les emplacements…");onClicked:{playbackError.close();Qt.callLater(function(){if(backend.directReadonly)root.openTriage("locations");else root.openLocationReview([])})}}
                Button{id:playbackFailureQueue;visible:!!playbackError.failedTrack&&root.pendingQueue.length>0;text:qsTranslate("WapitituneUI", "Ouvrir À suivre");onClicked:{playbackError.close();queuePopup.open()}}
            }
        }
    }

    LibraryController {
        id: backend
        Component.onCompleted: initialize()
    }
    Connections{target:backend;function onThumbEpochChanged(){if(root.playingTrackId.length)backend.requestThumbnail(root.playingTrackId);if(infoDialog.opened&&root.infoIds.length===1)backend.requestThumbnail(root.infoIds[0])}}
    Timer{interval:60;repeat:true;running:backend.thumbsPending;onTriggered:backend.pollThumbnails()}
    Timer{interval:80;repeat:true;running:backend.playlistSummaryPending;onTriggered:backend.pollPlaylistSummary()}
    Timer { interval: 80; repeat: true; running: backend.busy; onTriggered: backend.poll() }
    // Non-authoritative live import view. The previous library and its
    // playback queue are never rebound to a partially constructed master.
    Dialog {
        id: liveImport
        objectName:"liveImportPreview"
        popupType: Popup.Item
        title:qsTranslate("WapitituneUI", "Importation en cours")
        anchors.centerIn:parent
        width:Math.min(root.width-32,780)
        height:Math.min(root.height-44,620)
        modal:true
        closePolicy:Popup.NoAutoClose
        property string kind:"tracks"
        property string groupKey:""
        property string secondary:""
        property int rowCount:0
        property string playingId:""
        property string playingTitle:""
        property var windows:({})
        property var art:backend.importPreviewArt.length?JSON.parse(backend.importPreviewArt):({})
        property bool cancelling:false
        function normalize(r){return {rid:String(r.id),pid:String(r.persistent_id||""),label:String(r.title||"Inconnu"),artist:String(r.artist||""),album:String(r.album||""),isGroup:!!r.group,groupKey:String(r.key||""),secondary:String(r.secondary||""),groupCount:String(r.count||"")}}
        function rowAt(i){const rows=windows[String(Math.floor(i/100))];return rows?rows[i%100]||null:null}
        function navigate(k,key,sub,off){
            kind=k;groupKey=key||"";secondary=sub||"";windows={};rowCount=0
            previewList.currentIndex=-1;previewList.positionViewAtBeginning()
            backend.previewImportPage(kind,groupKey,secondary,0);sync()
        }
        function sync(){
            const value=backend.importPreviewRows.length?JSON.parse(backend.importPreviewRows):({})
            rowCount=Number(value.count||0)
            // Discovery order remains stable while verified batches arrive.
            // Invalidate bounded windows, not the global viewport position.
            windows={"0":(value.rows||[]).map(normalize)}
            importWindowTimer.restart()
        }
        function prefetch(){
            if(!opened||!rowCount)return
            const first=Math.floor(Math.max(0,previewList.contentY-previewList.originY)/54),last=Math.min(rowCount-1,first+Math.ceil(previewList.height/54)+2)
            const lo=Math.max(0,Math.floor(first/100)-1),hi=Math.min(Math.floor((rowCount-1)/100),Math.floor(last/100)+1)
            let next={};for(let p=lo;p<=hi;p++)next[String(p)]=windows[String(p)]||(JSON.parse(backend.previewImportWindow(p*100)).rows||[]).map(normalize)
            windows=next
        }
        Timer{id:importWindowTimer;interval:12;onTriggered:liveImport.prefetch()}
        function playTrack(id,title){
            if(cancelling)return
            const uri=backend.previewImportUri(id)
            if(!uri.length)return
            player.pause()
            previewPlayer.stop()
            playingId=id;playingTitle=title
            previewPlayer.source=uri;previewPlayer.play()
        }
        onOpened:{
            cancelling=false;playingId="";playingTitle=""
            navigate("tracks","","",0);sync()
        }
        onClosed:{
            previewPlayer.stop();previewPlayer.source=""
            playingId="";playingTitle="";windows={};rowCount=0
        }
        Connections{
            target:backend
            function onImportPreviewActiveChanged(){
                if(backend.importPreviewActive)Qt.callLater(function(){if(backend.importPreviewActive)liveImport.open()})
                else liveImport.close()
            }
            function onImportPreviewRowsChanged(){if(liveImport.opened)liveImport.sync()}
        }
        AudioOutput{id:previewAudio;volume:root.masterVolume;muted:root.playbackTest||backend.smokeCaptureMode==="progressive-import"}
        MediaPlayer{id:previewPlayer;audioOutput:previewAudio}
        ColumnLayout{
            anchors.fill:parent;spacing:8
            Label{text:backend.importPreviewPresentation;Layout.fillWidth:true;wrapMode:Text.WordWrap;font.bold:true}
            Label{text:root.displayStatus;Layout.fillWidth:true;wrapMode:Text.WordWrap}
            Label{text:qsTranslate("WapitituneUI", "Écoute facultative des sources déjà reconnues. Rien n’est ajouté définitivement avant la validation finale.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            RowLayout{
                Layout.fillWidth:true
                Button{text:qsTranslate("WapitituneUI", "Morceaux");highlighted:liveImport.kind==="tracks";onClicked:liveImport.navigate("tracks","","",0)}
                Button{text:qsTranslate("WapitituneUI", "Artistes");highlighted:liveImport.kind==="artists"||liveImport.kind==="artist-tracks";onClicked:liveImport.navigate("artists","","",0)}
                Button{text:qsTranslate("WapitituneUI", "Albums");highlighted:liveImport.kind==="albums"||liveImport.kind==="album-tracks";onClicked:liveImport.navigate("albums","","",0)}
                Item{Layout.fillWidth:true}
                Label{text:backend.importPreviewTotal+qsTranslate("WapitituneUI", " reconnu(s)")}
            }
            Label{
                visible:liveImport.kind==="artist-tracks"||liveImport.kind==="album-tracks"
                text:liveImport.groupKey.length?liveImport.groupKey:"Inconnu";Layout.fillWidth:true;elide:Text.ElideRight
            }
            ListView{
                id:previewList
                objectName:"liveImportRows"
                Layout.fillWidth:true;Layout.fillHeight:true;clip:true;cacheBuffer:0
                model:liveImport.rowCount
                onContentYChanged:importWindowTimer.restart();onHeightChanged:importWindowTimer.restart()
                ScrollBar.vertical:ScrollBar{}
                delegate:ItemDelegate{
                    id:previewRow
                    required property int index
                    readonly property var row:liveImport.rowAt(index)||({})
                    readonly property string rid:row.rid||""
                    readonly property string pid:row.pid||""
                    readonly property string label:row.label||""
                    readonly property string artist:row.artist||""
                    readonly property string album:row.album||""
                    readonly property bool isGroup:!!row.isGroup
                    readonly property string groupKey:row.groupKey||""
                    readonly property string secondary:row.secondary||""
                    readonly property string groupCount:row.groupCount||""
                    enabled:rid.length>0
                    width:ListView.view.width;height:54
                    highlighted:previewList.currentIndex===index
                    property bool inViewport:y+height>previewList.contentY&&y<previewList.contentY+previewList.height
                    Timer{
                        interval:450;repeat:true;running:liveImport.opened&&previewRow.rid.length>0&&previewRow.inViewport&&liveImport.art[previewRow.rid]===undefined
                        triggeredOnStart:true
                        onTriggered:backend.previewImportArtwork(previewRow.rid)
                    }
                    contentItem:RowLayout{
                        spacing:8
                        Rectangle{
                            Layout.preferredWidth:44;Layout.preferredHeight:44;radius:4;color:"#303640"
                            Label{anchors.centerIn:parent;text:"♪";visible:!previewImage.source.toString().length}
                            Image{id:previewImage;anchors.fill:parent;source:liveImport.art[previewRow.rid]||"";fillMode:Image.PreserveAspectCrop;cache:false}
                        }
                        ColumnLayout{
                            Layout.fillWidth:true;spacing:1
                            Label{text:previewRow.label;Layout.fillWidth:true;elide:Text.ElideRight;font.bold:true}
                            Label{text:previewRow.isGroup?(previewRow.artist+"  ·  "+previewRow.groupCount+qsTranslate("WapitituneUI", " morceau(x)")):(previewRow.artist+"  ·  "+previewRow.album);Layout.fillWidth:true;elide:Text.ElideRight;font.pixelSize:11}
                        }
                        Label{text:previewRow.isGroup?"›":liveImport.playingId===previewRow.rid?"♫":"▶"}
                    }
                    onClicked:{
                        previewList.currentIndex=index
                        if(isGroup)liveImport.navigate(liveImport.kind==="artists"?"artist-tracks":"album-tracks",groupKey,secondary,0)
                        else liveImport.playTrack(rid,label)
                    }
                }
                Label{anchors.centerIn:parent;visible:liveImport.rowCount===0;text:qsTranslate("WapitituneUI", "Les premiers morceaux apparaîtront dès leur reconnaissance.");wrapMode:Text.WordWrap;width:parent.width-24;horizontalAlignment:Text.AlignHCenter}
            }
            RowLayout{
                Layout.fillWidth:true
                Label{text:liveImport.rowCount+qsTranslate("WapitituneUI", " résultat(s)")}
                Item{Layout.fillWidth:true}
                Button{text:previewPlayer.playbackState===MediaPlayer.PlayingState?"Pause":"Reprendre";enabled:previewPlayer.source.toString().length>0&&!liveImport.cancelling;onClicked:if(previewPlayer.playbackState===MediaPlayer.PlayingState)previewPlayer.pause();else previewPlayer.play()}
                Button{text:qsTranslate("WapitituneUI", "Arrêter");enabled:previewPlayer.source.toString().length>0;onClicked:{previewPlayer.stop();previewPlayer.source="";liveImport.playingId="";liveImport.playingTitle=""}}
            }
            RowLayout{
                Layout.fillWidth:true
                Label{text:liveImport.playingTitle.length?qsTranslate("WapitituneUI", "Écoute : ")+liveImport.playingTitle:qsTranslate("WapitituneUI", "Aucune écoute lancée");Layout.fillWidth:true;elide:Text.ElideRight}
                Button{text:backend.importPreviewCommitted?qsTranslate("WapitituneUI", "Enregistrée"):liveImport.cancelling?qsTranslate("WapitituneUI", "Annulation…"):qsTranslate("WapitituneUI", "Annuler l’importation");enabled:!liveImport.cancelling&&!backend.importPreviewCommitted;onClicked:{liveImport.cancelling=true;previewPlayer.stop();previewPlayer.source="";backend.cancel()}}
            }
        }
    }

    Timer{
        id:progressiveImportSmoke
        interval:40;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="progressive-import"
        property int phase:0
        property int ticks:0
        property double started:0
        property string previousCatalog:""
        property var scenario:({})
        onTriggered:{
            if(++ticks>1000){stop();Qt.exit(254);return}
            if(phase===0){
                if(backend.busy||!backend.catalog.length)return
                previousCatalog=backend.catalog;scenario=JSON.parse(backend.smokeFolderChoice())
                started=backend.smokeMonotonicMs()
                backend.createItlFromFolder(scenario.source,scenario.dest);phase=1
            }else if(phase===1){
                if(!backend.busy){backend.smokeLog("Progressive preview finished before visible row");Qt.exit(253);return}
                if(!liveImport.opened||liveImport.rowCount===0)return
                const first=liveImport.rowAt(0)
                if(first.isGroup||!first.pid.length||!backend.previewImportUri(first.rid).length){Qt.exit(252);return}
                backend.smokeLog("PROGRESSIVE_FIRST_ROW_MS "+(backend.smokeMonotonicMs()-started))
                liveImport.playTrack(first.rid,first.label);liveImport.navigate("albums","","",0);phase=2
            }else if(phase===2){
                if(!backend.busy){Qt.exit(251);return}
                if(liveImport.rowCount===0||!liveImport.rowAt(0).isGroup)return
                if(!previewPlayer.source.toString().length||previewPlayer.playbackState!==MediaPlayer.PlayingState)return
                const id=liveImport.rowAt(0).rid
                backend.previewImportArtwork(id)
                if(liveImport.art[id]===undefined)return
                if(!liveImport.art[id].length){Qt.exit(250);return}
                backend.smokeLog("PROGRESSIVE_ALBUM_ART_PLAYING_MS "+(backend.smokeMonotonicMs()-started))
                if(scenario.continuous){liveImport.navigate("tracks","","",0);phase=4;return}
                if(scenario.cancel){liveImport.cancelling=true;previewPlayer.stop();previewPlayer.source="";backend.cancel()}
                phase=3
            }else if(phase===4){
                if(!backend.busy){Qt.exit(251);return}
                if(liveImport.rowCount<140)return
                previewList.positionViewAtIndex(139,ListView.Contain);importWindowTimer.restart();phase=5
            }else if(phase===5){
                if(!backend.busy){Qt.exit(251);return}
                const row=liveImport.rowAt(139);if(!row)return
                if(!row.pid.length||row.isGroup||Object.keys(liveImport.windows).length>5||!backend.previewImportUri(row.rid).length){Qt.exit(252);return}
                backend.smokeLog("PROGRESSIVE_CONTINUOUS_OK row139, previous explicit playback retained")
                liveImport.cancelling=true;previewPlayer.stop();previewPlayer.source="";backend.cancel();phase=3
            }else if(phase===3&&!backend.busy){
                if(backend.importPreviewActive||liveImport.opened||previewPlayer.source.toString().length){Qt.exit(249);return}
                if(scenario.cancel&&backend.catalog!==previousCatalog){Qt.exit(248);return}
                if(!scenario.cancel&&(!backend.directReadonly||backend.catalog===previousCatalog)){Qt.exit(247);return}
                backend.smokeLog("PROGRESSIVE_DONE_MS "+(backend.smokeMonotonicMs()-started))
                stop();root.endSmoke()
            }
        }
    }
    Timer { id: debounce; interval: 120; repeat: false; onTriggered: if(root.libraryContentActive)backend.search(searchBox.text) }
    Timer{
        id:customItlSmoke;interval:200;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="itl-custom-empty"
        property int phase:0
        property int attempts:0
        property var scenario:({})
        onTriggered:{
            if(++attempts>150){stop();Qt.exit(250);return}
            if(phase===0){
                if(!libraryChooser.opened)return
                scenario=JSON.parse(backend.smokeFolderChoice())
                libraryChooser.close();backend.createCustomEmptyItl(scenario.directory);phase=1
            }else if(phase===1&&!backend.busy){
                if(!root.initialOwnedEmpty){backend.smokeLog("Custom empty state: "+backend.status);Qt.exit(251);return}
                backend.createItlFromFolder(scenario.source,"");phase=2
            }else if(phase===2&&!backend.busy){
                if(!backend.directReadonly||root.trackRows.length!==scenario.expected){backend.smokeLog("Custom fill state: "+backend.status);Qt.exit(252);return}
                stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:itlCreateSmoke;interval:200;repeat:true
        running:backend.smokeCapture.length>0&&(backend.smokeCaptureMode==="itl-create"||backend.smokeCaptureMode==="itl-oobe-default")
        property int phase:0
        property int attempts:0
        property var scenario:({})
        onTriggered:{
            if(++attempts>150){stop();Qt.exit(246);return}
            if(phase===0){
                if(backend.smokeCaptureMode==="itl-oobe-default"){
                    if(backend.busy||!root.initialOwnedEmpty)return
                }else{
                    if(!libraryChooser.opened)return
                    if(backend.catalog.length||root.recentLibraryRows.length){Qt.exit(247);return}
                    libraryChooser.close()
                }
                scenario=JSON.parse(backend.smokeFolderChoice())
                root.chosenSource=scenario.source;experimentalItlWarning.open();phase=1
            }else if(phase===1&&experimentalItlWarning.opened){
                if(scenario.useDefault===true&&experimentalItlWarning.defaultLocation.path!==scenario.dest){Qt.exit(249);return}
                experimentalItlWarning.close();phase=2;backend.createItlFromFolder(scenario.source,scenario.useDefault===true?"":scenario.dest)
            }else if(phase===2&&!backend.busy){
                if(!backend.directReadonly||root.trackRows.length!==scenario.expected){backend.smokeLog("ITL create status: "+backend.status);Qt.exit(248);return}
                stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:firstNativeImportSmoke;interval:100;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="itl-first-managed"
        property int phase:0
        property int attempts:0
        property var scenario:({})
        onTriggered:{
            if(++attempts>500){backend.smokeLog("First import timeout: "+backend.status);stop();Qt.exit(231);return}
            const dialog=experimentalItlWarning
            if(phase===0){
                if(backend.busy||!root.initialOwnedEmpty)return
                scenario=JSON.parse(backend.smokeFolderChoice())
                root.chosenSource=scenario.source;dialog.open();phase=1
            }else if(phase===1&&dialog.opened){
                if(!dialog.canCopy||dialog.destination!==scenario.dest||backend.copyMode!==scenario.initialCopy){Qt.exit(232);return}
                if(scenario.action==="cancel"){
                    dialog.copyChoice=true
                    dialog.mediaParent=scenario.source;dialog.mediaName="Nested"
                    dialog.submit()
                    if(!dialog.preflightError.length||firstImportConfirm.opened||backend.busy){Qt.exit(233);return}
                    dialog.mediaParent=scenario.parent;dialog.mediaName=scenario.name
                    rememberFirstMode.checked=true;dialog.submit();phase=2
                }else{
                    dialog.copyChoice=scenario.action==="copy"
                    dialog.mediaParent=scenario.parent;dialog.mediaName=scenario.name
                    rememberFirstMode.checked=scenario.remember
                    dialog.submit();phase=3
                }
            }else if(phase===2&&firstImportConfirm.opened){
                firstImportConfirm.reject();dialog.reject()
                if(backend.busy||!root.initialOwnedEmpty||backend.copyMode!==scenario.initialCopy){Qt.exit(234);return}
                stop();root.endSmoke()
            }else if(phase===3&&firstImportConfirm.opened){
                firstImportConfirm.accept();phase=4
            }else if(phase===4&&!backend.busy){
                if(!backend.nativeEditable||root.trackRows.length!==scenario.expected||backend.copyMode!==(scenario.remember?scenario.action==="copy":scenario.initialCopy)){
                    backend.smokeLog("First import failed: "+backend.status);Qt.exit(235);return
                }
                stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:libraryChooserSmoke;interval:200;repeat:true
        running:backend.smokeCapture.length>0&&(backend.smokeCaptureMode==="library-chooser"||backend.smokeCaptureMode==="library-switch"||backend.smokeCaptureMode==="library-cancel")
        onTriggered:{
            if(backend.busy)return
            if(root.librarySmokePhase===0){
                if(!libraryChooser.opened)return
                if(backend.catalog.length||root.recentLibraryRows.length!==2){Qt.exit(92);return}
                if(backend.smokeCaptureMode==="library-chooser"){stop();root.endSmoke();return}
                if(backend.smokeCaptureMode==="library-cancel"){
                    root.librarySmokePhase=10
                    libraryChooser.reject();return
                }
                const first=recentLibraryList.itemAtIndex(0)
                if(!first){Qt.exit(93);return}
                const p=first.mapToItem(null,30,25)
                root.librarySmokePhase=1
                if(!backend.smokeClick(p.x,p.y,0)){Qt.exit(94);return}
            }else if(root.librarySmokePhase===10){
                if(!backend.catalog.length||backend.libraryName!=="Second sample"||libraryChooser.opened){Qt.exit(226);return}
                stop();root.endSmoke()
            }else if(root.librarySmokePhase===1){
                if(!backend.catalog.length||backend.libraryName!=="Second sample"||libraryChooser.opened){Qt.exit(95);return}
                root.librarySmokePhase=2
                backend.createEmptyCatalog(backend.smokeEmptyPath(),"Third sample")
            }else if(root.librarySmokePhase===2){
                if(backend.libraryName!=="Third sample"||root.recentLibraryRows.length!==3||root.trackRows.length!==0){Qt.exit(96);return}
                root.librarySmokePhase=3;backend.exportXml(backend.smokeExportPath())
            }else if(root.librarySmokePhase===3){
                if(!backend.status.toLowerCase().includes("xml")){Qt.exit(97);return}
                root.librarySmokePhase=4;libraryChooser.open()
            }else if(root.librarySmokePhase===4&&libraryChooser.opened){stop();root.endSmoke()}
        }
    }
    Timer{
        id:managedAppendSmoke;interval:250;repeat:true
        onTriggered:{
            if(root.appendSmokePhase===0&&appendConfirm.opened){
                if(!root.appendCopy||!root.appendMediaParent.length){console.error("Managed preferences not selected");Qt.exit(175);return}
                if(backend.smokeCaptureMode==="append-managed-options"){stop();root.endSmoke();return}
                const button=appendConfirm.standardButton(Dialog.Ok),p=button.mapToItem(null,button.width/2,button.height/2);
                root.appendSmokePhase=1
                if(!backend.smokeClick(p.x,p.y,0)){Qt.exit(176);return}
            }else if(root.appendSmokePhase===1&&!backend.busy&&appendReportDialog.opened){
                const r=root.appendSummary
                if(r.mode!=="copy-organized"||r.added!==1||r.unchanged!==1||!r.batch||r.copied_bytes<=0||root.trackRows.length!==2){console.error("Managed report",JSON.stringify(r));Qt.exit(177);return}
                stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:menuLossSmoke;interval:500;repeat:true
        property int checks:0
        onTriggered:{
            root.updateGlobalMenu()
            if(!root.menuHostAvailable){
                if(root.nativeMenuReady||!root.localMenuVisible){Qt.exit(249);return}
                stop();console.log("ROCKDOCK_MENU_LOSS_OK");root.endSmoke()
            }else if(++checks>24){stop();Qt.exit(248)}
        }
    }
    Timer{
        id:recommendationSmoke;interval:150;repeat:true
        property int attempts:0
        onTriggered:{
            if(++attempts>100){stop();Qt.exit(245);return}
            if(backend.busy)return
            const r=root.recommendations
            if(!r.items||r.items.length<2){stop();console.error("Recommendation preview failed",backend.status);Qt.exit(244);return}
            if(r.source!=="local"||r.items[0].id!==root.recommendationSeed){stop();Qt.exit(243);return}
            if(backend.smokeCaptureMode==="recommendation-create"){
                recommendationName.text="Mix fictif"
                if(!backend.createRecommendationPlaylist(recommendationName.text)){stop();Qt.exit(242);return}
                recommendationDialog.close()
                if(!backend.selectedPlaylist||backend.heading!=="Mix fictif"){stop();Qt.exit(241);return}
            }
            stop();root.endSmoke()
        }
    }
    Timer{
        id:directRecommendationSmoke;interval:150;repeat:true
        property int attempts:0
        property int readyTicks:0
        onTriggered:{
            if(++attempts>100){stop();Qt.exit(239);return}
            if(backend.smokeCaptureMode==="recommendation-menu"){stop();root.endSmoke();return}
            if(backend.busy)return
            if(!backend.selectedPlaylist||!root.currentRecommendation||root.trackRows.length<2){stop();Qt.exit(238);return}
            if(root.currentRecommendation.source!==(backend.smokeCaptureMode==="recommendation-direct-cache"?"cache":"local")||root.currentRecommendation.limit!==25){stop();Qt.exit(237);return}
            if(backend.playlistSummaryPending||(++readyTicks<5)|| (backend.thumbsPending&&readyTicks<20))return
            stop();root.endSmoke()
        }
    }
    Timer{
        id:idleElkSmoke;interval:450;repeat:false
        onTriggered:{
            if(!idleElk.visible||idleElk.width<50||idleElk.height<25||Math.abs(idleElk.x+idleElk.width/2-idleElkContainer.width/2)>1||idleElkContainer.width<200){Qt.exit(236);return}
            root.endSmoke()
        }
    }
    Timer{
        id:folderChoiceSmoke;interval:350;repeat:true
        property int phase:0
        property var scenario:({})
        onTriggered:{
            if(phase===0){
                if(importSourceField.text!==scenario.child||!useBrowsedFolder.visible){stop();Qt.exit(235);return}
                if(backend.smokeCaptureMode==="folder-source-selection"){stop();root.endSmoke();return}
                useBrowsedFolder.clicked()
                if(importSourceField.text!==scenario.parent||!backend.validImportFolder(importSourceField.text)){stop();Qt.exit(234);return}
                const selected=importSourceField.text
                folderImportOptions.close();phase=1;backend.importFolder(selected,scenario.dest)
            }else if(!backend.busy){
                if(backend.catalog!==scenario.dest||root.trackRows.length!==scenario.expected){stop();Qt.exit(233);return}
                stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:miniPlayerSmoke;interval:120;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="mini-player"
        property int phase:0
        property int tries:0
        property int originalWidth:0
        property int originalHeight:0
        property string source:""
        property string queue:""
        property real volume:0
        property real positionBefore:0
        function fail(message){backend.smokeLog("Mini-player smoke: "+message);stop();Qt.exit(236)}
        function sameTransport(){return player.source.toString()===source&&JSON.stringify(root.pendingQueue)===queue&&root.masterVolume===volume&&root.nowPlayingRow!==null}
        onTriggered:{
            if(++tries>120){fail("timeout "+phase+" "+backend.status);return}
            if(phase===0){
                if(backend.busy||root.activeTracks.length<2)return
                originalWidth=root.width;originalHeight=root.height
                preferences.open();phase=1
            }else if(phase===1&&preferences.visible){
                root.enterMini()
                if(root.miniPlayer||root.miniTransition){fail("modal was concealed");return}
                preferences.close()
                root.playbackTest=true;root.chooseAndPlay(0)
                root.pendingQueue=[root.activeTracks[1],root.activeTracks[0]]
                source=player.source.toString();queue=JSON.stringify(root.pendingQueue);volume=root.masterVolume;phase=2
            }else if(phase===2&&player.playbackState===MediaPlayer.PlayingState&&player.position>100){
                positionBefore=player.position
                const cover=nowPlayingCoverClick.mapToItem(null,nowPlayingCoverClick.width/2,nowPlayingCoverClick.height/2)
                if(!nowPlayingCoverClick.visible||!backend.smokeClick(cover.x,cover.y,0)){fail("cover click");return}
                phase=3
            }else if(phase===3){
                if(!root.miniPlayer||!compactBody.visible||libraryBody.visible||searchBox.visible||chromeHeader.visible||chromeFooter.visible||!miniReturn.visible||miniReturn.width<32||miniReturn.contentItem.width<18||!miniPrevious.visible||!miniPlay.visible||!miniNext.visible||root.height>=originalHeight||root.width>=originalWidth||!sameTransport()||player.playbackState!==MediaPlayer.PlayingState||player.position<positionBefore){fail("playing artwork-only transition");return}
                miniNext.clicked();phase=4
            }else if(phase===4&&root.nowPlayingRow&&player.source.toString()!==source){
                miniPrevious.clicked();phase=41
            }else if(phase===41&&sameTransport()&&player.playbackState===MediaPlayer.PlayingState){
                miniPlay.clicked();phase=5
            }else if(phase===5&&player.playbackState===MediaPlayer.PausedState){
                positionBefore=player.position
                if(!backend.captureSmoke()){fail("compact capture");return}
                root.menuPreference="hidden"
                if(!backend.smokeKey(Qt.Key_M,3,"M")){fail("restore shortcut delivery");return}
                phase=6
            }else if(phase===6){
                if(root.miniPlayer||!libraryBody.visible||!searchBox.visible||root.width!==originalWidth||root.height!==originalHeight||!sameTransport()||player.playbackState!==MediaPlayer.PausedState||Math.abs(player.position-positionBefore)>60){fail("paused restore");return}
                root.enterMini();phase=7
            }else if(phase===7){
                if(!root.miniPlayer||!sameTransport()||player.playbackState!==MediaPlayer.PausedState){fail("paused compact");return}
                miniReturn.clicked();phase=8
            }else if(phase===8){
                if(root.miniPlayer||root.width!==originalWidth||root.height!==originalHeight||!sameTransport()){fail("restore chrome");return}
                root.showMaximized();phase=9
            }else if(phase===9&&root.windowMaximized){
                root.enterMini();phase=10
            }else if(phase===10&&!root.miniTransition&&root.miniPlayer){
                if(!sameTransport()){fail("maximized compact");return}
                miniReturn.clicked();phase=11
            }else if(phase===11&&root.windowMaximized&&!root.miniPlayer){
                if(!sameTransport()||player.playbackState!==MediaPlayer.PausedState){fail("maximized restore");return}
                backend.smokeLog("Artwork mini-player, previous/next, playing/paused, queue preservation, modal block, hidden menu shortcut and maximized restore verified")
                stop();Qt.quit()
            }
        }
    }
    Timer{
        id:windowChromeSmoke;interval:350;repeat:true
        property int phase:0
        property int retries:0
        onTriggered:{
            if(++retries>35){stop();Qt.exit(232);return}
            if(phase===0){
                if(root.windowCornerRadius!==8||!(root.flags&Qt.FramelessWindowHint)||!topWindowGrip.visible||!bottomWindowGrip.visible||!bodyLeftGrip.visible||!bodyRightGrip.visible){stop();Qt.exit(231);return}
                const spacer=transportSpacerLeft.width>8?transportSpacerLeft:transportSpacerRight
                const point=spacer.mapToItem(null,spacer.width/2,spacer.height/2)
                if(spacer.width<=8||!backend.smokeClick(point.x,point.y,0)||root.smokeTransportDrags!==1){stop();Qt.exit(230);return}
                const control=windowMaximize.mapToItem(null,windowMaximize.width/2,windowMaximize.height/2)
                if(!backend.smokeClick(control.x,control.y,0)||root.smokeTransportDrags!==1){stop();Qt.exit(229);return}
                phase=1
            }else if(phase===1){
                if(!root.windowMaximized)return
                if(root.windowCornerRadius!==0||topWindowGrip.visible||bottomWindowGrip.visible){stop();Qt.exit(228);return}
                windowMaximize.clicked();phase=2
            }else if(phase===2){
                if(root.windowMaximized||!root.windowResizeEnabled)return
                root.width=900;root.height=600;phase=3
            }else if(phase===3){
                // A requested Wayland resize is asynchronous. Force a real
                // frame capture/polish before testing window-local hit delivery.
                if(root.width!==900||root.height!==600)return
                if(!backend.captureSmoke()){stop();Qt.exit(226);return}
                phase=4
            }else{
                const closeX=windowClose.mapToItem(transportBar,windowClose.width,0).x
                const bottom=chromeFooter.mapToItem(root.contentItem,0,chromeFooter.height)
                const center=transportPlay.y+transportPlay.height/2
                const aligned=[transportPrevious,transportNext,transportVolume,windowMinimize,windowMaximize,windowClose].every(item=>Math.abs(item.y+item.height/2-center)<2)
                if(root.windowCornerRadius!==8||!aligned||bottom.y>root.height||chromeFooter.height<38){stop();Qt.exit(253);return}
                if(windowClose.contentItem.width<20||windowMaximize.contentItem.width<20||!topWindowGrip.visible||!bottomWindowGrip.visible){stop();Qt.exit(227);return}
                if(closeX>transportBar.width+0.75)backend.smokeLog("Window-coordinate diagnostic: Qt mapped close edge "+closeX+" versus width "+transportBar.width+"; verifying actual local hit instead")
                // Do not infer correctness from a stale mapToItem result.
                // The expected right-edge hit uses the known local toolbar
                // margin and the fixed button width, not the item's position.
                // Test-mode close intercept below records the real delivered
                // click; the separate pixel checker validates the rendered X.
                const x=root.width-6-windowClose.width/2
                const y=transportBar.height/2
                if(!backend.smokeClick(x,y,0)||root.smokeCloseClicks!==1||root.smokeTransportDrags!==1){
                    backend.smokeLog("Window-local close hit failed at "+x+","+y+" mapped edge "+closeX)
                    stop();backend.captureSmoke();Qt.exit(227);return
                }
                backend.smokeLog("Window-local close hit and compact resize verified")
                stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:externalDropSmoke;interval:150;repeat:true
        property int attempts:0
        onTriggered:{
            if(++attempts>120){stop();Qt.exit(225);return}
            if(backend.busy)return
            const r=backend.appendReport.length?JSON.parse(backend.appendReport):({})
            if(r.added!==3||root.trackRows.length!==4){stop();Qt.exit(224);return}
            stop();root.endSmoke()
        }
    }
    Timer{
        id:playlistArtworkPrefetchSmoke;interval:140;repeat:true
        running:backend.smokeCaptureMode==="playlist-artwork-prefetch"&&backend.smokeCapture.length>0
        property int phase:0;property int tries:0;property int jumps:0
        function fail(reason){backend.smokeLog("Playlist cover prefetch: "+reason);stop();Qt.exit(192)}
        function loadedViewport(){
            const first=Math.max(0,Math.floor(Math.max(0,songTable.contentY-songTable.originY)/54)),last=Math.min(songTable.count-1,first+Math.floor(songTable.height/54)-1)
            if(last<=first)return false
            for(let i=first;i<=last;i++){let row=root.virtualRow(i);if(!row||!String(root.albumThumbs[row.track_id]||"").startsWith("data:image/"))return false}
            return true
        }
        onTriggered:{
            if(++tries>240){fail("timeout "+phase+" keys "+Object.keys(root.albumThumbs).length);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){let p=root.playlistRows.find(v=>v.name==="Artwork prefetch fixture");if(!p)return;root.openPlaylist(Number(p.ordinal),p.name);root.choosePlaylistPresentation("playlist");phase=1}
            else if(phase===1&&songTable.count===220&&root.playlistArtworkMode){songTable.positionViewAtIndex(100,ListView.Beginning);phase=2}
            else if(phase===2){songTable.positionViewAtIndex([205,0,160,40,180][jumps],ListView.Beginning);if(++jumps===5)phase=3}
            else if(phase===3&&loadedViewport()){if(root.playingTrackId.length){fail("playback occurred");return}songTable.positionViewAtIndex(0,ListView.Beginning);phase=4}
            else if(phase===4&&loadedViewport()){if(root.playingTrackId.length||Object.keys(root.albumThumbs).length>256){fail("playback or cache bound");return}backend.smokeLog("WAPITITUNE_PLAYLIST_COVER_PREFETCH_OK");stop();root.endSmoke()}
        }
    }
    Timer{
        id:metadataWorkflowSmoke;interval:180;repeat:true
        running:backend.smokeCapture.length>0&&["metadata-release-picker","metadata-artwork-owned","metadata-artwork-reopen","metadata-artwork-readonly","metadata-layout-small"].includes(backend.smokeCaptureMode)
        property int phase:0;property int tries:0;property string trackKey:"";property var before:({})
        function fail(reason){backend.smokeLog("Metadata workflow: "+reason+" "+backend.status);stop();Qt.exit(191)}
        function footerOK(){let a=infoApplyButton.mapToItem(infoFooter,0,0),b=infoCancelButton.mapToItem(infoFooter,0,0);return a.y>=0&&b.y>=0&&a.y+infoApplyButton.height<=infoFooter.height&&b.y+infoCancelButton.height<=infoFooter.height&&a.x+infoApplyButton.width<=infoFooter.width&&b.x+infoCancelButton.width<=a.x&&Math.abs(a.y-b.y)<1&&Math.abs(infoApplyButton.height-infoCancelButton.height)<1&&infoApplyButton.mapToGlobal(0,0).y+infoApplyButton.height<=root.y+root.height-2}
        onTriggered:{
            if(++tries>160){fail("timeout phase "+phase);return}
            if(backend.busy||!backend.catalog.length||!root.trackRows.length)return
            let mode=backend.smokeCaptureMode
            if(phase===0){
                root.width=mode==="metadata-layout-small"?900:1360;root.height=mode==="metadata-layout-small"?600:780
                root.selectTracks(0,"single");root.openTrackInfo();trackKey=String(root.infoIds[0]);before=JSON.parse(backend.trackInfo(trackKey));phase=1
            }else if(phase===1&&infoDialog.opened){
                if(mode==="metadata-release-picker"){
                    if(!metadataSearchButton.enabled){fail("lookup button");return}
                    metadataSearchButton.clicked();phase=2;return
                }
                infoTabs.currentIndex=1;phase=6
            }else if(phase===2&&metadataSearchDialog.opened){
                if(Object.keys(root.infoPatch).length!==0||metadataSearchDialog.choices.length!==0){fail("unsolicited draft");return}
                metadataSearchConfirm.clicked();phase=3
            }else if(phase===3&&metadataSearchDialog.choices.length===2){
                if(metadataSearchDialog.selected!==-1||Object.keys(root.infoPatch).length!==0){fail("unreviewed changes");return}
                metadataSearchDialog.selected=1;phase=4
            }else if(phase===4){
                if(!backend.captureSmoke()){fail("edition capture");return}
                prepareMetadataButton.clicked();phase=5
            }else if(phase===5&&!metadataSearchDialog.opened){
                if(root.infoPatch.Album!=="Remaster edition"||root.infoPatch.Year!==2001||root.infoPatch["Track Number"]!==4||JSON.parse(backend.trackInfo(trackKey)).Album!==before.Album){fail("release draft or saved before OK");return}
                infoApplyButton.clicked();phase=9
            }else if(phase===9&&!infoDialog.opened){
                const raw=JSON.parse(backend.trackInfo(trackKey));if(raw.Album!=="Remaster edition"||raw["Track Number"]!==4||raw.Name!=="Fictional recording"){fail("approved metadata not saved");return}
                backend.smokeLog("WAPITITUNE_METADATA_EDITION_REVIEW_OK");stop();Qt.quit()
            }else if(phase===6){
                if(!footerOK()){fail("footer alignment");return}
                if(mode==="metadata-artwork-readonly"){
                    if(backend.nativeEditable||addCoverButton.enabled||backend.setCover(trackKey,backend.smokeCoverPath())){fail("historical artwork mutation admitted");return}
                }else if(mode==="metadata-artwork-owned"){
                    if(!backend.nativeEditable||!addCoverButton.enabled||!backend.setCover(trackKey,backend.smokeCoverPath())){fail("owned artwork refused");return}
                    root.coverData=backend.coverUri(trackKey);if(!root.coverData.startsWith("data:image/png;base64,")){fail("missing local cover");return}
                }else if(mode==="metadata-artwork-reopen"){
                    if(!backend.nativeEditable||!root.coverData.startsWith("data:image/png;base64,")){fail("cover did not survive ITL reopen");return}
                    if(!backend.removeCover(trackKey)||backend.coverUri(trackKey)!==""||!backend.restoreCoverDefault(trackKey)){fail("remove/restore");return}
                    root.coverData=backend.coverUri(trackKey)
                }else if(mode==="metadata-layout-small"){
                    if(!addCoverButton.enabled||!backend.setCover(trackKey,backend.smokeCoverPath())){fail("local artwork refused");return}
                    root.coverData=backend.coverUri(trackKey)
                }
                phase=7
            }else if(phase===7){
                if(!footerOK()){fail("footer realigned incorrectly");return}
                backend.smokeLog("WAPITITUNE_METADATA_FOOTER_ARTWORK_OK "+mode);stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:nativeBatchMetadataSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&(backend.smokeCaptureMode==="native-batch-metadata"||backend.smokeCaptureMode==="native-batch-metadata-readonly")
        property int phase:0;property int attempts:0;property string pid:""
        property bool readonlyMode:backend.smokeCaptureMode==="native-batch-metadata-readonly"
        function fail(reason){backend.smokeLog("Native batch metadata: "+reason+" "+backend.status);stop();Qt.exit(190)}
        onTriggered:{
            if(++attempts>200){fail("timeout phase "+phase);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){
                const p=root.playlistRows.find(v=>v.name==="Fictional managed PID repeats");if(!p)return
                if(backend.nativeEditable===readonlyMode){fail("ownership gate");return}
                pid=p.persistent_id;root.openPlaylist(Number(p.ordinal),p.name);phase=1
            }else if(phase===1&&root.trackRows.length===3){
                if(root.trackRows[0].track_id!==root.trackRows[2].track_id||root.trackRows[0].track_id===root.trackRows[1].track_id){fail("occurrence order");return}
                root.selectDisplayed();root.openTrackInfo();phase=2
            }else if(phase===2&&infoDialog.opened){
                if(root.infoIds.length!==2||!root.isMixed("Name")||root.isMixed("Artist")===readonlyMode||!root.isMixed("Album")||!root.isMixed("Rating")||Object.keys(root.infoPatch).length){fail("mixed unique selection");return}
                if(infoNameLine.clearButton.visible||infoGroupingLine.clearButton.visible||infoArtistLine.clearButton.visible===readonlyMode){fail("nullable field clear gate");return}
                if(readonlyMode){
                    if(backend.editTrackInfo(JSON.stringify(root.infoIds),'{"Genre":"forbidden"}')||backend.busy){fail("historical edit admitted");return}
                    stop();root.endSmoke();return
                }
                infoArtistLine.clearButton.clicked()
                if(Object.keys(root.infoPatch).length!==1||!root.infoPatch.hasOwnProperty("Artist")||root.infoPatch.Artist!==null||root.isMixed("Artist")){fail("explicit mixed clear draft");return}
                infoCancelButton.clicked();phase=3
            }else if(phase===3&&!infoDialog.opened){
                root.selectDisplayed();root.openTrackInfo();phase=4
            }else if(phase===4&&infoDialog.opened){
                if(Object.keys(root.infoPatch).length!==0||!root.isMixed("Name")){fail("cancelled draft retained");return}
                infoArtistLine.clearButton.clicked()
                if(!root.infoPatch.hasOwnProperty("Artist")||root.infoPatch.Artist!==null||root.isMixed("Artist")){fail("explicit mixed clear");return}
                root.setInfoValue("Genre","batchgenre");root.setInfoValue("Comments","verified batch")
                if(!backend.captureSmoke()){fail("capture");return}
                infoApplyButton.clicked();phase=5
            }else if(phase===5&&!infoDialog.opened){
                const p=root.playlistRows.find(v=>v.persistent_id===pid)
                if(!p||!backend.selectedPlaylist||Number(p.ordinal)!==backend.selectedOrdinal||root.trackRows.length!==3||root.trackRows[0].track_id!==root.trackRows[2].track_id){fail("playlist view not restored");return}
                for(const id of root.infoIds){const raw=JSON.parse(backend.trackInfo(id));if(raw.Genre!=="batchgenre"||raw.Comments!=="verified batch"||raw.Artist!==undefined){fail("field commit");return}}
                backend.smokeLog("WAPITITUNE_NATIVE_BATCH_CONTEXT_OK");stop();Qt.quit()
            }
        }
    }
    Timer{
        id:fileTextSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&["flac-file-text","mp3-file-text"].includes(backend.smokeCaptureMode)
        property int phase:0
        property int tries:0
        property var scenario:({})
        property string originalName:""
        property string originalGenre:""
        property string token:""
        function fail(msg){stop();backend.smokeLog("File text UI: "+msg+" · "+backend.status);Qt.exit(239)}
        function fill(index,value){
            const item=fileTextFields.itemAt(index)
            if(!item){fail("missing field");return}
            if(!item.fieldCheck.checked)item.fieldCheck.click()
            item.fieldInput.text=value;item.fieldInput.textEdited()
        }
        onTriggered:{
            if(++tries>320){fail("timeout "+phase);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){
                if(root.trackRows.length!==1)return
                scenario=JSON.parse(backend.smokeFolderChoice());root.selectTracks(0,"single");root.openTrackInfo();phase=1
            }else if(phase===1&&infoDialog.opened){
                originalName=String(root.infoData.Name||"");originalGenre=String(root.infoData.Genre||"")
                if(scenario.kind!=="local"&&scenario.kind!=="profile-refused"){
                    if(fileTextOriginalButton.enabled||root.fileTextEligible){fail("forbidden file advertised");return}
                    backend.previewFileText(String(root.infoIds[0]),'{"Name":"Forbidden"}',backend.catalog)
                    if(backend.busy||!root.fileTextResult.error||fileTextDialog.opened){fail("forbidden preview admitted");return}
                    stop();root.endSmoke();return
                }
                if(!fileTextOriginalButton.enabled||!root.fileTextEligible){fail("local file blocked");return}
                fileTextOriginalButton.clicked();phase=2
            }else if(phase===2&&fileTextDialog.opened){
                if(fileTextPreview.enabled||fileTextApply.enabled){fail("opt-in not required");return}
                fill(0,"Fictional new title")
                if(!fileTextPreview.enabled||fileTextDialog.proposal.Name!=="Fictional new title"||Object.keys(fileTextDialog.proposal).length!==1){fail("field opt-in");return}
                fileTextPreview.clicked();phase=3
            }else if(phase===3){
                const r=root.fileTextPlan
                if(scenario.kind==="profile-refused"){
                    if(r.token||!root.fileTextResult.error||fileTextApply.enabled){fail("unsupported physical profile accepted");return}
                    stop();root.endSmoke();return
                }
                if(scenario.format&&r.format!==scenario.format){fail("reviewed wrong format");return}
                if(!r.token||r.fields.Name.previous!==originalName||r.fields.Name.proposed!=="Fictional new title"||!r.backup||fileTextApply.enabled){fail("preview mismatch or confirmation");return}
                token=r.token
                backend.applyFileText(fileTextDialog.trackId,JSON.stringify(fileTextDialog.proposal),fileTextDialog.sourceCatalog,token,false)
                if(backend.busy||fileTextApply.enabled){fail("unconfirmed write");return}
                fill(0,"Changed after preview")
                if(fileTextApply.enabled||root.fileTextPlan.token){fail("stale field proposal not invalidated");return}
                backend.applyFileText(fileTextDialog.trackId,JSON.stringify(fileTextDialog.proposal),fileTextDialog.sourceCatalog,token,true)
                if(backend.busy||!root.fileTextResult.error){fail("stale token admitted");return}
                const catalog=fileTextDialog.sourceCatalog
                fileTextDialog.sourceCatalog="not-current.sqlite"
                if(fileTextPreview.enabled||fileTextApply.enabled){fail("changed catalogue admitted");return}
                fileTextDialog.sourceCatalog=catalog;fileTextCancel.clicked();phase=4
            }else if(phase===4&&!fileTextDialog.opened){
                if(String(root.infoData.Name)!==originalName||Object.keys(root.infoPatch).length){fail("cancel altered catalogue draft");return}
                fileTextOriginalButton.clicked();phase=5
            }else if(phase===5&&fileTextDialog.opened){
                fill(0,"Fictional new title");fileTextPreview.clicked();phase=6
            }else if(phase===6){
                if(!root.fileTextPlan.token){fail("second review");return}
                fileTextConfirm.click()
                if(!fileTextApply.enabled){fail("valid review confirmation");return}
                fileTextCancel.clicked();phase=7
            }else if(phase===7&&!fileTextDialog.opened){
                fileTextOriginalButton.clicked();phase=8
            }else if(phase===8&&fileTextDialog.opened){
                fill(0,"Fictional new title");fill(4,"Blues")
                fileTextPreview.clicked();phase=9
            }else if(phase===9){
                if(!root.fileTextPlan.token||root.fileTextPlan.fields.Genre.previous!==originalGenre||root.fileTextPlan.fields.Genre.proposed!=="Blues"||fileTextApply.enabled){fail("final review");return}
                fileTextConfirm.click()
                if(!fileTextApply.enabled||!backend.captureSmoke()){fail("final confirmation capture");return}
                fileTextApply.clicked();phase=10
            }else if(phase===10){
                const r=root.fileTextResult
                if(r.changed!==true||r.catalog_untouched!==true||r.audio_payload_verified!==true||r.unrelated_tag_payloads_verified!==true||!r.backup){fail("verified result");return}
                const raw=JSON.parse(backend.trackInfo(String(root.infoIds[0])))
                if(raw.Name!==originalName||String(raw.Genre||"")!==originalGenre||root.infoData.Name!==originalName||Object.keys(root.infoPatch).length){fail("catalogue changed");return}
                backend.smokeLog("Physical file text UI: explicit opt-in, stale/cancel guards, original backup, catalogue unchanged")
                stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:nativeUndoSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="native-itl-undo"
        property int phase:0
        property int tries:0
        property var scenario:({})
        property string token:""
        property string catalogBefore:""
        property string playbackBefore:""
        function fail(msg){stop();backend.smokeLog("Native undo smoke: "+msg+" · "+backend.status);Qt.exit(237)}
        onTriggered:{
            if(++tries>350){fail("timeout "+phase);return}
            if(phase===0){
                if(backend.busy||!backend.catalog.length)return
                scenario=JSON.parse(backend.smokeFolderChoice())
                catalogBefore=backend.catalog;playbackBefore=player.source.toString()
                if(scenario.playlist){const p=root.playlistRows.find(x=>x.name===scenario.playlist);if(!p){fail("playlist not found");return}root.openPlaylist(Number(p.ordinal),p.name)}
                nativeUndoAction.trigger();phase=1
            }else if(phase===1&&!backend.busy&&nativeUndoDialog.opened){
                if(scenario.action==="blocked"){
                    if(!root.nativeUndoResult.error||root.nativeUndoReview.review_token||nativeUndoApply.enabled||backend.catalog!==catalogBefore){fail("unavailable undo not blocked");return}
                    stop();root.endSmoke();return
                }
                const r=root.nativeUndoReview
                if(!r.review_token||r.sha256!==scenario.current||r.previous_sha256!==scenario.previous||!r.media_unchanged||nativeUndoApply.enabled||r.action!==scenario.edit){fail("preview mismatch");return}
                token=r.review_token
                backend.applyNativeUndo(token,false)
                if(backend.busy||nativeUndoApply.enabled){fail("unconfirmed apply");return}
                if(scenario.action==="cancel"){
                    nativeUndoCancel.clicked()
                    if(backend.catalog!==catalogBefore||player.source.toString()!==playbackBefore){fail("cancel changed view");return}
                    stop();root.endSmoke();return
                }
                if(scenario.action==="stale"){
                    backend.applyNativeUndo("invalid-review-token",true);phase=2;return
                }
                nativeUndoConfirm.checked=true
                if(!nativeUndoApply.enabled||!backend.captureSmoke()){fail("confirmation unavailable");return}
                nativeUndoApply.clicked();phase=3
            }else if(phase===2&&!backend.busy){
                if(!root.nativeUndoResult.error||root.nativeUndoReview.review_token||backend.catalog!==catalogBefore||nativeUndoApply.enabled){fail("stale token not blocked");return}
                stop();root.endSmoke();return
            }else if(phase===3&&!backend.busy){
                const r=root.nativeUndoResult
                if(r.sha256!==scenario.previous||r.undone_sha256!==scenario.current||r.media_unchanged!==true||r.undo_available!==false||root.nativeUndoReview.review_token||nativeUndoApply.enabled){fail("restored revision mismatch");return}
                if(scenario.playlist&&(!backend.selectedPlaylist||root.trackRows.length!==3||root.trackRows[0].track_id!==root.trackRows[2].track_id||root.trackRows[0].track_id===root.trackRows[1].track_id)){fail("duplicate playlist context not restored");return}
                stop();root.endSmoke()
            }
        }
    }
    Timer{
        interval:150;repeat:true;running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="siwc-browser"
        property int phase:0;property int ticks:0
        function fail(s){stop();backend.smokeLog("SIWC browser smoke: "+s);Qt.exit(246)}
        onTriggered:{
            if(++ticks>180){fail("timeout");return}if(backend.busy||!backend.catalog.length)return
            if(phase===0){if(!backend.aiHelpSmokeAllowed()||backend.aiOptIn||!JSON.parse(backend.siwcStart(-1,false,true)).error){fail("default gate");return}backend.saveAiOptIn(true);siwcAccount.open();phase=1}
            else if(phase===1&&siwcAccount.opened){if(!preferences.opened||!preferences.modal||root.centralView==="ai-account"||!JSON.parse(backend.siwcStart(-1,false,false)).error||!siwcContinue.enabled){fail("explicit gate or preferences popup");return}siwcContinue.clicked();if(!siwcAccount.smokeValid||!siwcAccount.accountState.pending||siwcAccount.accountState.has_session){fail("real browser URL and listener");return}phase=2}
            else if(phase===2){backend.siwcCancel();siwcAccount.refresh();if(siwcAccount.accountState.pending||siwcAccount.accountState.has_session||siwcAccount.accountState.account.connected){fail("cancel gate");return}phase=3}
            else if(phase===3){siwcPlan.checked=true;siwcContinue.clicked();if(!siwcAccount.smokeValid||!siwcAccount.accountState.pending||siwcAccount.accountState.has_session){fail("plan scope gate");return}backend.siwcCancel();siwcAccount.close();phase=4}
            else if(phase===4){if(!JSON.parse(backend.siwcLoadModels(true)).error||!JSON.parse(backend.siwcPropose("fictional","fake","[]",true)).error||!JSON.parse(backend.siwcDiscover("fictional","fake","[]",false,true)).error||!JSON.parse(backend.siwcCatalogueSend(true)).error){fail("unverified plan denial");return}aiHelpButton.clicked();phase=5}
            else if(phase===5&&siwcPlaylist.opened){
                if(root.centralView!=="ai-chat"||!siwcPlaylist.visible||libraryMediaPane.visible||siwcLoad.enabled||siwcSend.enabled||siwcCatalogueSend.enabled||siwcCreate.enabled){fail("unverified prompt UI or central routing");return}
                root.openAiPreferences();phase=55
            }else if(phase===55&&preferences.opened){
                if(!preferences.modal||prefsTabs.currentIndex!==4||root.centralView!=="ai-chat"||!siwcPlaylist.visible){fail("preferences overlay must preserve chat");return}
                preferences.close();phase=56
            }else if(phase===56&&!preferences.opened){
                if(root.centralView!=="ai-chat"||!siwcPlaylist.opened){fail("chat should remain after settings");return}
                if(JSON.parse(backend.smokeFolderChoice()||"{}").preview===true&&backend.aiHelpSmokeAllowed()){
                    root.width=1100;root.height=820;siwcPlaylist.conversation=[{role:"user",content:"Propose-moi une liste pour un jam de blues."},{role:"assistant",content:"On peut partir sur un shuffle dynamique, quelques slow blues et des standards à huit mesures. Tu veux une vingtaine de morceaux ou davantage ?"},{role:"user",content:"Une vingtaine, avec des solos de guitare."},{role:"assistant",content:"D’accord. Je privilégierais le blues électrique et des titres qui laissent de la place à l’improvisation. Écris /playlist quand tu veux préparer la liste."}]
                    phase=6
                }else if(JSON.parse(backend.smokeFolderChoice()||"{}").review===true&&backend.aiHelpSmokeAllowed()){
                    phase=60
                }else phase=7
            }else if(phase===6){
                if(chatMessages.count!==4||!siwcPrompt.visible||!backend.captureSmoke()){fail("central bubble screenshot");return}
                phase=7
            }else if((phase===60||phase===61)&&!siwcReviewDialog.visible&&backend.aiHelpSmokeAllowed()){
                // Only the marked synthetic three-track ITL may simulate an authorised UI.
                // Use the real local review/apply methods, not a fabricated playlist write.
                const ids=JSON.parse(backend.smokeFolderChoice()).ids||[]
                if(ids.length!==3){fail("synthetic review rows unavailable");return}
                const e=JSON.parse(backend.aiHelpExport(JSON.stringify(ids)))
                if(e.error){fail("synthetic export: "+e.error);return}
                const v=JSON.parse(backend.aiHelpReview(JSON.stringify({session:e.session,name:"Confirmation synthétique",tracks:[e.tracks[2].id,e.tracks[0].id]})))
                if(v.error){fail("synthetic review: "+v.error);return}
                siwcPlaylist.review=v;siwcPlaylist.authorized=true;siwcReviewDialog.open()
                if(!siwcReviewDialog.modal||!siwcCreate.enabled||root.centralView!=="ai-chat"||root.playlistRows.some(p=>p.name===v.name)){fail("modal must not create without approval");return}
                if(phase===60){siwcReviewDialog.close();siwcPlaylist.clearProposal();phase=61}
                else{siwcCreate.clicked();phase=62}
            }else if(phase===62&&!backend.busy){
                if(!root.playlistRows.some(p=>p.name==="Confirmation synthétique")){fail("modal confirm did not create list");return}
                backend.smokeLog("SIWC_PLAYLIST_MODAL_PASS");phase=7
            }else if(phase===7){
                siwcPlaylist.close();backend.saveAiOptIn(false);if(!JSON.parse(backend.siwcStart(-1,false,true)).error){fail("revocation gate");return}
                backend.smokeLog("SIWC_BROWSER_LOCAL_ONLY_PASS");stop();if(JSON.parse(backend.smokeFolderChoice()||"{}").preview===true)Qt.quit();else root.endSmoke()
            }
        }
    }
    Timer{
        interval:150;repeat:true;running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="remote-assistant"
        property int phase:0;property int ticks:0;property int prior:0;property int receiptTicks:0
        property string scenario:"normal"
        function fail(s){stop();backend.smokeLog("Remote assistant smoke: "+s);Qt.exit(247)}
        onTriggered:{
            if(++ticks>400){fail("timeout "+phase);return}if(backend.busy||!backend.catalog.length)return
            if(phase===0){scenario=JSON.parse(backend.smokeFolderChoice()||"{}").remote||"normal";if(!backend.aiHelpSmokeAllowed()||backend.aiOptIn!==!(scenario==="normal"||scenario==="queue"||scenario==="queue-live")||JSON.parse(backend.remotePoll()).active||!JSON.parse(backend.remoteEnable(false)).error){fail("default/restart gate");return}if(scenario==="normal"||scenario==="queue"||scenario==="queue-live"){if(!JSON.parse(backend.remoteEnable(true)).error){fail("default gate");return}backend.saveAiOptIn(true)}if(!backend.nativeEditable){if(!JSON.parse(backend.remoteEnable(true)).error){fail("historical gate");return}backend.smokeLog("REMOTE_HISTORICAL_DENIED");stop();root.endSmoke();return}prior=root.playlistRows.length;if(scenario==="queue-resume"){root.refreshRemoteDrafts();if(root.remoteDrafts.length!==2){fail("persistent queue");return}remoteInbox.open();phase=20}else{remoteControl.open();phase=1}}
            else if(phase===1&&remoteControl.opened){remoteConsent.checked=true;if(!remoteEnableButton.enabled){fail("activation");return}if(scenario==="queue"||scenario==="queue-live")remoteDeferredEnableButton.clicked();else remoteEnableButton.clicked();if(!root.remoteLease.active){fail("listener");return}remoteControl.close();backend.smokeLog("REMOTE_LEASE_READY");phase=2}
            else if(phase===2&&(scenario==="queue"||scenario==="queue-live")){root.refreshRemoteDrafts();if(root.remoteDrafts.length===2){if(root.playlistRows.length!==prior||root.remoteLease.status!=="queued"){fail("staged only");return}backend.smokeLog("REMOTE_QUEUE_STAGED");if(scenario==="queue-live"){remoteInbox.open();phase=20}else{stop();root.close()}}}
            else if(phase===20&&remoteInbox.opened){if(root.centralView!=="ai-inbox"||libraryMediaPane.visible){fail("inbox main pane");return}remoteInbox.selectedId=root.remoteDrafts[0].id;if(!JSON.parse(backend.remoteQueueApprove(remoteInbox.selectedId,false)).error){fail("local approval gate");return}inboxConfirm.checked=true;inboxApprove.clicked();phase=21}
            else if(phase===21&&!backend.busy){root.refreshRemoteDrafts();if(root.remoteDrafts.length===1&&root.playlistRows.length===prior+1){remoteInbox.selectedId=root.remoteDrafts[0].id;inboxConfirm.checked=true;inboxApprove.clicked();phase=22}}
            else if(phase===22&&!backend.busy){root.refreshRemoteDrafts();if(root.remoteDrafts.length===0&&root.playlistRows.length===prior+2){if(scenario==="queue-live"){const v=JSON.parse(backend.remotePoll());if(!v.active||!v.deferred){fail("active hook not preserved");return}backend.smokeLog("REMOTE_QUEUE_LIVE_APPROVED")}else backend.smokeLog("REMOTE_QUEUE_APPROVED");stop();root.endSmoke()}}
            else if(phase===2&&scenario==="switch"){if(!backend.aiBridgeSmokeSwitch(false)){fail("switch fixture");return}phase=3}
            else if(phase===3&&scenario==="switch"&&!backend.busy){if(JSON.parse(backend.remotePoll()).active||backend.nativeEditable){fail("switch revocation");return}backend.smokeLog("REMOTE_SWITCH_REVOKED");stop();root.endSmoke()}
            else if(phase===2&&scenario==="close"){backend.smokeLog("REMOTE_CLOSE_REVOKED");stop();root.close()}
            else if(phase===2&&scenario==="revoke"&&root.remoteLease.status==="reviewed"){remoteControl.open();phase=4}
            else if(phase===4&&remoteControl.opened){remoteRevokeButton.clicked();if(JSON.parse(backend.remotePoll()).active){fail("revoke");return}backend.smokeLog("REMOTE_REVIEW_REVOKED");stop();root.endSmoke()}
            else if(phase===2&&scenario==="stale"&&root.remoteLease.status==="verification_required"){if(++receiptTicks>20){backend.remoteStop();root.remoteLease=({active:false});backend.smokeLog("REMOTE_STALE_REFUSED");stop();root.endSmoke()}}
            else if(phase===2&&scenario==="normal"&&root.playlistRows.length===prior+2&&root.remoteLease.status==="created") {if(++receiptTicks>20){backend.remoteStop();root.remoteLease=({active:false});backend.smokeLog("REMOTE_TWO_PROMPTS_CREATED");stop();root.endSmoke()}}
        }
    }
    Timer{
        id:aiCatalogSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="ai-catalog-bridge"
        property int phase:0
        property int ticks:0
        property int prior:0
        function fail(s){stop();backend.smokeLog("Catalogue assistant smoke: "+s+" / "+aiHelpDialog.journal);Qt.exit(210)}
        onTriggered:{
            if(++ticks>300){fail("timeout "+phase);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){
                if(!backend.aiHelpSmokeAllowed()){fail("fixture guard");return}
                root.browse("music","Morceaux");root.applySelection([]);prior=root.playlistRows.length;aiHelpDialog.open();phase=1
            }else if(phase===1&&aiHelpDialog.opened){
                if(backend.aiOptIn||aiCatalogMode.checked||aiBridgeStart.enabled||!JSON.parse(backend.aiBridgeStartCatalog(true)).error){fail("default denied");return}
                backend.saveAiOptIn(true);backend.aiHelpEnable(true)
                if(aiCatalogMode.checked||!JSON.parse(backend.aiBridgeStartCatalog(false)).error||!JSON.parse(backend.aiBridgeStartPrompt("fictional",true,"[]",false)).error||!JSON.parse(backend.aiBridgeStartPrompt(" ",true,"[]",true)).error){fail("explicit catalogue gate");return}
                aiCatalogMode.checked=true;aiHelpDialog.clearSession();aiPrompt.text="Find three diagnostic catalogue songs";aiSend.clicked()
                if(!aiHelpDialog.bridgeDirectory.length||aiExport.text.length){fail("authorization or automatic export");return}
                backend.smokeLog("CATALOG_BRIDGE_READY");phase=2
            }else if(phase===2&&aiHelpDialog.review.tracks){
                if(aiCreate.enabled||aiConfirm.checked||root.playlistRows.length!==prior||aiHelpDialog.review.tracks.length!==3){fail("pending-only");return}
                backend.smokeLog("CATALOG_BRIDGE_REVIEW_PENDING");phase=3
            }else if(phase===3){
                if(!aiConfirm.enabled||!aiHelpDialog.review.tracks||root.playlistRows.length!==prior){fail("review state");return}
                aiConfirm.checked=true;if(!aiCreate.enabled){fail("confirmation");return}
                aiCreate.clicked();phase=4
            }else if(phase===4){
                if(root.playlistRows.length!==prior+1||backend.heading!=="Synthetic catalogue assistant"||root.trackRows.length!==3||root.trackRows[0].track_id!==root.trackRows[2].track_id||root.trackRows[0].track_id===root.trackRows[1].track_id||JSON.parse(backend.aiBridgePoll()).active){fail("order/revocation");return}
                aiClose.clicked();backend.smokeLog("CATALOG_BRIDGE_GUI_CONFIRMED");stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:aiBridgeSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="ai-help-bridge"
        property int phase:0
        property int ticks:0
        property int prior:0
        property var expected:[]
        property string oldCatalog:""
        function fail(s){stop();backend.smokeLog("Local assistant smoke: "+s+" / "+aiHelpDialog.journal);Qt.exit(209)}
        function prepare(){
            root.selectDisplayed();backend.saveAiOptIn(true);backend.aiHelpEnable(true);aiPrompt.text="Prepare the fictional C A C playlist";aiSend.clicked()
            return aiHelpDialog.bridgeDirectory.length>0
        }
        onTriggered:{
            if(++ticks>300){fail("timeout "+phase);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){
                if(!backend.aiHelpSmokeAllowed()){fail("fixture guard");return}
                root.browse("music","Morceaux");oldCatalog=backend.catalog;phase=1
            }else if(phase===1&&root.trackRows.length===3){
                prior=root.playlistRows.length;root.selectDisplayed();expected=root.selectedRows().map(r=>String(r.track_id))
                aiHelpDialog.open();phase=2
            }else if(phase===2&&aiHelpDialog.opened){
                if(aiBridgeStart.enabled||!JSON.parse(backend.aiBridgeStart()).error){fail("disabled gate");return}
                if(!prepare()){fail("first authorize");return}
                backend.smokeLog("LOCAL_BRIDGE_READY_1");phase=3
            }else if(phase===3&&aiHelpDialog.review.tracks){
                if(aiCreate.enabled||aiConfirm.checked||root.playlistRows.length!==prior){fail("automatic write");return}
                if(!backend.saveAiOptIn(false)){fail("disable preference");return}
                if(backend.aiOptIn||aiHelpDialog.bridgeDirectory.length||backend.aiHelpApply(true)){fail("revoke gate");return}
                backend.smokeLog("LOCAL_BRIDGE_REVOKED_1");phase=4
            }else if(phase===4){
                if(!prepare()){fail("second authorize");return}
                backend.smokeLog("LOCAL_BRIDGE_READY_2");phase=5
            }else if(phase===5&&aiHelpDialog.review.tracks){
                if(aiCreate.enabled||root.playlistRows.length!==prior||!backend.aiBridgeSmokeSwitch(false)){fail("switch gate");return}
                phase=6
            }else if(phase===6&&backend.catalog!==oldCatalog){
                if(JSON.parse(backend.aiBridgePoll()).active||backend.aiHelpApply(true)){fail("stale library");return}
                aiClose.clicked();backend.smokeLog("LOCAL_BRIDGE_SWITCH_REVOKED");if(!backend.aiBridgeSmokeSwitch(true)){fail("restore fixture");return}
                phase=7
            }else if(phase===7&&backend.catalog===oldCatalog&&!aiHelpDialog.opened){
                root.browse("music","Morceaux");aiHelpDialog.open();phase=8
            }else if(phase===8&&aiHelpDialog.opened&&root.trackRows.length===3){
                if(!prepare()){fail("third authorize");return}
                backend.smokeLog("LOCAL_BRIDGE_READY_3");phase=9
            }else if(phase===9&&aiHelpDialog.review.tracks){
                if(aiCreate.enabled||aiConfirm.checked||root.playlistRows.length!==prior){fail("third no automatic write");return}
                if(!backend.nativeEditable){
                    if(aiConfirm.enabled||backend.aiHelpApply(true)){fail("historical gate");return}
                    aiClose.clicked();stop();root.endSmoke();return
                }
                aiConfirm.checked=true;if(!aiCreate.enabled){fail("confirmation");return}
                aiCreate.clicked();phase=10
            }else if(phase===10){
                if(root.playlistRows.length!==prior+1||backend.heading!=="Synthetic local assistant"||JSON.stringify(root.trackRows.map(r=>String(r.track_id)))!==JSON.stringify([expected[2],expected[0],expected[2]])||JSON.parse(backend.aiBridgePoll()).active||backend.aiHelpApply(true)){fail("commit/order/replay");return}
                aiClose.clicked();backend.smokeLog("LOCAL_BRIDGE_GUI_CONFIRMED");stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:aiHelpSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="ai-help"
        property int phase:0
        property int ticks:0
        property int prior:0
        property var expected:[]
        function fail(s){stop();backend.smokeLog("AI help smoke: "+s+" central="+root.centralView+" fixture="+aiHelpDialog.opened+" prefs="+preferences.opened+" allowed="+backend.aiHelpSmokeAllowed());Qt.exit(208)}
        onTriggered:{
            if(++ticks>200){fail("timeout "+phase);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){
                if(!backend.aiHelpSmokeAllowed()){fail("fixture guard");return}
                root.browse("music","Morceaux");phase=1
            }else if(phase===1&&root.trackRows.length===3){
                root.selectDisplayed();expected=root.selectedRows().map(r=>String(r.track_id))
                prior=root.playlistRows.length
                if(expected.length!==3){fail("selection");return}
                aiHelpDialog.open();phase=2
            }else if(phase===2&&aiHelpDialog.opened){
                const persisted=JSON.parse(backend.smokeFolderChoice()||"{}").persisted===true
                if(backend.aiOptIn!==persisted||JSON.parse(backend.aiBridgePoll()).active||!JSON.parse(backend.aiBridgeStartPrompt("fictional",true,"[]",false)).error||(!persisted&&(aiPrepare.enabled||!JSON.parse(backend.aiHelpExport(JSON.stringify(expected))).error))){fail("opt-in or persistence");return}
                if(!persisted){aiHelpDialog.openPreferences();phase=21}
                else phase=23
            }else if(phase===21&&preferences.opened&&prefsTabs.currentIndex===4){
                if(prefAiOptIn.checked||backend.aiOptIn){fail("default preference");return}
                prefAiOptIn.click()
                if(!backend.aiOptIn||!prefAiOptIn.checked||JSON.parse(backend.aiBridgePoll()).active){fail("preference falsely authorized");return}
                preferences.close();phase=22
            }else if(phase===22&&!preferences.opened&&!aiHelpDialog.opened){
                aiHelpDialog.open();phase=23
            }else if(phase===23&&aiHelpDialog.opened){
                if(!backend.aiOptIn||aiPrompt.text.length||aiHelpDialog.bridgeDirectory.length||JSON.parse(backend.aiBridgePoll()).active){fail("inactive prompt on opening");return}
                aiHelpDialog.expert=true;aiPrepare.clicked()
                if(!aiExport.text.length){fail("fixture selection export "+aiHelpDialog.journal);return}
                const data=JSON.parse(aiExport.text)
                if(data.tracks.length!==3||data.session.length!==48||aiExport.text.includes("file:")||aiExport.text.includes("/tmp/")||Object.keys(data.tracks[0]).sort().join(",")!=="album,artist,duration_ms,genre,id,title"){fail("export scope");return}
                const p={session:data.session,name:"Synthetic AI playlist",tracks:["t3","t1","t3"]}
                aiInput.text=JSON.stringify({session:"wrong",name:p.name,tracks:p.tracks});aiReview.clicked()
                if(aiConfirm.enabled||aiHelpDialog.review.tracks){fail("wrong token");return}
                aiInput.text=JSON.stringify({session:p.session,name:p.name,tracks:["invented"]});aiReview.clicked()
                if(aiConfirm.enabled||aiHelpDialog.review.tracks){fail("invented ID");return}
                aiInput.text=JSON.stringify({session:p.session,name:p.name,tracks:p.tracks,delete:true});aiReview.clicked()
                if(aiConfirm.enabled||aiHelpDialog.review.tracks){fail("unknown action");return}
                aiInput.text=JSON.stringify(p);aiReview.clicked()
                if(!aiHelpDialog.review.tracks||aiCreate.enabled||root.playlistRows.length!==prior){fail("review gate");return}
                if(!backend.nativeEditable){
                    if(aiConfirm.enabled||backend.aiHelpApply(true)){fail("historical write");return}
                    aiClose.clicked();stop();root.endSmoke();return
                }
                aiClose.clicked();phase=3
            }else if(phase===3&&!aiHelpDialog.opened){
                if(root.playlistRows.length!==prior||backend.aiHelpApply(true)){fail("cancel");return}
                aiHelpDialog.open();phase=4
            }else if(phase===4&&aiHelpDialog.opened){
                backend.saveAiOptIn(true);backend.aiHelpEnable(true);aiHelpDialog.expert=true;aiPrepare.clicked()
                if(!aiExport.text.length){fail("fixture selection export "+aiHelpDialog.journal);return}
                const data=JSON.parse(aiExport.text)
                aiInput.text=JSON.stringify({session:data.session,name:"Synthetic AI playlist",tracks:["t3","t1","t3"]});aiReview.clicked()
                if(aiCreate.enabled||!aiConfirm.enabled||!aiHelpDialog.review.tracks){fail("second review");return}
                aiConfirm.checked=true
                if(!aiCreate.enabled||!backend.captureSmoke()){fail("confirmation");return}
                aiCreate.clicked();phase=5
            }else if(phase===5){
                if(root.playlistRows.length!==prior+1||backend.heading!=="Synthetic AI playlist"||JSON.stringify(root.trackRows.map(r=>String(r.track_id)))!==JSON.stringify([expected[2],expected[0],expected[2]])||backend.aiHelpApply(true)){fail("order or replay");return}
                aiClose.clicked();backend.smokeLog("AI help scoped export, invalid token/id/action, cancel, confirmation and one-time ordered native playlist PASS");stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:playlistDragSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="playlist-drag-drop"
        property int phase:0;property int ticks:0
        property var expected:[]
        property var scenario:({})
        function fail(msg){stop();backend.smokeLog("Playlist drag smoke: "+msg+" / "+backend.status);Qt.exit(239)}
        function row(name){return root.playlistRows.find(p=>p.name===name)}
        function pointer(from,name){
            const first=songTable.itemAtIndex(from)
            const i=root.sidebarPlaylistRows.findIndex(p=>p.name===name)
            let target=playlistList.itemAtIndex(i)
            if(i<0||!target||!first)return false
            const a=first.mapToItem(null,25,10),b=target.mapToItem(null,target.width/2,target.height/2)
            return backend.smokeDrag(a.x,a.y,b.x,b.y)
        }
        onTriggered:{
            if(++ticks>275){fail("timeout "+phase);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){
                scenario=JSON.parse(backend.smokeFolderChoice())
                if(!row(scenario.playlist)){fail("source absent");return}
                if(scenario.kind==="historical"){root.openPlaylist(Number(row(scenario.playlist).ordinal),scenario.playlist);phase=10;return}
                backend.createLocalPlaylist("Fictional drag target");phase=1
            }else if(phase===1&&row("Fictional drag target")){
                root.openPlaylist(Number(row(scenario.playlist).ordinal),scenario.playlist);phase=2
            }else if(phase===2&&root.trackRows.length===3&&songTable.itemAtIndex(0)){
                expected=root.trackRows.map(r=>String(r.track_id))
                if(expected[0]!==expected[2]||expected[0]===expected[1]){fail("source repeat");return}
                root.selectTracks(1,"single")
                if(!pointer(1,"Fictional drag target")){fail("single event");return}
                phase=3
            }else if(phase===3){
                const dest=row("Fictional drag target")
                if(Number(dest.count)!==1){fail("single count "+dest.count);return}
                root.openPlaylist(Number(row(scenario.playlist).ordinal),scenario.playlist);phase=4
            }else if(phase===4&&root.trackRows.length===3&&songTable.itemAtIndex(0)){
                root.selectDisplayed()
                if(root.selectedRows().length!==3||!pointer(0,"Fictional drag target")){fail("multi event");return}
                phase=5
            }else if(phase===5){
                if(Number(row("Fictional drag target").count)!==4||Number(row(scenario.playlist).count)!==3){fail("multi count/source changed");return}
                root.openPlaylist(Number(row(scenario.playlist).ordinal),scenario.playlist);phase=6
            }else if(phase===6&&root.trackRows.length===3&&songTable.itemAtIndex(0)){
                // Drop on the source playlist (no self-duplication), and outside
                // any drop zone (cancelled copy).
                root.selectDisplayed()
                if(!pointer(0,scenario.playlist)){fail("self event");return}
                if(!row("Fictional protected folder")?.folder||!row("Fictional protected smart")?.smart){fail("protected fixture");return}
                if(!pointer(0,"Fictional protected folder")||!pointer(0,"Fictional protected smart")){fail("protected target event");return}
                const a=songTable.itemAtIndex(0).mapToItem(null,25,10)
                if(!backend.smokeDrag(a.x,a.y,root.width-20,root.height-20)){fail("outside event");return}
                phase=7
            }else if(phase===7){
                if(Number(row("Fictional drag target").count)!==4||Number(row(scenario.playlist).count)!==3){fail("invalid target changed");return}
                root.openPlaylist(Number(row("Fictional drag target").ordinal),"Fictional drag target");phase=8
            }else if(phase===8&&root.trackRows.length===4){
                if(JSON.stringify(root.trackRows.map(r=>String(r.track_id)))!==JSON.stringify([expected[1],...expected])){fail("B-A-B-A order");return}
                backend.smokeLog("PLAYLIST_DRAG_COPY_PASS B-A-B-A, source unchanged, self/outside/folder/smart refused")
                stop();root.endSmoke()
            }else if(phase===10&&root.trackRows.length===3&&songTable.itemAtIndex(0)){
                root.selectDisplayed()
                if(root.canOrganizePlaylists||!pointer(0,scenario.playlist)){fail("historical gate");return}
                phase=11
            }else if(phase===11){
                if(playlistDrag.Drag.active||Number(row(scenario.playlist).count)!==3){fail("read-only changed");return}
                backend.smokeLog("PLAYLIST_DRAG_HISTORICAL_DENIED")
                stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:selectionPlaylistSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="selection-playlist"
        property int phase:0
        property int ticks:0
        property int priorCount:0
        property var expected:[]
        property var scenario:({})
        function fail(msg){stop();backend.smokeLog("Selection playlist smoke: "+msg+" · "+backend.status);Qt.exit(238)}
        onTriggered:{
            if(++ticks>240){fail("timeout "+phase);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){
                scenario=JSON.parse(backend.smokeFolderChoice())
                const p=root.playlistRows.find(r=>r.name===scenario.playlist)
                if(!p){fail("source playlist unavailable");return}
                priorCount=root.playlistRows.length
                root.openPlaylist(Number(p.ordinal),p.name);phase=1
            }else if(phase===1&&root.trackRows.length===3){
                root.selectDisplayed();expected=root.selectedRows().map(r=>String(r.track_id))
                if(expected.length!==3||expected[0]!==expected[2]||expected[0]===expected[1]){fail("source repeats");return}
                if(backend.directReadonly){
                    if(removeLibraryAction.enabled){fail("direct ITL remove action advertised");return}
                    root.openTrackRemoval()
                    if(trackRemovalDialog.opened||backend.busy){fail("direct ITL removal opened");return}
                }
                if(scenario.kind==="historical"){
                    if(selectionPlaylistAction.enabled||copyPlaylistAction.enabled||createRecommendationAction.enabled||backend.nativeEditable){fail("historical authority advertised");return}
                    if(backend.createSelectionPlaylist("Forbidden",JSON.stringify(expected),backend.catalog,backend.selectedOrdinal,backend.playlistRevision)||backend.busy||root.playlistRows.length!==priorCount){fail("historical write admitted");return}
                    stop();root.endSmoke();return
                }
                if(!selectionPlaylistAction.enabled){fail("selection shortcut disabled");return}
                if(!backend.smokeKey(Qt.Key_N,3,"N")){fail("shortcut delivery");return}
                phase=2
            }else if(phase===2&&selectionPlaylistDialog.opened){
                if(selectionPlaylistCreate.enabled||JSON.stringify(selectionPlaylistDialog.ids)!==JSON.stringify(expected)){fail("empty name or preview");return}
                selectionPlaylistName.text="   "
                if(selectionPlaylistCreate.enabled){fail("blank name admitted");return}
                selectionPlaylistName.text="Fictional new selection"
                if(!selectionPlaylistCreate.enabled){fail("valid name disabled");return}
                root.applySelection([root.rowKey(root.activeTracks[1])])
                if(selectionPlaylistCreate.enabled||selectionPlaylistDialog.selectionCurrent){fail("stale selection admitted");return}
                if(backend.createSelectionPlaylist("Stale",JSON.stringify(expected),backend.catalog,backend.selectedOrdinal,"invalid-revision")||backend.busy){fail("stale backend revision admitted");return}
                selectionPlaylistCancel.clicked();phase=3
            }else if(phase===3&&!selectionPlaylistDialog.opened){
                if(root.playlistRows.length!==priorCount){fail("cancel wrote list");return}
                root.selectDisplayed();root.menuPreference="hidden"
                if(!backend.smokeKey(Qt.Key_N,3,"N")){fail("hidden menu shortcut delivery");return}
                phase=4
            }else if(phase===4&&selectionPlaylistDialog.opened){
                selectionPlaylistName.text="Fictional new selection"
                if(!selectionPlaylistCreate.enabled){fail("hidden menu preview");return}
                selectionPlaylistCancel.clicked();phase=5
            }else if(phase===5&&!selectionPlaylistDialog.opened){
                if(root.playlistRows.length!==priorCount){fail("valid cancellation wrote list");return}
                selectionPlaylistAction.trigger();phase=6
            }else if(phase===6&&selectionPlaylistDialog.opened){
                selectionPlaylistName.text="Fictional new selection"
                if(!selectionPlaylistCreate.enabled||!backend.captureSmoke()){fail("commit preview");return}
                selectionPlaylistCreate.clicked();phase=7
            }else if(phase===7&&!selectionPlaylistDialog.opened){
                if(root.playlistRows.length!==priorCount+1||backend.heading!=="Fictional new selection"||JSON.stringify(root.trackRows.map(row=>String(row.track_id)))!==JSON.stringify(expected)){fail("atomic result or order");return}
                backend.smokeLog("Selection playlist preserved A-B-A, cancelled and stale picks rejected");stop();root.endSmoke()
            }
        }
    }
    Timer {
        id:nativeEditSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="native-itl-edit"
        property int phase:0
        property int tries:0
        property var ids:[]
        property string playlistPid:""
        onTriggered:{
            if(++tries>240){backend.smokeLog("native ITL timeout phase "+phase+": "+backend.status);Qt.exit(181);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){
                if(backend.nativeEditable||root.trackRows.length<3)return
                ids=root.trackRows.slice(0,3).map(v=>String(v.track_id))
                backend.createNativeEditableCopy(backend.smokeExportPath());phase=1
            }else if(phase===1){
                if(!backend.nativeEditable){backend.smokeLog("Native adopt: "+backend.status);Qt.exit(182);return}
                backend.createLocalPlaylist("Liste ITL test");phase=2
            }else if(phase===2){
                if(!backend.localEditable||backend.heading!=="Liste ITL test"){backend.smokeLog("Native create: "+backend.status);Qt.exit(183);return}
                playlistPid=root.playlistRows.find(v=>Number(v.ordinal)===backend.selectedOrdinal).persistent_id
                backend.appendTracks(backend.selectedOrdinal,JSON.stringify([ids[0],ids[1],ids[0],ids[2]]));phase=3
            }else if(phase===3){
                if(root.trackRows.length!==4||String(root.trackRows[2].track_id)!==ids[0]){backend.smokeLog("Native append: "+backend.status);Qt.exit(184);return}
                backend.movePlaylistMembers(JSON.stringify([{position:2,expected_track:ids[0]}]),backend.playlistRevision,-1);phase=4
            }else if(phase===4){
                if(root.trackRows.length!==4||String(root.trackRows[1].track_id)!==ids[0]){backend.smokeLog("Native move: "+backend.status);Qt.exit(185);return}
                backend.removePlaylistMembers(JSON.stringify([{position:1,expected_track:ids[0]}]),backend.playlistRevision);phase=5
            }else if(phase===5){
                if(root.trackRows.length!==3||String(root.trackRows[1].track_id)!==ids[1]){backend.smokeLog("Native remove: "+backend.status);Qt.exit(186);return}
                backend.renameLocalPlaylist("Liste ITL révisée");phase=6
            }else if(phase===6){
                if(backend.heading!=="Liste ITL révisée"||root.playlistRows.find(v=>Number(v.ordinal)===backend.selectedOrdinal)?.persistent_id!==playlistPid){backend.smokeLog("Native rename: "+backend.status);Qt.exit(187);return}
                if(!backend.editTrackInfo(JSON.stringify([ids[0]]),JSON.stringify({Name:"Titre ITL modifié",Artist:"Artiste fictif modifié",Album:"Album fictif modifié",Rating:80}))){Qt.exit(188);return}
                phase=7
            }else if(phase===7){
                if(JSON.parse(backend.trackInfo(ids[0])).Name!=="Titre ITL modifié"){backend.smokeLog("Native edit metadata: "+backend.status);Qt.exit(189);return}
                const p=root.playlistRows.find(v=>v.persistent_id===playlistPid)
                if(!p){Qt.exit(190);return}
                backend.selectPlaylist(Number(p.ordinal),p.name);phase=8
            }else if(phase===8){
                if(!backend.localEditable||root.trackRows.length!==3){Qt.exit(191);return}
                backend.deleteLocalPlaylist();phase=9
            }else if(phase===9){
                if(root.playlistRows.some(v=>v.persistent_id===playlistPid)){backend.smokeLog("Native delete: "+backend.status);Qt.exit(192);return}
                // An ordinary native playlist generated by local recommendations
                // becomes authoritative in the .itl rather than the index.
                backend.generateRecommendationPlaylist(ids[1]);phase=10
            }else if(phase===10){
                if(!backend.localEditable||root.trackRows.length<2){backend.smokeLog("Native recommendations: "+backend.status);Qt.exit(193);return}
                stop();backend.smokeLog("Native ITL GUI edit, repeated occurrence, metadata and recommendations PASS");root.endSmoke()
            }
        }
    }
    Timer{
        id:nativeRecommendationReadonlySmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="native-recommendation-readonly"
        property int phase:0;property int ticks:0
        onTriggered:{
            if(++ticks>100){Qt.exit(215);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){
                if(!backend.directReadonly||backend.nativeEditable||root.trackRows.length!==3){Qt.exit(216);return}
                root.selectTracks(0,"single");root.openRecommendations();phase=1
            }else if(phase===1){
                if(!recommendationDialog.opened)return
                if(!recommendationReadonlyNotice.visible||!recommendationEditableCopy.enabled||recommendationSaveButton.enabled||createRecommendationAction.enabled||(root.recommendations.items||[]).length<2){Qt.exit(217);return}
                recommendationEditableCopy.click();phase=2
            }else if(phase===2){
                if(!nativeItlCopyPicker.visible)return
                nativeItlCopyPicker.close();phase=3
            }else if(!nativeItlCopyPicker.visible){
                if(!backend.directReadonly||backend.nativeEditable||root.trackRows.length!==3){Qt.exit(218);return}
                stop();backend.smokeLog("Historical recommendations read-only; explicit copy picker and Cancel PASS");root.endSmoke()
            }
        }
    }
    Timer{
        id:nativeRecommendationMockSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="native-recommendation-mock"
        property int phase:0
        property int tries:0
        property int current:0
        property var rows:[]
        property var uuids:["11111111-1111-1111-1111-111111111111","22222222-2222-2222-2222-222222222222","33333333-3333-3333-3333-333333333333"]
        function fail(msg){stop();backend.smokeLog("Native recommendation mock failed: "+msg+" · "+backend.status);Qt.exit(214)}
        onTriggered:{
            if(++tries>240){fail("timeout "+phase);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase<7&&!backend.smokeNativeMetadataFixture()){fail("unsafe fixture");return}
            if(phase===0){
                if(!backend.nativeEditable||root.trackRows.length!==3)return
                rows=["A first","B second","C third"].map(title=>root.trackRows.find(v=>v.title===title)?.track_id||"")
                if(rows.some(v=>!v.length)){fail("track fixture mismatch");return}
                root.selectTracks(root.trackRows.findIndex(v=>v.track_id===rows[current]),"single");root.openRecommendations();phase=1
            }else if(phase===1){
                if(root.recommendations.source!=="local"||root.recommendations.seed_mbid||root.recommendations.seed_id!==rows[current]){fail("network/MBID before confirmation");return}
                recommendationAssociateButton.click();phase=2
            }else if(phase===2){
                if(!mbidDialog.visible)return
                recordingMbid.text=uuids[current]
                if(recommendationMbidApply.enabled){fail("unconfirmed MBID enabled");return}
                verifiedMbid.click();recommendationMbidApply.click();phase=3
            }else if(phase===3){
                if(root.recommendations.seed_mbid!==uuids[current]){fail("association not restored");return}
                if(++current<3){root.recommendationSeed=rows[current];backend.previewRecommendations(rows[current],false);phase=1}
                else{root.recommendationSeed=rows[0];backend.previewRecommendations(rows[0],false);phase=4}
            }else if(phase===4){
                if(root.recommendations.source!=="local"||root.recommendations.tagged_tracks!==3){fail("offline preview or IDs");return}
                recommendationOnlineButton.click();phase=5
            }else if(phase===5){
                if(!confirmRecommendationsOnline.visible)return
                recommendationOnlineCancel.click()
                if(backend.busy||root.recommendations.source!=="local"){fail("cancelled lookup executed");return}
                recommendationOnlineButton.click();phase=6
            }else if(phase===6){
                if(!confirmRecommendationsOnline.visible)return
                recommendationOnlineConfirm.click();phase=7
            }else if(phase===7){
                const actual=(root.recommendations.items||[]).map(v=>v.id)
                if(root.recommendations.source!=="listenbrainz"||JSON.stringify(actual)!==JSON.stringify([rows[0],rows[2],rows[1]])){fail("reviewed online ranking");return}
                recommendationName.text="Synthetic reviewed recommendation"
                recommendationSaveButton.click();phase=8
            }else if(phase===8){
                if(backend.heading!=="Synthetic reviewed recommendation"||!backend.nativeEditable||JSON.stringify(root.trackRows.map(v=>v.track_id))!==JSON.stringify([rows[0],rows[2],rows[1]])){fail("native commit order / close race");return}
                root.selectTracks(root.trackRows.findIndex(v=>v.track_id===rows[1]),"single");root.openRecommendations();phase=9
            }else if(phase===9){
                if(root.recommendations.source!=="local"||!recommendationSaveButton.enabled){fail("offline review");return}
                recommendationName.text="Synthetic local recommendation"
                recommendationSaveButton.click();phase=10
            }else if(phase===10){
                if(backend.heading!=="Synthetic local recommendation"||root.trackRows.length!==3){fail("offline commit");return}
                root.selectTracks(root.trackRows.findIndex(v=>v.track_id===rows[2]),"single")
                if(!createRecommendationAction.enabled){fail("context action unavailable");return}
                createRecommendationAction.trigger();phase=11
            }else{
                if(backend.heading!=="C third"||!backend.nativeEditable||root.trackRows.length!==3||root.trackRows[0].track_id!==rows[2]){fail("contextual commit");return}
                stop();backend.smokeLog("Native MBID explicit association, mock consent, reviewed native playlist PASS; offline reviewed and contextual playlists PASS");root.endSmoke()
            }
        }
    }
    Timer {
        id:nativeStaticSmartSmoke;interval:180;repeat:true
        running:backend.smokeCapture.length>0&&(backend.smokeCaptureMode==="native-itl-static-smart"||backend.smokeCaptureMode==="native-itl-static-smart-readonly")
        property int attempts:0
        property int phase:0
        property string priorToken:""
        property string firstId:""
        property string thirdId:""
        property string smartPid:""
        function click(item){const p=item.mapToItem(null,item.width/2,item.height/2);return backend.smokeClick(p.x,p.y,0)}
        function fail(message){stop();backend.smokeLog("Native static smart phase "+phase+": "+message+" / "+backend.status);Qt.exit(198)}
        function configure(){nativeStaticName.text="Reviewed frozen year";nativeStaticField.currentIndex=1;nativeStaticValue.text="1990"}
        onTriggered:{
            if(++attempts>300){fail("timeout");return}
            if(backend.busy||!backend.catalog.length)return
            if(backend.smokeCaptureMode==="native-itl-static-smart-readonly"){
                if(phase===0){
                    if(backend.nativeEditable||!backend.directReadonly||backend.previewNativeStaticSmart("Refused","year_greater_than","1990")){fail("historical gate");return}
                    root.openNativeStaticDialog();if(nativeStaticDialog.opened||backend.busy){fail("historical dialog");return}
                    const row=root.playlistRows.find(p=>p.name==="Reviewed frozen year")
                    if(!row||row.smart_kind!=="apple_opaque"||row.editable){fail("historical smart recognition");return}
                    root.openPlaylist(Number(row.ordinal),row.name);phase=1;return
                }
                if(phase===1){
                    if(!smartPlaylistNoticeLabel.visible||!root.currentSmartNotice.includes("historique")||!root.currentSmartNotice.includes("ni recalculées")||backend.localEditable){fail("historical smart banner");return}
                    backend.exportPlaylistXml(backend.selectedOrdinal,backend.smokeExportPath());phase=2;return
                }
                if(!backend.status.includes("réimportation dans iTunes non validés")){fail("historical smart export warning");return}
                stop();root.endSmoke();return
            }
            if(!backend.nativeEditable){fail("ownership");return}
            if(phase===0){
                if(root.trackRows.length<3)return
                const ids=root.trackRows.slice(0,3).map(r=>String(r.track_id))
                firstId=ids.find(id=>Number(JSON.parse(backend.trackInfo(id)).Year)===1980)||""
                thirdId=ids.find(id=>Number(JSON.parse(backend.trackInfo(id)).Year)===2010)||""
                if(!firstId||!thirdId||backend.previewNativeStaticSmart("Unsupported","rating","80")){fail("fixture or unsupported rule gate");return}
                root.openNativeStaticDialog();phase=1
            }else if(phase===1){
                if(!nativeStaticDialog.opened){fail("dialog");return}
                configure();phase=2;if(!click(nativeStaticPreview))fail("first preview click")
            }else if(phase===2){
                if(!nativeStaticDialog.verified||nativeStaticDialog.review.member_count!==2||nativeStaticCreate.enabled){fail("review count/explicit confirmation");return}
                priorToken=nativeStaticDialog.review.review_token;phase=3
                if(!backend.editTrackInfo(JSON.stringify([firstId]),JSON.stringify({Year:2020})))fail("synthetic metadata change")
            }else if(phase===3){
                if(Number(JSON.parse(backend.trackInfo(firstId)).Year)!==2020){fail("metadata revision");return}
                phase=4;if(!backend.applyNativeStaticSmart("Reviewed frozen year","year_greater_than","1990",priorToken,true))fail("stale request dispatch")
            }else if(phase===4){
                if(root.playlistRows.some(p=>p.name==="Reviewed frozen year")||!backend.status.toLowerCase().includes("périmé")){fail("stale token refusal");return}
                nativeStaticDialog.close();root.openNativeStaticDialog();phase=5
            }else if(phase===5){
                if(!nativeStaticDialog.opened){fail("reopen");return}
                configure();phase=6;if(!click(nativeStaticPreview))fail("review again")
            }else if(phase===6){
                if(!nativeStaticDialog.verified||nativeStaticDialog.review.member_count!==3||nativeStaticCreate.enabled){fail("review revised count");return}
                if(!click(nativeStaticConfirm)||!nativeStaticConfirm.checked||!nativeStaticCreate.enabled){fail("explicit frozen confirmation");return}
                phase=7;if(!click(nativeStaticCreate))fail("apply click")
            }else if(phase===7){
                const row=root.playlistRows.find(p=>p.name==="Reviewed frozen year")
                if(!row||!row.smart||row.folder||backend.localEditable||Number(row.count)!==3||root.trackRows.length!==3){fail("static selection or protected list");return}
                smartPid=row.persistent_id;phase=8
                if(!backend.editTrackInfo(JSON.stringify([thirdId]),JSON.stringify({Year:1980})))fail("second metadata change")
            }else if(phase===8){
                const row=root.playlistRows.find(p=>p.persistent_id===smartPid)
                if(!row||Number(row.count)!==3||Number(JSON.parse(backend.trackInfo(thirdId)).Year)!==1980){fail("snapshot changed after metadata");return}
                backend.selectPlaylist(Number(row.ordinal),row.name);phase=9
            }else if(phase===9){
                if(root.trackRows.length!==3||backend.localEditable||!smartPlaylistNoticeLabel.visible||!root.currentSmartNotice.includes("figée")||!root.currentSmartNotice.includes("ne s’actualise pas automatiquement")){fail("frozen selection/banner");return}
                backend.smokeLog("Native static smart preview count, explicit acknowledgement, stale refusal, unsupported rule, frozen membership PASS");stop();root.endSmoke()
            }
        }
    }
    Timer {
        id:nativeFolderSmoke;interval:180;repeat:true
        running:backend.smokeCapture.length>0&&(backend.smokeCaptureMode==="native-itl-folders"||backend.smokeCaptureMode==="native-itl-folders-readonly")
        property int phase:0
        property int attempts:0
        property var ids:[]
        property string listPid:""
        property string parentPid:""
        property string nestedPid:""
        function row(pid){return root.playlistRows.find(p=>p.persistent_id===pid)}
        function named(name){return root.playlistRows.find(p=>p.name===name)}
        function clickOk(){const p=folderEditOk.mapToItem(null,folderEditOk.width/2,folderEditOk.height/2);return backend.smokeClick(p.x,p.y,0)}
        function fail(message){stop();backend.smokeLog("Native folder phase "+phase+": "+message+" / "+backend.status);Qt.exit(194)}
        onTriggered:{
            if(++attempts>300){fail("timeout");return}
            if(backend.busy||!backend.catalog.length)return
            if(backend.smokeCaptureMode==="native-itl-folders-readonly"){
                if(backend.nativeEditable||root.canOrganizePlaylists||!backend.directReadonly){fail("read-only gate");return}
                backend.createPlaylistFolder("Refused","");root.openFolderDialog("createFolder",null,"")
                if(backend.busy||folderEditDialog.opened||named("Refused")){fail("historical write");return}
                stop();root.endSmoke();return
            }
            if(!backend.nativeEditable){fail("missing ownership");return}
            if(phase===0){
                if(root.trackRows.length<3)return
                ids=root.trackRows.slice(0,3).map(v=>String(v.track_id))
                backend.createLocalPlaylist("Native repeats");phase=1
            }else if(phase===1){
                const p=named("Native repeats");if(!p||!backend.localEditable){fail("create list");return}
                listPid=p.persistent_id;backend.appendTracks(Number(p.ordinal),JSON.stringify([ids[0],ids[1],ids[0]]));phase=2
            }else if(phase===2){
                if(root.trackRows.length!==3||String(root.trackRows[2].track_id)!==ids[0]){fail("duplicate occurrences");return}
                root.openFolderDialog("createFolder",null,"");phase=3
            }else if(phase===3){
                if(!folderEditDialog.opened){fail("create dialog");return}
                folderEditName.text="Native Folder A";phase=4;if(!clickOk())fail("click create")
            }else if(phase===4){
                const p=named("Native Folder A");if(!p||!p.folder||!root.canOrganizeRow(p)){fail("folder create");return}
                parentPid=p.persistent_id;root.openFolderDialog("createFolder",null,parentPid);phase=5
            }else if(phase===5){
                if(!folderEditDialog.opened||folderDestination.currentValue!==parentPid){fail("nested target");return}
                folderEditName.text="Native Folder B";phase=6;if(!clickOk())fail("click nested")
            }else if(phase===6){
                const p=named("Native Folder B");if(!p||p.parent_id!==parentPid){fail("nesting");return}
                nestedPid=p.persistent_id;const l=row(listPid);root.openFolderDialog("move",l,l.parent_id);phase=7
            }else if(phase===7){
                folderDestination.currentIndex=folderDestination.model.findIndex(p=>p.pid===nestedPid)
                if(folderDestination.currentIndex<0){fail("move target");return}
                phase=8;if(!clickOk())fail("move click")
            }else if(phase===8){
                const l=row(listPid),leaf=root.sidebarPlaylistRows.find(p=>p.persistent_id===listPid)
                if(!l||l.parent_id!==nestedPid||!leaf||leaf.depth!==2||!backend.localEditable||root.trackRows.length!==3||String(root.trackRows[0].track_id)!==String(root.trackRows[2].track_id)){fail("move in and select");return}
                root.openFolderDialog("rename",row(nestedPid),parentPid);phase=9
            }else if(phase===9){
                folderEditName.text="Native Renamed B";phase=10;if(!clickOk())fail("rename click")
            }else if(phase===10){
                if(row(nestedPid).name!=="Native Renamed B"){fail("rename identity");return}
                root.openFolderDialog("move",row(parentPid),"");phase=11
            }else if(phase===11){
                if(folderDestination.model.some(p=>p.pid===nestedPid||p.pid===parentPid)){fail("cycle target exposed");return}
                folderEditDialog.close();backend.organizeNativePlaylist(parentPid,"",row(parentPid).name,"move",nestedPid);phase=12
            }else if(phase===12){
                if(!backend.status.toLowerCase().includes("cycle")||row(parentPid).parent_id!==""){fail("cycle rejected");return}
                root.openFolderDialog("move",row(listPid),nestedPid);phase=13
            }else if(phase===13){
                folderDestination.currentIndex=folderDestination.model.findIndex(p=>p.pid==="")
                phase=14;if(!clickOk())fail("move root click")
            }else if(phase===14){
                const l=row(listPid),leaf=root.sidebarPlaylistRows.find(p=>p.persistent_id===listPid)
                if(l.parent_id!==""||leaf.depth!==0||!backend.localEditable||root.trackRows.length!==3||String(root.trackRows[0].track_id)!==String(root.trackRows[2].track_id)){fail("move out");return}
                backend.smokeLog("Native ITL folder creation, nesting, move, rename, cycle rejection and repeated occurrences PASS");stop();root.endSmoke()
            }
        }
    }
    Timer {
        id:nativeAppendSmoke;interval:180;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="native-itl-append"
        property int phase:0
        property int attempts:0
        onTriggered:{
            if(++attempts>240){backend.smokeLog("Native append smoke timeout: "+phase+" "+backend.status);Qt.exit(207);return}
            if(backend.busy||!backend.catalog.length)return
            const urls=backend.smokeDropPayload()
            if(phase===0){
                if(!backend.nativeEditable||root.trackRows.length!==1||!backend.copyMode){Qt.exit(201);return}
                if(backend.appendDroppedPaths(urls)||backend.busy||!backend.copyMode||!backend.status.includes("Copier/organiser")){Qt.exit(202);return}
                root.appendSources=[backend.smokeAppendPath()];root.appendIsFolder=true;root.appendBrowsedSource="";root.appendSourceError="";appendConfirm.open();phase=1
            }else if(phase===1&&appendConfirm.opened){
                if(!root.appendCopy||!appendConfirm.standardButton(Dialog.Ok).enabled){Qt.exit(203);return}
                const p=nativeAppendReferenceRadio.mapToItem(null,20,14)
                if(!backend.smokeClick(p.x,p.y,0)){Qt.exit(204);return}phase=2
            }else if(phase===2&&appendConfirm.opened){
                if(root.appendCopy||!backend.copyMode||!appendConfirm.standardButton(Dialog.Ok).enabled){Qt.exit(205);return}
                const b=appendConfirm.standardButton(Dialog.Ok),p=b.mapToItem(null,b.width/2,b.height/2);phase=3
                if(!backend.smokeClick(p.x,p.y,0)){Qt.exit(206);return}
            }else if(phase===3&&appendReportDialog.opened){
                if(root.appendSummary.mode!=="native-reference"||root.appendSummary.added!==1||root.trackRows.length!==2||!backend.copyMode){backend.smokeLog("Native menu result "+JSON.stringify(root.appendSummary));Qt.exit(208);return}
                appendReportDialog.accept();backend.saveFilePreferences(false,backend.mediaParent,backend.mediaName);phase=4
            }else if(phase===4&&!appendReportDialog.opened){
                if(backend.copyMode){Qt.exit(209);return}
                const p=libraryMediaPane.mapToItem(null,libraryMediaPane.width/2,libraryMediaPane.height/2)
                if(!backend.smokeUrlDrop(p.x,p.y,urls,false)||backend.busy){Qt.exit(210);return}
                if(!backend.smokeUrlDrop(p.x,p.y,urls,true)){Qt.exit(211);return}phase=5
            }else if(phase===5&&appendReportDialog.opened){
                if(root.appendSummary.added!==1||root.trackRows.length!==3||!backend.nativeEditable){backend.smokeLog("Native drop result "+JSON.stringify(root.appendSummary));Qt.exit(212);return}
                appendReportDialog.accept();phase=6
            }else if(phase===6&&!appendReportDialog.opened){
                if(!backend.appendDroppedPaths(urls)){Qt.exit(213);return}phase=7
            }else if(phase===7&&appendReportDialog.opened){
                if(root.appendSummary.added!==0||root.appendSummary.no_op!==true||root.trackRows.length!==3){Qt.exit(214);return}
                stop();backend.smokeLog("Native append GUI: explicit copy confirmation guard, reference menu, actual drop, duplicate no-op PASS");root.endSmoke()
            }
        }
    }
    Timer {
        id:nativeManagedSmoke;interval:180;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="native-itl-managed"
        property int phase:0
        property int attempts:0
        function openDrop(){
            const p=libraryMediaPane.mapToItem(null,libraryMediaPane.width/2,libraryMediaPane.height/2)
            return backend.smokeUrlDrop(p.x,p.y,backend.smokeDropPayload(),true)
        }
        onTriggered:{
            if(++attempts>240){backend.smokeLog("Native managed smoke timeout: "+phase+" "+backend.status);Qt.exit(171);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){
                if(!backend.nativeEditable||root.trackRows.length!==1||!backend.copyMode||backend.appendDroppedPaths(backend.smokeDropPayload())||!openDrop()){Qt.exit(172);return}
                phase=1
            }else if(phase===1&&appendConfirm.opened){
                if(!root.appendCopy||!appendConfirm.standardButton(Dialog.Ok).enabled||backend.busy){Qt.exit(173);return}
                appendConfirm.reject();phase=2
            }else if(phase===2&&!appendConfirm.opened){
                if(root.trackRows.length!==1||!backend.copyMode||!openDrop()){Qt.exit(174);return}
                phase=3
            }else if(phase===3&&appendConfirm.opened){
                const b=appendConfirm.standardButton(Dialog.Ok),p=b.mapToItem(null,b.width/2,b.height/2);phase=4
                if(!backend.smokeClick(p.x,p.y,0)){Qt.exit(175);return}
            }else if(phase===4&&appendReportDialog.opened){
                if(root.appendSummary.mode!=="native-copy-organized"||root.appendSummary.added!==1||!root.appendSummary.media_copied||root.trackRows.length!==2||!backend.nativeEditable||!backend.copyMode){backend.smokeLog("Native managed result "+JSON.stringify(root.appendSummary));Qt.exit(176);return}
                appendReportDialog.accept();phase=5
            }else if(phase===5&&!appendReportDialog.opened){
                if(!openDrop()){Qt.exit(177);return}phase=6
            }else if(phase===6&&appendConfirm.opened){
                const b=appendConfirm.standardButton(Dialog.Ok),p=b.mapToItem(null,b.width/2,b.height/2);phase=7
                if(!backend.smokeClick(p.x,p.y,0)){Qt.exit(178);return}
            }else if(phase===7&&appendReportDialog.opened){
                if(root.appendSummary.added!==0||root.appendSummary.no_op!==true||root.appendSummary.managed_duplicates_verified!==1||root.trackRows.length!==2){backend.smokeLog("Native managed duplicate "+JSON.stringify(root.appendSummary));Qt.exit(179);return}
                stop();backend.smokeLog("Native ITL managed actual drop, explicit cancel, verified copied path, duplicate no-op PASS");root.endSmoke()
            }
        }
    }
    // Opt-in synthetic-only smoke: native import followed by distinct category views.
    Timer {
        id:nativeBookSmoke;interval:180;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="native-aac-book"
        property int phase:0
        property int attempts:0
        onTriggered:{
            if(++attempts>180){backend.smokeLog("Native audiobook smoke timeout: "+phase+" "+backend.status);Qt.exit(81);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){
                if(!backend.nativeEditable){Qt.exit(82);return}
                root.browse("tracks","Morceaux");phase=1
            }else if(phase===1&&root.trackRows.length===1&&root.trackRows[0].media_category==="music"){
                root.appendSources=[backend.smokeAppendPath()];root.appendIsFolder=true;root.appendBrowsedSource="";root.appendSourceError="";appendConfirm.open();phase=2
            }else if(phase===2&&appendConfirm.opened){
                if(root.appendCopy||!appendConfirm.standardButton(Dialog.Ok).enabled){Qt.exit(83);return}
                const b=appendConfirm.standardButton(Dialog.Ok),p=b.mapToItem(null,b.width/2,b.height/2);phase=3
                if(!backend.smokeClick(p.x,p.y,0)){Qt.exit(84);return}
            }else if(phase===3&&appendReportDialog.opened){
                if(root.appendSummary.mode!=="native-reference"||root.appendSummary.added!==1||root.trackRows.length!==2||root.trackRows.filter(r=>r.media_category==="music").length!==1||root.trackRows.filter(r=>r.media_category==="audiobooks").length!==1){backend.smokeLog(JSON.stringify(root.appendSummary));Qt.exit(85);return}
                appendReportDialog.accept();root.browse("audiobooks","Livres audio");phase=4
            }else if(phase===4&&root.trackRows.length===1&&root.trackRows[0].media_category==="audiobooks"){
                if(root.trackRows[0].title!=="Synthetic audiobook"){Qt.exit(86);return}
                backend.smokeLog("Native AAC import: combined tracks contains music and book; Audiobooks view contains only book, title preserved");stop();root.endSmoke()
            }
        }
    }
    // Opt-in technical File panel test. Generated silent media or explicit
    // guarded fake references only; no physical playback or library edits.
    Timer{
        id:localAudioDetailSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&(backend.smokeCaptureMode==="local-audio-details"||backend.smokeCaptureMode==="local-audio-details-refuse")
        property int phase:0
        property int attempts:0
        property bool refused:backend.smokeCaptureMode==="local-audio-details-refuse"
        property int selected:0
        property string stored:""
        function prepare(){
            const idx=refused?root.trackRows.findIndex(r=>String(r.track_id)===String(selected+1)):0
            if(idx<0)return false
            root.selectTracks(idx,"single");root.openTrackInfo();infoTabs.currentIndex=5
            stored=JSON.stringify(root.infoData);return true
        }
        function scrollBottom(){const f=fileInfoScroll.contentItem;f.contentY=Math.max(0,f.contentHeight-f.height)}
        onTriggered:{
            if(++attempts>180){backend.smokeLog("Local technical inspection timeout "+phase+" "+backend.status);Qt.exit(99);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){
                if(!prepare()){Qt.exit(100);return}
                phase=1
            }else if(phase===1&&infoDialog.opened){
                if(root.localAudioRequested||root.localAudioObservation.read_only||root.localAudioObservation.error||!inspectLocalAudioButton.enabled||(!refused&&root.infoData.Channels!==undefined)){Qt.exit(101);return}
                scrollBottom();phase=2
            }else if(phase===2){
                const p=inspectLocalAudioButton.mapToItem(null,inspectLocalAudioButton.width/2,inspectLocalAudioButton.height/2)
                if(!backend.smokeClick(p.x,p.y,0)){Qt.exit(102);return}
                phase=3
            }else if(phase===3&&root.localAudioRequested&&(root.localAudioObservation.read_only||root.localAudioObservation.error)){
                const r=root.localAudioObservation
                if(JSON.stringify(root.infoData)!==stored){Qt.exit(103);return}
                if(refused){
                    if(r.read_only||!r.error||!String(r.error).includes(selected===0?"Protected":"local file URIs")){backend.smokeLog(JSON.stringify(r));Qt.exit(104);return}
                    if(selected===0){selected++;infoDialog.close();phase=4;return}
                }else if(!r.read_only||r.codec!=="PCM"||r.channels!==2||r.bit_depth!==16||r.sample_rate!==22050||r.duration_ms!==2000){backend.smokeLog(JSON.stringify(r));Qt.exit(105);return}
                scrollBottom();phase=5
            }else if(phase===4&&!infoDialog.opened){
                if(!prepare()){Qt.exit(106);return}phase=1
            }else if(phase===5){
                scrollBottom();backend.smokeLog(refused?"Technical File inspection refuses protected and remote references":"Technical File inspection explicit click; PCM 22050 Hz 2 channels 16 bits; stored native fields unchanged");stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:nativeMixedReviewSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="native-mixed-review"
        property int phase:0
        property int attempts:0
        onTriggered:{
            if(++attempts>200){backend.smokeLog("Native mixed review timeout "+phase+" "+backend.status);Qt.exit(115);return}
            if(backend.busy||!backend.catalog.length)return
            if(phase===0){
                if(!backend.nativeEditable||root.trackRows.length!==1){Qt.exit(116);return}
                root.appendSources=[backend.smokeAppendPath()];root.appendIsFolder=true;root.appendBrowsedSource="";root.appendSourceError="";appendConfirm.open();phase=1
            }else if(phase===1&&appendConfirm.opened){
                if(!reviewAppendMedia.enabled){Qt.exit(117);return}
                const p=reviewAppendMedia.mapToItem(null,reviewAppendMedia.width/2,reviewAppendMedia.height/2);phase=2
                if(!backend.smokeClick(p.x,p.y,0)){Qt.exit(118);return}
            }else if(phase===2&&nativeMediaReviewDialog.opened&&nativeMediaReviewDialog.report.read_only){
                const r=nativeMediaReviewDialog.report
                if(r.eligible_profile_count!==1||r.recognized_unscanned_media.count!==2||r.other_unscanned_files!==1||!r.native_format_blocked||root.trackRows.length!==1){backend.smokeLog(JSON.stringify(r));Qt.exit(119);return}
                nativeMediaReviewDialog.close();phase=3
            }else if(phase===3&&!nativeMediaReviewDialog.opened&&appendConfirm.opened){
                const b=appendConfirm.standardButton(Dialog.Ok),p=b.mapToItem(null,b.width/2,b.height/2);phase=4
                if(!backend.smokeClick(p.x,p.y,0)){Qt.exit(120);return}
            }else if(phase===4&&nativeMediaReviewDialog.opened&&nativeMediaReviewDialog.report.blocked){
                const e=nativeMediaReviewDialog.report.error||""
                if(!e.includes("2 recognized potential media")||!e.includes("fixture.m4v")||!e.includes("fixture.pdf")||root.trackRows.length!==1||!backend.nativeEditable){backend.smokeLog(e);Qt.exit(121);return}
                const text=nativeMediaReviewText.text
                if(!nativeRefusalSummary.visible||!nativeRefusalSummary.text.includes(qsTranslate("WapitituneUI","%1 fichiers incompatibles avec l’importation ITL intégrale").arg(2))||!text.includes("/work/mixed/fixture.m4v")||!text.includes("/work/mixed/fixture.pdf")||!text.includes(qsTranslate("WapitituneUI","Extension média non prise en charge pour l’importation ITL (contenu non examiné)."))||text.includes("Native media selection refused:")||text.includes('"uri"')||nativeMediaReviewText.textFormat!==TextEdit.PlainText||nativeMediaReviewDialog.refusalDetails("unexpected <b>text</b>")!==null){backend.smokeLog(text);Qt.exit(122);return}
                const specialPath="/work/<b>plain</b>.m4b"
                const invalidProfile="Native media selection refused: 3 tracks scanned; no ITL written because these formats/fields are unverified: "+JSON.stringify({"metadata exceeds native field capacity":1})+". Rejected paths (up to 100): "+JSON.stringify([{path:specialPath,uri:"file:///work/%3Cb%3Eplain%3C/b%3E.m4b",reason:"metadata exceeds native field capacity"}])
                const profile=nativeMediaReviewDialog.refusalDetails(invalidProfile)
                if(!profile||profile.count!==1||profile.kind!=="profile"||!nativeMediaReviewDialog.examples("Échantillon",profile.examples,false).includes(specialPath)||nativeMediaReviewDialog.refusalDetails(invalidProfile.replace('3 tracks scanned','0 tracks scanned'))!==null){Qt.exit(123);return}
                showNativeTechnical.checked=true
                if(JSON.parse(nativeMediaReviewText.text).error!==e){Qt.exit(123);return}
                showNativeTechnical.checked=false
                stop();backend.smokeLog("Native mixed selection preview and full append refusal; no subset published");backend.smokeLog("Localized refusal summary, exact two paths, selectable raw details, plain text verified");root.endSmoke()
            }
        }
    }
    Timer{
        id:directFallbackSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode.startsWith("itl-open-fallback-")
        property int phase:0
        property int ticks:0
        property string previous:""
        onTriggered:{
            if(++ticks>100){Qt.exit(201);return}
            if(backend.busy)return
            if(phase===0){
                previous=backend.catalog
                if(!previous.length||root.trackRows.length!==2){Qt.exit(202);return}
                const target=backend.smokeFolderChoice()
                if(!target.length){Qt.exit(203);return}
                backend.openCatalog(target);phase=1
            }else if(phase===1||phase===3){
                if(!directItlFailure.opened)return
                const expected=backend.smokeCaptureMode==="itl-open-fallback-version"?"unsupported_version":"invalid_structure"
                if(root.directItlDiagnostic.kind!==expected||backend.catalog!==previous||root.trackRows.length!==2||
                    directItlFailureReason.textFormat!==Text.PlainText||!directItlFailureReason.text.includes(expected==="unsupported_version"?"12.13.12.3":"12.10.11.2")||
                    !directItlFailureXml.enabled){Qt.exit(204);return}
                if(phase===1){directItlFailureCancel.click();phase=2}
                else{directItlFailureXml.click();phase=4}
            }else if(phase===2){
                if(directItlFailure.visible)return
                if(backend.catalog!==previous){Qt.exit(205);return}
                backend.openCatalog(backend.smokeFolderChoice());phase=3
            }else if(phase===4){
                if(!xmlPicker.visible)return
                xmlPicker.close();phase=5
            }else if(phase===5&&!xmlPicker.visible){
                if(backend.catalog!==previous||root.trackRows.length!==2){Qt.exit(206);return}
                stop();backend.smokeLog("Direct ITL failure reason, Cancel, XML chooser, previous source unchanged PASS");root.endSmoke()
            }
        }
    }
    Timer{
        id:sectionDisplaySmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&(backend.smokeCaptureMode==="section-views"||backend.smokeCaptureMode==="section-views-reopen")
        property int phase:0;property int ticks:0
        onTriggered:{
            if(++ticks>220){backend.smokeLog("Section display timeout "+phase+" "+backend.status);Qt.exit(116);return}
            if(backend.busy||!backend.catalog.length)return
            const reopen=backend.smokeCaptureMode==="section-views-reopen"
            if(phase===0){root.width=1363;root.height=795;root.browse("albums","Albums");phase=1}
            else if(phase===1&&facetGrid.visible&&facetGrid.count>=6000){
                if(!reopen){sectionDisplayOptions.open();phase=2}
                else{if(root.albumViewSettings.cover_size!==256||root.albumViewSettings.spacing!==36||root.albumViewSettings.group!=="year"||root.albumViewSettings.sort!=="count"||!root.albumViewSettings.descending){Qt.exit(117);return}phase=3}
            }else if(phase===2&&sectionDisplayOptions.opened){
                sectionDisplayOptions.update({cover_size:256,spacing:36,sort:"count",group:"year",descending:true})
                const b=sectionDisplayOptions.standardButton(Dialog.Ok),p=b.mapToItem(null,b.width/2,b.height/2);phase=3;if(!backend.smokeClick(p.x,p.y,0)){Qt.exit(118);return}
            }else if(phase===3&&!sectionDisplayOptions.opened){
                if(facetGrid.cellWidth!==292||root.albumViewSettings.group!=="year"||root.sectionView("music").cover_size!==186||facetGrid.count<6000){Qt.exit(119);return}
                const r=root.facetRowSync(0);if(!r||r.year!=="1980"){Qt.exit(120);return}
                root.width=920;root.height=610;facetGrid.positionViewAtIndex(facetGrid.count-1,GridView.End);phase=4
            }else if(phase===4){
                const r=root.facetRow(facetGrid.count-1);if(!r)return
                if(Object.keys(root.facetWindows).length>5){Qt.exit(121);return}
                root.browse("music","Morceaux");phase=5
            }else if(phase===5&&root.trackRows.length){
                if(!reopen){if(!root.setSectionView("music",{mode:"artwork-list"})){Qt.exit(122);return}}
                phase=6
            }else if(phase===6&&songTable.visible&&songTable.itemAtIndex(0)&&songTable.itemAtIndex(1)&&songTable.itemAtIndex(4)){
                if(!root.groupedArtworkMode||backend.sortKey!=="album-group"||songTable.count!==32000||!songTable.itemAtIndex(0).albumStart||songTable.itemAtIndex(1).albumStart||!songTable.itemAtIndex(4).albumStart){Qt.exit(123);return}
                root.browse("tracks","Tous les médias");phase=7
            }else if(phase===7&&root.trackRows.length){
                if(root.groupedArtworkMode||root.sectionView("tracks").mode!=="standard"){Qt.exit(124);return}
                root.browse("music","Morceaux");phase=8
            }else if(phase===8&&root.groupedArtworkMode&&songTable.itemAtIndex(0)&&songTable.itemAtIndex(0).albumStart&&songTable.itemAtIndex(0).artworkReady){
                backend.smokeLog("SECTION_DISPLAY_OK 32000 tracks, 8000 albums, persistent independent geometry/group/sort and album list");stop();root.endSmoke()
            }
        }
    }
    Timer{
        interval:120;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode==="smart-mix-mosaic"
        property int phase:0
        property int ticks:0
        onTriggered:{
            if(++ticks>180){Qt.exit(201);return}
            if(backend.busy)return
            if(phase===0){
                if(!backend.catalog.length)return
                smartMixAction.trigger();phase=1
            }else if(phase===1){
                if(!smartMixMosaic.opened)return
                if(smartMixMosaic.eligible.length!==13||smartMixMosaic.cardCount!==13||smartMixMosaic.requested.length>12||smartMixMosaic.cachedCount>32){Qt.exit(202);return}
                const tile=smartMixMosaic.cardAt(0)
                if(!tile||tile.readyCovers()!==4)return
                if(JSON.stringify(smartMixMosaic.coverIds(smartMixMosaic.eligible[0]))!==JSON.stringify(["1","2","3","4"])){Qt.exit(203);return}
                if(!backend.captureSmoke()){Qt.exit(204);return}
                smartMixMosaic.scrollTo(12);phase=2
            }else if(phase===2){
                if(smartMixMosaic.cardCount!==13||smartMixMosaic.requested.length>12||smartMixMosaic.cachedCount>32){Qt.exit(205);return}
                const p=smartMixMosaic.eligible[12]
                if(!smartMixMosaic.cardAt(12)||!smartMixMosaic.tileCache[String(p.ordinal)])return
                if(smartMixMosaic.coverIds(p).length!==1){Qt.exit(206);return}
                root.centralAllPlaylists=true;phase=3
            }else if(phase===3){
                if(smartMixMosaic.cardCount!==14||smartMixMosaic.eligible.length!==14){Qt.exit(207);return}
                smartMixMosaic.scrollTo(0);phase=4
            }else if(phase===4){
                const tile=smartMixMosaic.cardAt(0)
                if(!tile||tile.modelData.name!=="Synthetic Genius mix")return
                tile.click();phase=5
            }else if(phase===5){
                if(smartMixMosaic.visible)return
                if(backend.heading!=="Synthetic Genius mix"||JSON.stringify(root.trackRows.map(r=>String(r.track_id)))!==JSON.stringify(["1","2","1","3","4","5"])){Qt.exit(208);return}
                stop();backend.smokeLog("Smart mix mosaic four real covers, continuous grid, bounded viewport, placeholder group, ordinary toggle and exact playlist occurrence navigation PASS");Qt.quit()
            }
        }
    }
    Timer{
        id:centralPlaylistSmoke;interval:150;repeat:true;running:backend.smokeCapture.length>0&&["central-playlists","central-playlists-reopen"].includes(backend.smokeCaptureMode)
        property int phase:0;property int ticks:0;property bool inside:false
        function fail(message){backend.smokeLog("Central playlists failed "+phase+": "+message);stop();Qt.exit(210)}
        onTriggered:{
            if(inside)return;inside=true
            try{
                if(++ticks>200){fail("timeout");return}if(backend.busy||!backend.catalog.length)return
                const reopen=backend.smokeCaptureMode==="central-playlists-reopen"
                if(phase===0){const p=playlistBrowserButton.mapToItem(null,playlistBrowserButton.width/2,playlistBrowserButton.height/2);phase=1;if(!backend.smokeClick(p.x,p.y,0)){fail("sidebar click");return}}
                else if(phase===1&&smartMixMosaic.visible){
                    if(root.centralView!=="playlists"||libraryMediaPane.visible||!root.centralAllPlaylists||smartMixMosaic.grouped.mix.length!==1||smartMixMosaic.grouped.smart.length!==1||smartMixMosaic.grouped.ordinary.length!==101||smartMixMosaic.grouped.folder.length!==1||smartMixMosaic.cardCount!==104||smartMixMosaic.requested.length>12||smartMixMosaic.cachedCount>32){fail("groups or view geometry");return}
                    if(reopen&&!smartMixMosaic.listMode){fail("mode not persistent");return}
                    if(!reopen){if(!root.setSectionView("playlists",{mode:"artwork-list"})){fail("save list mode");return}}phase=2
                }else if(phase===2&&smartMixMosaic.listMode){
                    const t=smartMixMosaic.cardAt(0);if(!t||t.readyCovers()!==4)return
                    if(root.sectionView("music").mode!=="standard"||root.activeTracks.length!==0){fail("scope or old selection");return}
                    searchBox.text="Folder child";phase=3
                }else if(phase===3){if(smartMixMosaic.cardCount!==1||smartMixMosaic.eligible[0].name!=="Folder child"){fail("playlist filter");return}searchBox.text="";root.openPlaylistFolder("1111111111111111");phase=4}
                else if(phase===4){if(smartMixMosaic.cardCount!==1||smartMixMosaic.eligible[0].name!=="Folder child"){fail("folder group");return}root.openPlaylist(Number(smartMixMosaic.eligible[0].ordinal),"Folder child");phase=5}
                else if(phase===5&&libraryMediaPane.visible){if(backend.heading!=="Folder child"||JSON.stringify(root.trackRows.map(r=>String(r.track_id)))!==JSON.stringify(["1","2","1"])){fail("exact repeat membership");return}root.navStep(true);phase=6}
                else if(phase===6&&smartMixMosaic.visible){if(root.currentPlaylistFolder!=="1111111111111111"||smartMixMosaic.cardCount!==1){fail("back restores folder");return}root.openPlaylistFolder("");root.width=920;root.height=610;phase=7}
                else if(phase===7&&smartMixMosaic.cardCount===104){smartMixMosaic.scrollTo(103);phase=8}
                else if(phase===8){if(!smartMixMosaic.cardAt(103))return;if(smartMixMosaic.cachedCount>32||smartMixMosaic.requested.length>12){fail("bounded summaries");return}smartMixMosaic.scrollTo(0);phase=9}
                else if(phase===9){const t=smartMixMosaic.cardAt(0);if(!t||t.readyCovers()!==4)return;backend.smokeLog("CENTRAL_PLAYLISTS_OK grouped types, original order, search, folder/back, bounded cards, persistent list mode");stop();root.endSmoke()}
            }finally{inside=false}
        }
    }
    // Locale smoke uses only a private synthetic catalog; the same production
    // menu, preference and playlist controls are exercised.
    Timer{
        id:i18nSmoke;interval:150;repeat:true
        running:backend.smokeCapture.length>0&&backend.smokeCaptureMode.startsWith("i18n-")
        property int phase:0;property int ticks:0;property bool inside:false
        function fail(message){backend.smokeLog("I18N_FAIL "+phase+": "+message);stop();Qt.exit(219)}
        onTriggered:{
            if(inside)return;inside=true
            try{
                if(++ticks>120){fail("timeout");return}
                if(backend.busy||!backend.catalog.length)return
                const english=backend.smokeCaptureMode.startsWith("i18n-en")
                const saveFrench=backend.smokeCaptureMode==="i18n-en-save-fr"
                const restoreSystem=backend.smokeCaptureMode==="i18n-fr-save-system"
                if(phase===0){
                    if(fileMenu.title!==(english?"File":"Fichier")){fail("menu: "+fileMenu.title);return}
                    root.browse("music","Morceaux");phase=1
                }else if(phase===1){
                    if(mediaSelector.displayText!==(english?"Music":"Musique")||backend.heading!=="Morceaux"||libraryHeadingLabel.text!==(english?"Songs":"Morceaux")||root.trackRows.length!==2||backend.status!=="2 morceau(x) · sources protégées"||backend.statusPresentation!==(english?"2 song(s) · protected sources":"2 morceau(x) · sources protégées")){fail("localized category, status or raw scope: "+backend.statusPresentation);return}
                    const row=root.playlistRows.find(p=>p.name==="Bibliothèque")
                    if(!row){fail("fixture playlist");return}
                    root.openPlaylist(Number(row.ordinal),row.name);phase=2
                }else if(phase===2){
                    if(libraryHeadingLabel.text!=="Bibliothèque"||backend.systemHeading||JSON.stringify(root.trackRows.map(r=>String(r.track_id)))!==JSON.stringify(["1","2","1"])){fail("playlist name/order changed");return}
                    root.navStep(true);phase=3
                }else if(phase===3){
                    if(libraryHeadingLabel.text!==(english?"Songs":"Morceaux")){fail("back translation");return}
                    preferences.open();phase=4
                }else if(phase===4&&preferences.opened){
                    if(preferences.title!==(english?"Preferences":"Préférences")||prefsTabs.itemAt(0).text!==(english?"General":"Général")){fail("preferences");return}
                    const values=interfaceLanguage.model.map(v=>v.key)
                    if(!["system","fr","en"].every(v=>values.includes(v))){fail("language choices "+JSON.stringify(values));return}
                    if(saveFrench||restoreSystem){
                        const key=saveFrench?"fr":"system"
                        interfaceLanguage.currentIndex=interfaceLanguage.indexOfValue(key)
                        interfaceLanguage.activated(interfaceLanguage.currentIndex)
                        languagePreferenceSave.clicked();phase=5
                    }else{backend.smokeLog("I18N_OK localized menus/category/preferences, exact playlist data");stop();root.endSmoke()}
                }else if(phase===5&&!preferences.opened){
                    if(backend.uiLanguagePreference()!==(saveFrench?"fr":"system")){fail("saved preference");return}
                    backend.smokeLog("I18N_OK saved language using Preferences, no library data changed");stop();root.endSmoke()
                }
            }finally{inside=false}
        }
    }
    // Headless verification/capture is opt-in through a controlled test path.
    Timer {
        interval: 1500; repeat: false
        running: backend.smokeCapture.length > 0 && !backend.busy && backend.catalog.length > 0 && backend.smokeCaptureMode!=="library-chooser" && backend.smokeCaptureMode!=="library-switch" && backend.smokeCaptureMode!=="library-cancel" && backend.smokeCaptureMode!=="itl-create" && backend.smokeCaptureMode!=="itl-oobe-default" && backend.smokeCaptureMode!=="itl-custom-empty" && backend.smokeCaptureMode!=="itl-first-managed" && backend.smokeCaptureMode!=="native-itl-edit" && backend.smokeCaptureMode!=="native-itl-undo" && backend.smokeCaptureMode!=="mpris-smoke" && !["metadata-release-picker","metadata-artwork-owned","metadata-artwork-reopen","metadata-artwork-readonly","metadata-layout-small","playlist-artwork-prefetch"].includes(backend.smokeCaptureMode) && backend.smokeCaptureMode!=="native-batch-metadata" && backend.smokeCaptureMode!=="native-batch-metadata-readonly" && backend.smokeCaptureMode!=="native-itl-folders" && backend.smokeCaptureMode!=="native-itl-folders-readonly" && backend.smokeCaptureMode!=="native-itl-static-smart" && backend.smokeCaptureMode!=="native-itl-static-smart-readonly" && backend.smokeCaptureMode!=="remote-assistant" && backend.smokeCaptureMode!=="siwc-browser" && backend.smokeCaptureMode!=="ai-catalog-bridge" && backend.smokeCaptureMode!=="ai-help-bridge" && backend.smokeCaptureMode!=="ai-help" && backend.smokeCaptureMode!=="native-recommendation-mock" && backend.smokeCaptureMode!=="native-recommendation-readonly" && backend.smokeCaptureMode!=="native-itl-append" && backend.smokeCaptureMode!=="native-itl-managed" && backend.smokeCaptureMode!=="progressive-import" && backend.smokeCaptureMode!=="mini-player" && backend.smokeCaptureMode!=="selection-playlist" && backend.smokeCaptureMode!=="playlist-drag-drop" && backend.smokeCaptureMode!=="native-aac-book" && backend.smokeCaptureMode!=="local-audio-details" && backend.smokeCaptureMode!=="local-audio-details-refuse" && backend.smokeCaptureMode!=="flac-file-text" && backend.smokeCaptureMode!=="mp3-file-text" && backend.smokeCaptureMode!=="native-mixed-review" && backend.smokeCaptureMode!=="section-views" && backend.smokeCaptureMode!=="section-views-reopen" && backend.smokeCaptureMode!=="wapitivisual-smoke" && backend.smokeCaptureMode!=="wapitivisual-central" && backend.smokeCaptureMode!=="central-playlists" && backend.smokeCaptureMode!=="central-playlists-reopen" && backend.smokeCaptureMode!=="smart-mix-mosaic" && backend.smokeCaptureMode!=="wapitiflow" && !backend.smokeCaptureMode.startsWith("itl-open-fallback-") && !backend.smokeCaptureMode.startsWith("i18n-")
        onTriggered: {
            if(backend.smokeCaptureMode.startsWith("large-library")&&largeLibrarySmoke.phase>0)return
            if(backend.smokeCaptureMode==="continuous-dialogs"&&(virtualDialogsSmoke.running||virtualDialogsSmoke.phase>0))return
            if (!root.trackRows.length) { console.error("Empty test catalog"); Qt.exit(1); return }
            if(backend.smokeCaptureMode==="music-view-scope"){
                const labels=mediaSelector.model
                if(!labels.some(x=>x.kind==="music"&&x.title==="Musique")||!labels.some(x=>x.kind==="tracks"&&x.title==="Tous les médias")){Qt.exit(87);return}
                root.browse("music","Musique")
                const musicSnapshot=backend.navigationSnapshot()
                if(root.trackRows.length!==2||root.trackRows.some(r=>r.media_category!=="music")||mediaSelector.currentValue!=="music"){Qt.exit(88);return}
                root.browse("audiobooks","Livres audio")
                const bookSnapshot=backend.navigationSnapshot()
                if(root.trackRows.length!==1||root.trackRows[0].media_category!=="audiobooks"){Qt.exit(89);return}
                root.browse("movies","Films")
                if(root.trackRows.length!==1||root.trackRows[0].media_category!=="movies"){Qt.exit(90);return}
                if(!backend.restoreNavigation(bookSnapshot)||root.trackRows.length!==1||root.trackRows[0].media_category!=="audiobooks"){Qt.exit(91);return}
                if(!backend.restoreNavigation(musicSnapshot)||root.trackRows.length!==2||root.trackRows.some(r=>r.media_category!=="music")){Qt.exit(92);return}
                root.browse("albums","Albums")
                if(root.facetRows.length!==1||String(root.facetRows[0].count)!=="2"||mediaSelector.currentValue!=="music"){Qt.exit(93);return}
                const group=root.facetRows[0];root.openFacet("albums",group.key,group.secondary,group.name)
                const albumSnapshot=backend.navigationSnapshot()
                if(root.trackRows.length!==2||root.trackRows.some(r=>r.media_category!=="music")){Qt.exit(94);return}
                root.browse("artists","Artistes")
                if(root.facetRows.length!==1||String(root.facetRows[0].count)!=="2"){Qt.exit(95);return}
                if(!backend.restoreNavigation(albumSnapshot)||root.trackRows.length!==2||root.trackRows.some(r=>r.media_category!=="music")){Qt.exit(96);return}
                root.browse("tracks","Tous les médias")
                if(root.trackRows.length!==7||mediaSelector.currentValue!=="tracks"){Qt.exit(97);return}
                root.openPlaylist(0,"Mixed fictional list")
                if(root.trackRows.length!==3||root.trackRows[0].track_id!==root.trackRows[2].track_id||root.trackRows[1].media_category!=="audiobooks"){Qt.exit(98);return}
                // The same actual source Action.trigger() is used by the
                // native Plasma menu bridge even when the local menu is hidden.
                showMusicRowsAction.trigger()
                if(!backend.selectedPlaylist||root.trackRows.length!==3||root.trackRows[1].media_category!=="audiobooks"){Qt.exit(107);return}
                root.menuPreference="window"
                if(!backend.smokeKey(Qt.Key_M,2,"m")||root.localMenuVisible){Qt.exit(108);return}
                showAllMediaAction.trigger()
                if(backend.selectedPlaylist||backend.heading!=="Tous les médias"||mediaSelector.currentValue!=="tracks"||root.trackRows.length!==7){Qt.exit(109);return}
                root.toggleColumnBrowser()
                if(!root.columnBrowser||backend.heading!=="Tous les médias"||root.trackRows.length!==7){Qt.exit(110);return}
                showMusicRowsAction.trigger()
                if(backend.heading!=="Morceaux"||mediaSelector.currentValue!=="music"||root.trackRows.length!==2){Qt.exit(111);return}
                root.toggleColumnBrowser()
                if(!root.columnBrowser||mediaSelector.currentValue!=="music"||root.trackRows.length!==2){Qt.exit(112);return}
                root.browse("audiobooks","Livres audio");root.toggleColumnBrowser()
                if(!root.columnBrowser||mediaSelector.currentValue!=="audiobooks"||root.trackRows.length!==1){Qt.exit(113);return}
                showMusicRowsAction.trigger()
                if(!backend.smokeKey(Qt.Key_M,2,"m")||!root.localMenuVisible||root.trackRows.length!==2){Qt.exit(114);return}
                backend.smokeLog("Music-only views and category labels, album count, navigation restore, mixed explicit playlist PASS")
                backend.smokeLog("Actual menu actions and hidden keyboard, Music/All/Audiobooks column scope PASS");root.endSmoke();return
            }
            if(backend.smokeCaptureMode==="media-categories"){
                root.browse("movies","Films");mediaCategorySmoke.start();return
            }
            if(backend.smokeCaptureMode.indexOf("direct-itl")===0){
                if(!backend.directReadonly||!backend.experimentalItl||backend.localEditable||root.trackRows.length<2||backend.appendDroppedPaths("[]")||backend.editTrackInfo('["1"]','{"Name":"must not write"}')){Qt.exit(241);return}
                if(backend.smokeCaptureMode==="direct-itl-mapped"){
                    const raw=JSON.parse(backend.trackInfo(String(root.trackRows[0].track_id)))
                    if(!String(raw.Location||"").includes("/mnt/fictional/")){Qt.exit(242);return}
                }
                const ordinary=root.playlistRows.find(p=>!p.system&&!p.folder&&!p.smart)
                if(!ordinary){Qt.exit(243);return}
                root.openPlaylist(Number(ordinary.ordinal),ordinary.name)
                if(backend.localEditable||root.trackRows.length<2){Qt.exit(244);return}
                if(backend.smokeCaptureMode!=="direct-itl-real"&&
                   (root.trackRows.length<3||String(root.trackRows[0].track_id)!==String(root.trackRows[2].track_id)||String(root.trackRows[0].track_id)===String(root.trackRows[1].track_id))){Qt.exit(245);return}
                backend.smokeLog("Direct ITL read-only playlist selection and repeated item order; rows="+root.trackRows.length)
                Qt.callLater(function(){root.endSmoke()});return
            }
            if(backend.smokeCaptureMode==="external-drop"){
                if(root.externalDropSmokeStarted)return
                root.externalDropSmokeStarted=true
                const urls=backend.smokeDropPayload()
                const p=libraryMediaPane.mapToItem(null,libraryMediaPane.width/2,libraryMediaPane.height/2)
                if(!backend.smokeUrlDrop(p.x,p.y,urls,false)||backend.busy||backend.appendReport.length){Qt.exit(223);return}
                if(!backend.smokeUrlDrop(p.x,p.y,urls,true)){Qt.exit(222);return}
                externalDropSmoke.start()
            }else if(backend.smokeCaptureMode==="thumbnail-queue"){
                root.width=1363;root.height=795;root.browse("albums","Albums");thumbnailQueueSmoke.start()
            }else if(backend.smokeCaptureMode==="window-chrome"){
                windowChromeSmoke.start()
            }else if(backend.smokeCaptureMode==="folder-source-selection"||backend.smokeCaptureMode==="folder-source-import"){
                if(root.folderChoiceSmokeStarted)return
                root.folderChoiceSmokeStarted=true
                folderChoiceSmoke.scenario=JSON.parse(backend.smokeFolderChoice())
                root.chosenSource=folderChoiceSmoke.scenario.child
                root.browsedSource=folderChoiceSmoke.scenario.parent
                root.importCopy=false;root.folderSourceError="";folderImportOptions.open()
                folderChoiceSmoke.start()
            }else if(backend.smokeCaptureMode==="idle-wapiti-light"||backend.smokeCaptureMode==="idle-wapiti-dark"){
                if(backend.smokeCaptureMode==="idle-wapiti-dark"){
                    root.palette.window="#25272b";root.palette.base="#1e2024";root.palette.alternateBase="#2d3035"
                    root.palette.text="#eaecef";root.palette.windowText="#eaecef";root.palette.button="#33363b"
                    root.palette.buttonText="#eaecef";root.palette.placeholderText="#a0a4aa";root.palette.mid="#646970";root.palette.highlight="#417ba6";root.palette.highlightedText="#ffffff"
                }
                idleElk.requestPaint();idleElkSmoke.start()
            }else if(backend.smokeCaptureMode==="recommendation-preview"||backend.smokeCaptureMode==="recommendation-create"||backend.smokeCaptureMode==="recommendation-real"||backend.smokeCaptureMode==="recommendation-direct-real"||backend.smokeCaptureMode==="recommendation-direct"||backend.smokeCaptureMode==="recommendation-direct-cache"||backend.smokeCaptureMode==="recommendation-menu"){
                if(root.recommendationSmokeStarted)return
                root.recommendationSmokeStarted=true
                let i=0
                if(backend.smokeCaptureMode==="recommendation-real"||backend.smokeCaptureMode==="recommendation-direct-real"||backend.smokeCaptureMode==="recommendation-direct-cache"||backend.smokeCaptureMode==="recommendation-menu"){
                    const target=JSON.parse(backend.smokeRecommendationSeed())
                    searchBox.text=target.title;debounce.stop();backend.search(target.title)
                    i=root.trackRows.findIndex(t=>t.track_id===target.id)
                    if(i<0){Qt.exit(240);return}
                }
                root.selectTracks(i,"single")
                if(backend.smokeCaptureMode==="recommendation-menu"){
                    mainMenus.menuAt(0).open();mainMenus.menuAt(0).itemAt(0).subMenu.open()
                    directRecommendationSmoke.start()
                }else if(backend.smokeCaptureMode==="recommendation-direct"||backend.smokeCaptureMode==="recommendation-direct-real"||backend.smokeCaptureMode==="recommendation-direct-cache"){
                    root.directRecommendations();directRecommendationSmoke.start()
                }else{root.openRecommendations();recommendationSmoke.start()}
            }else if(backend.smokeCaptureMode==="global-menu-fallback"||backend.smokeCaptureMode==="global-menu-hidden"||backend.smokeCaptureMode==="global-menu-native"||backend.smokeCaptureMode==="global-menu-loss"){
                const native=backend.smokeCaptureMode==="global-menu-native"||backend.smokeCaptureMode==="global-menu-loss"
                root.updateGlobalMenu()
                if(root.nativeMenuReady!==native||root.localMenuVisible===native){console.error("Menu startup",root.menuHostAvailable,root.nativeMenuReady,root.localMenuVisible);Qt.exit(254);return}
                if(!backend.smokeKey(Qt.Key_M,2,"m")||root.localMenuVisible!==native){Qt.exit(253);return}
                if(!native&&!recoverLocalMenu.visible){Qt.exit(252);return}
                if(backend.smokeCaptureMode==="global-menu-hidden"){root.endSmoke();return}
                if(!root.localMenuVisible){
                    if(!backend.smokeKey(Qt.Key_N,2,"n")||!playlistNameDialog.visible){Qt.exit(247);return}
                    playlistNameDialog.close()
                }
                if(!backend.smokeKey(Qt.Key_M,2,"m")||root.localMenuVisible===native){Qt.exit(251);return}
                if(!native&&recoverLocalMenu.visible){Qt.exit(250);return}
                if(!root.localMenuVisible){
                    if(!backend.smokeKey(Qt.Key_N,2,"n")||!playlistNameDialog.visible){Qt.exit(246);return}
                    playlistNameDialog.close()
                }
                console.log("ROCKDOCK_MENU_TOGGLE_OK",native?"native":"fallback")
                if(backend.smokeCaptureMode==="global-menu-loss"){
                    root.menuPreference="auto";menuLossSmoke.start()
                }else root.endSmoke()
            }else if(backend.smokeCaptureMode.startsWith("triage-")){
                root.openTriage(backend.smokeCaptureMode.startsWith("triage-missing")?"locations":"duplicates")
                if(backend.smokeCaptureMode.endsWith("small")){root.width=900;root.height=600}
                triageSmoke.start()
            }else if(backend.smokeCaptureMode.startsWith("track-removal")){
                if(root.trackRows.length!==3){Qt.exit(224);return}
                root.selectTracks(0,"single");trackRemovalSmoke.removedId=root.trackRows[0].track_id;root.enqueueSelected(false)
                if(!backend.smokeKey(Qt.Key_Delete,0,"")){Qt.exit(225);return}
                if(backend.smokeCaptureMode==="track-removal-small"){root.width=900;root.height=600}
                trackRemovalSmoke.start()
            }else if(backend.smokeCaptureMode==="column-options"){
                root.selectTracks(0,"single")
                if(!backend.editTrackInfo(JSON.stringify([root.trackRows[0].track_id]),JSON.stringify({"Composer":"Compositeur fictif","Album Artist":"Ensemble fictif","BPM":120}))){Qt.exit(171);return}
                if(!backend.smokeKey(Qt.Key_J,2,"j")){Qt.exit(172);return}
                columnOptionSmoke.start()
            }else if(backend.smokeCaptureMode==="large-library"||backend.smokeCaptureMode==="large-library-optimize"||backend.smokeCaptureMode==="large-library-page400"){
                if(backend.pageCount!==400||root.trackRows.length!==100){Qt.exit(164);return}
                if(backend.smokeCaptureMode==="large-library-optimize")optimizeSearchDialog.open()
                largeLibrarySmoke.start()
            }else if(backend.smokeCaptureMode==="keyboard-pages"){
                root.selectTracks(0,"single");keyboardSmoke.start()
            }else if(backend.smokeCaptureMode==="playlist-art"||backend.smokeCaptureMode==="playlist-art-small"){
                const a=root.trackRows.find(r=>r.artist==="Copper Canyon"),b=root.trackRows.find(r=>r.artist==="Electric Pines"),c=root.trackRows.find(r=>r.artist==="Les Lanternes")
                if(!a||!b||!c){Qt.exit(138);return}
                const ids=[a.track_id,b.track_id,c.track_id,a.track_id]
                backend.createLocalPlaylist("Sur la route · sélection fictive")
                backend.appendTracks(backend.selectedOrdinal,JSON.stringify(ids))
                if(backend.smokeCaptureMode==="playlist-art-small"){root.width=900;root.height=600}
                playlistArtSmoke.start()
            }else if(backend.smokeCaptureMode==="playlist-merge-preview"||backend.smokeCaptureMode==="playlist-merge-apply"||backend.smokeCaptureMode==="playlist-merge-blocked"||backend.smokeCaptureMode==="playlist-merge-replay"){
                root.previewImportedPlaylist(backend.smokePlaylistXml());playlistMergeSmoke.start()
            }else if(backend.smokeCaptureMode==="playlist-interop"){
                const entry=root.playlistRows.find(p=>p.editable&&!p.folder&&!p.smart)
                if(!entry){Qt.exit(129);return}
                root.openPlaylist(Number(entry.ordinal),entry.name)
                if(root.trackRows.length!==3||root.trackRows[0].track_id!==root.trackRows[2].track_id||root.trackRows[0].track_id===root.trackRows[1].track_id){Qt.exit(130);return}
                backend.editPlaylistEntry(Number(entry.ordinal),"rename",entry.name+" (local)")
                if(!root.playlistRows.some(p=>p.name===entry.name+" (local)")){Qt.exit(131);return}
                backend.undoPlaylistEdit()
                if(!root.playlistRows.some(p=>p.name===entry.name&&p.persistent_id===entry.persistent_id)){Qt.exit(132);return}
                backend.exportPlaylistXml(Number(entry.ordinal),backend.smokeExportPath());playlistInteropSmoke.start()
            }else if(backend.smokeCaptureMode==="smart-list"){
                root.openSmartDialog(null,"");smartSmoke.start()
            }else if(backend.smokeCaptureMode==="local-folders"){
                root.openFolderDialog("createFolder",null,"");localFolderSmoke.start()
            } else if(backend.smokeCaptureMode==="append-managed"||backend.smokeCaptureMode==="append-managed-options"){
                if(root.trackRows.length!==1||!backend.smokeAppendPath().length){Qt.exit(174);return}
                root.appendSources=[backend.smokeAppendPath()];root.appendIsFolder=true;appendConfirm.open();managedAppendSmoke.start()
            } else if(backend.smokeCaptureMode==="append-incremental"){
                if(root.appendSmokePhase===0){
                    if(root.trackRows.length!==2||!backend.smokeAppendPath().length){Qt.exit(90);return}
                    backend.sortTracks("title");root.appendSmokePhase=1;backend.appendFolder(backend.smokeAppendPath())
                }else{
                    const r=root.appendSummary
                    if(r.added!==1||r.unchanged!==1||r.changed!==1||r.unverified!==0||root.trackRows.length!==3||backend.sortKey!=="title"||!appendReportDialog.opened){console.error("Append check",JSON.stringify(r),root.trackRows.length,backend.sortKey,appendReportDialog.opened);Qt.exit(91);return}
                    root.endSmoke()
                }
            } else if(backend.smokeCaptureMode==="playlist-occurrence"){
                const leaf=root.sidebarPlaylistRows.find(p=>p.name==="Road mix")
                root.openPlaylist(Number(leaf.ordinal),leaf.name)
                if(backend.playlistRevision!=="0"||root.trackRows.length!==3){Qt.exit(81);return}
                root.selectTracks(0,"single")
                if(root.selectedRows().length!==1||root.isRowSelected(root.trackRows[2],2)){Qt.exit(82);return}
                root.selectTracks(2,"toggle")
                if(root.selectedRows().length!==2||root.selectedTrackIds.length!==1||root.isRowSelected(root.trackRows[1],1)){Qt.exit(83);return}
                root.enqueueSelected(false)
                if(root.pendingQueue.length!==2||root.pendingQueue[0].track_id!==root.pendingQueue[1].track_id){Qt.exit(84);return}
                root.pendingQueue=[]
                root.removeSelectedMembers()
                if(!removeMembersDialog.opened||root.stagedRemoval.members.length!==2){Qt.exit(85);return}
                removeMembersDialog.accept()
                if(root.trackRows.length!==1||root.trackRows[0].track_id!=="1"){Qt.exit(86);return}
                backend.undoPlaylistEdit()
                if(root.trackRows.length!==3||root.trackRows[0].track_id!=="2"||root.trackRows[2].track_id!=="2"){Qt.exit(87);return}
                root.selectTracks(2,"single");root.moveSelectedMembers(-1)
                if(root.trackRows[0].track_id!=="2"||root.trackRows[1].track_id!=="2"||root.trackRows[2].track_id!=="1"){Qt.exit(88);return}
                backend.undoPlaylistEdit()
                backend.createLocalPlaylist("Duplicate selected")
                const target=root.localPlaylists.find(p=>p.name==="Duplicate selected")
                root.openPlaylist(Number(leaf.ordinal),leaf.name);root.selectTracks(0,"single");root.selectTracks(2,"toggle")
                backend.appendTracks(Number(target.ordinal),JSON.stringify(root.selectedRows().map(r=>r.track_id)))
                backend.selectPlaylist(Number(target.ordinal),target.name)
                if(root.trackRows.length!==2||root.trackRows.some(r=>r.track_id!=="2")){Qt.exit(89);return}
                root.openPlaylist(Number(leaf.ordinal),leaf.name);root.selectTracks(0,"single");root.selectTracks(2,"toggle")
                root.endSmoke()
            } else if(backend.smokeCaptureMode==="metadata-pointer"){
                let first=songTable.itemAtIndex(0),third=songTable.itemAtIndex(2),fourth=songTable.itemAtIndex(3)
                if(!first||!third||!fourth){Qt.exit(75);return}
                const a=first.mapToItem(null,35,10),b=third.mapToItem(null,35,10),c=fourth.mapToItem(null,35,10)
                if(!backend.smokeClick(a.x,a.y,0)||!backend.smokeClick(b.x,b.y,1)){Qt.exit(76);return}
                if(root.selectedTrackIds.length!==3){console.error("Shift input failed",root.selectedTrackIds);Qt.exit(77);return}
                if(!backend.smokeClick(c.x,c.y,2)||root.selectedTrackIds.length!==4){console.error("Ctrl input failed",root.selectedTrackIds);Qt.exit(78);return}
                if(!backend.smokeClick(c.x,c.y,2)||root.selectedTrackIds.length!==3){Qt.exit(79);return}
                root.openTrackInfo();if(root.infoIds.length!==3){Qt.exit(80);return}
                capturePopup.start()
            } else if(backend.smokeCaptureMode==="metadata-batch"){
                root.selectTracks(0,"single");root.selectTracks(2,"range")
                root.openTrackInfo()
                if(root.infoIds.length!==3||root.infoData.Artist!=="Copper Canyon"||!root.isMixed("Name")||root.isMixed("Genre")){Qt.exit(71);return}
                const ids=JSON.stringify(root.infoIds),untouched=root.trackRows[3].track_id
                root.setInfoValue("Genre","Blues")
                if(!backend.editTrackInfo(ids,JSON.stringify(root.infoPatch))){Qt.exit(72);return}
                if(JSON.parse(backend.trackInfo(untouched)).Genre!=="Rock"||JSON.parse(backend.trackInfo(root.infoIds[0])).Genre!=="Blues"){Qt.exit(73);return}
                if(!backend.undoTrackBatch(ids)||JSON.parse(backend.trackInfo(root.infoIds[0])).Genre!=="Rock"){Qt.exit(74);return}
                infoDialog.close();root.selectTracks(0,"single");root.selectTracks(2,"range");root.openTrackInfo()
                root.setInfoValue("Genre","Blues");root.setInfoValue("Comments","Fictional batch edit")
                capturePopup.start()
            } else if(backend.smokeCaptureMode==="imported-edit"){
                const leaf=root.sidebarPlaylistRows.find(p=>p.name==="Road mix")
                const folder=root.sidebarPlaylistRows.find(p=>p.name==="Rock folder")
                if(!leaf||!leaf.editable||folder.editable){Qt.exit(67);return}
                root.openPlaylist(Number(leaf.ordinal),leaf.name)
                if(!backend.localEditable||root.trackRows.length!==3){Qt.exit(68);return}
                backend.renameLocalPlaylist("Road mix revised")
                backend.appendTracks(Number(leaf.ordinal),JSON.stringify(["3","2"]))
                backend.moveLocalMember(4,-4,"2")
                if(root.trackRows.length!==5||root.trackRows[0].track_id!=="2"||root.trackRows[1].track_id!=="2"||backend.heading!=="Road mix revised"){Qt.exit(69);return}
                backend.deleteLocalPlaylist();backend.undoPlaylistEdit()
                if(root.trackRows.length!==5||backend.heading!=="Road mix revised"||backend.selectedOrdinal!==Number(leaf.ordinal)){Qt.exit(70);return}
                root.endSmoke()
            } else if(backend.smokeCaptureMode==="playlist-tree"){
                let list=root.sidebarPlaylistRows
                const malformed=root.playlistTree([
                    {ordinal:"1",persistent_id:"A",parent_id:"B",folder:true},
                    {ordinal:"2",persistent_id:"B",parent_id:"A",folder:true},
                    {ordinal:"3",persistent_id:"A",parent_id:"B",folder:true},
                    {ordinal:"4",persistent_id:"leaf",parent_id:"A",folder:false},
                ],{},true)
                if(malformed.length!==4||new Set(malformed.map(p=>p.ordinal)).size!==4){Qt.exit(65);return}
                const outer=list.find(p=>p.name==="Family collection"),inner=list.find(p=>p.name==="Rock folder"),leaf=list.find(p=>p.name==="Road mix")
                if(!outer||!outer.folder||outer.depth!==0||!inner||!inner.folder||inner.depth!==1||!leaf||leaf.folder||leaf.depth!==2){Qt.exit(60);return}
                if(list.indexOf(outer)>=list.indexOf(inner)||list.indexOf(inner)>=list.indexOf(leaf)){Qt.exit(61);return}
                root.togglePlaylistFolder(outer)
                if(root.sidebarPlaylistRows.some(p=>p.name==="Road mix"||p.name==="Rock folder")){Qt.exit(62);return}
                root.togglePlaylistFolder(outer)
                if(!root.sidebarPlaylistRows.some(p=>p.name==="Road mix")){Qt.exit(63);return}
                root.openPlaylist(Number(leaf.ordinal),leaf.name)
                if(root.trackRows.length!==3||root.trackRows[0].track_id!=="2"||root.trackRows[1].track_id!=="1"||root.trackRows[2].track_id!=="2"||backend.selectedOrdinal!==Number(leaf.ordinal)){Qt.exit(64);return}
                root.endSmoke()
            } else if(backend.smokeCaptureMode==="navigation"){
                root.browse("albums","Albums");let item=root.facetRows[0]
                root.openFacet("albums",item.key,item.secondary,item.name)
                let title=backend.heading
                if(root.trackRows.length!==4){Qt.exit(53);return}
                root.openDevice();root.navStep(true)
                if(root.deviceView||backend.heading!==title||root.trackRows.length!==4){Qt.exit(54);return}
                root.navStep(true)
                if(backend.mediaCategory!=="albums"||root.facetRows.length!==3){Qt.exit(55);return}
                root.navStep(false)
                if(backend.heading!==title||root.trackRows.length!==4){Qt.exit(56);return}
                root.navStep(false)
                if(!root.deviceView){Qt.exit(57);return}
                root.navStep(true)
                root.browse("tracks","Morceaux");searchBox.text="Highway";debounce.stop();backend.search("Highway")
                backend.sortTracks("title")
                if(root.trackRows.length!==1||root.trackRows[0].title!=="Silver Highway"){Qt.exit(58);return}
                root.browse("artists","Artistes");root.navStep(true)
                if(root.trackRows.length!==1||root.trackRows[0].title!=="Silver Highway"||searchBox.text!=="Highway"||backend.sortKey!=="title"){Qt.exit(59);return}
                root.endSmoke()
            } else if(backend.smokeCaptureMode==="queue-auto"){
                root.playbackTest=true;root.queueAutoTest=true
                root.chooseAndPlay(0)
                root.selectedTrackIds=[root.trackRows[2].track_id];root.enqueueSelected(true)
                queueAutoTimer.first=root.trackRows[0].track_id;queueAutoTimer.second=root.trackRows[2].track_id;queueAutoTimer.third=root.trackRows[1].track_id
                root.browse("albums","Albums");queueAutoTimer.start()
            } else if(backend.smokeCaptureMode==="queue"){
                root.playbackTest=true
                const a=root.trackRows[0].track_id,b=root.trackRows[1].track_id,c=root.trackRows[2].track_id
                root.chooseAndPlay(0)
                root.selectedTrackIds=[c];root.enqueueSelected(true)
                root.selectedTrackIds=[b];root.enqueueSelected(false)
                if(root.pendingQueue.length!==2||root.pendingQueue[0].track_id!==c){Qt.exit(41);return}
                root.moveQueue(1,-1);root.moveQueue(0,1)
                root.browse("albums","Albums")
                root.advancePlayback(false)
                if(root.playingTrackId!==c||root.pendingQueue.length!==1){Qt.exit(42);return}
                root.advancePlayback(false)
                if(root.playingTrackId!==b||root.pendingQueue.length!==0){Qt.exit(43);return}
                root.advancePlayback(false)
                if(root.playingTrackId!==b||root.contextIndex!==1){Qt.exit(44);return}
                root.stepTrack(-1)
                if(root.playingTrackId!==b||root.pendingQueue[0].track_id!==b){Qt.exit(45);return}
                root.advancePlayback(false);root.advancePlayback(false)
                if(root.playingTrackId!==c||root.contextIndex!==2){Qt.exit(46);return}
                const page=JSON.parse(backend.playbackPage(0))
                if(page.rows.length!==12||page.rows[0].track_id!==a){Qt.exit(47);return}
                root.browse("tracks","Morceaux")
                root.selectedTrackIds=[root.trackRows[4].track_id,root.trackRows[5].track_id];root.enqueueSelected(false)
                queuePopup.open();queuePreviewCapture.start()
            } else if(backend.smokeCaptureMode==="continuous-dialogs"){
                root.openTriage("locations");virtualDialogsSmoke.start()
            } else if(backend.smokeCaptureMode==="android-folder-smoke"||backend.smokeCaptureMode==="android-portable-smoke"){
                root.openDevice();root.deviceSection="android";androidDevicePage.startSmoke(backend.smokeCaptureMode==="android-portable-smoke")
            } else if(backend.smokeCaptureMode==="cd-import-mock"){
                root.openDevice();root.deviceSection="cdimport";cdImportPage.startSmoke()
            } else if(backend.smokeCaptureMode==="device-idle"){
                root.openDevice()
                if(backend.busy||backend.usbReport.length||backend.usbModel.length||player.source.toString().length||player.playbackState!==MediaPlayer.StoppedState||root.usbStatus!=="Détection USB non lancée"){Qt.exit(221);return}
                capturePopup.start()
            } else if(backend.smokeCaptureMode==="reveal-directory"){
                const row=root.trackRows.findIndex(r=>r.track_id==="1")
                if(row<0||backend.revealMedia("2")||backend.mediaDirectory("1").length===0){Qt.exit(215);return}
                root.selectTracks(row,"single")
                if(root.selectedRows().length!==1){Qt.exit(216);return}
                root.openSelectedMediaDirectory()
                if(!backend.status.includes("Demande d’affichage")){Qt.exit(217);return}
                capturePopup.start()
            } else if(backend.smokeCaptureMode.startsWith("historical-migration-")){
                if(historicalMigrationSmoke.started)return
                historicalMigrationSmoke.started=true
                if(!backend.directReadonly||backend.nativeEditable){Qt.exit(247);return}
                historicalMigrationSmoke.initialIndex=backend.catalog
                root.openLocationReview(JSON.parse(backend.smokeLocationRules()||"[]"));historicalMigrationSmoke.start()
            } else if(["location-preview","location-apply","location-blocked","location-edit","location-small","location-undo","location-clipboard","location-keyboard","location-error"].includes(backend.smokeCaptureMode)){
                if(backend.smokeCaptureMode==="location-small"){root.width=900;root.height=600}
                const rules=JSON.parse(backend.smokeLocationRules()||"[]");root.openLocationReview(rules);locationSmoke.start()
            } else if(backend.smokeCaptureMode==="missing-playback"){
                root.playbackTest=true
                if(root.activeTracks.length!==3){Qt.exit(93);return}
                root.chooseAndPlay(0);missingPlaybackSmoke.start()
            } else if(backend.smokeCaptureMode==="resume-write"||backend.smokeCaptureMode==="resume-read"){
                root.playbackTest=true
                if(backend.smokeCaptureMode==="resume-write"){
                    if(backend.rememberPlayback||backend.resumeAvailable){Qt.exit(197);return}
                    if(!backend.savePreferences(backend.copyMode,backend.mediaParent,backend.mediaName,backend.libraryName,backend.preferredVolume,backend.tableLayout,true)){Qt.exit(198);return}
                    root.chooseAndPlay(0);resumeSmoke.start()
                }else{
                    if(!backend.rememberPlayback||!backend.resumeAvailable||player.source.toString().length||player.playbackState!==MediaPlayer.StoppedState){Qt.exit(199);return}
                    const c=JSON.parse(backend.resumeCandidate());if(!c.row||c.position<1200){Qt.exit(200);return}
                    root.resumeBookmarked();resumeSmoke.start()
                }
            } else if(backend.smokeCaptureMode==="shuffle-pages"){
                root.playbackTest=true
                root.setShuffle(true);root.chooseAndPlay(99)
                if(!root.shuffleActive||root.shuffleRemaining!==103){console.error("Shuffle start",root.shuffleRemaining);Qt.exit(178);return}
                const initial=root.playingTrackId,expected=root.shufflePreview[0],manual=root.trackRows[2]
                root.pendingQueue=[manual];root.advancePlayback(false)
                if(root.playingTrackId!==manual.track_id||root.shuffleRemaining!==103){Qt.exit(179);return}
                root.advancePlayback(false)
                if(root.playingTrackId!==expected.track_id||root.shuffleRemaining!==102){Qt.exit(180);return}
                root.repeatMode="one";root.advancePlayback(true)
                if(root.playingTrackId!==expected.track_id||root.shuffleRemaining!==102){Qt.exit(181);return}
                root.repeatMode="off";root.browse("albums","Albums")
                let seen={99:true};seen[expected.scope_index]=true
                for(let i=0;i<102;i++){
                    const r=JSON.parse(backend.takeShuffle(false));
                    if(!r.ok||!r.row||seen[r.row.scope_index]){console.error("Shuffle duplicate",JSON.stringify(r));Qt.exit(182);return}
                    seen[r.row.scope_index]=true
                }
                if(Object.keys(seen).length!==104||JSON.parse(backend.takeShuffle(false)).row!==null){Qt.exit(183);return}
                const next=JSON.parse(backend.takeShuffle(true))
                if(!next.ok||!next.row||next.remaining!==103){Qt.exit(184);return}
                root.shufflePreview=next.preview;root.shuffleRemaining=next.remaining;root.repeatMode="all";if(!root.playRow(next.row,true)){Qt.exit(192);return};root.lastShuffleRow=next.row;queuePopup.open();queuePreviewCapture.start()
            } else if(backend.smokeCaptureMode==="shuffle-auto"){
                root.playbackTest=true;root.queueAutoTest=true
                root.setShuffle(true);root.repeatMode="one";root.chooseAndPlay(0)
                if(!root.shuffleActive||root.shuffleRemaining<1){Qt.exit(193);return}
                shuffleAutoTimer.first=root.playingTrackId;shuffleAutoTimer.second=root.shufflePreview[0].track_id
                shuffleAutoTimer.remaining=root.shuffleRemaining;shuffleAutoTimer.start()
            } else if(backend.smokeCaptureMode==="shuffle-repeat"){
                root.playbackTest=true
                const a=root.trackRows[0].track_id,b=root.trackRows[1].track_id
                backend.createLocalPlaylist("Alternance fictive")
                backend.appendTracks(backend.selectedOrdinal,JSON.stringify([a,b,a]))
                root.setShuffle(true);root.chooseAndPlay(0)
                if(!root.shuffleActive||root.shuffleRemaining!==2){Qt.exit(185);return}
                const positions=[root.nowPlayingRow.position]
                root.advancePlayback(false);positions.push(root.nowPlayingRow.position)
                root.advancePlayback(false);positions.push(root.nowPlayingRow.position)
                if(new Set(positions).size!==3||root.shuffleRemaining!==0){Qt.exit(186);return}
                const last=root.playingTrackId
                root.repeatMode="all";root.advancePlayback(true)
                if(root.playingTrackId===last||root.shuffleRemaining!==2){Qt.exit(187);return}
                root.repeatMode="one";const id=root.playingTrackId;root.advancePlayback(true)
                if(root.playingTrackId!==id||root.shuffleRemaining!==2){Qt.exit(188);return}
                root.stepTrack(-1);if(!root.pendingQueue.length){Qt.exit(189);return};root.advancePlayback(false)
                if(root.playingTrackId!==id||root.shuffleRemaining!==2){Qt.exit(190);return}
                const currentIndex=root.lastShuffleRow.scope_index
                root.setShuffle(false)
                if(root.shuffleActive||root.contextIndex!==currentIndex||root.playbackContext[root.contextIndex].track_id!==id){Qt.exit(191);return}
                root.endSmoke()
            } else if(backend.smokeCaptureMode==="queue-pages"){
                root.playbackTest=true
                const current=root.trackRows[99].track_id
                root.chooseAndPlay(99)
                if(root.playingTrackId!==current){Qt.exit(48);return}
                root.browse("albums","Albums")
                root.advancePlayback(false)
                if(root.contextOffset!==100||root.contextIndex!==0||root.playbackContext.length!==4||root.playingTrackId===current){Qt.exit(49);return}
                root.contextIndex=3;root.repeatMode="all";root.advancePlayback(true)
                if(root.contextOffset!==0||root.contextIndex!==0){Qt.exit(50);return}
                root.repeatMode="one";const id=root.playingTrackId;root.advancePlayback(true)
                if(root.playingTrackId!==id){Qt.exit(51);return}
                root.endSmoke()
            } else if(backend.smokeCaptureMode==="rangeOptions"){
                root.rangeTest=true;root.playbackTest=true
                let id=root.trackRows[root.trackRows.length-1].track_id
                if(!backend.editTrackInfo(JSON.stringify([id]),JSON.stringify({"Start Time":800,"Stop Time":1600,"Volume Adjustment":-50}))){Qt.exit(31);return}
                root.chooseAndPlay(root.trackRows.length-1);rangeTestTimer.start()
            } else if (backend.smokeCaptureMode==="iosnative") {
                if(root.iosSmokePhase===0&&backend.nativeEditable){root.iosSmokePhase=1;root.deviceView=true;root.deviceSection="iossnapshot";root.iosDbPath=backend.smokeIosDb();root.iosWalPath=backend.smokeIosWal();root.iosExaminedSource=root.iosDbPath;backend.inspectIosSnapshot(root.iosDbPath,root.iosWalPath,false,"200")}
                else if(root.iosSmokePhase===1&&root.iosReport.selected_playlist){root.iosSmokePhase=2;root.iosReviewCurrent=true;backend.reviewOwnedIosSnapshot(root.iosDbPath,root.iosWalPath,false,"200","Synthetic owned iPad list")}
                else if(root.iosSmokePhase===2&&root.iosReview.host_owned_itl&&root.iosReview.local_import_eligible_after_independent_review&&root.iosReview.matching_candidates===3){root.iosSmokePhase=3;backend.importReviewedOwnedIos(root.iosDbPath,root.iosWalPath,false,"200",root.iosReview.review_token,"Synthetic owned iPad list",true);root.deviceView=false}
                else if(root.iosSmokePhase===3&&backend.nativeEditable&&root.trackRows.length===3&&root.trackRows[0].track_id===root.trackRows[2].track_id&&root.trackRows[0].track_id!==root.trackRows[1].track_id){backend.smokeLog("Native ITL copied Music playlist A–B–A import PASS");root.endSmoke()}
                else { backend.smokeLog("Native iPad import phase "+root.iosSmokePhase+": "+backend.status);Qt.exit(196) }
            } else if (backend.smokeCaptureMode==="iosreview") {
                if(root.iosSmokePhase===0){root.iosSmokePhase=1;root.deviceView=true;root.deviceSection="iossnapshot";root.iosDbPath=backend.smokeIosDb();root.iosWalPath=backend.smokeIosWal();backend.inspectIosSnapshot(root.iosDbPath,root.iosWalPath,false,"200")}
                else if(root.iosSmokePhase===1&&root.iosReport.selected_playlist){root.iosSmokePhase=2;root.iosReviewCurrent=true;backend.reviewIosSnapshot(root.iosDbPath,root.iosWalPath,false,"200")}
                else if(root.iosSmokePhase===2&&root.iosReview.local_import_eligible_after_independent_review&&root.iosReview.matching_candidates===4){root.iosSmokePhase=3;backend.importReviewedIos(root.iosDbPath,root.iosWalPath,false,"200",root.iosReview.review_token,"Synthetic reviewed iPad list",true);root.deviceView=false}
                else if(root.iosSmokePhase===3&&root.trackRows.length===4&&root.trackRows[0].track_id==="2"&&root.trackRows[2].track_id==="2")root.endSmoke()
                else Qt.exit(28)
            } else if (backend.smokeCaptureMode==="toolbar-art"||backend.smokeCaptureMode==="toolbar-art-small") {
                root.playbackTest=true
                if(backend.smokeCaptureMode==="toolbar-art-small"){root.width=900;root.height=600}
                const id=root.trackRows[0].track_id
                if(!backend.setCover(id,backend.smokeCoverPath())){Qt.exit(27);return}
                root.chooseAndPlay(0);toolbarArtCapture.start()
            } else if (backend.smokeCaptureMode==="iossnapshot") {
                if(root.iosSmokePhase===0){root.iosSmokePhase=1;root.deviceView=true;root.deviceSection="iossnapshot";root.iosDbPath=backend.smokeIosDb();root.iosWalPath=backend.smokeIosWal();backend.inspectIosSnapshot(root.iosDbPath,root.iosWalPath,false,"")}
                else if(root.iosSmokePhase===1&&root.iosReport.status==="experimental_readonly"){root.iosSmokePhase=2;backend.inspectIosSnapshot(root.iosDbPath,root.iosWalPath,false,"200")}
                else if(root.iosSmokePhase===2&&root.iosReport.selected_playlist&&root.iosReport.selected_playlist.member_count===4){root.endSmoke()}
                else Qt.exit(26)
            } else if (backend.smokeCaptureMode==="toolbar-small") {root.width=900;root.height=600;capturePopup.start()}
            else if (backend.smokeCaptureMode==="drag") {
                if(!root.labCapturePending){
                    backend.createLocalPlaylist("Fictional drag list")
                    root.browse("tracks","Morceaux")
                    root.labCapturePending=true;dragCapture.start()
                }
            } else if(backend.smokeCaptureMode.startsWith("album-caption")){
                if(backend.smokeCaptureMode==="album-caption-reference"){root.width=1100;root.height=725}
                if(backend.smokeCaptureMode==="album-caption-small"){root.width=900;root.height=600}
                root.browse("albums","Albums");albumCaptionSmoke.start()
            } else if(backend.smokeCaptureMode==="sidecar"){
                const id=root.trackRows[0].track_id
                const cover=backend.coverUri(id)
                if(!cover.startsWith("data:image/png")){Qt.exit(100);return}
                if(!backend.removeCover(id)||backend.coverUri(id)!==""){Qt.exit(101);return}
                if(!backend.restoreCoverDefault(id)||backend.coverUri(id)!==cover){Qt.exit(102);return}
                root.browse("albums","Albums");sidecarCapture.start()
            } else if (backend.smokeCaptureMode==="thumb") {
                if(!root.labCapturePending){
                    const id=JSON.parse(backend.syncFacets("albums","",0)).rows[0].representative
                    if(!backend.setCover(id,backend.smokeCoverPath())){Qt.exit(22);return}
                    root.labCapturePending=true
                    backend.browseMedia("albums","Albums")
                    backend.requestThumbnail(id)
                    thumbCapture.start()
                }
            } else if (backend.smokeCaptureMode==="columns") {
                root.toggleColumnBrowser()
                root.pickColumn("genre",{key:"Rock"})
                root.pickColumn("artist",{key:"Copper Canyon"})
                backend.sortTracks("title")
                if(root.trackRows.length!==4||root.trackRows[0].title!=="At the Crossroads"){Qt.exit(21);return}
                capturePopup.start()
            } else if (backend.smokeCaptureMode==="selection") {
                if(!root.labCapturePending){
                    root.labCapturePending=true;root.deviceView=true;root.deviceSection="music";root.syncAll=false
                    const key=JSON.stringify(["genres","Rock",""]);let o={};o[key]={kind:"genres",key:"Rock",secondary:""};root.selectedSyncFacets=o;root.previewSyncSelection()
                }else if(root.syncPreview.unique_tracks===12)root.endSmoke()
                else Qt.exit(20)
            } else if (backend.smokeCaptureMode==="usb") {
                if(!root.labCapturePending){root.labCapturePending=true;root.deviceView=true;root.deviceSection="summary";backend.discoverUsb()}
                else if(root.usbReport.status)root.endSmoke()
            } else if (["lab","lab-capacity","lab-profile"].indexOf(backend.smokeCaptureMode)>=0) {
                if(!root.labCapturePending){
                    root.labCapturePending=true;root.deviceView=true;root.deviceSection="lab"
                    if(backend.smokeCaptureMode==="lab-capacity"){labTarget.currentIndex=1;labCapacity.currentIndex=2;labFault.currentIndex=2}
                    else if(backend.smokeCaptureMode==="lab-profile"){labTarget.currentIndex=2;labCapacity.currentIndex=1;labFault.currentIndex=3}
                    backend.runLabProfile(labTarget.currentValue,labCapacity.currentValue,labFault.currentValue)
                }else if(root.labReport.lab_only){
                    const r=root.labReport
                    if(backend.smokeCaptureMode==="lab-capacity"&&(r.status!=="blocked_capacity"||r.used!==128||r.final_revision!==1||r.physical_device_access!==false)){Qt.exit(98);return}
                    if(backend.smokeCaptureMode==="lab-profile"&&(r.status!=="committed"||r.target_profile!=="iphone"||r.used!==768||r.resumed!=="AlreadyCommitted"||r.physical_device_access!==false)){Qt.exit(99);return}
                    root.endSmoke()
                }
            } else if (["file-artwork-original","file-artwork-current"].includes(backend.smokeCaptureMode)) {
                if(fileArtworkOriginalSmoke.running)return
                songTable.currentIndex=0;root.selectedTrackIds=[root.trackRows[0].track_id];root.openTrackInfo();infoTabs.currentIndex=1
                if(!fileArtworkOriginalButton.enabled||root.infoIds.length!==1){Qt.exit(75);return}
                if(backend.smokeCaptureMode==="file-artwork-current"){if(!embedDisplayedCoverButton.enabled){Qt.exit(75);return}embedDisplayedCoverButton.clicked()}else{root.fileArtworkId=root.infoIds[0];root.fileArtworkImage=backend.smokeCoverPath();root.fileArtworkWaiting=true;backend.previewFileArtwork(root.fileArtworkId,root.fileArtworkImage)}fileArtworkOriginalSmoke.start()
            } else if (backend.smokeCaptureMode==="artwork") {
                songTable.currentIndex=0;root.selectedTrackIds=[root.trackRows[0].track_id];root.openTrackInfo()
                if(!backend.setCover(root.infoIds[0],backend.smokeCoverPath())){Qt.exit(15);return}
                infoTabs.currentIndex=1
                if(!root.coverData.startsWith("data:image/png;base64,")){Qt.exit(16);return}
                coverCapture.start()
            } else if (backend.smokeCaptureMode==="tagcopy") {
                if(!root.labCapturePending){
                    songTable.currentIndex=0;root.selectedTrackIds=[root.trackRows[0].track_id];root.openTrackInfo();root.showTaggedCopy();root.labCapturePending=true
                    if(!root.tagProposal.format){Qt.exit(18);return}
                    backend.exportTaggedCopy(root.infoIds[0],backend.smokeTagPath(),false)
                }else if(backend.status.startsWith("Nouvelle copie"))root.endSmoke()
                else Qt.exit(19)
            } else if (backend.smokeCaptureMode==="metadata") {
                songTable.currentIndex=0
                let id=root.trackRows[0].track_id
                if (!backend.editTrackInfo(JSON.stringify([id]),JSON.stringify({"Artist":"Fictional edited artist","Genre":"Rock"}))) {Qt.exit(12);return}
                if (JSON.parse(backend.trackInfo(id)).Artist!=="Fictional edited artist") {Qt.exit(13);return}
                if (!backend.undoTrackInfo(id)) {Qt.exit(14);return}
                songTable.currentIndex=0;root.selectedTrackIds=[root.trackRows[0].track_id];root.openTrackInfo();capturePopup.start()
            } else if (backend.smokeCaptureMode==="preferences") {
                preferences.open();prefsTabs.currentIndex=2;capturePopup.start()
            } else if (backend.smokeCaptureMode==="import-options") {
                root.importCopy=true;root.importMediaParent=backend.mediaParent;root.importMediaName=backend.mediaName
                folderImportOptions.open();capturePopup.start()
            } else if (backend.smokeFacet) {
                backend.browseMedia("artists","Artistes")
                if (root.facetRows.length!==3) {Qt.exit(7);return}
                const first=root.facetRows[0]
                backend.chooseFacet("artists",first.key,first.secondary,first.name)
                if (root.trackRows.length!==4) {Qt.exit(8);return}
                backend.browseMedia("albums","Albums")
                if (root.facetRows.length!==3) {Qt.exit(9);return}
                root.endSmoke()
            } else if (backend.smokePlaylist) {
                const a=root.trackRows[0].track_id
                const b=root.trackRows[1].track_id
                backend.createLocalPlaylist("Fictional road mix")
                let id=Number(root.localPlaylists[0].ordinal)
                backend.addToLocalPlaylist(id,a)
                backend.addToLocalPlaylist(id,b)
                backend.addToLocalPlaylist(id,a)
                backend.moveLocalMember(1,-1,b)
                backend.renameLocalPlaylist("Fictional edited mix")
                if (root.trackRows.length!==3 || root.trackRows[0].track_id!==b || root.trackRows[1].track_id!==a || root.trackRows[2].track_id!==a) {Qt.exit(5);return}
                backend.deleteLocalPlaylist()
                backend.undoPlaylistEdit()
                if (root.trackRows.length!==3) {Qt.exit(6);return}
                root.endSmoke()
            } else if (backend.smokePlayback) {
                root.playbackTest = true
                root.chooseAndPlay(0)
                playbackCheck.start()
            } else root.endSmoke()
        }
    }
    Timer {
        id:mediaCategorySmoke;interval:100;repeat:true;property int phase:0;property int ticks:0
        onTriggered:{
            if(++ticks>160){stop();console.error("Media category smoke timeout",phase,player.position,backend.status);Qt.exit(71);return}
            if(!audio.muted){stop();Qt.exit(72);return}
            if(phase===0&&root.trackRows.length===1&&root.trackRows[0].media_category==="movies"){
                root.chooseAndPlay(0);phase=1
            }else if(phase===1&&player.hasVideo&&videoWindow.opened&&mediaVideoOutput.sourceRect.width>0&&player.position>100){
                backend.smokeLog("Movie category and native video output active; physical audio muted")
                if(!backend.captureSmoke()){stop();Qt.exit(73);return}
                videoWindow.close();player.stop();root.browse("audiobooks","Livres audio");phase=2
            }else if(phase===2&&root.trackRows.length===1&&root.trackRows[0].media_category==="audiobooks"){
                root.chooseAndPlay(0);phase=3
            }else if(phase===3&&player.position>100&&!player.hasVideo&&player.playbackState===MediaPlayer.PlayingState&&root.nowPlayingRow.media_category==="audiobooks"){
                backend.smokeLog("Audiobook category and silent native playback active")
                player.stop();root.browse("books","Livres");phase=4
            }else if(phase===4&&root.trackRows.length===1&&root.trackRows[0].media_category==="books"){
                if(!backend.bookUri(root.trackRows[0].track_id).endsWith("fixture.pdf")){stop();Qt.exit(74);return}
                // Deliberately do not launch an external reader in smoke mode.
                backend.smokeLog("Book category and guarded local PDF reference active; reader not launched")
                stop();backend.smokeLog("WAPITITUNE_MEDIA_CATEGORIES_OK");Qt.quit()
            }
        }
    }
    Timer{
        id:fileArtworkOriginalSmoke;interval:100;repeat:true;property int phase:0;property int ticks:0
        onTriggered:{
            if(++ticks>200){stop();backend.smokeLog("Original artwork smoke timeout: "+backend.status);Qt.exit(76);return}
            if(phase===0&&fileArtworkConfirm.opened){
                const p=root.fileArtworkPlan
                if(fileArtworkConfirmed.checked||fileArtworkApplyButton.enabled||!String(p.source||"").endsWith("fixture.mp3")||!String(p.backup||"").includes("wapititune-backup")||p.new_cover?.fully_decoded!==true||p.source_untouched!==true){stop();Qt.exit(77);return}
                if(!backend.captureSmoke()){stop();Qt.exit(78);return}
                backend.smokeLog("Explicit original artwork review visible; replacement disabled until checkbox")
                fileArtworkConfirmed.checked=true
                if(!fileArtworkApplyButton.enabled){stop();Qt.exit(79);return}
                fileArtworkApplyButton.clicked();phase=1
            }else if(phase===1&&fileArtworkResult.opened){
                const r=root.fileArtworkAnswer
                if(r.changed!==true||r.audio_payload_verified!==true||r.unrelated_tag_payloads_verified!==true||r.catalog_untouched!==true||r.backup_sha256!==r.source_sha256_before){stop();Qt.exit(80);return}
                backend.smokeLog("WAPITITUNE_FILE_ARTWORK_ORIGINAL_OK");stop();Qt.quit()
            }
        }
    }
    Timer{
        id:missingPlaybackSmoke;interval:120;repeat:true;property int phase:0;property int ticks:0
        onTriggered:{
            if(++ticks>100){stop();Qt.exit(93);return}
            const a=root.activeTracks[0],b=root.activeTracks[1],c=root.activeTracks[2]
            if(phase===0&&player.playbackState===MediaPlayer.PlayingState){
                if(root.playingTrackId!==a.track_id||root.contextIndex!==0){stop();Qt.exit(94);return}
                root.chooseAndPlay(1);phase=1
            }else if(phase===1&&playbackError.opened){
                if(playbackError.failedTrack.track_id!==b.track_id||!playbackError.referenceProblem||root.playingTrackId!==a.track_id||root.contextIndex!==0||!playbackFailureLocations.visible){stop();Qt.exit(95);return}
                backend.smokeLog("Missing selected track dialog visible; playing scope preserved")
                if(!backend.captureSmoke()){stop();Qt.exit(96);return}
                playbackError.accept();phase=2
            }else if(phase===2&&!playbackError.opened){
                root.pendingQueue=[b,c];root.advancePlayback(false);phase=3
            }else if(phase===3&&playbackError.opened){
                if(root.pendingQueue.length!==2||root.playingTrackId!==a.track_id||!playbackFailureQueue.visible){stop();Qt.exit(97);return}
                playbackFailureQueue.clicked();phase=4
            }else if(phase===4&&queuePopup.opened){
                if(root.pendingQueue.length!==2||root.pendingQueue[0].track_id!==b.track_id){stop();Qt.exit(98);return}
                // Explicitly discard only the failed queue occurrence, not
                // the library track or any audio file.
                root.removeQueue(0);queuePopup.close();root.advancePlayback(false);phase=5
            }else if(phase===5&&root.playingTrackId===c.track_id&&player.playbackState===MediaPlayer.PlayingState){
                if(root.pendingQueue.length!==0||root.playbackContext.length!==3){stop();Qt.exit(99);return}
                backend.smokeLog("WAPITITUNE_MISSING_PLAYBACK_OK");stop();Qt.quit()
            }
        }
    }
    Timer{id:queuePreviewCapture;interval:500;onTriggered:{if(upcomingList.count<1||upcomingList.height<50||upcomingList.contentHeight<25){Qt.exit(66);return}root.endSmoke()}}
    Timer{id:columnOptionSmoke;interval:220;repeat:true;property int phase:0;property int composerIndex:-1
        function click(item){const p=item.mapToItem(null,item.width/2,item.height/2);return backend.smokeClick(p.x,p.y,0)}
        onTriggered:{
            if(phase===0){
                if(!viewOptions.opened||columnOptionRepeater.count!==21){Qt.exit(173);return}
                composerIndex=root.proposedTableLayout.order.indexOf("composer")
                const item=columnOptionRepeater.itemAt(composerIndex)
                if(!item||item.checkbox.checked){Qt.exit(174);return}
                columnOptionScroll.contentItem.contentY=Math.min(columnOptionScroll.contentItem.contentHeight-columnOptionScroll.height,Math.max(0,item.y-25));phase=1
            }else if(phase===1){
                const item=columnOptionRepeater.itemAt(composerIndex)
                stop();phase=2;if(!click(item.checkbox)){Qt.exit(175);return}start()
            }else if(phase===2){
                if(root.proposedTableLayout.hidden.indexOf("composer")>=0){Qt.exit(176);return}
                const item=columnOptionRepeater.itemAt(composerIndex)
                stop();phase=3;if(!click(item.moveUpButton)){Qt.exit(177);return}start()
            }else if(phase===3){
                if(root.proposedTableLayout.order.indexOf("composer")!==composerIndex-1){Qt.exit(178);return}
                stop();phase=4;if(!click(viewOptions.standardButton(Dialog.Ok))){Qt.exit(179);return}start()
            }else if(phase===4){
                if(viewOptions.opened||root.tableLayout.hidden.indexOf("composer")>=0||root.tableLayout.order.indexOf("composer")!==composerIndex-1){Qt.exit(180);return}
                backend.sortTracks("composer");backend.sortTracks("composer")
                if(root.trackRows[0].composer!=="Compositeur fictif"){Qt.exit(181);return}
                viewOptions.open();phase=5
            }else if(phase===5&&viewOptions.opened){
                const item=columnOptionRepeater.itemAt(composerIndex-1)
                columnOptionScroll.contentItem.contentY=Math.min(columnOptionScroll.contentItem.contentHeight-columnOptionScroll.height,Math.max(0,item.y-70))
                phase=6
            }else if(phase===6){stop();root.endSmoke()}
        }
    }
    Timer{id:largeLibrarySmoke;interval:50;repeat:true;property int phase:0;property int ticks:0;property bool firstReady:false;property real startMs:0;property real resultMs:0
        onTriggered:{
            ticks++;if(ticks>200){backend.smokeLog("Large library test timeout "+phase+" "+backend.status+" "+JSON.stringify([facetGrid.contentY,facetGrid.originY,facetGrid.count,facetGrid.width,facetGrid.height,facetGrid.indexAt(1,facetGrid.contentY+2),Object.keys(root.facetWindows)]));Qt.exit(165);return}
            if(phase===0){
                if(backend.smokeCaptureMode==="large-library-optimize"){
                    if(!optimizeSearchDialog.opened){Qt.exit(166);return}
                    const b=optimizeSearchDialog.standardButton(Dialog.Ok)
                    if(!b.enabled){Qt.exit(167);return}
                    startMs=backend.smokeMonotonicMs();phase=1
                    b.click()
                }else phase=2
            }else if(phase===1&&!backend.busy&&!optimizeSearchDialog.visible){
                backend.smokeLog("Qt metadata-only old-catalog upgrade elapsed "+(backend.smokeMonotonicMs()-startMs).toFixed(2)+" ms");phase=2
            }else if(phase===2){
                stop();phase=99;backend.sortTracks("title");root.selectTracks(0,"single")
                startMs=backend.smokeMonotonicMs()
                backend.smokeKey(Qt.Key_End,2,"")
                if(!root.continuousTracks||songTable.count!==40000||songTable.currentIndex!==39999||root.currentRow?.track_id!=="40000"){backend.smokeLog("end failure "+[root.continuousTracks,songTable.count,songTable.currentIndex,root.currentRow?.track_id]);Qt.exit(168);return}
                backend.smokeLog("Native Ctrl+End to global row 40000: "+(backend.smokeMonotonicMs()-startMs).toFixed(2)+" ms")
                phase=4;start()
            }else if(phase===4){
                if(!root.currentRow||root.currentRow.track_id!=="40000"){backend.smokeLog("end after prefetch "+JSON.stringify([root.currentRow,songTable.currentIndex,Object.keys(root.trackWindows)]));Qt.exit(168);return}
                if(backend.smokeCaptureMode==="large-library-page400"){stop();root.endSmoke();return}
                songTable.positionViewAtIndex(20000,ListView.Beginning);virtualPrefetch.restart();phase=5
            }else if(phase===5){
                if(!root.virtualRow(20000))return
                if(Object.keys(root.trackWindows).length>5||root.selectedRows().length!==1||root.selectedRows()[0].track_id!=="40000"){backend.smokeLog("mid selection "+JSON.stringify([Object.keys(root.trackWindows),root.selectedRows().map(r=>r.track_id),songTable.currentIndex]));Qt.exit(168);return}
                root.selectTracks(99,"single");root.selectTracks(101,"range")
                if(root.selectedRows().map(r=>r.track_id).join(",")!=="100,101,102"){backend.smokeLog("range "+JSON.stringify(root.selectedRows().map(r=>r.track_id)));Qt.exit(168);return}
                backend.sortTracks("title");root.selectTracks(0,"single")
                if(root.currentRow?.track_id!=="40000"){backend.smokeLog("sort "+JSON.stringify([root.currentRow,backend.sortKey,backend.sortDescending]));Qt.exit(168);return}
                backend.smokeKey(Qt.Key_F,2,"f")
                if(!searchBox.activeFocus){Qt.exit(169);return}
                startMs=backend.smokeMonotonicMs();backend.smokeKey(Qt.Key_F,0,"Fictional title 39999");phase=3;start()
            }else if(phase===3&&root.trackRows.length===1&&root.trackRows[0].title==="Fictional title 39999"){
                resultMs=backend.smokeMonotonicMs()-startMs
                if(backend.pageCount!==1||backend.pageIndex!==0){Qt.exit(170);return}
                backend.smokeLog("Native search input to one visible result (120ms debounce + poll): "+resultMs.toFixed(2)+" ms")
                const playlist=root.playlistRows.find(p=>p.name==="Continuous repeat")
                if(!playlist){Qt.exit(171);return}
                root.openPlaylist(Number(playlist.ordinal),playlist.name);phase=6
            }else if(phase===6){
                if(!root.continuousTracks||songTable.count!==104){Qt.exit(171);return}
                root.selectTracks(99,"single");root.selectTracks(101,"range")
                const rows=root.selectedRows()
                if(rows.map(r=>r.track_id).join(",")!=="2,1,2"||rows.map(r=>Number(r.position)).join(",")!=="99,100,101"||root.selectedOccurrenceKeys.length!==3){backend.smokeLog("repeat boundary "+JSON.stringify(rows));Qt.exit(172);return}
                songTable.positionViewAtIndex(0,ListView.Beginning);virtualPrefetch.restart();phase=7
            }else if(phase===7){
                if(root.selectedRows().length!==3||root.selectedOccurrenceKeys.length!==3){Qt.exit(172);return}
                backend.smokeLog("Continuous playlist occurrence positions 99/100/101, B-A-B exact, preserved after scroll")
                root.browse("albums","Albums");phase=8
            }else if(phase===8){
                if(!root.continuousFacets||facetGrid.count!==backend.facetCount||facetGrid.count<4000){Qt.exit(173);return}
                facetGrid.currentIndex=facetGrid.count-1;facetGrid.positionViewAtIndex(facetGrid.count-1,GridView.End);facetPrefetch.restart();phase=9
            }else if(phase===9){
                const index=facetGrid.count-1;const group=root.facetRow(index)
                if(!group)return
                if(Object.keys(root.facetWindows).length>5){Qt.exit(173);return}
                const expected=Number(group.count);root.activateFacet(index)
                if(backend.trackCount!==expected||root.facetView){Qt.exit(174);return}
                root.browse("artists","Artistes");phase=10
            }else if(phase===10){
                if(!root.continuousFacets||artistNames.count<400){Qt.exit(175);return}
                artistNames.positionViewAtIndex(artistNames.count-1,ListView.End);facetPrefetch.restart();phase=11
            }else if(phase===11){
                const row=root.facetRow(artistNames.count-1);if(!row)return
                root.activateFacet(artistNames.count-1)
                if(root.selectedArtistKey!==row.key){Qt.exit(175);return}
                backend.search("Artist huge");phase=12
            }else if(phase===12){
                if(root.facetRows.length!==1||root.facetRows[0].key!=="Artist huge")return
                root.activateFacet(0)
                if(!root.largeArtist||artistVirtualList.count!==1000){Qt.exit(176);return}
                root.selectTracks(999,"single")
                if(!root.currentRow||root.currentRow.artist!=="Artist huge"){Qt.exit(176);return}
                root.selectTracks(99,"single");root.selectTracks(101,"range")
                if(root.selectedRows().length!==3||root.selectedRows().some(r=>r.artist!=="Artist huge")){Qt.exit(177);return}
                root.browse("genres","Genres");phase=13
            }else if(phase===13){
                if(!root.continuousFacets||facetGrid.count!==400){Qt.exit(178);return}
                root.activateFacet(399);if(backend.trackCount!==100){Qt.exit(178);return}
                root.browse("composers","Compositeurs");phase=14
            }else if(phase===14){
                if(!root.continuousFacets||facetGrid.count!==600){Qt.exit(179);return}
                root.activateFacet(599);if(backend.trackCount<60){Qt.exit(179);return}
                root.browse("music","Musique");root.toggleColumnBrowser();phase=15
            }else if(phase===15){
                const pane=columnPanes.itemAt(4);if(!pane||pane.groupList.count<4000)return
                pane.groupList.positionViewAtIndex(pane.groupList.count-1,ListView.End);phase=16
            }else if(phase===16){
                const pane=columnPanes.itemAt(4);const row=pane.rowAt(pane.groupList.count-1);if(!row)return
                if(Object.keys(pane.windows).length>5){Qt.exit(180);return}
                root.pickColumn("album",row)
                if(backend.trackCount!==Number(row.count)){Qt.exit(180);return}
                backend.smokeLog("Continuous album/artist/large artist/genre/composer/column groups verified")
                stop();root.endSmoke()
            }
        }
    }
    Timer{id:keyboardSmoke;interval:150;repeat:true;property int phase:0
        function key(k,m,text){return backend.smokeKey(k,m,text||"")}
        onTriggered:{
            if(phase===0){
                if(!songTable.activeFocus||backend.pageCount!==2||!key(Qt.Key_Down,0)||songTable.currentIndex!==1||root.selectedRows().length!==1){Qt.exit(151);return}
                if(!key(Qt.Key_Down,1)||songTable.currentIndex!==2||root.selectedRows().length!==2){Qt.exit(152);return}
                if(!key(Qt.Key_Down,2)||songTable.currentIndex!==3||root.selectedRows().length!==2){Qt.exit(153);return}
                if(!key(Qt.Key_Space,2)||root.selectedRows().length!==3){Qt.exit(154);return}
                if(!key(Qt.Key_Escape,0)||root.selectedRows().length!==0||root.isRowSelected(root.trackRows[3],3)){Qt.exit(155);return}
                if(!key(Qt.Key_Home,2)||backend.pageIndex!==0||songTable.currentIndex!==0){Qt.exit(156);return}
                if(!key(Qt.Key_End,2)||songTable.count!==104||songTable.currentIndex!==103){Qt.exit(157);return}
                if(!key(Qt.Key_Home,0)||songTable.currentIndex!==0){Qt.exit(158);return}
                if(!key(Qt.Key_Up,0)||songTable.currentIndex!==0){Qt.exit(159);return}
                // Global Ctrl+F moves focus to native search field; typing real
                // key text must filter without modifying the source.
                if(!key(Qt.Key_F,2,"f")||!searchBox.activeFocus){Qt.exit(160);return}
                if(!key(Qt.Key_F,0,"Fictional track 092")){Qt.exit(161);return}
                phase=1
            }else if(phase===1){
                if(searchBox.text!=="Fictional track 092"){Qt.exit(162);return}
                if(root.trackRows.length===1&&root.trackRows[0].title==="Fictional track 092"){
                    if(!key(Qt.Key_Escape,0)||searchBox.text!==""||backend.pageIndex!==0||!songTable.activeFocus){Qt.exit(163);return}
                    stop();root.endSmoke()
                }
            }
        }
    }
    Timer{id:playlistArtSmoke;interval:150;repeat:true;property int phase:0;property int ticks:0
        function toggle(){const p=playlistViewToggle.mapToItem(null,playlistViewToggle.width/2,playlistViewToggle.height/2);return backend.smokeClick(p.x,p.y,0)}
        onTriggered:{
            ticks++;if(ticks>100){console.error("Playlist art test",phase,JSON.stringify(root.playlistTotals),root.playlistRealCovers.length);Qt.exit(139);return}
            if(phase===0&&!backend.playlistSummaryPending&&root.playlistTotals.member_count===4&&root.playlistRealCovers.length===3){
                if(!root.playlistArtworkMode||root.playlistTotals.known_duration_ms!==12000||root.playlistTotals.unknown_duration_count!==0||root.trackRows.length!==4){Qt.exit(140);return}
                if(!toggle()){Qt.exit(141);return}phase=1
            }else if(phase===1){
                if(root.playlistArtworkMode||songTable.itemAtIndex(0).height!==Number(root.tableLayout.row_height)){Qt.exit(142);return}
                if(!toggle()){Qt.exit(143);return}phase=2
            }else if(phase===2){
                if(!root.playlistArtworkMode||songTable.itemAtIndex(0).height!==54){Qt.exit(144);return}
                backend.search(root.trackRows[0].title)
                if(root.trackRows.length!==2||root.playlistTotals.member_count!==4){Qt.exit(145);return}
                backend.search("");phase=3
            }else if(phase===3&&root.trackRows.length===4&&root.playlistRealCovers.length===3){stop();root.endSmoke()}
        }
    }
    Timer{id:playlistMergeSmoke;interval:200;repeat:true;property int phase:0;property int ticks:0;property int before:0
        function clickApply(){const p=applyPlaylistButton.mapToItem(null,applyPlaylistButton.width/2,applyPlaylistButton.height/2);return backend.smokeClick(p.x,p.y,0)}
        onTriggered:{
            ticks++;if(ticks>100){console.error("Merge timeout",backend.status);Qt.exit(134);return}
            if(phase===0&&!backend.busy&&root.playlistImportReport.member_count!==undefined){
                if(backend.smokeCaptureMode==="playlist-merge-blocked"){
                    if(root.playlistImportReport.eligible!==false||root.playlistImportReport.unresolved!==1||applyPlaylistButton.enabled||!importPlaylistReview.opened){Qt.exit(146);return}
                    stop();root.endSmoke();return
                }
                if(root.playlistImportReport.eligible!==true||root.playlistImportReport.matching!==3||!importPlaylistReview.opened){console.error(JSON.stringify(root.playlistImportReport));Qt.exit(135);return}
                if(backend.smokeCaptureMode==="playlist-merge-preview"){stop();root.endSmoke();return}
                before=root.playlistRows.length
                if(backend.smokeCaptureMode==="playlist-merge-replay"&&(!allowSameName.visible||applyPlaylistButton.enabled)){Qt.exit(147);return}
                if(allowSameName.visible)allowSameName.checked=true
                phase=1;if(!clickApply()){Qt.exit(136);return}
            }else if(phase===1&&!backend.busy&&backend.status.startsWith("Liste XML disponible")){
                if(root.trackRows.length!==3||root.trackRows[0].track_id!==root.trackRows[2].track_id||root.trackRows[0].track_id===root.trackRows[1].track_id||root.playlistRows.length!==before+1){Qt.exit(137);return}
                if(importPlaylistReview.opened)importPlaylistReview.close()
                if(backend.smokeCaptureMode==="playlist-merge-replay"){root.previewImportedPlaylist(backend.smokePlaylistXml());phase=2}
                else{stop();root.endSmoke()}
            }else if(phase===2&&!backend.busy&&root.playlistImportReport.replay_ordinal!==undefined){
                if(root.playlistImportReport.replay_ordinal===null||allowSameName.visible||!applyPlaylistButton.enabled){Qt.exit(148);return}
                phase=3;if(!clickApply()){Qt.exit(149);return}
            }else if(phase===3&&!backend.busy&&backend.status.startsWith("Liste XML disponible")){
                if(root.playlistRows.length!==before+1||root.trackRows.length!==3||root.trackRows[0].track_id!==root.trackRows[2].track_id){Qt.exit(150);return}
                stop();root.endSmoke()
            }
        }
    }
    Timer{id:playlistInteropSmoke;interval:150;repeat:true;property int ticks:0
        onTriggered:{ticks++;if(!backend.busy&&backend.status.includes("Liste XML exportée")){stop();root.endSmoke()}else if(ticks>120){console.error(backend.status);Qt.exit(133)}}
    }
    Timer{
        id:smartSmoke;interval:350;repeat:true;property int phase:0;property var entry:null
        function clickOk(){let p=smartSave.mapToItem(null,smartSave.width/2,smartSave.height/2);return backend.smokeClick(p.x,p.y,0)}
        onTriggered:{
            if(phase===0){
                if(!smartDialog.opened){Qt.exit(122);return}
                smartName.text="Copper selection";smartRuleModel.setProperty(0,"ruleValue","Copper")
                smartRuleModel.append({ruleField:"year",ruleOp:"at_least",ruleValue:"1980"})
                phase=1;if(!clickOk()){Qt.exit(123);return}
            }else if(phase===1){
                entry=root.playlistRows.find(p=>p.name==="Copper selection")
                if(!entry||!entry.smart||!entry.local||backend.localEditable||root.trackRows.length!==4){console.error("Smart create",JSON.stringify(entry),root.trackRows.length,backend.status);Qt.exit(124);return}
                root.openSmartDialog(entry,"");phase=2
            }else if(phase===2){
                smartRuleModel.setProperty(0,"ruleValue","Electric");phase=3;if(!clickOk()){Qt.exit(125);return}
            }else if(phase===3){
                if(root.trackRows.length!==4||root.trackRows.some(r=>r.artist!=="Electric Pines")){Qt.exit(126);return}
                backend.undoPlaylistEdit()
                if(root.trackRows.length!==4||root.trackRows.some(r=>r.artist!=="Copper Canyon")){Qt.exit(127);return}
                root.openSmartDialog(root.playlistRows.find(p=>p.ordinal===entry.ordinal),"");phase=4
            }else if(phase===4){if(!smartDialog.opened){Qt.exit(128);return}stop();root.endSmoke()}
        }
    }
    Timer{
        id:localFolderSmoke;interval:300;repeat:true;property int phase:0;property var parentRow:null;property var childRow:null;property var mixRow:null;property var importedRow:null
        function clickOk(){let p=folderEditOk.mapToItem(null,folderEditOk.width/2,folderEditOk.height/2);return backend.smokeClick(p.x,p.y,0)}
        onTriggered:{
            if(phase===0){
                if(!folderEditDialog.opened){Qt.exit(104);return}
                folderEditName.text="My local collection";phase=1;if(!clickOk()){Qt.exit(105);return}
            }else if(phase===1){
                parentRow=root.playlistRows.find(p=>p.name==="My local collection")
                if(!parentRow||!parentRow.folder||!parentRow.local||parentRow.parent_id!==""){backend.smokeLog("Folder creation failed "+JSON.stringify(parentRow)+" "+JSON.stringify(root.playlistRows)+" "+backend.status+" opened="+folderEditDialog.opened+" destination="+folderDestination.currentValue);backend.captureSmoke();Qt.exit(106);return}
                root.openFolderDialog("createFolder",null,parentRow.persistent_id);phase=2
            }else if(phase===2){
                if(folderDestination.currentValue!==parentRow.persistent_id){Qt.exit(107);return}
                folderEditName.text="Rock subfolder";phase=3;if(!clickOk()){Qt.exit(108);return}
            }else if(phase===3){
                childRow=root.playlistRows.find(p=>p.name==="Rock subfolder")
                if(!childRow||!childRow.folder||childRow.parent_id!==parentRow.persistent_id){Qt.exit(109);return}
                root.openFolderDialog("createPlaylist",null,childRow.persistent_id);phase=4
            }else if(phase===4){
                if(folderDestination.currentValue!==childRow.persistent_id){Qt.exit(110);return}
                folderEditName.text="Local repeats";phase=5;if(!clickOk()){Qt.exit(111);return}
            }else if(phase===5){
                mixRow=root.playlistRows.find(p=>p.name==="Local repeats")
                if(!mixRow||mixRow.parent_id!==childRow.persistent_id||mixRow.folder||!backend.localEditable){Qt.exit(112);return}
                backend.appendTracks(Number(mixRow.ordinal),JSON.stringify(["1","1"]))
                if(root.trackRows.length!==2){Qt.exit(113);return}
                importedRow=root.playlistRows.find(p=>p.name==="Road mix")
                root.openFolderDialog("move",importedRow,importedRow.parent_id);phase=6
            }else if(phase===6){
                folderDestination.currentIndex=folderDestination.model.findIndex(p=>p.pid===childRow.persistent_id)
                phase=7;if(!clickOk()){Qt.exit(114);return}
            }else if(phase===7){
                const moved=root.playlistRows.find(p=>p.ordinal===importedRow.ordinal)
                if(moved.parent_id!==childRow.persistent_id||moved.persistent_id!==importedRow.persistent_id){Qt.exit(115);return}
                // Engine rejects a folder cycle, and leaves hierarchy unchanged.
                backend.editPlaylistEntry(Number(parentRow.ordinal),"move",childRow.persistent_id)
                if(root.playlistRows.find(p=>p.ordinal===parentRow.ordinal).parent_id!==""||!backend.status.includes("cycle")){Qt.exit(116);return}
                backend.editPlaylistEntry(Number(parentRow.ordinal),"delete","")
                if(!root.playlistRows.some(p=>p.ordinal===parentRow.ordinal)){Qt.exit(117);return}
                root.openFolderDialog("rename",childRow,childRow.parent_id);phase=8
            }else if(phase===8){
                folderEditName.text="Renamed";phase=9;if(!clickOk()){Qt.exit(118);return}
            }else if(phase===9){
                const renamed=root.playlistRows.find(p=>p.ordinal===childRow.ordinal)
                if(renamed.name!=="Renamed"||renamed.persistent_id!==childRow.persistent_id){Qt.exit(119);return}
                backend.undoPlaylistEdit()
                if(root.playlistRows.find(p=>p.ordinal===childRow.ordinal).name!=="Rock subfolder"){Qt.exit(120);return}
                const moved=root.playlistRows.find(p=>p.ordinal===importedRow.ordinal);root.openPlaylist(Number(moved.ordinal),moved.name)
                if(root.trackRows.length!==3||root.trackRows[0].track_id!==root.trackRows[2].track_id){Qt.exit(121);return}
                stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:triageSmoke;interval:150;repeat:true;property int ticks:0;property int phase:0
        function click(item){if(!item)return false;const p=item.mapToItem(null,item.width/2,item.height/2);return backend.smokeClick(p.x,p.y,0)}
        onTriggered:{
            ticks++;if(ticks>140){console.error("Triage smoke timeout",phase,backend.status);Qt.exit(235);return}
            if(phase===0&&!backend.busy&&triageDialog.opened&&backend.triageSummary.length){
                if(root.triageSummary.checked_tracks!==6||root.triageSummary.read_media!==false||root.triageSummary.automatic_removal!==false){Qt.exit(236);return}
                if(backend.smokeCaptureMode.startsWith("triage-missing")){
                    if(root.triageSummary.counts.exists!==2||root.triageSummary.issue_rows!==4||root.triageData.count!==4){Qt.exit(237);return}
                    if(triageCloseButton.mapToItem(null,0,triageCloseButton.height).y>root.height-4){Qt.exit(246);return}
                    stop();root.endSmoke();return
                }
                if(root.triageSummary.categories.same_pid.rows!==2||root.triageData.count!==2){Qt.exit(238);return}
                if(backend.smokeCaptureMode==="triage-duplicate"){stop();root.endSmoke();return}
                if(!click(triageTabs.itemAt(1))){Qt.exit(239);return}phase=1
            }else if(phase===1&&root.triageCategory==="same_path"){
                if(root.triageData.count!==2||triageList.count!==2){Qt.exit(240);return}
                if(backend.smokeCaptureMode==="triage-small"){if(triageCloseButton.mapToItem(null,0,triageCloseButton.height).y>root.height-4){Qt.exit(247);return}stop();root.endSmoke();return}
                if(backend.smokeCaptureMode==="triage-filter"){
                    if(!click(triageSearch)||!backend.smokeKey(Qt.Key_V,0,"Version 2")){Qt.exit(248);return}phase=5;return
                }
                if(backend.smokeCaptureMode==="triage-export"){
                    backend.exportTriage(backend.smokeExportPath());phase=4;return
                }
                if(!click(triageTabs.itemAt(2))){Qt.exit(241);return}phase=2
            }else if(phase===2&&root.triageCategory==="possible"){
                if(root.triageData.count!==2||triageList.count!==2){Qt.exit(242);return}
                const delegate=triageList.itemAtIndex(0);if(!delegate||!click(delegate.checkButton)||Object.keys(root.triageSelected).length!==1){Qt.exit(243);return}
                if(!triageRemoveButton.enabled||!click(triageRemoveButton)){Qt.exit(244);return}phase=3
            }else if(phase===3&&!backend.busy&&trackRemovalDialog.opened&&root.removalPreview.token){
                if(root.removalPreview.count!==1||trackRemovalApply.enabled||root.trackRows.length!==6){Qt.exit(245);return}
                stop();root.endSmoke()
            }else if(phase===4&&!backend.busy&&backend.status.startsWith("Rapport privé créé")){stop();root.endSmoke()}
            else if(phase===5&&root.triageData.count===1){if(root.triageData.total_count!==2||root.triageData.rows[0].id!=="2"){Qt.exit(249);return}stop();root.endSmoke()}
        }
    }
    Timer{id:virtualDialogsSmoke;interval:150;repeat:true;property int phase:0;property int ticks:0
        function fail(msg){stop();backend.smokeLog(msg);Qt.exit(231)}
        onTriggered:{
            if(++ticks>200){fail("virtual dialogs timeout "+phase);return}
            if(backend.busy)return
            if(phase===0){
                if(!triageDialog.opened||root.triageData.count!==220)return
                triageList.positionViewAtIndex(219,ListView.End);triageWindowTimer.restart();phase=1
            }else if(phase===1){
                const item=triageList.itemAtIndex(219);if(!item||!item.checkButton.enabled)return
                const row=root.triageRow(219);if(!row||Object.keys(root.triageWindows).length>5){fail("triage window");return}
                item.checkButton.click();if(!root.triageSelected[row.id]){fail("triage last select");return}
                triageList.positionViewAtIndex(0,ListView.Beginning);triageWindowTimer.restart();phase=2
            }else if(phase===2){
                const item=triageList.itemAtIndex(0);if(!item||!item.checkButton.enabled)return
                item.checkButton.click()
                if(Object.keys(root.triageSelected).length!==2){fail("triage selection retention");return}
                triageDialog.close()
                root.openDevice();root.deviceSection="music";root.syncAll=false;phase=3
            }else if(phase===3){
                const group=syncFacetGroups.itemAt(2);if(!group||group.groupList.count!==220)return
                group.groupList.positionViewAtIndex(219,ListView.End);phase=4
            }else if(phase===4){
                const group=syncFacetGroups.itemAt(2),item=group.groupList.itemAtIndex(219)
                if(!item||!item.enabled)return
                const row=group.rowAt(219);if(!row||Object.keys(group.windows).length>5){fail("lab last window");return}
                item.click();const key=JSON.stringify(["albums",row.key,row.secondary])
                if(!root.selectedSyncFacets[key]){fail("lab last select");return}
                group.groupList.positionViewAtIndex(0,ListView.Beginning);phase=5
            }else if(phase===5){
                const group=syncFacetGroups.itemAt(2),item=group.groupList.itemAtIndex(0)
                if(!item||!item.enabled)return
                item.click();if(Object.keys(root.selectedSyncFacets).length!==2||backend.usbReport.length){fail("lab selection retention");return}
                backend.smokeLog("Continuous triage and lab selectors preserve two stable selections, no removal or USB action")
                root.deviceSection="android";androidDevicePage.startVirtualSmoke();stop()
            }
        }
    }
    Timer{
        id:trackRemovalSmoke;interval:150;repeat:true;property int phase:0;property int ticks:0;property string removedId:""
        function click(item){const p=item.mapToItem(null,item.width/2,item.height/2);return backend.smokeClick(p.x,p.y,0)}
        onTriggered:{
            ticks++;if(ticks>120){console.error("Removal smoke timeout",phase,backend.status);Qt.exit(226);return}
            if(phase===0&&!backend.busy&&trackRemovalDialog.opened&&root.removalPreview.token){
                if(root.removalPreview.count!==1||root.removalPreview.affected_occurrences!==2||trackRemovalApply.enabled||root.trackRows.length!==3||root.pendingQueue.length!==1){Qt.exit(227);return}
                if(backend.smokeCaptureMode==="track-removal-preview"||backend.smokeCaptureMode==="track-removal-small"){stop();root.endSmoke();return}
                if(backend.smokeCaptureMode==="track-removal-cancel"){
                    if(!click(trackRemovalCancel)){Qt.exit(228);return}phase=1;return
                }
                if(!click(trackRemovalConfirmed)||!trackRemovalApply.enabled){Qt.exit(229);return}
                if(!click(trackRemovalApply)){Qt.exit(230);return}phase=2
            }else if(phase===1&&!trackRemovalDialog.opened){
                if(root.trackRows.length!==3||root.pendingQueue.length!==1||root.removalUndo.batch){Qt.exit(231);return}stop();root.endSmoke()
            }else if(phase===2&&!backend.busy&&!trackRemovalDialog.opened&&backend.removalResult.length){
                if(root.trackRows.length!==2||root.trackRows.some(r=>r.track_id===removedId)||root.pendingQueue.length||player.source.toString().length||Number(root.removalUndo.count)!==1){Qt.exit(232);return}
                if(backend.smokeCaptureMode==="track-removal-apply"){stop();root.endSmoke();return}
                root.openTrackRemovalUndo();phase=3
            }else if(phase===3&&trackRemovalUndoDialog.opened){
                if(!trackRemovalUndoApply.enabled||!click(trackRemovalUndoApply)){Qt.exit(233);return}phase=4
            }else if(phase===4&&!backend.busy&&!trackRemovalUndoDialog.opened&&backend.removalResult.length){
                if(root.trackRows.length!==3||!root.trackRows.some(r=>r.track_id===removedId)||root.removalUndo.batch||root.pendingQueue.length||player.source.toString().length){Qt.exit(234);return}
                stop();root.endSmoke()
            }
        }
    }
    // Opt-in synthetic tests only; no player, device or media-file operations.
    Timer{
        id:historicalMigrationSmoke;interval:150;repeat:true
        property bool started:false;property int phase:0;property int ticks:0
        property string initialIndex:"";property int waitUntil:0
        function click(item){const p=item.mapToItem(null,item.width/2,item.height/2);return backend.smokeClick(p.x,p.y,0)}
        function fail(msg){backend.smokeLog("Historical migration failed: "+msg+" "+backend.status);Qt.exit(247)}
        onTriggered:{
            ticks++;if(ticks>150){fail("timeout phase "+phase);return}
            const mode=backend.smokeCaptureMode
            if(phase===0&&!backend.busy&&!root.locationDirty&&locationDialog.opened){
                const r=root.locationPreview
                if(r.historical_review!==true||r.track_count!==3||r.groups["C:/"]!==1||r.groups["D:/"]!==1||r.groups["//server/share"]!==1||!backend.directReadonly||backend.catalog!==initialIndex||player.source.toString().length){fail("source groups");return}
                if(mode==="historical-migration-missing"||mode==="historical-migration-collision"||mode==="historical-migration-ambiguous"){
                    if(r.can_apply||r.historical_blocked<1||locationConfirmed.enabled||applyLocationsButton.enabled){fail("blocked rules enabled");return}
                    if(mode==="historical-migration-missing"&&r.counts.mapped_missing!==1){fail("missing count");return}
                    if(mode==="historical-migration-collision"&&r.counts.target_collision!==2){fail("collision count");return}
                    if(mode==="historical-migration-ambiguous"&&r.counts.ambiguous_rule!==1){fail("ambiguity count");return}
                    stop();backend.smokeLog("Historical migration blocked PASS "+mode);root.endSmoke();return
                }
                if(r.eligible!==2||r.counts.unmapped_legacy!==1||!r.can_apply||applyLocationsButton.enabled){fail("valid preview");return}
                if(mode==="historical-migration-stale"){
                    // Test driver removes its own synthetic sentinel after
                    // this marker. Production UI contains no write hook.
                    backend.smokeLog("HISTORICAL-MIGRATION-STALE-READY");waitUntil=ticks+12;phase=1;return
                }
                if(!click(locationConfirmed)||!applyLocationsButton.enabled||!click(applyLocationsButton)){fail("explicit click");return}
                phase=2
            }else if(phase===1&&ticks>=waitUntil){
                if(!click(locationConfirmed)||!applyLocationsButton.enabled||!click(applyLocationsButton)){fail("stale explicit click");return}
                phase=3
            }else if(phase===2&&!backend.busy&&!locationDialog.opened&&backend.catalog!==initialIndex){
                if(!backend.directReadonly||backend.nativeEditable||root.trackRows.length!==3||player.source.toString().length){fail("mapped index guards");return}
                const a=JSON.parse(backend.trackInfo("1")), b=JSON.parse(backend.trackInfo("2")), c=JSON.parse(backend.trackInfo("3"))
                if(!String(a.Location).includes("/Linux%20C/song.wav")||!String(b.Location).includes("/Linux%20D/song.wav")||!String(c.Location).includes("//server/share/other.wav")){fail("mapped locations");return}
                const ordinary=root.playlistRows.find(p=>!p.system&&!p.folder&&!p.smart)
                if(!ordinary){fail("playlist missing");return}
                root.openPlaylist(Number(ordinary.ordinal),ordinary.name)
                if(backend.localEditable||root.trackRows.map(x=>String(x.track_id)).join(",")!=="1,2,1"){fail("playlist order");return}
                stop();backend.smokeLog("Historical migration verified mapped index PASS");root.endSmoke()
            }else if(phase===3&&!backend.busy&&!locationDialog.opened){
                if(backend.catalog!==initialIndex||!backend.directReadonly||!backend.status.includes("changed")||player.source.toString().length){fail("stale did not refuse");return}
                stop();backend.smokeLog("Historical migration stale target refused PASS");root.endSmoke()
            }
        }
    }
    Timer{
        id:locationSmoke;interval:150;repeat:true;property int phase:0;property int ticks:0
        function click(item){const p=item.mapToItem(null,item.width/2,item.height/2);return backend.smokeClick(p.x,p.y,0)}
        onTriggered:{
            ticks++;if(ticks>120){console.error("Location smoke timeout",phase,backend.status);Qt.exit(203);return}
            if(phase===0&&backend.smokeCaptureMode==="location-error"&&!backend.busy&&locationDialog.opened){
                if(!root.locationDirty||applyLocationsButton.enabled||exportLocationsButton.enabled||!locationStatusLabel.text.includes("invalide")){console.error("Location rule error",locationStatusLabel.text);Qt.exit(222);return}
                stop();root.endSmoke();return
            }
            if(phase===0&&!backend.busy&&!root.locationDirty&&locationDialog.opened){
                const r=root.locationPreview
                if(r.track_count!==7){console.error("Location track count",JSON.stringify(r));Qt.exit(204);return}
                if(backend.smokeCaptureMode==="location-undo"){
                    if(!undoLocationsButton.enabled||root.locationUndo.count!==2||r.eligible!==0||r.counts.already_associated!==2||!click(undoLocationsButton)){Qt.exit(212);return}
                    phase=4;return
                }
                if(backend.smokeCaptureMode==="location-blocked"){
                    if(r.blocked<1||locationConfirmed.enabled||applyLocationsButton.enabled){Qt.exit(205);return}
                    stop();root.endSmoke();return
                }
                if(r.eligible!==2||r.blocked!==0||r.counts.mapped_missing!==1||r.counts.mapped_size_mismatch!==1||r.counts.unmapped_legacy!==1||!r.can_apply){console.error("Location preview",JSON.stringify(r));Qt.exit(206);return}
                if(backend.smokeCaptureMode==="location-clipboard"){
                    const first=locationRowsView.itemAtIndex(0)
                    if(!first||!click(first.sourceCopy)||backend.smokeClipboardText()!==(r.samples[0].source_display||r.samples[0].source)){Qt.exit(218);return}
                    stop();root.endSmoke();return
                }
                if(backend.smokeCaptureMode==="location-keyboard"){
                    const first=locationRuleList.itemAtIndex(0)
                    if(!first||!click(first.sourceInput)||!first.sourceInput.activeFocus||!backend.smokeKey(Qt.Key_Tab,0,"")){Qt.exit(219);return}
                    phase=6;return
                }
                if(backend.smokeCaptureMode==="location-edit"){
                    const field=locationRuleList.itemAtIndex(0).sourceInput
                    if(!click(field)||!backend.smokeKey(Qt.Key_End,0,"")||!backend.smokeKey(Qt.Key_X,0,"x")){Qt.exit(207);return}
                    phase=3;return
                }
                if(backend.smokeCaptureMode==="location-preview"||backend.smokeCaptureMode==="location-small"){
                    backend.exportLocationReport(root.locationRulesJson(),r.token,backend.smokeExportPath());phase=1;return
                }
                if(!click(locationConfirmed)||!applyLocationsButton.enabled||!click(applyLocationsButton)){Qt.exit(208);return}
                phase=2
            }else if(phase===1&&!backend.busy){
                if(!backend.status.includes("exporté")){console.error(backend.status);Qt.exit(209);return}
                stop();root.endSmoke()
            }else if(phase===2&&!backend.busy&&root.locationResult.updated!==undefined){
                if(root.locationResult.updated!==2||root.locationResult.untouched!==5||!backend.mediaDirectory("1").includes("Andr%C3%A9")){console.error("Mapped directory",backend.mediaDirectory("1"),JSON.stringify(root.locationResult));Qt.exit(210);return}
                stop();root.endSmoke()
            }else if(phase===3){
                if(!root.locationDirty||applyLocationsButton.enabled||exportLocationsButton.enabled){Qt.exit(211);return}
                stop();root.endSmoke()
            }else if(phase===4&&undoLocationDialog.opened){
                if(!click(undoLocationDialog.standardButton(Dialog.Ok))){Qt.exit(213);return}
                phase=5
            }else if(phase===5&&!backend.busy&&root.locationResult.restored!==undefined){
                if(root.locationResult.restored!==2||undoLocationsButton.enabled){Qt.exit(214);return}
                stop();root.endSmoke()
            }else if(phase===6){
                const first=locationRuleList.itemAtIndex(0)
                if(!first.destinationInput.activeFocus||!backend.smokeKey(Qt.Key_Escape,0,"")){console.error("Location keyboard focus",first.destinationInput.activeFocus);Qt.exit(220);return}
                phase=7
            }else if(phase===7&&!locationDialog.opened){
                stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:resumeSmoke;interval:100;repeat:true;property int ticks:0;property int phase:0
        onTriggered:{
            ticks++;if(ticks>80){console.error("Resume timeout",phase,player.position);Qt.exit(201);return}
            if(backend.smokeCaptureMode==="resume-write"){
                if(phase===0&&player.playbackState===MediaPlayer.PlayingState&&player.seekable&&player.position>100){player.position=1500;player.pause();phase=1}
                else if(phase===1&&player.playbackState===MediaPlayer.PausedState&&Math.abs(player.position-1500)<300){
                    root.rememberCurrentPosition();const c=JSON.parse(backend.resumeCandidate())
                    if(!backend.resumeAvailable||!c.row||c.position<1200){Qt.exit(202);return}
                    stop();root.endSmoke()
                }
            }else if(player.playbackState===MediaPlayer.PlayingState&&player.position>1250&&player.position<2900&&root.pendingResumePosition===-1){
                player.pause();stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:shuffleAutoTimer;interval:75;repeat:true;property int phase:0;property int ticks:0
        property string first:"";property string second:"";property int remaining:0
        onTriggered:{
            ticks++;if(ticks>180){console.error("Shuffle auto timeout",phase,player.position,root.playingTrackId);Qt.exit(194);return}
            if(phase===0&&root.playingTrackId===first&&player.playbackState===MediaPlayer.PlayingState&&player.position>1900)phase=1
            else if(phase===1&&root.playingTrackId===first&&player.playbackState===MediaPlayer.PlayingState&&player.position>80&&player.position<1000){
                if(root.shuffleRemaining!==remaining){Qt.exit(195);return};root.repeatMode="off";phase=2
            }else if(phase===2&&root.playingTrackId===second&&player.playbackState===MediaPlayer.PlayingState&&player.position>100){
                if(root.shuffleRemaining!==remaining-1){Qt.exit(196);return}
                stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:queueAutoTimer;interval:100;repeat:true;property string first:"";property string second:"";property string third:"";property int ticks:0;property int phase:0
        onTriggered:{
            ticks++
            if(phase===0&&root.playingTrackId===first&&player.playbackState===MediaPlayer.PlayingState&&player.position>100)phase=1
            if(phase===1&&root.playingTrackId===second&&player.playbackState===MediaPlayer.PlayingState&&player.position>100&&root.pendingQueue.length===0)phase=2
            if(phase===2&&root.playingTrackId===third&&player.playbackState===MediaPlayer.PlayingState&&player.position>100){stop();root.endSmoke()}
            if(ticks>140){console.error("Automatic queue transition failed",phase,root.playingTrackId,player.position);Qt.exit(52)}
        }
    }
    Timer{
        id:rangeTestTimer;interval:50;repeat:true;property int ticks:0
        onTriggered:{
            ticks++
            if(player.position>=790&&player.position<1300&&!root.rangePending)root.rangeTestSawStart=true
            if(root.rangeEnded&&player.playbackState===MediaPlayer.PausedState&&root.rangeTestSawStart&&Math.abs(root.trackVolumeFactor-0.5)<0.01){
                stop();root.endSmoke()
            }else if(ticks>180){console.error("Range test failed",player.position,root.rangePending,root.rangeEnded,root.rangeTestSawStart);Qt.exit(32)}
        }
    }
    Timer {id:toolbarArtCapture;interval:100;repeat:true;onTriggered:{if(nowPlayingArt.status===Image.Ready&&player.playbackState===MediaPlayer.PlayingState){stop();root.endSmoke()}}}
    Timer {id:dragCapture;interval:500;onTriggered:{
        let first=songTable.itemAtIndex(0);let index=root.sidebarPlaylistRows.findIndex(p=>p.local);let target=playlistList.itemAtIndex(index)
        if(!first||!target){Qt.exit(23);return}
        let a=first.mapToItem(null,25,10);let b=target.mapToItem(null,target.width/2,target.height/2)
        if(!backend.smokeDrag(a.x,a.y,b.x,b.y)){Qt.exit(24);return}
        Qt.callLater(()=>{backend.selectPlaylist(Number(root.sidebarPlaylistRows[index].ordinal),root.sidebarPlaylistRows[index].name)
            if(root.trackRows.length!==1){Qt.exit(25);return}
            capturePopup.start()})
    }}
    Timer{
        id:thumbnailQueueSmoke;interval:120;repeat:true
        property int phase:0
        property int ticks:0
        property int offset:0
        property string firstKey:""
        function visibleLoaded(){
            let n=0,ready=0
            for(let i=0;i<root.facetRows.length;i++){
                const tile=facetGrid.itemAtIndex(i)
                if(tile&&tile.inViewport){n++;if(tile.coverImage.status===Image.Ready)ready++}
            }
            return n>0&&n===ready
        }
        onTriggered:{
            if(++ticks>450){console.error("thumbnail queue timeout",phase,offset,Object.keys(root.albumThumbs).length);stop();Qt.exit(254);return}
            if(!facetGrid.visible||!root.facetRows.length)return
            if(phase===0){
                if(root.facetRows.length!==100){Qt.exit(255);return}
                firstKey="album:"+root.facetRows[0].representative
                root.facetRows.forEach(row=>backend.requestAlbumThumbnail(row.representative))
                facetGrid.positionViewAtIndex(97,GridView.Beginning)
                phase=1;return
            }
            if(phase===1){
                if(!visibleLoaded())return
                phase=2;offset=0
            }
            if(phase===2||phase===3){
                if(backend.thumbsPending)return
                if(offset<root.facetRows.length){
                    for(const r of root.facetRows.slice(offset,offset+16))backend.requestAlbumThumbnail(r.representative)
                    offset+=16;return
                }
                if(phase===2){backend.next();phase=3;offset=0;facetGrid.positionViewAtIndex(facetGrid.count-1,GridView.End);return}
                if(Object.prototype.hasOwnProperty.call(root.albumThumbs,firstKey)){console.error("Offscreen first album not evicted",firstKey,Object.keys(root.albumThumbs).length,facetGrid.contentY);Qt.exit(249);return}
                backend.previous();facetGrid.positionViewAtBeginning();phase=4;return
            }
            if(phase===4&&visibleLoaded()&&Object.prototype.hasOwnProperty.call(root.albumThumbs,firstKey)){
                stop();root.endSmoke()
            }
        }
    }
    Timer{
        id:albumCaptionSmoke;interval:120;repeat:true;property int ticks:0;property bool geometryChecked:false;property int readyTicks:0
        onTriggered:{
            ticks++
            if(ticks>150){console.error("Album caption timeout",Object.keys(root.albumThumbs).length,facetGrid.contentY);Qt.exit(250);return}
            if(!facetGrid.visible||!root.facetRows.length)return
            if(!geometryChecked){
                const tile=facetGrid.itemAtIndex(0);if(!tile)return
                if(tile.coverRect.width!==tile.coverRect.height||tile.titleCaption.width!==tile.coverRect.width||tile.artistCaption.width!==tile.coverRect.width||tile.titleCaption.font.bold||tile.artistCaption.font.bold||tile.artistCaption.text!==(tile.modelData.detail||"Artiste inconnu")||tile.titleCaption.text!==tile.modelData.name||tile.artistCaption.y+tile.artistCaption.height>tile.contentItem.height+0.5||tile.artistCaption.y<=tile.titleCaption.y+tile.titleCaption.height){Qt.exit(251);return}
                if(backend.smokeCaptureMode==="album-caption-reference"&&Math.abs(tile.coverRect.width-186)>1){Qt.exit(252);return}
                geometryChecked=true
                if(backend.smokeCaptureMode!=="album-caption-reference"&&backend.smokeCaptureMode!=="album-caption-geometry"){
                    const first=root.facetRows.findIndex(r=>r.name!=="Inconnu"&&r.name.length>0)
                    const cols=Math.max(1,Math.floor(facetGrid.width/facetGrid.cellWidth))
                    if(first>=0)facetGrid.positionViewAtIndex(Math.min(root.facetRows.length-1,Math.ceil(first/cols)*cols+cols),GridView.Beginning)
                }
            }
            let visible=0,covers=0
            for(let i=0;i<root.facetRows.length;i++){let entry=facetGrid.itemAtIndex(i);if(entry&&entry.mapToItem(facetGrid,0,0).y>=-1&&entry.mapToItem(facetGrid,0,entry.height).y<=facetGrid.height+1){visible++;if(entry.coverImage.status===Image.Ready)covers++}}
            if(backend.smokeCaptureMode==="album-caption-geometry"){stop();root.endSmoke();return}
            const needed=backend.smokeCaptureMode==="album-caption-reference"?2:backend.smokeCaptureMode==="album-caption-small"?3:5
            if(visible>0&&covers>=Math.min(needed,visible))readyTicks++;else readyTicks=0
            if(readyTicks>=4){stop();root.endSmoke()}
        }
    }
    Timer{
        id:sidecarCapture;interval:120;repeat:true;property int ticks:0;property bool refreshed:false
        onTriggered:{
            ticks++
            const covers=Object.values(root.albumThumbs).filter(v=>v.startsWith("data:image/png"))
            if(covers.length===3){
                if(refreshed){stop();root.endSmoke()}
                else{refreshed=true;backend.refreshArtwork()}
            }else if(ticks>100){console.error("Sidecar thumbnail refresh failed",JSON.stringify(Object.keys(root.albumThumbs)));Qt.exit(103)}
        }
    }
    Timer {id:thumbCapture;interval:100;repeat:true;onTriggered:{if(Object.values(root.albumThumbs).some(v=>v.startsWith("data:image/png"))){stop();capturePopup.start()}}}
    Timer {id:coverCapture;interval:800;repeat:false;onTriggered:{if(coverImage.status!==Image.Ready){Qt.exit(17);return}root.endSmoke()}}
    Timer {id:capturePopup; interval:500; repeat:false; onTriggered:root.endSmoke()}
    Timer {
        id: playbackCheck; repeat:true; interval:150
        onTriggered: {
            root.playbackTestTicks++
            if (root.playbackTestTicks % 7 === 0)
                backend.smokeLog("phase="+root.playbackTestPhase+" state="+player.playbackState+" pos="+player.position+" duration="+player.duration+" seek="+player.seekable+" error="+player.errorString+" status="+player.mediaStatus)
            if (root.playbackTestTicks > 65) {
                backend.smokeLog("Playback test timeout")
                Qt.exit(4); return
            }
            if (root.playbackTestPhase===0 && player.playbackState===MediaPlayer.PlayingState && player.position>100 && player.duration>=2500 && player.seekable) {
                player.pause(); root.playbackTestPhase=1
            } else if (root.playbackTestPhase===1 && player.playbackState===MediaPlayer.PausedState) {
                player.position=1500; root.masterVolume=0.35; root.playbackTestPhase=2
            } else if (root.playbackTestPhase===2 && Math.abs(player.position-1500)<300 && Math.abs(root.masterVolume-0.35)<0.01) {
                player.play(); root.playbackTestPhase=3
            } else if (root.playbackTestPhase===3 && player.playbackState===MediaPlayer.PlayingState && player.position>1600) {
                player.pause(); root.playbackTestPhase=4
            } else if (root.playbackTestPhase===4 && player.playbackState===MediaPlayer.PausedState) {
                playbackCheck.stop(); console.log("ROCKDOCK_QT_SILENT_PLAY_PAUSE_SEEK_VOLUME_OK"); root.endSmoke()
            }
        }
    }
    function startNativeMediaReview(paths,recursive){
        if(backend.busy)return
        backend.previewNativeMedia(JSON.stringify(paths),recursive);nativeMediaReviewDialog.open()
    }
    Connections{
        target:backend
        function onNativeMediaReviewChanged(){
            if(backend.nativeMediaReview.length&&JSON.parse(backend.nativeMediaReview).blocked&&!nativeMediaReviewDialog.visible)nativeMediaReviewDialog.open()
        }
    }
    Dialog{
        id:nativeMediaReviewDialog;anchors.centerIn:parent;modal:true;width:Math.min(760,root.width-30);height:Math.min(600,root.height-35);popupType:Popup.Item;closePolicy:Popup.NoAutoClose
        title:qsTranslate("WapitituneUI", "Compatibilité des sources · lecture seule")
        readonly property var report:backend.nativeMediaReview.length?JSON.parse(backend.nativeMediaReview):({})
        // Pure presentation adapter for the two bounded, stable native refusal
        // messages. Preserve the original report; unexpected strings fall back
        // to selectable plain text rather than inventing counts or explanations.
        function refusalDetails(error){
            if(typeof error!=="string")return null
            const recognized=/^Native media selection refused: ([0-9]+) recognized potential media file\(s\) are not supported by native import; no ITL or copies written\. Review compatible files separately\. Examples \(up to 100\): ([\s\S]*)$/.exec(error)
            const profile=/^Native media selection refused: ([0-9]+) tracks scanned; no ITL written because these formats\/fields are unverified: ([\s\S]*?)\. Rejected paths \(up to 100\): ([\s\S]*)$/.exec(error)
            try{
                if(!recognized&&!profile)return null
                const rows=JSON.parse((recognized||profile)[recognized?2:3])
                let count=Number((recognized||profile)[1])
                if(!Number.isSafeInteger(count)||count<1)return null
                if(profile){
                    const reasons=JSON.parse(profile[2]);let total=0
                    if(!reasons||typeof reasons!=="object"||Array.isArray(reasons))return null
                    for(const key of Object.keys(reasons)){
                        const n=reasons[key];if(!Number.isSafeInteger(n)||n<1)return null;total+=n
                    }
                    if(!Number.isSafeInteger(total)||total<1||total>count)return null
                    count=total
                }
                if(!Array.isArray(rows)||rows.length!==Math.min(count,100)||!rows.every(r=>r&&typeof r.path==="string"&&typeof r.uri==="string"&&typeof r.reason==="string"))return null
                return {count:count,examples:rows,kind:recognized?"recognized":"profile"}
            }catch(e){return null}
        }
        readonly property var refusal:report.blocked?refusalDetails(report.error):null
        function reasonText(reason){
            if(reason==="Recognized media-like suffix is not supported by this native scanner; content not examined")return qsTranslate("WapitituneUI","Extension média non prise en charge pour l’importation ITL (contenu non examiné).")
            if(reason==="metadata exceeds native field capacity")return qsTranslate("WapitituneUI","Métadonnées hors des limites du format ITL.")
            if(reason==="Non-UTF8 media path is not yet supported by this ITL writer")return qsTranslate("WapitituneUI","Chemin non UTF-8 non pris en charge pour l’écriture ITL.")
            if(/^[^/]+\/[^/]+\/[^/]+$/.test(reason))return qsTranslate("WapitituneUI","Format ou codec non validé pour l’écriture ITL : ")+reason
            return reason
        }
        function examples(title,items,details){
            return title+(items.length?"\n"+items.map(e=>(e.path||e.uri||"")+(e.reason?"\n  "+reasonText(e.reason):"")+(details&&e.uri?"\n  URI : "+e.uri:"")).join("\n\n"):qsTranslate("WapitituneUI","\n  Aucun exemple."))
        }
        readonly property string refusalSummary:refusal?((refusal.count===1?qsTranslate("WapitituneUI","%1 fichier incompatible avec l’importation ITL intégrale"):qsTranslate("WapitituneUI","%1 fichiers incompatibles avec l’importation ITL intégrale")).arg(refusal.count)+(refusal.kind==="recognized"?qsTranslate("WapitituneUI"," (extensions détectées, contenu non examiné)."):qsTranslate("WapitituneUI"," (profils natifs non validés)."))):""
        onOpened:showNativeTechnical.checked=false
        ColumnLayout{
            anchors.fill:parent
            Label{text:qsTranslate("WapitituneUI", "Cet examen lit uniquement les métadonnées locales nécessaires. Aucun ITL ni fichier média n’est créé, copié, réécrit ou sélectionné automatiquement.");wrapMode:Text.WordWrap;Layout.fillWidth:true;font.bold:true}
            Label{visible:backend.busy;text:root.displayStatus;Layout.fillWidth:true;wrapMode:Text.WordWrap;textFormat:Text.PlainText}
            Label{visible:!!nativeMediaReviewDialog.report.blocked;text:qsTranslate("WapitituneUI", "L’importation intégrale est refusée. Aucun ITL ni copie média n'a été publié. Choisissez manuellement les fichiers compatibles ou un autre dossier ; aucun sous-ensemble n’est importé automatiquement.");wrapMode:Text.WordWrap;Layout.fillWidth:true;font.bold:true;color:"#b03030"}
            Label{id:nativeRefusalSummary;visible:!!nativeMediaReviewDialog.refusal;text:nativeMediaReviewDialog.refusalSummary;wrapMode:Text.WordWrap;Layout.fillWidth:true;font.bold:true;textFormat:Text.PlainText}
            Label{visible:!!nativeMediaReviewDialog.report.read_only;text:{
                    const r=nativeMediaReviewDialog.report
                    if(!r.read_only)return ""
                    return qsTranslate("WapitituneUI","%1 fichier(s) au profil natif reconnu · %2 média(s) potentiel(s) non examinés · %3 profil(s) natifs refusés · %4 avertissement(s) · %5 autres fichiers non examinés").arg(r.eligible_profile_count).arg(r.recognized_unscanned_media.count).arg(r.native_profile_rejected.count).arg(r.metadata_warning_count).arg(r.other_unscanned_files)
                }
                wrapMode:Text.WordWrap;Layout.fillWidth:true}
            Label{visible:!!nativeMediaReviewDialog.report.native_format_blocked;text:qsTranslate("WapitituneUI", "L’ajout intégral sera refusé. Sélectionnez manuellement les seuls fichiers/dossiers compatibles. L'aperçu ne modifie jamais la sélection.");wrapMode:Text.WordWrap;Layout.fillWidth:true;font.bold:true;color:"#b03030"}
            Label{visible:!!nativeMediaReviewDialog.report.read_only||!!nativeMediaReviewDialog.refusal;text:qsTranslate("WapitituneUI", "Jusqu’à 100 chemins exacts par groupe. Les comptes couvrent les entrées examinées; la compatibilité d’une bibliothèque existante ou d’un appareil n’est pas garantie.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            ScrollView{
                Layout.fillWidth:true;Layout.fillHeight:true;visible:!!nativeMediaReviewDialog.report.read_only||!!nativeMediaReviewDialog.report.error
                TextArea{
                    id:nativeMediaReviewText;readOnly:true;selectByMouse:true;wrapMode:TextEdit.WrapAnywhere;textFormat:TextEdit.PlainText
                    text:{
                        const r=nativeMediaReviewDialog.report
                        if(showNativeTechnical.checked)return JSON.stringify(r,null,2)
                        if(nativeMediaReviewDialog.refusal)return nativeMediaReviewDialog.examples(qsTranslate("WapitituneUI","Fichiers à examiner"),nativeMediaReviewDialog.refusal.examples,false)
                        if(r.error)return r.error
                        if(!r.read_only)return ""
                        return [nativeMediaReviewDialog.examples(qsTranslate("WapitituneUI","Médias potentiels non pris en charge (")+r.recognized_unscanned_media.count+")",r.recognized_unscanned_media.examples,false),
                                nativeMediaReviewDialog.examples(qsTranslate("WapitituneUI","Profils natifs non validés (")+r.native_profile_rejected.count+")",r.native_profile_rejected.examples,false),
                                nativeMediaReviewDialog.examples(qsTranslate("WapitituneUI","Avertissements / fichiers non vérifiés (")+r.metadata_warning_count+")",r.metadata_warning_examples,false),
                                nativeMediaReviewDialog.examples(qsTranslate("WapitituneUI","Profils reconnus (")+r.eligible_profile_count+")",r.eligible_profile_examples,false)].join("\n\n")
                    }
                }
            }
            RowLayout{
                Layout.fillWidth:true
                CheckBox{id:showNativeTechnical;visible:!!nativeMediaReviewDialog.refusal||!!nativeMediaReviewDialog.report.read_only;text:qsTranslate("WapitituneUI", "Détails techniques (sélectionnables)")}
                Item{Layout.fillWidth:true}
                Button{text:backend.busy?qsTranslate("WapitituneUI", "Annuler l’examen"):qsTranslate("WapitituneUI", "Fermer");onClicked:if(backend.busy)backend.cancel();else nativeMediaReviewDialog.close()}
            }
        }
    }
    property var appendSources:[]
    property bool appendIsFolder:false
    property bool appendCopy:false
    property string appendMediaParent:""
    property string appendMediaName:"RockDock Media"
    FileDialog {
        id: appendFilePicker; title:qsTranslate("WapitituneUI", "Choisir les fichiers audio à ajouter")
        fileMode:FileDialog.OpenFiles
        nameFilters:[qsTranslate("WapitituneUI","Fichiers audio (*.mp3 *.flac *.wav *.m4a *.m4b *.aac *.oga *.ogg *.opus *.aiff *.alac *.wv *.ape)"),qsTranslate("WapitituneUI","Tous les fichiers (*)")]
        onAccepted:{root.appendSources=selectedFiles.map(v=>v.toString());root.appendIsFolder=false;root.appendBrowsedSource="";root.appendSourceError="";appendConfirm.open()}
    }
    FolderDialog {
        id:appendFolderPicker;title:qsTranslate("WapitituneUI", "Choisir un dossier à ajouter à la bibliothèque")
        onAccepted:{
            root.appendSources=[selectedFolder.toString()]
            root.appendBrowsedSource=currentFolder.toString()
            root.appendSourceError="";root.appendIsFolder=true;appendConfirm.open()
        }
    }
    Dialog {
        id:appendConfirm;anchors.centerIn:parent;title:qsTranslate("WapitituneUI", "Ajouter à la bibliothèque actuelle");modal:true;width:Math.min(570,root.width-30)
        popupType:Popup.Item
        standardButtons:Dialog.Ok|Dialog.Cancel
        onOpened:{
            root.appendCopy=backend.copyMode;root.appendMediaParent=backend.mediaParent;root.appendMediaName=backend.mediaName
            appendRemember.checked=false;standardButton(Dialog.Ok).text=qsTranslate("WapitituneUI", "Ajouter");standardButton(Dialog.Ok).enabled=true;standardButton(Dialog.Cancel).text=qsTranslate("WapitituneUI", "Annuler")
            if(root.appendIsFolder)appendSourceField.text=backend.displayLocalPath(root.appendSources[0]||"")
        }
        ColumnLayout{
            width:appendConfirm.availableWidth
            Label{visible:root.appendIsFolder;text:qsTranslate("WapitituneUI", "Dossier exact à ajouter (sous-dossiers inclus)");font.bold:true;Layout.fillWidth:true}
            TextField{id:appendSourceField;visible:root.appendIsFolder;Layout.fillWidth:true;selectByMouse:true;placeholderText:qsTranslate("WapitituneUI", "Chemin absolu du dossier")}
            Label{
                visible:root.appendIsFolder&&root.appendBrowsedSource.length>0&&backend.displayLocalPath(root.appendBrowsedSource)!==appendSourceField.text
                text:qsTranslate("WapitituneUI", "Dossier affiché dans le sélecteur : ")+backend.displayLocalPath(root.appendBrowsedSource)
                Layout.fillWidth:true;wrapMode:Text.WrapAnywhere
            }
            RowLayout{
                Layout.fillWidth:true;visible:root.appendIsFolder
                Button{
                    visible:root.appendBrowsedSource.length>0&&backend.displayLocalPath(root.appendBrowsedSource)!==appendSourceField.text
                    text:qsTranslate("WapitituneUI", "Utiliser plutôt le dossier affiché")
                    onClicked:appendSourceField.text=backend.displayLocalPath(root.appendBrowsedSource)
                }
                Button{text:qsTranslate("WapitituneUI", "↑ Dossier parent");enabled:backend.parentLocalPath(appendSourceField.text).length>0;onClicked:appendSourceField.text=backend.parentLocalPath(appendSourceField.text)}
            }
            Label{visible:root.appendSourceError.length>0;text:root.appendSourceError;Layout.fillWidth:true;wrapMode:Text.WordWrap;color:root.palette.text}
            Label{text:qsTranslate("WapitituneUI", "Comment conserver les fichiers audio ?");font.bold:true;Layout.fillWidth:true;wrapMode:Text.WordWrap}
            ButtonGroup{id:appendModeGroup}
            RadioButton{id:nativeAppendReferenceRadio;text:qsTranslate("WapitituneUI", "Référencer les fichiers à leur emplacement actuel");checked:!root.appendCopy;ButtonGroup.group:appendModeGroup;onClicked:{root.appendCopy=false;appendConfirm.standardButton(Dialog.Ok).enabled=true}}
            RadioButton{text:qsTranslate("WapitituneUI", "Copier et organiser les nouveaux fichiers");checked:root.appendCopy;ButtonGroup.group:appendModeGroup;onClicked:root.appendCopy=true}
            Label{visible:!root.appendIsFolder;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Sélection : ")+root.appendSources.length+qsTranslate("WapitituneUI", " élément(s) · ")+root.appendSources.slice(0,4).map(v=>backend.displayLocalPath(v)).join("\n")+(root.appendSources.length>4?qsTranslate("WapitituneUI", "\n…"):"")}
            Label{visible:backend.nativeEditable&&root.appendCopy;text:qsTranslate("WapitituneUI", "Choisissez un dossier média distinct, à côté du dossier de l’ITL et non à l’intérieur. iTunes peut déplacer les chemins des références internes. Les copies sont vérifiées, l’ITL sauvegardé, et les originaux restent à leur place.");Layout.fillWidth:true;wrapMode:Text.WordWrap;font.bold:true}
            GridLayout{
                columns:2;Layout.fillWidth:true;enabled:root.appendCopy;visible:root.appendCopy
                Label{text:qsTranslate("WapitituneUI", "Dossier parent")}
                RowLayout{Layout.fillWidth:true
                    TextField{Layout.fillWidth:true;text:root.appendMediaParent;readOnly:true}
                    Button{text:qsTranslate("WapitituneUI", "Choisir…");onClicked:{root.mediaPickerContext="append";mediaParentPicker.open()}}
                }
                Label{text:qsTranslate("WapitituneUI", "Dossier médias")}
                TextField{Layout.fillWidth:true;text:root.appendMediaName;onTextEdited:root.appendMediaName=text}
                Label{visible:root.appendCopy;Layout.columnSpan:2;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Nouveau lot dans ")+root.appendMediaName+(backend.nativeEditable?"/Ajouts-ITL/<bibliothèque>/Lot-…/Artiste/Album":"/Ajouts/Lot-…/Artiste/Album")}
            }
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Les fichiers déjà présents sont ignorés. Les originaux, les listes de lecture et les fichiers existants restent intacts. La copie vérifie les octets et n’écrase jamais un dossier.")}
            Button{id:reviewAppendMedia;visible:backend.nativeEditable;text:qsTranslate("WapitituneUI", "Vérifier la compatibilité des sources…");enabled:!backend.busy;onClicked:root.startNativeMediaReview(root.appendIsFolder?[appendSourceField.text.trim()]:root.appendSources,root.appendIsFolder)}
            CheckBox{id:appendRemember;text:qsTranslate("WapitituneUI", "Mémoriser ce choix dans les préférences")}
        }
        onAccepted:{
            if(root.appendIsFolder){
                root.appendSources=[appendSourceField.text.trim()]
                if(!backend.validImportFolder(root.appendSources[0])){
                    root.appendSourceError="Choisissez un dossier local existant, non symbolique."
                    Qt.callLater(function(){appendConfirm.open()});return
                }
            }
            root.appendSourceError=""
            if(appendRemember.checked)backend.saveFilePreferences(root.appendCopy,root.appendMediaParent,root.appendMediaName)
            if(root.appendCopy){
                if(root.appendIsFolder)backend.appendManagedFolder(root.appendSources[0],root.appendMediaParent,root.appendMediaName)
                else backend.appendManagedFiles(JSON.stringify(root.appendSources),root.appendMediaParent,root.appendMediaName)
            }else if(root.appendIsFolder)backend.appendFolder(root.appendSources[0]);else backend.appendFiles(JSON.stringify(root.appendSources))
        }
    }
    FolderDialog {
        id: experimentalItlSource
        title:qsTranslate("WapitituneUI", "Choisir le dossier de musique — nouvel ITL expérimental")
        onAccepted:{root.chosenSource=selectedFolder.toString();experimentalItlWarning.open()}
    }
    Dialog{
        id:experimentalItlWarning;anchors.centerIn:parent;modal:true;width:Math.min(650,root.width-32)
        title:qsTranslate("WapitituneUI", "Créer une bibliothèque Wapititune")
        popupType:Popup.Item
        property var defaultLocation:({})
        property string alternative:""
        property bool choosingAlternative:false
        property string destination:alternative||defaultLocation.path||""
        property bool canCopy:alternative.length===0&&defaultLocation.fillable===true&&defaultLocation.active===true
        property bool mustOpen:alternative.length===0&&defaultLocation.exists===true&&!defaultLocation.fillable
        property bool copyChoice:false
        property string mediaParent:""
        property string mediaName:""
        property string preflightError:""
        function prepare(){
            defaultLocation=JSON.parse(backend.defaultItlLocation())
            copyChoice=canCopy&&backend.copyMode
            mediaParent=backend.mediaParent;mediaName=backend.mediaName
            rememberFirstMode.checked=false;preflightError=""
        }
        onOpened:{if(!choosingAlternative)prepare();choosingAlternative=false}
        function submit(){
            if(!destination.length||mustOpen)return
            preflightError=!backend.validImportFolder(root.chosenSource)?"Choisissez un dossier source local existant, non symbolique.":copyChoice?backend.previewFirstManagedImport(root.chosenSource,destination,mediaParent,mediaName):""
            if(preflightError.length)return
            firstImportConfirm.open()
        }
        function commitImport(){
            const selected=destination, copy=copyChoice, parentPath=mediaParent, name=mediaName, remember=rememberFirstMode.checked
            firstImportConfirm.close();experimentalItlWarning.close()
            backend.createFirstItlFromFolder(root.chosenSource,selected,copy,parentPath,name,remember)
            alternative="";root.deviceView=false
        }
        onClosed:{if(!choosingAlternative&&!firstImportConfirm.opened)alternative=""}
        ColumnLayout{
            width:experimentalItlWarning.availableWidth
            Label{Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;text:qsTranslate("WapitituneUI", "Source (sous-dossiers inclus) : ")+backend.displayLocalPath(root.chosenSource)}
            Label{Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;font.bold:true;text:qsTranslate("WapitituneUI", "Bibliothèque ITL : ")+(experimentalItlWarning.destination||experimentalItlWarning.defaultLocation.error||"")}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:experimentalItlWarning.mustOpen?qsTranslate("WapitituneUI", "Cette bibliothèque existe déjà. Ouvrez-la ou choisissez un autre emplacement."):qsTranslate("WapitituneUI", "Comment conserver les fichiers ?")}
            ButtonGroup{id:firstImportModes}
            RadioButton{id:firstReferenceRadio;visible:!experimentalItlWarning.mustOpen;text:qsTranslate("WapitituneUI", "Référencer les fichiers à leur emplacement actuel");checked:!experimentalItlWarning.copyChoice;ButtonGroup.group:firstImportModes;onClicked:{experimentalItlWarning.copyChoice=false;experimentalItlWarning.preflightError=""}}
            RadioButton{id:firstCopyRadio;visible:!experimentalItlWarning.mustOpen;enabled:experimentalItlWarning.canCopy;text:qsTranslate("WapitituneUI", "Copier et organiser les fichiers");checked:experimentalItlWarning.copyChoice;ButtonGroup.group:firstImportModes;onClicked:{experimentalItlWarning.copyChoice=true;experimentalItlWarning.preflightError=""}}
            Label{visible:!experimentalItlWarning.mustOpen&&!experimentalItlWarning.canCopy;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "La copie initiale est réservée à une bibliothèque vide Wapititune ouverte. À un autre emplacement, créez d'abord une bibliothèque vide ; ou importez ici par référence.")}
            GridLayout{
                visible:experimentalItlWarning.copyChoice;Layout.fillWidth:true;columns:2
                Label{text:qsTranslate("WapitituneUI", "Dossier parent média")}
                RowLayout{Layout.fillWidth:true
                    TextField{Layout.fillWidth:true;readOnly:true;text:backend.displayLocalPath(experimentalItlWarning.mediaParent)}
                    Button{text:qsTranslate("WapitituneUI", "Choisir…");onClicked:{root.mediaPickerContext="first";mediaParentPicker.open()}}
                }
                Label{text:qsTranslate("WapitituneUI", "Nom du dossier médias")}
                TextField{id:firstMediaName;Layout.fillWidth:true;text:experimentalItlWarning.mediaName;onTextEdited:{experimentalItlWarning.mediaName=text;experimentalItlWarning.preflightError=""}}
                Label{Layout.columnSpan:2;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Destination distincte : choisissez un dossier hors de la source musicale et hors du dossier ITL. Les originaux restent intacts ; les copies sont vérifiées et jamais écrasées.")}
            }
            Button{id:reviewFirstMedia;visible:!experimentalItlWarning.mustOpen;text:qsTranslate("WapitituneUI", "Vérifier la compatibilité des sources…");enabled:!backend.busy;onClicked:root.startNativeMediaReview([root.chosenSource],true)}
            CheckBox{id:rememberFirstMode;visible:!experimentalItlWarning.mustOpen;text:qsTranslate("WapitituneUI", "Mémoriser ce choix après réussite")}
            Label{visible:experimentalItlWarning.preflightError.length>0;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:experimentalItlWarning.preflightError}
            RowLayout{
                Layout.fillWidth:true
                Button{text:qsTranslate("WapitituneUI", "Annuler");onClicked:experimentalItlWarning.close()}
                Button{text:qsTranslate("WapitituneUI", "Autre emplacement…");onClicked:{experimentalItlWarning.choosingAlternative=true;experimentalItlWarning.close();experimentalItlDest.open()}}
                Item{Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Ouvrir");visible:experimentalItlWarning.mustOpen;onClicked:{experimentalItlWarning.close();backend.openCatalog(experimentalItlWarning.defaultLocation.path)}}
                Button{text:qsTranslate("WapitituneUI", "Continuer");highlighted:true;visible:!experimentalItlWarning.mustOpen;enabled:!!experimentalItlWarning.destination;onClicked:experimentalItlWarning.submit()}
            }
        }
    }
    Dialog{
        id:firstImportConfirm;anchors.centerIn:parent;modal:true;width:Math.min(600,root.width-32);popupType:Popup.Item
        title:experimentalItlWarning.copyChoice?qsTranslate("WapitituneUI", "Confirmer la copie initiale ITL"):qsTranslate("WapitituneUI", "Confirmer l’import par référence")
        standardButtons:Dialog.Ok|Dialog.Cancel
        onOpened:{standardButton(Dialog.Ok).text=qsTranslate("WapitituneUI", "Importer");standardButton(Dialog.Cancel).text=qsTranslate("WapitituneUI", "Retour")}
        ColumnLayout{
            width:firstImportConfirm.availableWidth
            Label{Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;text:qsTranslate("WapitituneUI", "Source : ")+backend.displayLocalPath(root.chosenSource)}
            Label{Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;text:qsTranslate("WapitituneUI", "ITL : ")+experimentalItlWarning.destination}
            Label{Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;text:experimentalItlWarning.copyChoice?qsTranslate("WapitituneUI", "Copier dans : ")+backend.displayLocalPath(experimentalItlWarning.mediaParent)+"/"+experimentalItlWarning.mediaName:qsTranslate("WapitituneUI", "Aucune copie des fichiers audio. Les références restent à leur emplacement actuel.")}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Les originaux restent intacts. Annulation possible pendant la lecture et la préparation, avant la publication de l’ITL.")}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:rememberFirstMode.checked?qsTranslate("WapitituneUI", "Votre choix sera mémorisé seulement après publication réussie."):qsTranslate("WapitituneUI", "Vos préférences de copie resteront inchangées.")}
        }
        onAccepted:experimentalItlWarning.commitImport()
    }
    FileDialog{
        id:experimentalItlDest
        title:qsTranslate("WapitituneUI", "Créer un NOUVEL ITL dans un dossier séparé")
        fileMode:FileDialog.SaveFile;defaultSuffix:"itl";nameFilters:[qsTranslate("WapitituneUI","Bibliothèque ITL (*.itl)")]
        onAccepted:{experimentalItlWarning.alternative=backend.displayLocalPath(selectedFile.toString());experimentalItlWarning.choosingAlternative=false;experimentalItlWarning.open()}
        onRejected:{experimentalItlWarning.choosingAlternative=false;experimentalItlWarning.open()}
    }
    FolderDialog {
        id: folderPicker
        title: qsTranslate("WapitituneUI", "Choisir le dossier de musique à importer")
        onAccepted: {
            root.chosenSource = selectedFolder.toString(); root.browsedSource=currentFolder.toString()
            root.folderSourceError="";root.operation = "folder"
            root.importCopy=backend.copyMode;root.importMediaParent=backend.mediaParent;root.importMediaName=backend.mediaName
            rememberMode.checked=false; folderImportOptions.open()
        }
    }
    FolderDialog {
        id: mediaParentPicker
        title: qsTranslate("WapitituneUI", "Choisir le dossier parent des médias Wapititune")
        onAccepted: {
            if(root.mediaPickerContext==="preferences") root.prefParent=selectedFolder.toString()
            else if(root.mediaPickerContext==="append")root.appendMediaParent=selectedFolder.toString()
            else if(root.mediaPickerContext==="first"){experimentalItlWarning.mediaParent=selectedFolder.toString();experimentalItlWarning.preflightError=""}
            else root.importMediaParent=selectedFolder.toString()
        }
    }
    Dialog {
        id:folderImportOptions
        popupType: Popup.Item
        title:qsTranslate("WapitituneUI", "Ajouter le dossier à la bibliothèque")
        anchors.centerIn:parent; modal:true; standardButtons:Dialog.Ok|Dialog.Cancel
        onOpened:{
            standardButton(Dialog.Cancel).text=qsTranslate("WapitituneUI", "Annuler");standardButton(Dialog.Ok).text=qsTranslate("WapitituneUI", "Continuer")
            importSourceField.text=backend.displayLocalPath(root.chosenSource)
        }
        ColumnLayout {
            width:Math.min(560,root.width-50); spacing:8
            Label{text:qsTranslate("WapitituneUI", "Dossier exact à importer (sous-dossiers inclus)");font.bold:true;Layout.fillWidth:true}
            TextField{id:importSourceField;Layout.fillWidth:true;selectByMouse:true;placeholderText:qsTranslate("WapitituneUI", "Chemin absolu du dossier")}
            Label{
                visible:root.browsedSource.length>0&&backend.displayLocalPath(root.browsedSource)!==importSourceField.text
                text:qsTranslate("WapitituneUI", "Dossier affiché dans le sélecteur : ")+backend.displayLocalPath(root.browsedSource)
                Layout.fillWidth:true;wrapMode:Text.WrapAnywhere
            }
            RowLayout{
                Layout.fillWidth:true
                Button{
                    id:useBrowsedFolder
                    visible:root.browsedSource.length>0&&backend.displayLocalPath(root.browsedSource)!==importSourceField.text
                    text:qsTranslate("WapitituneUI", "Utiliser plutôt le dossier affiché")
                    onClicked:importSourceField.text=backend.displayLocalPath(root.browsedSource)
                }
                Button{text:qsTranslate("WapitituneUI", "↑ Dossier parent");enabled:backend.parentLocalPath(importSourceField.text).length>0;onClicked:importSourceField.text=backend.parentLocalPath(importSourceField.text)}
            }
            Label{visible:root.folderSourceError.length>0;text:root.folderSourceError;wrapMode:Text.WordWrap;Layout.fillWidth:true}
            Label { text:qsTranslate("WapitituneUI", "Comment conserver les fichiers audio ?");font.bold:true }
            ButtonGroup { id:importModeGroup }
            RadioButton { text:qsTranslate("WapitituneUI", "Référencer les fichiers à leur emplacement actuel"); checked:!root.importCopy; ButtonGroup.group:importModeGroup; onClicked:root.importCopy=false }
            Label { text:qsTranslate("WapitituneUI", "Aucune copie. Wapititune conserve des liens vers votre musique."); wrapMode:Text.WordWrap; Layout.fillWidth:true; leftPadding:26 }
            RadioButton { text:qsTranslate("WapitituneUI", "Copier et organiser les fichiers dans un nouveau dossier Wapititune"); checked:root.importCopy; ButtonGroup.group:importModeGroup; onClicked:root.importCopy=true }
            GridLayout {
                columns:2; Layout.fillWidth:true; enabled:root.importCopy
                Label { text:qsTranslate("WapitituneUI", "Dossier parent"); }
                RowLayout { Layout.fillWidth:true; TextField { Layout.fillWidth:true;text:root.importMediaParent;readOnly:true }
                    Button { text:qsTranslate("WapitituneUI", "Choisir…");onClicked:{root.mediaPickerContext="import";mediaParentPicker.open()} } }
                Label { text:qsTranslate("WapitituneUI", "Nouveau dossier"); }
                TextField { Layout.fillWidth:true; text:root.importMediaName; onTextEdited:root.importMediaName=text }
            }
            Label { text:qsTranslate("WapitituneUI", "Les originaux restent toujours intacts. La copie vérifie l’espace, les collisions et les octets avant publication. Aucun dossier existant n’est écrasé.");wrapMode:Text.WordWrap; Layout.fillWidth:true }
            CheckBox {id:rememberMode;text:qsTranslate("WapitituneUI", "Mémoriser ce choix dans les préférences")}
        }
        onAccepted:{
            root.chosenSource=importSourceField.text.trim()
            if(!backend.validImportFolder(root.chosenSource)){
                root.folderSourceError="Choisissez un dossier local existant, non symbolique."
                Qt.callLater(function(){folderImportOptions.open()});return
            }
            root.folderSourceError=""
            if(rememberMode.checked) backend.saveFilePreferences(root.importCopy,root.importMediaParent,root.importMediaName)
            saveCatalog.open()
        }
    }
    FileDialog {
        id:itlPicker; title:qsTranslate("WapitituneUI", "Choisir une COPIE de bibliothèque iTunes (.itl)")
        nameFilters:[qsTranslate("WapitituneUI","Bibliothèque iTunes (*.itl)")]
        onAccepted:{
            root.chosenSource=selectedFile.toString();root.operation="itl"
            root.itlOldPrefix="";root.itlNewRoot="";itlOptions.open()
        }
    }
    FolderDialog {
        id:itlRootPicker;title:qsTranslate("WapitituneUI", "Choisir le dossier Linux correspondant")
        onAccepted:root.itlNewRoot=selectedFolder.toString()
    }
    Dialog {
        id:itlOptions;title:root.operation==="xml"?qsTranslate("WapitituneUI", "Importer une copie XML"):qsTranslate("WapitituneUI", "Importer ITL (expérimental)");anchors.centerIn:parent
        popupType:Popup.Item;modal:true;width:620;standardButtons:Dialog.Ok|Dialog.Cancel
        onOpened:{standardButton(Dialog.Cancel).text=qsTranslate("WapitituneUI", "Annuler");reviewLocationsAfterImport.checked=root.operation==="itl"}
        ColumnLayout {
            width:570;spacing:10
            Label {Layout.fillWidth:true;wrapMode:Text.WordWrap;text:root.operation==="xml"?qsTranslate("WapitituneUI", "Import d’un export XML iTunes dans un nouveau catalogue local. Les métadonnées, identifiants, listes et dates de l’export restent la référence ; aucun fichier audio ni appareil n’est modifié."):qsTranslate("WapitituneUI", "Lecture seule d’une copie ITL 12.10.11.2. Vérifiée sur une bibliothèque vide et un exemple réel de 19 pistes; votre bibliothèque reste à comparer. La synchronisation est bloquée pour ces identités expérimentales.")}
            CheckBox{id:reviewLocationsAfterImport;text:qsTranslate("WapitituneUI", "Examiner les anciens emplacements après l’import");checked:root.operation==="itl"}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Le nouveau catalogue conserve les chemins d’origine. L’étape d’association permet plusieurs règles, vérifie la présence des fichiers et demande confirmation. Aucun média n’est copié ni ouvert.")}
        }
        onAccepted:saveCatalog.open()
    }
    FileDialog {
        id: xmlPicker
        title: qsTranslate("WapitituneUI", "Choisir un export iTunes XML")
        nameFilters: [qsTranslate("WapitituneUI","Bibliothèque XML (*.xml)"), qsTranslate("WapitituneUI","Tous les fichiers (*)")]
        onAccepted:{root.chosenSource=selectedFile.toString();root.operation="xml";root.itlOldPrefix="";root.itlNewRoot="";itlOptions.open()}
    }
    property var recentLibraryRows:backend.recentLibraries.length?JSON.parse(backend.recentLibraries):[]
    property string newLibraryName:""
    property int librarySmokePhase:0
    Connections{
        target:backend
        function onLibraryChooserRequestedChanged(){
            if(backend.libraryChooserRequested){root.startupModifierProbe=false;Qt.callLater(function(){if(backend.libraryChooserRequested)libraryChooser.open()})}
        }
    }
    Dialog{
        id:libraryChooser;anchors.centerIn:parent;modal:true;width:Math.min(610,root.width-30);height:Math.min(445,root.height-35)
        title:qsTranslate("WapitituneUI", "Choisir une bibliothèque")
        onRejected:backend.dismissLibraryChooser()
        onOpened:{
            if(backend.smokeCaptureMode==="direct-itl-mapped"&&backend.smokeCapture.length){
                backend.smokeLog("Direct mapping smoke: chooser visible")
                Qt.callLater(function(){
                    root.directItlSource=backend.smokeFolderChoice()
                    libraryChooser.close()
                    directItlOptions.open()
                })
            }
        }
        ColumnLayout{
            anchors.fill:parent;spacing:8
            Label{text:qsTranslate("WapitituneUI", "Bibliothèques récentes");font.bold:true;font.pixelSize:20;Layout.fillWidth:true}
            Label{visible:root.recentLibraryRows.length===0;text:qsTranslate("WapitituneUI", "Aucune bibliothèque récente. Créez-en une ou ouvrez un catalogue existant.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            ListView{
                id:recentLibraryList;Layout.fillWidth:true;Layout.fillHeight:true;clip:true;model:root.recentLibraryRows
                delegate:ItemDelegate{
                    required property var modelData;width:ListView.view.width;height:56;enabled:modelData.available
                    contentItem:ColumnLayout{
                        Label{text:"♫  "+modelData.name;Layout.fillWidth:true;font.bold:true;elide:Text.ElideRight}
                        Label{text:modelData.path+(modelData.available?"":qsTranslate("WapitituneUI", " · introuvable"));Layout.fillWidth:true;elide:Text.ElideMiddle;opacity:0.7;font.pixelSize:12}
                    }
                    onClicked:{libraryChooser.close();backend.openCatalog(modelData.path)}
                }
                ScrollBar.vertical:ScrollBar{}
            }
            GridLayout{
                columns:2;Layout.fillWidth:true
                Button{text:qsTranslate("WapitituneUI", "Choisir un fichier ITL…");Layout.fillWidth:true;onClicked:{libraryChooser.close();directItlPicker.open()}}
                Button{text:qsTranslate("WapitituneUI", "Choisir un dossier iTunes…");Layout.fillWidth:true;onClicked:{libraryChooser.close();directItlFolderPicker.open()}}
                Button{text:qsTranslate("WapitituneUI", "Créer une bibliothèque…");Layout.fillWidth:true;highlighted:true;onClicked:{libraryChooser.close();customItlDirectory.open()}}
                Button{text:qsTranslate("WapitituneUI", "Annuler");Layout.fillWidth:true;onClicked:{libraryChooser.close();backend.dismissLibraryChooser()}}
            }
            Button{
                text:qsTranslate("WapitituneUI", "Importer / anciens aperçus…");Layout.fillWidth:true
                onClicked:legacyLibraryMenu.popup()
                Menu{
                    id:legacyLibraryMenu
                    MenuItem{text:qsTranslate("WapitituneUI", "Importer une bibliothèque XML…");onTriggered:{libraryChooser.close();xmlPicker.open()}}
                    MenuItem{text:qsTranslate("WapitituneUI", "Importer une copie ITL dans un index…");onTriggered:{libraryChooser.close();itlPicker.open()}}
                    MenuItem{text:qsTranslate("WapitituneUI", "Ouvrir un ancien aperçu SQLite…");onTriggered:{libraryChooser.close();catalogPicker.open()}}
                    MenuItem{text:qsTranslate("WapitituneUI", "Créer un ancien catalogue SQLite (test)…");onTriggered:{libraryChooser.close();newLibraryDialog.open()}}
                    MenuItem{text:qsTranslate("WapitituneUI", "Importer un dossier dans un ancien aperçu SQLite…");onTriggered:{libraryChooser.close();folderPicker.open()}}
                }
            }
            Label{text:qsTranslate("WapitituneUI", "Chaque bibliothèque a son propre catalogue. Les fichiers audio et les bibliothèques d’origine restent intacts.");wrapMode:Text.WordWrap;Layout.fillWidth:true;opacity:0.75}
        }
    }
    FolderDialog{
        id:customItlDirectory
        title:qsTranslate("WapitituneUI", "Choisir le dossier de la nouvelle bibliothèque")
        onAccepted:{backend.createCustomEmptyItl(selectedFolder.toString());root.deviceView=false}
    }
    Dialog{
        id:newLibraryDialog;anchors.centerIn:parent;modal:true;width:Math.min(480,root.width-30);title:qsTranslate("WapitituneUI", "Créer une bibliothèque vide")
        onOpened:{emptyLibraryName.text="Ma bibliothèque";emptyLibraryName.selectAll();emptyLibraryName.forceActiveFocus()}
        ColumnLayout{
            width:newLibraryDialog.availableWidth
            Label{text:qsTranslate("WapitituneUI", "Nom de la bibliothèque");font.bold:true}
            TextField{id:emptyLibraryName;Layout.fillWidth:true;maximumLength:128;selectByMouse:true}
            Label{text:qsTranslate("WapitituneUI", "Un nouveau catalogue local sera créé, sans effacer ni modifier une bibliothèque existante.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
            RowLayout{
                Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Annuler");onClicked:newLibraryDialog.close()}
                Button{text:qsTranslate("WapitituneUI", "Créer…");enabled:emptyLibraryName.text.trim().length>0;onClicked:{root.newLibraryName=emptyLibraryName.text.trim();root.operation="empty";newLibraryDialog.close();saveCatalog.open()}}
            }
        }
    }
    FileDialog {
        id: catalogPicker
        title: qsTranslate("WapitituneUI", "Ouvrir une bibliothèque Wapititune")
        nameFilters: [qsTranslate("WapitituneUI","Bibliothèques iTunes / Wapititune (*.itl *.ITL *.sqlite *.db)"), qsTranslate("WapitituneUI","Tous les fichiers (*)")]
        onAccepted: { backend.openCatalog(selectedFile.toString()); root.deviceView = false }
    }
    readonly property bool initialOwnedEmpty: {
        if(!backend.directReadonly||!backend.catalog.length||root.trackRows.length!==0)return false
        const v=JSON.parse(backend.defaultItlLocation())
        return v.fillable===true&&v.active===true
    }
    property string directItlSource:""
    Connections{
        target:backend
        function onStatusChanged(){
            if(backend.smokeCaptureMode==="direct-itl-mapped"&&backend.smokeCapture.length)backend.smokeLog("Direct mapping smoke status: "+backend.status)
        }
    }
    FileDialog{
        id:nativeItlCopyPicker
        title:qsTranslate("WapitituneUI", "Créer une nouvelle copie ITL d’essai")
        fileMode:FileDialog.SaveFile
        nameFilters:[qsTranslate("WapitituneUI","Bibliothèque ITL (*.itl)")]
        defaultSuffix:"itl"
        onAccepted:backend.createNativeEditableCopy(selectedFile.toString())
    }
    FileDialog{
        id:directItlPicker
        title:qsTranslate("WapitituneUI", "Ouvrir un ITL directement (lecture seule)")
        nameFilters:[qsTranslate("WapitituneUI","Bibliothèque iTunes (*.itl *.ITL)"),qsTranslate("WapitituneUI","Tous les fichiers (*)")]
        onAccepted:{root.directItlSource=selectedFile.toString();directItlOptions.open()}
    }
    FolderDialog{
        id:directItlFolderPicker
        title:qsTranslate("WapitituneUI", "Ouvrir un dossier iTunes existant (lecture seule)")
        onAccepted:{root.directItlSource=selectedFolder.toString();directItlOptions.open()}
    }
    Connections {
        target:backend
        function onDirectOpenFailureChanged(){
            if(!backend.directOpenFailure.length)return
            root.directItlDiagnostic=JSON.parse(backend.directOpenFailure)
            directItlFailure.open()
        }
    }
    property var directItlDiagnostic:({})
    Dialog{
        id:directItlFailure;anchors.centerIn:parent;modal:true;width:Math.min(580,root.width-32)
        title:qsTranslate("WapitituneUI", "Cette bibliothèque ITL n’a pas été ouverte")
        ColumnLayout{
            width:directItlFailure.availableWidth;spacing:10
            Label{id:directItlFailureReason;Layout.fillWidth:true;font.bold:true;wrapMode:Text.WordWrap;textFormat:Text.PlainText
                text:root.directItlDiagnostic.kind==="unsupported_version"
                    ?"Version du fichier : "+root.directItlDiagnostic.version+" · seule "+root.directItlDiagnostic.supported+" est vérifiée."
                    :root.directItlDiagnostic.kind==="invalid_structure"
                    ?"Structure ITL "+root.directItlDiagnostic.version+" incohérente ou non reconnue."
                    :"En-tête ITL non reconnu ou copie incomplète."}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;textFormat:Text.PlainText
                text:qsTranslate("WapitituneUI", "Le fichier original et vos médias restent intacts. Aucun nouvel index n’est ouvert. Gardez votre iTunes actuel et sa bibliothèque.")}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;textFormat:Text.PlainText
                text:qsTranslate("WapitituneUI", "Dans iTunes, choisissez Fichier → Bibliothèque → Exporter la bibliothèque (XML). Vous pourrez consulter cette copie dans un nouveau catalogue local ; ce n’est pas un remplacement de l’ITL ni une validation de synchronisation.")}
            RowLayout{Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{id:directItlFailureCancel;text:qsTranslate("WapitituneUI", "Annuler");onClicked:directItlFailure.close()}
                Button{id:directItlFailureXml;text:qsTranslate("WapitituneUI", "Choisir un XML…");onClicked:{directItlFailure.close();xmlPicker.open()}}
            }
        }
    }
    Dialog{
        id:directItlOptions;anchors.centerIn:parent;modal:true;width:Math.min(580,root.width-32)
        title:qsTranslate("WapitituneUI", "Bibliothèque ITL — consultation directe");standardButtons:Dialog.Ok|Dialog.Cancel
        ColumnLayout{
            width:parent.width
            Label{text:qsTranslate("WapitituneUI", "Le fichier ITL reste intact. Un index local temporaire et réutilisable accélère les recherches. Aucune musique n’est copiée ni analysée.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            Label{text:qsTranslate("WapitituneUI", "Laissez les champs vides pour consulter directement. Puis Fichier → Bibliothèque → Migration ITL historique (lecture seule) pour vérifier et associer plusieurs anciens préfixes sans modifier l’original. Les deux champs ci-dessous restent une association directe avancée sans aperçu.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            TextField{id:directOld;placeholderText:qsTranslate("WapitituneUI", "Ex. C:/Music");Layout.fillWidth:true}
            TextField{id:directNew;placeholderText:qsTranslate("WapitituneUI", "Ex. /mnt/music");Layout.fillWidth:true}
        }
        onOpened:{
            directOld.text="";directNew.text=""
            if(backend.smokeCaptureMode==="direct-itl-mapped"&&backend.smokeCapture.length){
                backend.smokeLog("Direct mapping smoke: actual options dialog visible")
                directOld.text="C:/Music";directNew.text="/mnt/fictional"
                Qt.callLater(function(){
                    backend.smokeLog("Direct mapping smoke: accepting options")
                    const button=directItlOptions.standardButton(Dialog.Ok)
                    if(button){button.clicked()}else{directItlOptions.accept()}
                })
            }
        }
        onAccepted:{
            if(backend.smokeCaptureMode==="direct-itl-mapped")backend.smokeLog("Direct mapping smoke accepted, source="+root.directItlSource+" prefix="+directOld.text+" target="+directNew.text)
            backend.openItlDirect(root.directItlSource,directOld.text,directNew.text);root.deviceView=false
        }
    }
    FileDialog {
        id: saveCatalog
        title: qsTranslate("WapitituneUI", "Créer une nouvelle bibliothèque Wapititune")
        fileMode: FileDialog.SaveFile
        defaultSuffix: "sqlite"
        nameFilters: [qsTranslate("WapitituneUI","Catalogue SQLite (*.sqlite)")]
        onAccepted: {
            if (root.operation === "folder") {
                if(root.importCopy) backend.importManagedFolder(root.chosenSource,selectedFile.toString(),root.importMediaParent,root.importMediaName)
                else backend.importFolder(root.chosenSource, selectedFile.toString())
            }
            else if(root.operation==="empty")backend.createEmptyCatalog(selectedFile.toString(),root.newLibraryName)
            else if(root.operation==="itl"){
                root.locationReviewAfterOpen=reviewLocationsAfterImport.checked;backend.importItl(root.chosenSource,selectedFile.toString(),"","")
            }
            else if(root.operation==="xml"){
                root.locationReviewAfterOpen=reviewLocationsAfterImport.checked;backend.importXmlMapped(root.chosenSource,selectedFile.toString(),"","")
            }
            else if (root.operation === "bridge") backend.bridgeImport(root.bridgeSource, root.bridgeSnapshot, selectedFile.toString())
            root.deviceView = false
        }
    }
    Dialog{
        id:optimizeSearchDialog;anchors.centerIn:parent;modal:true;width:Math.min(510,root.width-30)
        title:qsTranslate("WapitituneUI", "Optimiser la recherche de cette bibliothèque");standardButtons:Dialog.Ok|Dialog.Cancel
        onOpened:{standardButton(Dialog.Ok).text=qsTranslate("WapitituneUI", "Optimiser");standardButton(Dialog.Cancel).text=qsTranslate("WapitituneUI", "Annuler")}
        Label{width:optimizeSearchDialog.availableWidth;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Met à niveau uniquement l’index de métadonnées du catalogue Wapititune ouvert. Aucun fichier audio n’est lu, copié ou modifié. L’ITL, les XML d’origine et les listes restent intacts.")}
        onAccepted:backend.optimizeSearch()
    }
    property string importPlaylistSource:""
    property var playlistImportReport:backend.playlistImportReport.length?JSON.parse(backend.playlistImportReport):({})
    function previewImportedPlaylist(source){
        root.importPlaylistSource=source;allowSameName.checked=false;backend.previewPlaylistXml(source);importPlaylistReview.open()
    }
    FileDialog{
        id:importPlaylistPicker;title:qsTranslate("WapitituneUI", "Importer une liste de lecture XML dans la bibliothèque ouverte");nameFilters:[qsTranslate("WapitituneUI","Liste XML (*.xml)")]
        onAccepted:root.previewImportedPlaylist(selectedFile.toString())
    }
    Dialog{
        id:importPlaylistReview;anchors.centerIn:parent;modal:true;width:Math.min(800,root.width-30);height:Math.min(600,root.height-40)
        title:qsTranslate("WapitituneUI", "Vérifier la liste de lecture XML")
        Connections{target:backend
            function onStatusChanged(){if(backend.status.startsWith("Liste XML disponible dans le catalogue local"))importPlaylistReview.close()}
        }
        ColumnLayout{
            anchors.fill:parent;spacing:8
            Label{font.bold:true;Layout.fillWidth:true;text:root.playlistImportReport.name||qsTranslate("WapitituneUI", "Lecture de la copie XML…")}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:root.playlistImportReport.member_count!==undefined?root.playlistImportReport.matching+" / "+root.playlistImportReport.member_count+qsTranslate("WapitituneUI", " occurrences concordantes · ")+root.playlistImportReport.unresolved+qsTranslate("WapitituneUI", " non résolues"):root.displayStatus}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;visible:root.playlistImportReport.member_count!==undefined;text:root.playlistImportReport.namespace_verified?qsTranslate("WapitituneUI", "Même bibliothèque : identité persistante et métadonnées vérifiées. Aucun fichier audio copié."):qsTranslate("WapitituneUI", "Bibliothèque d’origine différente ou non vérifiée. Import bloqué.");color:root.playlistImportReport.namespace_verified?root.palette.text:"#bb5544"}
            ListView{
                Layout.fillWidth:true;Layout.fillHeight:true;clip:true;model:root.playlistImportReport.rows||[]
                delegate:ItemDelegate{
                    required property var modelData
                    width:ListView.view.width;implicitHeight:40
                    text:(Number(modelData.position)+1)+". "+(modelData.title||"[Absent]")+" — "+(modelData.artist||"")+"  ·  "+(modelData.status==="exact_pid_and_metadata"?qsTranslate("WapitituneUI", "✓ ID persistant et métadonnées"):modelData.status)
                }
                ScrollBar.vertical:ScrollBar{}
            }
            Label{visible:(root.playlistImportReport.member_count||0)>200;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Aperçu limité à 200 lignes (erreurs d’abord). Tous les membres sont contrôlés avant import.")}
            CheckBox{id:allowSameName;visible:(root.playlistImportReport.duplicate_names||0)>0&&root.playlistImportReport.replay_ordinal===null;text:qsTranslate("WapitituneUI", "Créer une liste distincte malgré le même nom")}
            Label{visible:root.playlistImportReport.replay_ordinal!==null&&root.playlistImportReport.replay_ordinal!==undefined;text:qsTranslate("WapitituneUI", "Cette liste a déjà été importée : elle sera rouverte, pas dupliquée.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:root.displayStatus;opacity:0.75}
            RowLayout{Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Fermer");onClicked:importPlaylistReview.close()}
                Button{id:applyPlaylistButton;text:qsTranslate("WapitituneUI", "Importer dans la bibliothèque");enabled:!backend.busy&&root.playlistImportReport.eligible===true&&(!allowSameName.visible||allowSameName.checked)
                    onClicked:backend.applyPlaylistXml(root.importPlaylistSource,root.playlistImportReport.review_token,allowSameName.checked)}
            }
        }
    }
    property int exportPlaylistOrdinal:-1
    function exportPlaylist(ordinal){root.exportPlaylistOrdinal=ordinal;savePlaylistXml.open()}
    FileDialog{
        id:savePlaylistXml;title:root.playlistRows.some(p=>Number(p.ordinal)===root.exportPlaylistOrdinal&&p.smart&&!p.folder&&!p.system)?qsTranslate("WapitituneUI", "Exporter liste intelligente/Genius XML · recalcul iTunes non validé"):qsTranslate("WapitituneUI", "Exporter une copie de liste XML (iTunes peut créer un doublon)");fileMode:FileDialog.SaveFile
        defaultSuffix:"xml";nameFilters:[qsTranslate("WapitituneUI","Liste XML (*.xml)")]
        onAccepted:backend.exportPlaylistXml(root.exportPlaylistOrdinal,selectedFile.toString())
    }
    FileDialog {
        id: saveXml
        title:root.hasSmartExportLists?qsTranslate("WapitituneUI", "Exporter bibliothèque XML · listes intelligentes/Genius, recalcul iTunes non validé"):qsTranslate("WapitituneUI", "Exporter une copie XML (pas un fichier ITL binaire)")
        fileMode: FileDialog.SaveFile
        defaultSuffix: "xml"
        nameFilters: [qsTranslate("WapitituneUI","Bibliothèque XML (*.xml)")]
        onAccepted: backend.exportXml(selectedFile.toString())
    }
    FileDialog {
        id: bridgeXml
        title: qsTranslate("WapitituneUI", "Choisir la copie XML de la bibliothèque")
        nameFilters: [qsTranslate("WapitituneUI","Bibliothèque XML (*.xml)")]
        onAccepted: root.bridgeSource = selectedFile.toString()
    }
    FileDialog {
        id: bridgeJson
        title: qsTranslate("WapitituneUI", "Choisir un instantané JSON normalisé (hors ligne)")
        nameFilters: [qsTranslate("WapitituneUI","Instantané JSON (*.json)")]
        onAccepted: root.bridgeSnapshot = selectedFile.toString()
    }

    Dialog {
        id:preferences;popupType:Popup.Item;anchors.centerIn:parent;title:qsTranslate("WapitituneUI", "Préférences");modal:true;focus:true
        width:Math.min(root.width-40,780);height:Math.min(root.height-40,600)
        property int requestedTab:0
        property string languageDraft:"system"
        property int requestedSubpage:0
        property int aiSubpage:0
        function showAiSettings(page){
            if(opened){prefsTabs.currentIndex=4;aiSubpage=page}
            else{requestedTab=4;requestedSubpage=page;open()}
        }
        onOpened:{
            languageDraft=backend.uiLanguagePreference()
            root.prefCopy=backend.copyMode;root.prefParent=backend.mediaParent;root.prefName=backend.mediaName
            root.prefLibraryName=backend.libraryName||"Bibliothèque musicale"
            root.prefVolume=root.masterVolume;root.prefRememberPlayback=backend.rememberPlayback;root.prefTableLayout=JSON.parse(JSON.stringify(root.tableLayout));root.prefError=""
            prefsTabs.currentIndex=requestedTab;aiSubpage=requestedSubpage;requestedTab=0;requestedSubpage=0
        }
        onClosed:{aiSubpage=0}
        StackLayout{
            anchors.fill:parent;currentIndex:preferences.aiSubpage
        ColumnLayout{
            Layout.fillWidth:true;Layout.fillHeight:true;spacing:8
            TabBar{
                id:prefsTabs;Layout.fillWidth:true
                TabButton{text:qsTranslate("WapitituneUI", "Général");icon.source:"qrc:/wapititune/icons/settings.svg";icon.width:18;icon.height:18}
                TabButton{text:qsTranslate("WapitituneUI", "Lecture");icon.source:"qrc:/wapititune/icons/play.svg";icon.width:18;icon.height:18}
                TabButton{text:qsTranslate("WapitituneUI", "Partage");enabled:false}
                TabButton{text:qsTranslate("WapitituneUI", "Télécharg.");enabled:false}
                TabButton{text:qsTranslate("WapitituneUI", "Aide IA")}
                TabButton{text:qsTranslate("WapitituneUI", "Restrictions")}
                TabButton{text:qsTranslate("WapitituneUI", "Appareils")}
                TabButton{text:qsTranslate("WapitituneUI", "Avancé")}
            }
            StackLayout{
                Layout.fillWidth:true;Layout.fillHeight:true;currentIndex:prefsTabs.currentIndex
                ColumnLayout{
                    Layout.fillWidth:true;Layout.fillHeight:true
                    RowLayout{Layout.fillWidth:true;Label{text:qsTranslate("WapitituneUI", "Nom de la bibliothèque");Layout.preferredWidth:180}
                        TextField{Layout.fillWidth:true;text:root.prefLibraryName;onTextEdited:root.prefLibraryName=text}}
                    RowLayout{
                        Layout.fillWidth:true
                        Label{text:qsTranslate("WapitituneUI", "Langue de l’interface");Layout.preferredWidth:180}
                        ComboBox{id:interfaceLanguage;Layout.fillWidth:true
                            model:JSON.parse(backend.uiLanguages())
                            textRole:"label";valueRole:"key";currentIndex:Math.max(0,indexOfValue(preferences.languageDraft))
                            onActivated:preferences.languageDraft=currentValue
                        }
                    }
                    Label{text:qsTranslate("WapitituneUI", "Le changement de langue sera appliqué au prochain lancement.");wrapMode:Text.WordWrap;Layout.fillWidth:true;opacity:0.75}
                    Item{Layout.preferredHeight:8}
                    Label{text:qsTranslate("WapitituneUI", "Affichage de la bibliothèque");font.bold:true}
                    CheckBox{text:qsTranslate("WapitituneUI", "Afficher les notes par étoiles");checked:(root.prefTableLayout.hidden||[]).indexOf("rating")<0;onClicked:{let p=JSON.parse(JSON.stringify(root.prefTableLayout));p.hidden=p.hidden.filter(k=>k!=="rating");if(!checked)p.hidden.push("rating");root.prefTableLayout=p}}
                    CheckBox{text:qsTranslate("WapitituneUI", "Afficher les cases à cocher des morceaux");enabled:false}
                    RowLayout{
                        Label{text:qsTranslate("WapitituneUI", "Taille des lignes");Layout.preferredWidth:180}
                        ComboBox{
                            model:[{label:qsTranslate("WapitituneUI", "Compacte"),value:18},{label:qsTranslate("WapitituneUI", "Moyenne"),value:22},{label:qsTranslate("WapitituneUI", "Grande"),value:28},{label:qsTranslate("WapitituneUI", "Très grande"),value:34}]
                            textRole:"label";valueRole:"value";currentIndex:Math.max(0,model.findIndex(v=>v.value===root.prefTableLayout.row_height))
                            onActivated:{let p=JSON.parse(JSON.stringify(root.prefTableLayout));p.row_height=currentValue;root.prefTableLayout=p}
                        }
                    }
                    Label{text:qsTranslate("WapitituneUI", "Les largeurs et colonnes se règlent dans Affichage → Options d’affichage (Ctrl+J).");wrapMode:Text.WordWrap;Layout.fillWidth:true;color:root.palette.text;opacity:0.75}
                    Item{Layout.fillHeight:true}
                }
                ColumnLayout{
                    Label{text:qsTranslate("WapitituneUI", "Lecture de la musique locale");font.bold:true}
                    RowLayout{Label{text:qsTranslate("WapitituneUI", "Volume principal");Layout.preferredWidth:180}
                        Slider{Layout.preferredWidth:250;from:0;to:1;value:root.prefVolume;onMoved:root.prefVolume=value}
                        Label{text:Math.round(root.prefVolume*100)+" %"}}
                    CheckBox{text:qsTranslate("WapitituneUI", "Mémoriser la position du dernier morceau");checked:root.prefRememberPlayback;onClicked:root.prefRememberPlayback=checked}
                    Label{text:qsTranslate("WapitituneUI", "La reprise reste manuelle dans Contrôles. Aucun fichier n’est lu à l’ouverture.");wrapMode:Text.WordWrap;Layout.fillWidth:true;opacity:0.75}
                    CheckBox{text:qsTranslate("WapitituneUI", "Fondu enchaîné");enabled:false}
                    CheckBox{text:qsTranslate("WapitituneUI", "Amélioration du son");enabled:false}
                    CheckBox{text:qsTranslate("WapitituneUI", "Égalisation automatique du volume");enabled:false}
                    Label{text:qsTranslate("WapitituneUI", "Les réglages individuels de début, fin et volume se trouvent dans les informations du morceau.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
                    Item{Layout.fillHeight:true}
                }
                Label{text:qsTranslate("WapitituneUI", "Partage Apple non pris en charge")}
                Label{text:qsTranslate("WapitituneUI", "Téléchargements automatiques non pris en charge")}
                ColumnLayout{
                    Label{text:qsTranslate("WapitituneUI", "Aide IA");font.bold:true;font.pixelSize:18}
                    Label{text:qsTranslate("WapitituneUI", "Facultative et désactivée par défaut. Aucun catalogue ni prompt n’est transmis automatiquement.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
                    CheckBox{id:prefAiOptIn;text:qsTranslate("WapitituneUI", "Activer l’Aide IA");checked:backend.aiOptIn;onClicked:{
                        const requested=checked
                        if(!backend.saveAiOptIn(requested)){root.prefError=root.displayStatus;checked=backend.aiOptIn}else root.prefError=""
                    }}
                    Button{text:qsTranslate("WapitituneUI", "Compte ChatGPT…");enabled:backend.aiOptIn;onClicked:siwcAccount.open()}
                    RowLayout{Layout.fillWidth:true
                        Button{id:siwcLoad;text:qsTranslate("WapitituneUI", "Charger les modèles du compte");enabled:backend.aiOptIn&&siwcPlaylist.authorized&&!siwcPlaylist.engaged;onClicked:siwcPlaylist.loadModels()}
                        ComboBox{id:siwcModel;Layout.fillWidth:true;model:siwcPlaylist.models;textRole:"name";enabled:siwcPlaylist.authorized&&!siwcPlaylist.engaged}
                    }
                    CheckBox{id:siwcWeb;Layout.fillWidth:true;enabled:backend.aiOptIn&&!siwcPlaylist.engaged;text:qsTranslate("WapitituneUI", "Autoriser la recherche Web (selon modèle et compte)")}
                    Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Le chat ne lit pas la collection avant /playlist. Chaque envoi utilise le forfait ChatGPT autorisé.")}
                    Button{text:qsTranslate("WapitituneUI", "Commande distante depuis téléphone…");enabled:backend.aiOptIn;onClicked:remoteControl.open()}
                    Button{text:qsTranslate("WapitituneUI", "Ouvrir Aide IA");enabled:backend.aiOptIn;onClicked:{preferences.close();siwcPlaylist.open()}}
                    Item{Layout.fillHeight:true}
                }
                ColumnLayout{
                    Label{text:qsTranslate("WapitituneUI", "Restrictions");font.bold:true}
                    CheckBox{text:qsTranslate("WapitituneUI", "Contrôle parental par classification");enabled:false}
                    CheckBox{text:qsTranslate("WapitituneUI", "Aucun transfert IA automatique");checked:true;enabled:false}
                    Label{text:qsTranslate("WapitituneUI", "Wapititune ne se connecte à aucun compte Apple et n’accède à aucun Store. Les contrôles parentaux ne sont pas encore disponibles.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
                    Item{Layout.fillHeight:true}
                }
                ColumnLayout{
                    Label{text:qsTranslate("WapitituneUI", "Appareils et sécurité");font.bold:true}
                    CheckBox{text:qsTranslate("WapitituneUI", "Empêcher toute synchronisation automatique");checked:true;enabled:false}
                    CheckBox{text:qsTranslate("WapitituneUI", "Synchroniser via Wi-Fi");enabled:false}
                    CheckBox{text:qsTranslate("WapitituneUI", "Sauvegarder automatiquement les appareils");enabled:false}
                    Label{text:qsTranslate("WapitituneUI", "La détection USB n’est jamais lancée sans action. Aucun appareil ne sera modifié tant que sa compatibilité n’a pas été vérifiée.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
                    Button{text:qsTranslate("WapitituneUI", "Gestion des appareils…");onClicked:{preferences.close();root.openDevice()}}
                    Item{Layout.fillHeight:true}
                }
                ColumnLayout{
                    Layout.fillWidth:true;Layout.fillHeight:true
                    Label{text:qsTranslate("WapitituneUI", "Emplacement du dossier RockDock Media");font.bold:true}
                    RowLayout{Layout.fillWidth:true;TextField{Layout.fillWidth:true;text:root.prefParent;readOnly:true;selectByMouse:true}
                        Button{text:qsTranslate("WapitituneUI", "Modifier…");onClicked:{root.mediaPickerContext="preferences";mediaParentPicker.open()}}}
                    RowLayout{Label{text:qsTranslate("WapitituneUI", "Nom du dossier");Layout.preferredWidth:150}
                        TextField{Layout.fillWidth:true;text:root.prefName;onTextEdited:root.prefName=text}}
                    ButtonGroup{id:prefMode}
                    RadioButton{text:qsTranslate("WapitituneUI", "Référencer les fichiers en place (sans copie)");checked:!root.prefCopy;ButtonGroup.group:prefMode;onClicked:root.prefCopy=false}
                    RadioButton{text:qsTranslate("WapitituneUI", "Copier les fichiers vers un nouveau dossier organisé lors d’un import");checked:root.prefCopy;ButtonGroup.group:prefMode;onClicked:root.prefCopy=true}
                    Label{text:backend.nativeEditable?qsTranslate("WapitituneUI", "Les ajouts à un ITL éditable acceptent les références ou les copies organisées, après confirmation explicite. Les copies exigent un dossier média dédié hors du dossier de gestion de l’ITL. Aucun original n’est déplacé."):qsTranslate("WapitituneUI", "Les originaux restent intacts. Les catalogues locaux peuvent référencer les fichiers ou utiliser une copie gérée vérifiée.");wrapMode:Text.WordWrap;Layout.fillWidth:true;color:root.palette.text;opacity:0.75}
                    Item{Layout.fillHeight:true}
                    Label{text:qsTranslate("WapitituneUI", "Bibliothèque actuelle");font.bold:true}
                    TextField{Layout.fillWidth:true;readOnly:true;selectByMouse:true;text:backend.catalog||"Aucune"}
                    Button{text:qsTranslate("WapitituneUI", "Exporter une copie XML…");enabled:backend.catalog.length>0&&!backend.busy;onClicked:saveXml.open()}
                }
            }
            Label{visible:root.prefError.length>0;text:root.prefError;color:"#b03030";wrapMode:Text.WordWrap;Layout.fillWidth:true}
            RowLayout{
                Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{text:qsTranslate("WapitituneUI", "Annuler");onClicked:preferences.close()}
                Button{id:languagePreferenceSave;text:qsTranslate("WapitituneUI", "OK");onClicked:{
                    if(backend.savePreferences(root.prefCopy,root.prefParent,root.prefName,root.prefLibraryName,root.prefVolume,JSON.stringify(root.prefTableLayout),root.prefRememberPlayback)){
                        if(!backend.saveUiLanguagePreference(preferences.languageDraft)){root.prefError=qsTranslate("WapitituneUI", "Impossible d’enregistrer la langue.");return}
                        root.masterVolume=root.prefVolume;preferences.close()
                    }else root.prefError=root.displayStatus
                }}
            }
        }
            Item {
                id:siwcAccount;Layout.fillWidth:true;Layout.fillHeight:true
                readonly property bool opened:preferences.opened&&preferences.aiSubpage===1
                function open(){preferences.showAiSettings(1)}
                function close(){if(opened)preferences.close()}
                property var accountState:({})
        property string message:""
        property var accounts:[]
        property bool smokeValid:false
        function refresh(){accountState=JSON.parse(backend.siwcPoll());if(accountState.message)message=accountState.message}
        function loadAccounts(){const v=JSON.parse(backend.siwcProfiles());accounts=[{id:-1,email:"Ajouter un compte ChatGPT"}].concat(v.profiles||[]);if(v.error)message=v.error;accountChoice.currentIndex=accounts.length>1?1:0;}
        onOpenedChanged:if(opened){message="";siwcPlan.checked=false;refresh();if(!accountState.pending&&!accountState.disconnecting)loadAccounts()} else {backend.siwcCancel();smokeValid=false}
        Timer{interval:150;repeat:true;running:siwcAccount.opened;onTriggered:siwcAccount.refresh()}
        ColumnLayout{
            anchors.fill:parent;spacing:10
            Label{text:qsTranslate("WapitituneUI", "Préférences · Compte ChatGPT");font.pixelSize:22;font.bold:true}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Connexion officielle dans votre navigateur habituel. Wapititune ne demande jamais votre mot de passe, votre code ou votre clé API.")}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Choisissez une connexion d’identité seule ou autorisez votre forfait pour des demandes séparées. Aucun historique ChatGPT ou Dot, prompt ni collection n’est transmis lors de la connexion.")}
            ComboBox{id:accountChoice;Layout.fillWidth:true;model:siwcAccount.accounts;textRole:"email";enabled:backend.aiOptIn&&!siwcAccount.accountState.pending&&!siwcAccount.accountState.has_session&&!siwcAccount.accountState.disconnecting;visible:!siwcAccount.accountState.has_session}
            CheckBox{id:siwcPlan;Layout.fillWidth:true;visible:!siwcAccount.accountState.has_session;enabled:!siwcAccount.accountState.pending&&!siwcAccount.accountState.disconnecting;text:qsTranslate("WapitituneUI", "Autoriser mon forfait ChatGPT (optionnel)")}
            Label{Layout.fillWidth:true;visible:siwcPlan.visible&&siwcPlan.checked;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Les demandes IA éligibles utilisent votre forfait et, selon votre compte, vos crédits. Les limites sont partagées avec les autres applications. Chaque envoi est à confirmer; aucun basculement vers une clé API facturée.")}
            Button{id:siwcContinue;Layout.fillWidth:true;text:qsTranslate("WapitituneUI", "Continuer avec ChatGPT");highlighted:true;enabled:backend.aiOptIn&&!siwcAccount.accountState.pending&&!siwcAccount.accountState.has_session&&!siwcAccount.accountState.disconnecting&&accountChoice.currentIndex>=0;onClicked:{
                const result=JSON.parse(backend.siwcStart(siwcAccount.accounts[accountChoice.currentIndex].id,siwcPlan.checked,true));if(result.error){siwcAccount.message=result.error;return}
                // Test mode only suppresses the browser on the explicitly synthetic fixture. No fake success state.
                if(backend.smokeCaptureMode==="siwc-browser"&&backend.aiHelpSmokeAllowed()){
                    siwcAccount.smokeValid=result.url.startsWith("https://auth.openai.com/api/accounts/authorize?")&&result.url.includes("client_id=dynamic_agent_client")&&result.url.includes("code_challenge_method=S256")&&result.url.includes("scope=openid%20profile%20email")&&(siwcPlan.checked?(result.url.includes("offline_access")&&result.url.includes("resource.invoke")&&result.url.includes("chatgpt.tokens.use.direct")):!result.url.includes("offline_access"))
                }else if(!Qt.openUrlExternally(result.url)){backend.siwcCancel();siwcAccount.message=qsTranslate("WapitituneUI","Impossible d’ouvrir le navigateur.")}
                siwcAccount.refresh()
            }}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;textFormat:Text.PlainText;visible:!!siwcAccount.accountState.has_session;text:siwcAccount.accountState.account&&siwcAccount.accountState.account.connected?qsTranslate("WapitituneUI", "Identité vérifiée : ")+siwcAccount.accountState.account.email:qsTranslate("WapitituneUI", "Session expirée. Déconnectez-vous puis reconnectez-vous.");font.bold:true}
            Button{text:qsTranslate("WapitituneUI", "Annuler la connexion");visible:!!siwcAccount.accountState.pending;onClicked:{backend.siwcCancel();siwcAccount.refresh()}}
            Button{text:qsTranslate("WapitituneUI", "Déconnecter le compte");visible:!!siwcAccount.accountState.has_session;onClicked:{backend.siwcSignOut();siwcPlaylist.reset();siwcPlaylist.models=[];siwcPlaylist.authorized=false;siwcPlaylist.accountKey="";siwcAccount.refresh()}}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;visible:!!siwcAccount.accountState.has_session;text:siwcAccount.accountState.account&&siwcAccount.accountState.account.plan?qsTranslate("WapitituneUI", "Forfait autorisé par OpenAI. Aucun envoi automatique."):qsTranslate("WapitituneUI", "Identité seule, pas d’autorisation d’inférence. Déconnectez-vous et reconnectez-vous avec le forfait si souhaité.")}
            Button{text:qsTranslate("WapitituneUI", "Proposer une liste avec ChatGPT…");visible:!!siwcAccount.accountState.has_session;enabled:!!(siwcAccount.accountState.account&&siwcAccount.accountState.account.plan);onClicked:{preferences.close();siwcPlaylist.open()}}

            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;textFormat:Text.PlainText;text:siwcAccount.message}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Les jetons restent uniquement en mémoire; une nouvelle connexion sera nécessaire au prochain démarrage.")}
            Button{text:qsTranslate("WapitituneUI", "Gérer mon compte et mon usage sur ChatGPT");onClicked:Qt.openUrlExternally("https://chatgpt.com/settings/usage")}
            Item{Layout.fillHeight:true}
            Button{text:qsTranslate("WapitituneUI", "Retour aux préférences");Layout.alignment:Qt.AlignRight;onClicked:preferences.showAiSettings(0)}
        }
    }


            Item {
                id:remoteControl;Layout.fillWidth:true;Layout.fillHeight:true
                readonly property bool opened:preferences.opened&&preferences.aiSubpage===2
                function open(){preferences.showAiSettings(2)}
                function close(){if(opened)preferences.close()}
                property string message:""
        onOpenedChanged:if(opened){root.remoteLease=JSON.parse(backend.remotePoll());remoteConsent.checked=false;message=""}
        ColumnLayout{
            anchors.fill:parent;spacing:9
            Label{text:qsTranslate("WapitituneUI", "Préférences · Commande distante");font.pixelSize:22;font.bold:true}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Autorisation facultative, pour un assistant qui a déjà accès à cette session Linux. Choisissez une boîte de propositions à approuver plus tard sur l’ordinateur, ou une confirmation immédiate au téléphone.")}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Wapititune vérifie le même compte Linux, une capacité locale et la confirmation unique de la proposition. Il ne peut pas prouver que le programme appelant est votre Dot ni que le clic vient du téléphone. Activez uniquement si vous faites confiance aux programmes de votre compte.")}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Recherche musicale locale : titre, artiste, album, genre, durée, identifiant persistant, année, note et nombre d’écoutes si disponibles, aucun chemin ni audio. 100 résultats par page, 128 recherches par demande, une proposition par demande (100 occurrences). La boîte garde au plus 100 propositions et accepte jusqu’à 100 demandes par activation. Le mode téléphone immédiat reste limité à 2 h / 20 demandes. Aucune suppression, édition ou synchronisation, ni ITL historique. Pas de port réseau ni jeton permanent.")}
            CheckBox{id:remoteConsent;visible:!root.remoteLease.active;Layout.fillWidth:true;text:qsTranslate("WapitituneUI", "J’autorise ce mode local distant pour cette bibliothèque.");enabled:backend.aiOptIn&&backend.nativeEditable&&!backend.busy}
            Button{id:remoteDeferredEnableButton;visible:!root.remoteLease.active;highlighted:true;text:qsTranslate("WapitituneUI", "Activer la boîte de propositions (jusqu’à fermeture)");enabled:remoteConsent.enabled&&remoteConsent.checked;onClicked:{const v=JSON.parse(backend.remoteEnableDeferred(remoteConsent.checked));remoteConsent.checked=false;if(v.error)remoteControl.message=v.error;else{root.remoteLease=v;remoteControl.message=qsTranslate("WapitituneUI","Les nouvelles propositions restent en attente. Aucune création à distance.")}}}
            Button{id:remoteEnableButton;visible:!root.remoteLease.active;text:qsTranslate("WapitituneUI", "Confirmation immédiate au téléphone (2 h)");enabled:remoteConsent.enabled&&remoteConsent.checked;onClicked:{const v=JSON.parse(backend.remoteEnable(remoteConsent.checked));remoteConsent.checked=false;if(v.error)remoteControl.message=v.error;else{root.remoteLease=v;remoteControl.message=qsTranslate("WapitituneUI","Autorisation locale active. Demandez maintenant à votre assistant de créer une liste, puis confirmez la proposition au téléphone.")}}}
            Label{visible:!!root.remoteLease.active;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Actif · ")+(root.remoteLease.deferred?qsTranslate("WapitituneUI", "boîte ouverte jusqu’à fermeture"):Math.ceil((root.remoteLease.expires_seconds||0)/60)+qsTranslate("WapitituneUI", " min restantes"))+" · "+(root.remoteLease.remaining_prompts||0)+qsTranslate("WapitituneUI", " demandes restantes · ")+(root.remoteLease.status||"");font.bold:true}
            Button{text:qsTranslate("WapitituneUI", "Ouvrir la boîte de propositions (")+root.remoteDrafts.length+")";onClicked:{preferences.close();remoteInbox.open()}}
            Button{id:remoteRevokeButton;text:qsTranslate("WapitituneUI", "Révoquer immédiatement");visible:!!root.remoteLease.active;onClicked:{backend.remoteStop();root.remoteLease=({active:false});remoteControl.message=qsTranslate("WapitituneUI","Révoqué. Les propositions reçues restent dans la boîte; aucune liste n’est créée.")}}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;textFormat:Text.PlainText;text:remoteControl.message}
            Item{Layout.fillHeight:true}
            Button{text:qsTranslate("WapitituneUI", "Retour aux préférences");Layout.alignment:Qt.AlignRight;onClicked:preferences.showAiSettings(0)}
        }
    }


        }
    }
    header: Item {
        id:chromeHeader
        visible:!root.miniPlayer
        implicitHeight:root.miniPlayer?0:transportBar.implicitHeight+(root.localMenuVisible?mainMenus.implicitHeight:0)
        ToolBar {
        id:transportBar; anchors.top:parent.top;width:parent.width;height:implicitHeight
        implicitHeight: 62
        // Only these two chrome surfaces touch the physical window corners.
        // Their matching rounded backgrounds leave the alpha corners clear;
        // middle content remains rectangular over the window background.
        background:Rectangle{color:root.palette.button;radius:root.windowCornerRadius;antialiasing:radius>0}
        MouseArea {
            id:transportDragArea;anchors.fill:parent;acceptedButtons:Qt.LeftButton
            // Behind the controls: buttons, search, seek and volume retain
            // their own mouse events. Blank transport space moves the window.
            onPressed:{if(backend.smokeCapture.length)root.smokeTransportDrags++;root.startSystemMove()}
            onDoubleClicked:root.toggleMaximized()
        }
        RowLayout {
            id:transportContents
            anchors.fill: parent; anchors.margins: 6; spacing: root.width<1250?3:6
            ToolButton {id:recoverLocalMenu;icon.source:"qrc:/wapititune/icons/menu.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;visible:!root.localMenuVisible&&!root.nativeMenuReady;Accessible.name:qsTranslate("WapitituneUI", "Afficher les menus");ToolTip.text:qsTranslate("WapitituneUI", "Afficher les menus (Ctrl+M)");onClicked:root.menuPreference="window"}
            ChromeButton {id:transportPrevious;glyph:"previous";text:qsTranslate("WapitituneUI", "Précédent");Accessible.name:qsTranslate("WapitituneUI", "Morceau précédent");ToolTip.text:Accessible.name;enabled:root.activeTracks.length>0||root.nowPlayingRow!==null||root.pendingQueue.length>0;onClicked:root.stepTrack(-1)}
            ChromeButton {id:transportPlay;glyph:player.playbackState===MediaPlayer.PlayingState?"pause":"play";targetSize:40;emphasis:true;text:qsTranslate("WapitituneUI", "Lecture / pause");Accessible.name:text;ToolTip.text:text;enabled:root.activeTracks.length>0||root.nowPlayingRow!==null||root.pendingQueue.length>0;onClicked:root.togglePlay()}
            ChromeButton {id:transportNext;glyph:"next";text:qsTranslate("WapitituneUI", "Suivant");Accessible.name:qsTranslate("WapitituneUI", "Morceau suivant");ToolTip.text:Accessible.name;enabled:root.activeTracks.length>0||root.nowPlayingRow!==null||root.pendingQueue.length>0;onClicked:root.stepTrack(1)}
            Slider{
                id:transportVolume;Layout.alignment:Qt.AlignVCenter;Layout.minimumWidth:60;Layout.preferredWidth:root.width<1000?65:root.width<1250?85:112;Layout.preferredHeight:34
                from:0;to:1;value:root.masterVolume;onMoved:{root.masterVolume=value;volumeSave.restart()}
                Accessible.name:qsTranslate("WapitituneUI", "Volume");ToolTip.text:Accessible.name
                background:Rectangle{x:transportVolume.leftPadding;y:transportVolume.topPadding+(transportVolume.availableHeight-height)/2;width:transportVolume.availableWidth;height:5;radius:2.5;color:root.palette.mid
                    Rectangle{height:parent.height;width:transportVolume.visualPosition*parent.width;radius:parent.radius;color:root.palette.highlight}}
                handle:Rectangle{x:transportVolume.leftPadding+transportVolume.visualPosition*(transportVolume.availableWidth-width);y:transportVolume.topPadding+(transportVolume.availableHeight-height)/2;width:13;height:13;radius:6.5;color:root.palette.base;border.color:root.palette.mid;border.width:1}
            }
            Item { id:transportSpacerLeft;Layout.fillWidth: true }
            Rectangle {
                Layout.minimumWidth:150;Layout.preferredWidth:root.width<1000?180:root.width<1250?220:390; Layout.preferredHeight: 43; Layout.maximumHeight:43; Layout.alignment:Qt.AlignVCenter; radius: 5
                color: root.palette.base; border.color: root.palette.mid
                RowLayout {
                    anchors.fill:parent;anchors.margins:4;spacing:5
                    Rectangle {
                        Layout.preferredWidth:34;Layout.preferredHeight:34
                        visible:root.playingTrackId.length>0;clip:true
                        color:root.palette.alternateBase;radius:3
                        Image{id:nowPlayingArt;anchors.fill:parent;source:root.albumThumbs[root.playingTrackId]||"";fillMode:Image.PreserveAspectCrop;cache:false}
                        Image{anchors.centerIn:parent;visible:nowPlayingArt.status!==Image.Ready;source:"qrc:/wapititune/icons/placeholder-music.svg";width:19;height:width}
                        MouseArea{
                            id:nowPlayingCoverClick;anchors.fill:parent;hoverEnabled:true;cursorShape:Qt.PointingHandCursor
                            acceptedButtons:Qt.LeftButton;activeFocusOnTab:true
                            Accessible.role:Accessible.Button;Accessible.name:qsTranslate("WapitituneUI", "Ouvrir le mini-lecteur")
                            onClicked:root.enterMini()
                            Keys.onReturnPressed:root.enterMini()
                            Keys.onSpacePressed:root.enterMini()
                            ToolTip.visible:containsMouse;ToolTip.text:Accessible.name
                        }
                    }
                    ColumnLayout {
                        Layout.fillWidth:true;Layout.fillHeight:true;spacing:1
                        // Original vector silhouette, not an Apple mark. It adapts
                        // to the current palette and exists only in idle state.
                        Item{
                            id:idleElkContainer
                            Layout.fillWidth:true;Layout.preferredHeight:34
                            visible:!backend.busy&&root.playingTrackId.length===0&&root.playingTitle.length===0
                        Canvas {
                            id:idleElk
                            anchors.centerIn:parent;width:65;height:34
                            property color ink:root.palette.text
                            Accessible.role:Accessible.Graphic
                            Accessible.name:qsTranslate("WapitituneUI", "Wapititune, silhouette de wapiti")
                            onInkChanged:requestPaint()
                            onVisibleChanged:if(visible)requestPaint()
                            onPaint:{
                                const c=getContext("2d")
                                c.setTransform(1,0,0,1,0,0);c.clearRect(0,0,width,height)
                                c.scale(width/64,height/36)
                                c.strokeStyle=ink;c.fillStyle=ink;c.lineCap="round";c.lineJoin="round"
                                function antler(){
                                    c.lineWidth=2.3;c.beginPath()
                                    c.moveTo(26,18);c.quadraticCurveTo(21,10,16,7);c.quadraticCurveTo(11,4,5,5);c.stroke()
                                    c.lineWidth=1.8;c.beginPath()
                                    c.moveTo(9,5);c.quadraticCurveTo(5,3,5,1)
                                    c.moveTo(12,5);c.quadraticCurveTo(13,2,12,1)
                                    c.moveTo(17,8);c.quadraticCurveTo(19,4,18,1)
                                    c.moveTo(20,10);c.quadraticCurveTo(15,10,11,11)
                                    c.moveTo(24,14);c.quadraticCurveTo(26,10,24,6);c.stroke()
                                }
                                antler();c.save();c.translate(64,0);c.scale(-1,1);antler();c.restore()
                                // Upright antlered head, long ears and narrow muzzle.
                                c.beginPath();c.moveTo(27,15);c.quadraticCurveTo(32,13,37,15)
                                c.lineTo(41,14);c.quadraticCurveTo(47,11,51,13)
                                c.quadraticCurveTo(48,18,40,21);c.lineTo(39,27)
                                c.quadraticCurveTo(37,33,32,35);c.quadraticCurveTo(27,33,25,27)
                                c.lineTo(24,21);c.quadraticCurveTo(16,18,13,13)
                                c.quadraticCurveTo(17,11,23,14);c.closePath();c.fill()
                            }
                            HoverHandler{id:elkHover}
                            ToolTip.visible:elkHover.hovered
                            ToolTip.text:qsTranslate("WapitituneUI", "Wapititune")
                        }
                        }
                        Label { visible:!idleElkContainer.visible;Layout.alignment:Qt.AlignHCenter; text: backend.busy ? qsTranslate("WapitituneUI", "Opération en cours…") : root.playingTitle.length ? root.playingTitle + " · " + root.playingArtist : qsTranslate("WapitituneUI", "Wapititune · ")+(backend.libraryName||qsTranslate("WapitituneUI", "Bibliothèque musicale")); color:root.palette.text; elide:Text.ElideRight; Layout.fillWidth:true; horizontalAlignment:Text.AlignHCenter }
                        ProgressBar { Layout.fillWidth:true;Layout.preferredHeight:9; visible:backend.busy; indeterminate:true }
                        RowLayout{
                            Layout.fillWidth:true;Layout.preferredHeight:12;spacing:3
                            visible:!backend.busy&&player.source.toString().length>0
                            Label{text:root.timeText(player.position);font.pixelSize:10;opacity:0.8}
                            Slider {Layout.fillWidth:true;Layout.preferredHeight:12;enabled:player.seekable;from:0;to:Math.max(1,player.duration);value:player.position;onMoved:{player.position=value;root.mprisSeekSerial++}}
                            Label{text:"−"+root.timeText(Math.max(0,player.duration-player.position));font.pixelSize:10;opacity:0.8}
                        }
                    }
                }
            }
            Item { id:transportSpacerRight;Layout.fillWidth: true }
            ToolButton{icon.source:"qrc:/wapititune/icons/shuffle.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:ToolTip.text;checkable:true;checked:root.shuffleMode;onClicked:root.setShuffle(!root.shuffleMode);ToolTip.text:qsTranslate("WapitituneUI", "Lecture aléatoire par morceaux")}
            ToolButton{icon.source:"qrc:/wapititune/icons/"+(root.repeatMode==="one"?"repeat-one":"repeat")+".svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:ToolTip.text;checkable:true;checked:root.repeatMode!=="off";onClicked:root.repeatMode=root.repeatMode==="off"?"all":root.repeatMode==="all"?"one":"off";ToolTip.text:root.repeatMode==="one"?qsTranslate("WapitituneUI", "Répéter un morceau"):root.repeatMode==="all"?qsTranslate("WapitituneUI", "Répéter tous les morceaux"):qsTranslate("WapitituneUI", "Répétition désactivée")}
            ToolButton{id:transportQueue;icon.source:"qrc:/wapititune/icons/queue.svg";icon.width:18;icon.height:18;text:root.pendingQueue.length?String(root.pendingQueue.length):"";Accessible.name:qsTranslate("WapitituneUI", "File d’attente");ToolTip.text:Accessible.name;onClicked:queuePopup.open()}
            TextField {
                id: searchBox; visible:!root.miniPlayer;Layout.minimumWidth:85;Layout.preferredWidth:root.width<1000?95:root.width<1250?115:220
                placeholderText: root.centralView==="playlists"?qsTranslate("WapitituneUI", "Rechercher une liste…"):qsTranslate("WapitituneUI", "Rechercher…"); selectByMouse: true;maximumLength:512
                ToolTip.visible:searchBox.hovered&&searchBox.text.length===0;ToolTip.text:qsTranslate("WapitituneUI", "Titre, artiste, album, compositeur, genre… Utilisez des guillemets pour une phrase exacte.");
                Keys.onEscapePressed:{text="";debounce.stop();if(root.libraryContentActive)backend.search("");if(songTable.visible)songTable.forceActiveFocus()}
                onTextChanged: if(root.libraryContentActive)debounce.restart()
            }
            ChromeButton{id:windowMinimize;glyph:"minimize";targetSize:32;text:qsTranslate("WapitituneUI", "Réduire");Accessible.name:qsTranslate("WapitituneUI", "Réduire la fenêtre");ToolTip.text:Accessible.name;onClicked:root.showMinimized()}
            ChromeButton{id:windowMaximize;glyph:root.miniPlayer||root.windowMaximized?"restore":"maximize";targetSize:32;text:root.miniPlayer?qsTranslate("WapitituneUI", "Afficher la bibliothèque"):root.windowMaximized?"Restaurer":"Agrandir";Accessible.name:root.miniPlayer?qsTranslate("WapitituneUI", "Afficher la bibliothèque complète"):text+qsTranslate("WapitituneUI", " la fenêtre");ToolTip.text:Accessible.name;onClicked:root.toggleMaximized()}
            ChromeButton{id:windowClose;glyph:"close";targetSize:32;text:qsTranslate("WapitituneUI", "Fermer");Accessible.name:qsTranslate("WapitituneUI", "Fermer la fenêtre");ToolTip.text:Accessible.name;onClicked:{if(backend.smokeCapture.length&&backend.smokeCaptureMode==="window-chrome")root.smokeCloseClicks++;else root.close()}}
        }
    }
        ResizeGrip{id:topWindowGrip;x:8;y:0;width:parent.width-16;height:5;resizeEdges:Qt.TopEdge;cursorShape:Qt.SizeVerCursor}
        ResizeGrip{x:0;y:0;width:8;height:8;resizeEdges:Qt.TopEdge|Qt.LeftEdge;cursorShape:Qt.SizeFDiagCursor}
        ResizeGrip{x:parent.width-8;y:0;width:8;height:8;resizeEdges:Qt.TopEdge|Qt.RightEdge;cursorShape:Qt.SizeBDiagCursor}
        ResizeGrip{x:0;y:8;width:5;height:Math.max(0,parent.height-8);resizeEdges:Qt.LeftEdge;cursorShape:Qt.SizeHorCursor}
        ResizeGrip{x:parent.width-5;y:8;width:5;height:Math.max(0,parent.height-8);resizeEdges:Qt.RightEdge;cursorShape:Qt.SizeHorCursor}
        MenuBar { id:mainMenus; anchors.top:transportBar.bottom; width:parent.width;visible:root.localMenuVisible
        Menu {
            id:fileMenu;title: qsTranslate("WapitituneUI", "Fichier"); width:410
            Menu {
                title:qsTranslate("WapitituneUI", "Nouveau"); width:275
                Action {text:qsTranslate("WapitituneUI", "Bibliothèque vide…");enabled:!root.miniPlayer&&(!backend.busy);onTriggered:newLibraryDialog.open()}
                Action {text:qsTranslate("WapitituneUI", "Liste de lecture…");shortcut:"Ctrl+N";enabled:!root.miniPlayer&&(backend.catalog.length>0&&(!backend.directReadonly||backend.nativeEditable)&&!backend.busy);onTriggered:root.playlistName("new")}
                Action{id:selectionPlaylistAction;text:qsTranslate("WapitituneUI", "Liste de lecture à partir de la sélection…");shortcut:"Ctrl+Shift+N";enabled:root.selectionPlaylistAvailable;onTriggered:root.openSelectionPlaylist()}
                Action {text:qsTranslate("WapitituneUI", "Liste intelligente…");shortcut:"Ctrl+Alt+N";enabled:!root.miniPlayer&&(root.canOrganizePlaylists&&!backend.directReadonly);onTriggered:root.openSmartDialog(null,"")}
                Action{text:qsTranslate("WapitituneUI", "Liste intelligente figée (ITL)…");enabled:!root.miniPlayer&&(root.canOrganizePlaylists&&backend.nativeEditable);onTriggered:root.openNativeStaticDialog()}
                Action {text:qsTranslate("WapitituneUI", "Dossier de listes de lecture…");enabled:!root.miniPlayer&&(root.canOrganizePlaylists);onTriggered:root.openFolderDialog("createFolder",null,"")}
                Action{text:qsTranslate("WapitituneUI", "Liste de morceaux similaires");enabled:!root.miniPlayer&&(root.currentRow!==null&&!backend.busy&&(!backend.directReadonly||backend.nativeEditable));onTriggered:root.directRecommendations()}
            }
            MenuSeparator {}
            Action {text:qsTranslate("WapitituneUI", "Importer un CD audio…");enabled:!root.miniPlayer;onTriggered:{root.openDevice();root.deviceSection="cdimport"}}
            Action {text:qsTranslate("WapitituneUI", "Ajouter des fichiers à la bibliothèque…");shortcut:"Ctrl+O";enabled:!root.miniPlayer&&(!backend.busy&&backend.catalog.length>0&&(!backend.directReadonly||backend.nativeEditable));onTriggered:appendFilePicker.open()}
            Action {text:qsTranslate("WapitituneUI", "Ajouter un dossier à la bibliothèque…");enabled:!root.miniPlayer&&(!backend.busy&&(!backend.directReadonly||backend.nativeEditable||root.initialOwnedEmpty));onTriggered:if(root.initialOwnedEmpty)experimentalItlSource.open();else if(backend.catalog.length)appendFolderPicker.open();else folderPicker.open()}
            Menu {
                title:qsTranslate("WapitituneUI", "Bibliothèque");width:380
                Action {text:qsTranslate("WapitituneUI", "Changer de bibliothèque…");enabled:!root.miniPlayer&&(!backend.busy);onTriggered:libraryChooser.open()}
                Action {text:qsTranslate("WapitituneUI", "Nouvelle bibliothèque d’un dossier…");enabled:!root.miniPlayer&&(!backend.busy);onTriggered:folderPicker.open()}
                Action {text:qsTranslate("WapitituneUI", "Créer un ITL expérimental d’un dossier…");enabled:!root.miniPlayer&&(!backend.busy);onTriggered:experimentalItlSource.open()}
                Action {text:qsTranslate("WapitituneUI", "Ouvrir une bibliothèque…");enabled:!root.miniPlayer&&(!backend.busy);onTriggered:catalogPicker.open()}
                Action {text:qsTranslate("WapitituneUI", "Importer une liste / bibliothèque XML…");enabled:!root.miniPlayer&&(!backend.busy);onTriggered:xmlPicker.open()}
                Action {text:qsTranslate("WapitituneUI", "Ouvrir ITL directement (lecture seule)…");enabled:!root.miniPlayer&&(!backend.busy);onTriggered:directItlPicker.open()}
                Action {text:qsTranslate("WapitituneUI", "Créer une copie ITL modifiable (expérimental)…");enabled:!root.miniPlayer&&(backend.directReadonly&&backend.catalog.length>0&&!backend.busy);onTriggered:nativeItlCopyPicker.open()}
                Action {text:qsTranslate("WapitituneUI", "Ouvrir un dossier iTunes existant…");enabled:!root.miniPlayer&&(!backend.busy);onTriggered:directItlFolderPicker.open()}
                Action {text:qsTranslate("WapitituneUI", "Importer une copie ITL (expérimental)…");enabled:!root.miniPlayer&&(!backend.busy);onTriggered:itlPicker.open()}
                Action{text:qsTranslate("WapitituneUI", "Afficher les doublons…");enabled:!root.miniPlayer&&(backend.catalog.length>0&&!backend.busy);onTriggered:root.openTriage("duplicates")}
                Action{text:qsTranslate("WapitituneUI", "Repérer les références introuvables…");enabled:!root.miniPlayer&&(backend.catalog.length>0&&!backend.busy);onTriggered:root.openTriage("locations")}
                Action{text:qsTranslate("WapitituneUI", "Associer les emplacements des morceaux…");enabled:!root.miniPlayer&&(!backend.directReadonly&&backend.catalog.length>0&&!backend.busy);onTriggered:root.openLocationReview([])}
                Action{text:qsTranslate("WapitituneUI", "Migration ITL historique (lecture seule)…");enabled:!root.miniPlayer&&backend.directReadonly&&!backend.nativeEditable&&backend.catalog.length>0&&!backend.busy;onTriggered:root.openLocationReview([])}
                Action {text:qsTranslate("WapitituneUI", "Optimiser la recherche…");enabled:!root.miniPlayer&&(!backend.directReadonly&&backend.catalog.length>0&&!backend.busy);onTriggered:optimizeSearchDialog.open()}
                Action {text:qsTranslate("WapitituneUI", "Importer une liste de lecture XML…");enabled:!root.miniPlayer&&(!backend.directReadonly&&backend.catalog.length>0&&!backend.busy);onTriggered:importPlaylistPicker.open()}
                Action {text:qsTranslate("WapitituneUI", "Exporter la liste de lecture XML…");enabled:!root.miniPlayer&&root.libraryContentActive&&(backend.selectedOrdinal>=0&&!backend.busy);onTriggered:root.exportPlaylist(backend.selectedOrdinal)}
                Action {text:qsTranslate("WapitituneUI", "Exporter la bibliothèque XML…");enabled:!root.miniPlayer&&(!backend.busy&&backend.catalog.length>0);onTriggered:saveXml.open()}
                MenuSeparator {}
                Action {text:qsTranslate("WapitituneUI", "Organiser la bibliothèque…");enabled:false}
            }
            Menu {
                title:qsTranslate("WapitituneUI", "Appareils");width:295
                Action {text:qsTranslate("WapitituneUI", "Gestion des appareils");enabled:!root.miniPlayer;onTriggered:root.openDevice()}
                Action {text:qsTranslate("WapitituneUI", "Synchroniser");enabled:false}
                Action {text:qsTranslate("WapitituneUI", "Sauvegarder");enabled:false}
                Action {text:qsTranslate("WapitituneUI", "Restaurer à partir d’une sauvegarde");enabled:false}
            }
            MenuSeparator {}
            Action {text:qsTranslate("WapitituneUI", "Quitter");shortcut:StandardKey.Quit;onTriggered:root.close()}
        }
        Menu {
            title:qsTranslate("WapitituneUI", "Édition");width:310
            Action{text:qsTranslate("WapitituneUI", "Sélectionner les morceaux affichés");enabled:!root.miniPlayer&&(root.activeTracks.length>0&&!root.deviceView);onTriggered:root.selectDisplayed()}

            Action {text:qsTranslate("WapitituneUI", "Annuler la modification de liste");enabled:!root.miniPlayer&&(backend.canUndoPlaylist);onTriggered:backend.undoPlaylistEdit()}
            Action{id:nativeUndoAction;text:qsTranslate("WapitituneUI", "Annuler la dernière modification ITL…");enabled:!root.miniPlayer&&!backend.busy&&backend.directReadonly;onTriggered:nativeUndoDialog.open()}
            Action {text:qsTranslate("WapitituneUI", "Annuler le dernier retrait de morceaux…");enabled:!root.miniPlayer&&(!!root.removalUndo.batch&&!backend.busy);onTriggered:root.openTrackRemovalUndo()}
            Action {text:qsTranslate("WapitituneUI", "Rétablir");enabled:false}
            MenuSeparator {}
            Action {text:qsTranslate("WapitituneUI", "Renommer la liste…");enabled:!root.miniPlayer&&root.libraryContentActive&&(backend.localEditable);onTriggered:root.playlistName("rename")}
            Action{text:qsTranslate("WapitituneUI", "Déplacer la liste vers un dossier…");enabled:!root.miniPlayer&&root.libraryContentActive&&(backend.localEditable&&!backend.busy);onTriggered:{let row=root.playlistRows.find(p=>Number(p.ordinal)===backend.selectedOrdinal);if(row)root.openFolderDialog("move",row,row.parent_id)}}
            Action {text:qsTranslate("WapitituneUI", "Retirer la liste du catalogue…");enabled:!root.miniPlayer&&root.libraryContentActive&&(backend.localEditable);onTriggered:deletePlaylistDialog.open()}
            MenuSeparator {}
            Action {text:qsTranslate("WapitituneUI", "Obtenir des informations…");shortcut:"Ctrl+I";enabled:!root.miniPlayer&&(root.currentRow!==null);onTriggered:root.openTrackInfo()}
            MenuSeparator {}
            Action {text:qsTranslate("WapitituneUI", "Préférences…");shortcut:"Ctrl+,";enabled:!root.miniPlayer;onTriggered:preferences.open()}
        }
        Menu {
            title:qsTranslate("WapitituneUI", "Morceau");width:350
            Action{id:createRecommendationAction;text:qsTranslate("WapitituneUI", "Créer une liste de morceaux similaires");enabled:!root.miniPlayer&&root.currentRow!==null&&root.canOrganizePlaylists;onTriggered:root.directRecommendations()}
            Action{text:qsTranslate("WapitituneUI", "Options des recommandations…");enabled:!root.miniPlayer&&(root.currentRow!==null&&!backend.busy);onTriggered:root.openRecommendations()}
            MenuSeparator {}
            Action {text:qsTranslate("WapitituneUI", "Lire");enabled:!root.miniPlayer&&(root.currentRow!==null);onTriggered:root.chooseAndPlay(root.activeIndex)}
            Action {text:qsTranslate("WapitituneUI", "Lire ensuite");enabled:!root.miniPlayer&&(root.currentRow!==null);onTriggered:root.enqueueSelected(true)}
            Action {text:qsTranslate("WapitituneUI", "Ajouter à la file d’attente");enabled:!root.miniPlayer&&(root.currentRow!==null);onTriggered:root.enqueueSelected(false)}
            Action{text:qsTranslate("WapitituneUI", "Afficher dans l’explorateur de fichiers");enabled:!root.miniPlayer&&(root.selectedRows().length===1);onTriggered:root.openSelectedMediaDirectory()}
            MenuSeparator {}
            Action {text:qsTranslate("WapitituneUI", "Ajouter à une liste de lecture…");enabled:!root.miniPlayer&&(root.currentRow!==null&&root.editablePlaylists.length>0);onTriggered:addTrackDialog.open()}
            Action {id:copyPlaylistAction;text:qsTranslate("WapitituneUI", "Copier la liste en liste locale…");enabled:!root.miniPlayer&&root.libraryContentActive&&root.canOrganizePlaylists&&backend.selectedPlaylist&&(!backend.directReadonly||backend.localEditable);onTriggered:root.playlistName("copy")}
            Action {text:qsTranslate("WapitituneUI", "Retirer de la liste");enabled:!root.miniPlayer&&(backend.localEditable&&root.currentRow!==null);onTriggered:root.removeSelectedMembers()}
            Action {id:removeLibraryAction;text:qsTranslate("WapitituneUI", "Supprimer de la bibliothèque…");enabled:!root.miniPlayer&&!backend.directReadonly&&(root.selectedRows().length>0&&!backend.busy&&!root.deviceView);onTriggered:root.openTrackRemoval()}
        }
        Menu {
            title:qsTranslate("WapitituneUI", "Affichage");width:310
            Action{text:qsTranslate("WapitituneUI", "WapitiVisual (Ctrl+T)");checkable:true;checked:root.centralView==="visual";enabled:!root.miniPlayer;onTriggered:root.toggleVisualView()}
            Action{id:smartMixAction;text:qsTranslate("WapitituneUI", "Mosaïque des mix et listes…");enabled:!backend.busy&&backend.catalog.length>0&&!root.miniPlayer;onTriggered:root.openPlaylistBrowser(false)}
            Action{id:miniToggleAction;text:root.miniPlayer?qsTranslate("WapitituneUI", "Afficher la bibliothèque (Ctrl+Shift+M)"):qsTranslate("WapitituneUI", "Mini-lecteur (Ctrl+Shift+M)");checkable:true;checked:root.miniPlayer;enabled:!root.miniTransition;onTriggered:root.toggleMini()}
            Action{text:qsTranslate("WapitituneUI", "Barre de menus dans la fenêtre (Ctrl+M)");checkable:true;checked:root.localMenuVisible;onTriggered:root.toggleLocalMenu()}
            Action{text:qsTranslate("WapitituneUI", "Menus automatiques (Plasma)");checkable:true;checked:root.menuPreference==="auto";onTriggered:root.menuPreference="auto"}
            MenuSeparator {}
            Action {text:qsTranslate("WapitituneUI", "Options d’affichage…");shortcut:"Ctrl+J";enabled:!root.miniPlayer&&(root.centralView==="playlists"||root.libraryContentActive&&(!root.facetView||backend.mediaCategory==="albums"));onTriggered:{if(root.centralView==="playlists"||backend.mediaCategory==="albums"||root.groupedArtworkMode)sectionDisplayOptions.open();else{if(root.playlistArtworkMode)root.choosePlaylistPresentation("songs");viewOptions.open()}}}
            Action{text:qsTranslate("WapitituneUI", "Présentation de la section…");enabled:!root.miniPlayer&&(root.centralView==="playlists"||root.libraryContentActive&&(backend.mediaCategory==="albums"||root.canGroupArtwork));onTriggered:sectionDisplayOptions.open()}
            MenuSeparator {}
            Menu {
                title:qsTranslate("WapitituneUI", "Afficher comme");width:225
                Action {text:qsTranslate("WapitituneUI", "Artistes");enabled:!root.miniPlayer;onTriggered:root.browse("artists","Artistes")}
                Action {text:qsTranslate("WapitituneUI", "Albums");enabled:!root.miniPlayer;onTriggered:root.browse("albums","Albums")}
                Action {id:showMusicRowsAction;text:qsTranslate("WapitituneUI", "Morceaux");enabled:!root.miniPlayer;onTriggered:if(backend.selectedPlaylist)root.choosePlaylistPresentation("songs");else root.browse("music","Morceaux")}
                Action {text:qsTranslate("WapitituneUI", "Liste de lecture");enabled:!root.miniPlayer&&(backend.selectedPlaylist);onTriggered:root.choosePlaylistPresentation("playlist")}
                Action {text:qsTranslate("WapitituneUI", "Genres");enabled:!root.miniPlayer;onTriggered:root.browse("genres","Genres")}
                Action {text:qsTranslate("WapitituneUI", "Compositeurs");enabled:!root.miniPlayer;onTriggered:root.browse("composers","Compositeurs")}
            }
            Menu {
                title:qsTranslate("WapitituneUI", "Navigateur par colonnes");width:300
                Action {text:root.columnBrowser?qsTranslate("WapitituneUI", "Masquer le navigateur par colonnes"):qsTranslate("WapitituneUI", "Afficher le navigateur par colonnes");enabled:!root.miniPlayer&&(backend.catalog.length>0);onTriggered:root.toggleColumnBrowser()}
            }
            Action {text:qsTranslate("WapitituneUI", "Ordre de la liste de lecture");enabled:!root.miniPlayer&&root.libraryContentActive&&(backend.selectedPlaylist);onTriggered:backend.sortTracks("position")}
            Action{text:qsTranslate("WapitituneUI", "Actualiser les pochettes locales");enabled:!root.miniPlayer&&(backend.catalog.length>0);onTriggered:backend.refreshArtwork()}
            Action {text:qsTranslate("WapitituneUI", "Afficher les listes système importées");checkable:true;checked:root.showSystemLists;enabled:!root.miniPlayer;onTriggered:root.showSystemLists=!root.showSystemLists}
            MenuSeparator {}
            Action {id:showAllMediaAction;text:qsTranslate("WapitituneUI", "Bibliothèque · Tous les médias");enabled:!root.miniPlayer;onTriggered:root.browse("tracks","Tous les médias")}
            Action {text:qsTranslate("WapitituneUI", "Gestion des appareils");enabled:!root.miniPlayer;onTriggered:root.openDevice()}
        }
        Menu {
            title:qsTranslate("WapitituneUI", "Contrôles");width:275
            Action {text:qsTranslate("WapitituneUI", "Reprendre le dernier morceau");enabled:backend.resumeAvailable;onTriggered:root.resumeBookmarked()}
            Action {text:qsTranslate("WapitituneUI", "Lire / Pause");enabled:root.activeTracks.length>0||root.nowPlayingRow!==null||root.pendingQueue.length>0;onTriggered:root.togglePlay()}
            Action {text:qsTranslate("WapitituneUI", "Précédent");enabled:root.activeTracks.length>0||root.nowPlayingRow!==null||root.pendingQueue.length>0;onTriggered:root.stepTrack(-1)}
            Action {text:qsTranslate("WapitituneUI", "Suivant");enabled:root.activeTracks.length>0||root.nowPlayingRow!==null||root.pendingQueue.length>0;onTriggered:root.stepTrack(1)}
            MenuSeparator {}
            Action {text:qsTranslate("WapitituneUI", "Augmenter le volume");enabled:root.masterVolume<1;onTriggered:{root.masterVolume=Math.min(1,root.masterVolume+0.1);volumeSave.restart()}}
            Action {text:qsTranslate("WapitituneUI", "Réduire le volume");enabled:root.masterVolume>0;onTriggered:{root.masterVolume=Math.max(0,root.masterVolume-0.1);volumeSave.restart()}}
            Action {text:qsTranslate("WapitituneUI", "Sourdine");checkable:true;checked:audio.muted;onTriggered:audio.muted=!audio.muted}
            MenuSeparator {}
            Menu {title:qsTranslate("WapitituneUI", "Lecture aléatoire");width:220;Action{text:qsTranslate("WapitituneUI", "Désactivée");checkable:true;checked:!root.shuffleMode;onTriggered:root.setShuffle(false)} Action {text:qsTranslate("WapitituneUI", "Par morceaux");checkable:true;checked:root.shuffleMode;onTriggered:root.setShuffle(true)} Action {text:qsTranslate("WapitituneUI", "Par albums");enabled:false}}
            Menu {title:qsTranslate("WapitituneUI", "Répéter");width:240;Action{text:qsTranslate("WapitituneUI", "Désactivé");checkable:true;checked:root.repeatMode==="off";onTriggered:root.repeatMode="off"} Action{text:qsTranslate("WapitituneUI", "Un morceau");checkable:true;checked:root.repeatMode==="one";onTriggered:root.repeatMode="one"} Action{text:qsTranslate("WapitituneUI", "Tous les morceaux");checkable:true;checked:root.repeatMode==="all";onTriggered:root.repeatMode="all"}}
        }
        Menu {
            title:qsTranslate("WapitituneUI", "Compte");width:300
            Action {text:qsTranslate("WapitituneUI", "Wapititune · bibliothèque locale");enabled:false}
            Action {text:qsTranslate("WapitituneUI", "Aucun compte Apple requis ou connecté");enabled:false}
        }
        Menu {
            title:qsTranslate("WapitituneUI", "Aide");width:250
            Action {text:qsTranslate("WapitituneUI", "À propos de Wapititune");enabled:!root.miniPlayer;onTriggered:about.open()}
        }
    }
    }

    Dialog {
        id: about
        anchors.centerIn: parent
        title: qsTranslate("WapitituneUI", "À propos de Wapititune"); modal: true
        standardButtons: Dialog.Ok
        Label {
            width: 420; wrapMode: Text.WordWrap
            text: qsTranslate("WapitituneUI", "Wapititune · Qt6 + Rust\n\nConçu par Marc-André Legault et développé avec l’assistance des outils d’IA d’OpenAI : ChatGPT, Codex et Dot.\n\nLicence AGPLv3 uniquement. Projet indépendant, non affilié à Apple.")
        }
    }

    // Artwork mini-player: one cover, three transport buttons and one
    // return arrow; no secondary menus, queue controls or duplicate player.
    Rectangle{
        id:compactBody;anchors.fill:parent;visible:root.miniPlayer
        color:root.palette.alternateBase;radius:root.windowCornerRadius;clip:true
        Image{id:compactCover;anchors.centerIn:parent;width:Math.min(parent.width,parent.height);height:width;source:root.albumThumbs[root.playingTrackId]||"";fillMode:Image.PreserveAspectCrop;cache:false;asynchronous:true}
        Image{anchors.centerIn:parent;visible:compactCover.status!==Image.Ready;source:"qrc:/wapititune/icons/placeholder-music.svg";width:Math.min(parent.width,parent.height)*0.30;height:width;sourceSize.width:96;sourceSize.height:96;Accessible.name:qsTranslate("WapitituneUI", "Aucune pochette")}
        MouseArea{anchors.fill:parent;acceptedButtons:Qt.LeftButton;onPressed:root.startSystemMove();onDoubleClicked:root.restoreMini()}
        component MiniButton:ChromeButton{
            glyphColor:"white";targetSize:40;emphasis:true
            background:Rectangle{radius:9;color:parent.down?"#aaffffff":parent.hovered?"#40ffffff":"transparent";border.color:"white";border.width:parent.visualFocus?1:0}
            ToolTip.visible:hovered;ToolTip.text:Accessible.name
        }
        Rectangle{
            anchors.left:parent.left;anchors.top:parent.top;anchors.margins:9;width:42;height:42;radius:11;color:"#a0000000"
            MiniButton{id:miniReturn;anchors.centerIn:parent;width:40;height:40;glyph:"back";text:qsTranslate("WapitituneUI", "Bibliothèque");Accessible.name:qsTranslate("WapitituneUI", "Revenir à la bibliothèque (Ctrl+Shift+M)");onClicked:root.restoreMini()}
        }
        Rectangle{
            anchors.horizontalCenter:parent.horizontalCenter;anchors.bottom:parent.bottom;anchors.bottomMargin:12
            width:154;height:54;radius:15;color:"#b0000000"
            RowLayout{
                anchors.centerIn:parent;spacing:4
                MiniButton{id:miniPrevious;glyph:"previous";text:qsTranslate("WapitituneUI", "Précédent");Accessible.name:qsTranslate("WapitituneUI", "Morceau précédent");enabled:transportPrevious.enabled;onClicked:root.stepTrack(-1)}
                MiniButton{id:miniPlay;glyph:player.playbackState===MediaPlayer.PlayingState?"pause":"play";targetSize:48;text:qsTranslate("WapitituneUI", "Lecture / pause");Accessible.name:text;enabled:transportPlay.enabled;onClicked:root.togglePlay()}
                MiniButton{id:miniNext;glyph:"next";text:qsTranslate("WapitituneUI", "Suivant");Accessible.name:qsTranslate("WapitituneUI", "Morceau suivant");enabled:transportNext.enabled;onClicked:root.stepTrack(1)}
            }
        }
        ResizeGrip{x:8;y:0;width:parent.width-16;height:5;resizeEdges:Qt.TopEdge;cursorShape:Qt.SizeVerCursor}
        ResizeGrip{x:8;y:parent.height-5;width:parent.width-16;height:5;resizeEdges:Qt.BottomEdge;cursorShape:Qt.SizeVerCursor}
        ResizeGrip{x:parent.width-8;y:parent.height-8;width:8;height:8;resizeEdges:Qt.BottomEdge|Qt.RightEdge;cursorShape:Qt.SizeFDiagCursor}
    }
    ColumnLayout {
        id:libraryBody;visible:!root.miniPlayer
        anchors.fill:parent; spacing:0
        ToolBar {
            Layout.fillWidth:true; implicitHeight:39
            RowLayout {
                anchors.fill:parent; anchors.leftMargin:9;anchors.rightMargin:9
                ToolButton { icon.source:"qrc:/wapititune/icons/chevron-left.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:ToolTip.text;enabled:root.navBack.length>0;onClicked:root.navStep(true);ToolTip.text:qsTranslate("WapitituneUI", "Reculer") }
                ToolButton { icon.source:"qrc:/wapititune/icons/chevron-right.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:ToolTip.text;enabled:root.navForward.length>0;onClicked:root.navStep(false);ToolTip.text:qsTranslate("WapitituneUI", "Avancer") }
                ComboBox {
                    id:mediaSelector; Layout.preferredWidth:145
                    textRole:"display";valueRole:"kind"
                    model:[{kind:"music",title:"Musique",display:qsTranslate("WapitituneUI", "Musique")},{kind:"movies",title:"Films",display:qsTranslate("WapitituneUI", "Films")},{kind:"tv",title:"Séries TV",display:qsTranslate("WapitituneUI", "Séries TV")},
                        {kind:"music-videos",title:"Clips vidéo",display:qsTranslate("WapitituneUI", "Clips vidéo")},{kind:"videos",title:"Autres vidéos",display:qsTranslate("WapitituneUI", "Autres vidéos")},
                        {kind:"audiobooks",title:"Livres audio",display:qsTranslate("WapitituneUI", "Livres audio")},{kind:"books",title:"Livres",display:qsTranslate("WapitituneUI", "Livres")},{kind:"podcasts",title:"Podcasts",display:qsTranslate("WapitituneUI", "Podcasts")},{kind:"tracks",title:"Tous les médias",display:qsTranslate("WapitituneUI", "Tous les médias")}]
                    currentIndex:indexOfValue((root.facetView||backend.mediaCategory==="recent")?"music":backend.mediaCategory)
                    onActivated:index=>root.browse(model[index].kind,model[index].title)
                }
                ChromeButton { id:deviceToolbarButton;glyph:"device";targetSize:32;emphasis:true;text:qsTranslate("WapitituneUI", "Appareils");Accessible.name:qsTranslate("WapitituneUI", "Gestion des appareils");onClicked:root.openDevice();ToolTip.visible:hovered;ToolTip.text:Accessible.name }
                Item { Layout.fillWidth:true }
                ToolButton {icon.source:"qrc:/wapititune/icons/library.svg";icon.width:18;icon.height:18; text:qsTranslate("WapitituneUI", "Bibliothèque"); checked:root.libraryContentActive; checkable:true; onClicked:root.openLibrary() }
                ToolButton {icon.source:"qrc:/wapititune/icons/playlist.svg";icon.width:18;icon.height:18; text:qsTranslate("WapitituneUI", "Listes de lecture");checked:!root.deviceView&&root.centralView==="playlists";checkable:true;enabled:backend.catalog.length>0;onClicked:root.openPlaylistBrowser(true) }
                ToolButton {icon.source:"qrc:/wapititune/icons/ai.svg";icon.width:18;icon.height:18;id:aiHelpButton;text:qsTranslate("WapitituneUI", "Aide IA");checkable:true;checked:root.centralView==="ai-chat";enabled:!backend.busy;onClicked:siwcPlaylist.open()}
                ToolButton{icon.source:"qrc:/wapititune/icons/inbox.svg";icon.width:18;icon.height:18;id:remoteInboxTab;visible:!!root.remoteLease.active||root.remoteDrafts.length>0;text:(root.remoteLease.active?qsTranslate("WapitituneUI", "Distant actif"):"Propositions")+(root.remoteDrafts.length?" ("+root.remoteDrafts.length+")":"");checkable:true;checked:root.centralView==="ai-inbox";onClicked:remoteInbox.open()}

                Item { Layout.fillWidth:true }
            }
        }
        RowLayout {
        Layout.fillWidth:true; Layout.fillHeight:true; spacing: 0
        Rectangle {
            Layout.preferredWidth: 220; Layout.fillHeight: true;visible:!root.deviceView
            color: root.palette.alternateBase
            ColumnLayout {
                anchors.fill: parent; anchors.margins: 10; spacing: 7
                Label { text: qsTranslate("WapitituneUI", "BIBLIOTHÈQUE"); font.bold: true; color: root.palette.mid; topPadding:7 }
                Repeater {
                    model:[
                        {kind:"recent",title:"Ajouts récents",display:qsTranslate("WapitituneUI", "Ajouts récents"),icon:"recent"},
                        {kind:"artists",title:"Artistes",display:qsTranslate("WapitituneUI", "Artistes"),icon:"artists"},
                        {kind:"albums",title:"Albums",display:qsTranslate("WapitituneUI", "Albums"),icon:"disc"},
                        {kind:"music",title:"Morceaux",display:qsTranslate("WapitituneUI", "Morceaux"),icon:"music"},
                        {kind:"genres",title:"Genres",display:qsTranslate("WapitituneUI", "Genres"),icon:"genres"},
                        {kind:"composers",title:"Compositeurs",display:qsTranslate("WapitituneUI", "Compositeurs"),icon:"composers"}
                    ]
                    delegate:ItemDelegate {
                        required property var modelData
                        Layout.fillWidth:true; implicitHeight:29
                        icon.source:"qrc:/wapititune/icons/"+modelData.icon+".svg";icon.width:17;icon.height:17;spacing:8
                        text:modelData.display||modelData.title
                        highlighted:root.libraryContentActive && backend.heading===modelData.title
                        onClicked:root.browse(modelData.kind,modelData.title)
                    }
                }
                ItemDelegate { Layout.fillWidth:true; implicitHeight:29; text:qsTranslate("WapitituneUI", "Clips vidéo");icon.source:"qrc:/wapititune/icons/video.svg";icon.width:18;icon.height:18; highlighted:backend.mediaCategory==="music-videos";onClicked:root.browse("music-videos","Clips vidéo") }
                RowLayout {
                    Layout.fillWidth:true
                    ItemDelegate{id:playlistBrowserButton;text:qsTranslate("WapitituneUI", "LISTES DE LECTURE");font.bold:true;Layout.fillWidth:true;implicitHeight:31;highlighted:root.centralView==="playlists";enabled:backend.catalog.length>0;onClicked:root.openPlaylistBrowser(true);Accessible.name:qsTranslate("WapitituneUI", "Toutes les listes de lecture")}
                    ToolButton {icon.source:"qrc:/wapititune/icons/plus.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:ToolTip.text;enabled:root.canOrganizePlaylists;ToolTip.text:qsTranslate("WapitituneUI", "Nouvelle liste ou nouveau dossier");onClicked:newEntryMenu.popup()}
                }
                ListView {
                    id:playlistList
                    Layout.fillHeight: true; Layout.fillWidth: true; clip: true
                    model: root.sidebarPlaylistRows
                    delegate: ItemDelegate {
                        required property var modelData
                        width: ListView.view.width; implicitHeight:29
                        icon.source:"qrc:/wapititune/icons/"+(modelData.folder?(root.collapsedPlaylistFolders[root.folderCollapseKey(modelData)]?"folder":"folder-open"):modelData.recommendation?"spark":modelData.smart?"smart":modelData.local||modelData.edited?"playlist-edit":"playlist")+".svg";icon.width:17;icon.height:17;spacing:7
                        text:modelData.name+(backend.nativeEditable&&modelData.smart&&!modelData.folder&&!modelData.system?qsTranslate("WapitituneUI", " · figée"):"")+(modelData.folder?"":" · "+modelData.count)
                        leftPadding:12+Math.min(8,modelData.depth||0)*13
                        highlighted: root.libraryContentActive && backend.selectedOrdinal===Number(modelData.ordinal)
                        ToolTip.text:root.smartPlaylistNotice(modelData)
                        ToolTip.visible:hovered&&ToolTip.text.length>0
                        DropArea {
                            anchors.fill:parent;keys:["rockdock-track"];enabled:root.canDropTracks(modelData)
                            onEntered:function(drag){if(drag.source!==playlistDrag)drag.accepted=false}
                            onDropped:function(drop){if(!root.dropTracks(modelData,drop))drop.accepted=false}
                            Rectangle{anchors.fill:parent;visible:parent.containsDrag;color:"transparent";border.color:root.palette.highlight;border.width:2;radius:4}
                        }
                        onClicked:if(modelData.folder)root.togglePlaylistFolder(modelData);else root.openPlaylist(Number(modelData.ordinal),modelData.name)
                        TapHandler{acceptedButtons:Qt.RightButton;onTapped:{root.playlistContextRow=modelData;playlistContextMenu.popup()}}
                    }
                    ScrollBar.vertical: ScrollBar {}
                }
                Label { text: qsTranslate("WapitituneUI", "APPAREILS"); font.bold: true; color: root.palette.mid }
                ItemDelegate {
                    Layout.fillWidth: true; icon.source:"qrc:/wapititune/icons/device.svg";icon.width:18;icon.height:18;text: qsTranslate("WapitituneUI", "Gestion des appareils"); highlighted: root.deviceView
                    onClicked:root.openDevice()
                }
                Label { text: root.usbStatus; color: root.palette.mid; font.pixelSize: 12 }
            }
        }
        Rectangle { Layout.preferredWidth: 1; Layout.fillHeight: true; color: root.palette.mid }
        StackLayout {
            Layout.fillWidth: true; Layout.fillHeight: true
            currentIndex: root.deviceView?3:({"library":0,"playlists":1,"visual":2,"ai-chat":4,"ai-inbox":5,"ai-fixture":6}[root.centralView]||0)
            Item {
                id:libraryMediaPane
                Layout.fillWidth: true; Layout.fillHeight: true
                ColumnLayout{
                    anchors.fill:parent;spacing:4
                RowLayout {
                    id:mediaHeading
                    Layout.fillWidth: true; Layout.margins: 18;visible:!root.artistView;spacing:16
                    Rectangle{
                        id:playlistMosaic
                        visible:root.playlistArtworkMode;Layout.preferredWidth:80;Layout.preferredHeight:80
                        color:root.palette.alternateBase;clip:true
                        Image{anchors.centerIn:parent;source:"qrc:/wapititune/icons/placeholder-music.svg";width:38;height:width;visible:root.playlistRealCovers.length===0}
                        Repeater{
                            model:root.playlistRealCovers
                            delegate:Image{
                                required property string modelData;required property int index
                                readonly property int n:root.playlistRealCovers.length
                                x:n===1?0:n===3?(index===0?0:parent.width/2):index%2*parent.width/2
                                y:n<=2?0:n===3?(index===2?parent.height/2:0):Math.floor(index/2)*parent.height/2
                                width:n===1?parent.width:parent.width/2
                                height:n<=2||(n===3&&index===0)?parent.height:parent.height/2
                                source:modelData;fillMode:Image.PreserveAspectCrop;cache:false
                            }
                        }
                    }
                    ColumnLayout{
                        Layout.fillWidth:true;spacing:3
                        Label{id:libraryHeadingLabel;text:backend.systemHeading?qsTranslate("WapitituneUI",backend.heading):backend.heading;font.pixelSize:26;font.bold:true;Layout.fillWidth:true;elide:Text.ElideRight}
                        Label{visible:backend.mediaCategory==="books";text:qsTranslate("WapitituneUI", "Double-cliquez pour ouvrir un PDF ou EPUB local dans votre lecteur.");font.pixelSize:11;wrapMode:Text.WordWrap}
                        Label{visible:backend.mediaCategory==="tv"&&root.activeTracks.length>0&&root.activeIndex>=0;Layout.fillWidth:true;elide:Text.ElideRight;
                            text:(root.activeTracks[root.activeIndex]?.show||"")+(root.activeTracks[root.activeIndex]?.episode_id?" · "+root.activeTracks[root.activeIndex].episode_id:"");font.pixelSize:11}
                        Label{visible:["videos","movies","tv","music-videos"].indexOf(backend.mediaCategory)>=0;text:qsTranslate("WapitituneUI", "Lecture locale avec Qt Multimedia; codecs disponibles selon le système. Synchronisation Apple non validée.");font.pixelSize:11;wrapMode:Text.WordWrap}
                        Label{visible:backend.selectedPlaylist;text:root.playlistSubtitle();Layout.fillWidth:true;elide:Text.ElideRight;color:root.palette.text;opacity:0.7}
                        Label{id:smartPlaylistNoticeLabel;visible:root.currentSmartNotice.length>0;text:root.currentSmartNotice;Layout.fillWidth:true;wrapMode:Text.WordWrap;font.pixelSize:11;color:root.palette.text;opacity:0.85}
                    }
                    Label{visible:!!root.currentRecommendation;text:root.currentRecommendation?.source==="local"?qsTranslate("WapitituneUI", "Métadonnées locales"):"ListenBrainz";font.pixelSize:11}
                    ComboBox{id:recommendationSize;visible:!!root.currentRecommendation;model:[25,50,75,100];currentIndex:Math.max(0,model.indexOf(root.currentRecommendation?.limit||25));Layout.preferredWidth:70;ToolTip.text:qsTranslate("WapitituneUI", "Nombre maximum de morceaux")}
                    Button{text:qsTranslate("WapitituneUI", "Actualiser");visible:!!root.currentRecommendation;enabled:!backend.busy;onClicked:refreshRecommendationConfirm.open()}
                    Button{text:qsTranslate("WapitituneUI", "Lire");visible:backend.selectedPlaylist;enabled:root.trackRows.length>0;onClicked:{root.openPlaylist(backend.selectedOrdinal,backend.heading);root.chooseAndPlay(0)}}
                    ToolButton{id:playlistViewToggle;visible:backend.selectedPlaylist;icon.source:"qrc:/wapititune/icons/"+(root.playlistArtworkMode?"list":"artwork-list")+".svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:ToolTip.text;ToolTip.text:root.playlistArtworkMode?qsTranslate("WapitituneUI", "Afficher comme morceaux"):qsTranslate("WapitituneUI", "Afficher comme liste avec pochettes");onClicked:root.choosePlaylistPresentation(root.playlistArtworkMode?"songs":"playlist")}
                    Button{visible:root.initialOwnedEmpty;text:qsTranslate("WapitituneUI", "Ajouter votre musique…");highlighted:true;enabled:!backend.busy;onClicked:experimentalItlSource.open()}
                    Label { visible:backend.experimentalItl;text:backend.nativeEditable?qsTranslate("WapitituneUI", "ITL D’ESSAI · ÉDITION LIMITÉE"):backend.directReadonly?qsTranslate("WapitituneUI", "ITL DIRECT · LECTURE SEULE"):qsTranslate("WapitituneUI", "ITL EXPÉRIMENTAL · SYNCHRO BLOQUÉE");font.bold:true;color:root.palette.mid }
                }
                RowLayout {
                    Layout.fillWidth:true;Layout.fillHeight:true;spacing:0;visible:root.artistView
                    Rectangle {
                        Layout.preferredWidth:root.width<1000?185:260;Layout.fillHeight:true;color:root.palette.base
                        ListView {
                            id:artistNames;anchors.fill:parent;clip:true;model:root.continuousFacets?backend.facetCount:root.facetRows
                            cacheBuffer:120;onContentYChanged:facetPrefetch.restart();onHeightChanged:facetPrefetch.restart()
                            Keys.onReturnPressed:root.activateFacet(currentIndex);Keys.onEnterPressed:root.activateFacet(currentIndex)
                            header:Label{width:artistNames.width;height:34;text:qsTranslate("WapitituneUI", "Artistes");font.bold:true;leftPadding:15;verticalAlignment:Text.AlignVCenter}
                            delegate:ItemDelegate {
                                required property var modelData;required property int index
                                readonly property var group:root.continuousFacets?(root.facetRow(index)||({})):modelData
                                enabled:group.key!==undefined
                                width:artistNames.width;height:48
                                highlighted:group.key===root.selectedArtistKey
                                onClicked:root.activateFacet(index)
                                contentItem:RowLayout{
                                    spacing:10
                                    Rectangle{width:32;height:32;radius:16;color:root.palette.alternateBase;Image{anchors.centerIn:parent;source:"qrc:/wapititune/icons/placeholder-artists.svg";width:20;height:width}}
                                    Label{Layout.fillWidth:true;text:group.name||"";elide:Text.ElideRight;color:group.key===root.selectedArtistKey?root.palette.highlightedText:root.palette.text}
                                    Label{text:group.count||"";color:group.key===root.selectedArtistKey?root.palette.highlightedText:root.palette.mid;rightPadding:6}
                                }
                            }
                            ScrollBar.vertical:ScrollBar{}
                        }
                    }
                    Rectangle { Layout.preferredWidth:1;Layout.fillHeight:true;color:root.palette.mid }
                    ColumnLayout{
                        Layout.fillWidth:true;Layout.fillHeight:true;Layout.margins:16;spacing:5
                        Label{text:root.artistDetail.artist===undefined?qsTranslate("WapitituneUI", "Choisissez un artiste"):root.artistDetail.artist||"Inconnu";font.pixelSize:24;font.bold:true;Layout.fillWidth:true;elide:Text.ElideRight}
                        Label{text:(root.artistDetail.album_count||0)+((root.artistDetail.album_count===1)?qsTranslate("WapitituneUI", " album"):qsTranslate("WapitituneUI", " albums"))+" · "+(root.artistDetail.library_count||0)+qsTranslate("WapitituneUI", " morceaux");color:root.palette.mid}
                        ListView{
                            id:artistList;visible:!root.largeArtist;Layout.fillWidth:true;Layout.fillHeight:true;clip:true;model:root.artistEntries
                            cacheBuffer:Math.min(1600,height)
                            onContentYChanged:{if(Math.abs(contentY-root.previousArtistY)>1)root.artistScrollDirection=contentY>root.previousArtistY?1:-1;root.previousArtistY=contentY;root.scheduleAlbumPrefetch()}
                            onHeightChanged:root.scheduleAlbumPrefetch();onVisibleChanged:root.scheduleAlbumPrefetch()
                            delegate:Item{
                                required property var modelData
                                width:artistList.width;height:modelData.kind==="album"?75:25
                                Loader{
                                    anchors.fill:parent;sourceComponent:modelData.kind==="album"?artistAlbumHeader:artistTrackDelegate
                                    property var itemData:modelData
                                }
                            }
                            ScrollBar.vertical:ScrollBar{}
                        }
                        ListView{
                            id:artistVirtualList;visible:root.largeArtist;Layout.fillWidth:true;Layout.fillHeight:true;clip:true
                            model:root.largeArtist?root.virtualTrackCount:0;cacheBuffer:120
                            onContentYChanged:if(root.largeArtist)virtualPrefetch.restart()
                            onHeightChanged:if(root.largeArtist)virtualPrefetch.restart()
                            Keys.priority:Keys.BeforeItem;Keys.onPressed:function(event){root.handleSongKey(event)}
                            delegate:ItemDelegate{
                                required property int index
                                readonly property var row:root.virtualRow(index)||({})
                                enabled:!!row.track_id;width:artistVirtualList.width;height:32
                                highlighted:root.isRowSelected(row,index)
                                contentItem:RowLayout{
                                    Label{text:row.track_number||"";Layout.preferredWidth:28}
                                    Label{text:row.title||"";Layout.fillWidth:true;elide:Text.ElideRight}
                                    Label{text:row.album||"";Layout.preferredWidth:Math.max(80,artistVirtualList.width*.28);elide:Text.ElideRight;opacity:.85}
                                    Label{text:row.duration_ms?root.timeText(row.duration_ms):"";Layout.preferredWidth:42}
                                }
                                TapHandler{acceptedModifiers:Qt.NoModifier;onTapped:root.selectTracks(index,"single");onDoubleTapped:root.chooseAndPlay(index)}
                                TapHandler{acceptedModifiers:Qt.ControlModifier;onTapped:root.selectTracks(index,"toggle")}
                                TapHandler{acceptedModifiers:Qt.ShiftModifier;onTapped:root.selectTracks(index,"range")}
                                TapHandler{acceptedButtons:Qt.RightButton;onTapped:{if(!root.isRowSelected(row,index))root.selectTracks(index,"single");else artistVirtualList.currentIndex=index;trackMenu.popup()}}
                            }
                            ScrollBar.vertical:ScrollBar{}
                        }
                    }
                }
                Component{
                    id:artistAlbumHeader
                    RowLayout{
                        id:artistAlbumRoot
                        property var entry:parent?parent.itemData:({})
                        anchors.fill:parent;anchors.topMargin:9;anchors.bottomMargin:9;spacing:12
                        readonly property string coverKey:"album:"+entry.representative
                        readonly property bool inViewport:visible&&parent&&parent.parent&&parent.parent.y+height>artistList.contentY&&parent.parent.y<artistList.contentY+artistList.height
                        Rectangle{
                            Layout.preferredWidth:56;Layout.preferredHeight:56;color:root.palette.alternateBase;clip:true
                            Image{id:artistCover;anchors.fill:parent;asynchronous:true;source:root.albumThumbs[artistAlbumRoot.coverKey]||"";fillMode:Image.PreserveAspectCrop;cache:false}
                            Image{anchors.centerIn:parent;source:"qrc:/wapititune/icons/placeholder-disc.svg";width:28;height:width;visible:artistCover.status!==Image.Ready}
                        }
                        ColumnLayout{Layout.fillWidth:true;Label{font.bold:true;font.pixelSize:19;text:artistAlbumRoot.entry.album||qsTranslate("WapitituneUI", "Album inconnu");elide:Text.ElideRight;Layout.fillWidth:true}
                            Label{text:(artistAlbumRoot.entry.genre||"")+(artistAlbumRoot.entry.year?" · "+artistAlbumRoot.entry.year:"");color:root.palette.mid}}
                        Label{text:(artistAlbumRoot.entry.count||0)+qsTranslate("WapitituneUI", " morceaux");color:root.palette.mid;rightPadding:8}
                    }
                }
                Component{
                    id:artistTrackDelegate
                    Rectangle{
                        id:artistTrackRoot
                        property var entry:parent?parent.itemData:({})
                        property var row:entry.row||({})
                        color:root.isRowSelected(row,entry.index)?root.palette.highlight:root.palette.base
                        RowLayout{
                            anchors.fill:parent;anchors.leftMargin:8;anchors.rightMargin:8
                            Label{text:artistTrackRoot.row.track_number||"";Layout.preferredWidth:30;color:root.isRowSelected(artistTrackRoot.row,artistTrackRoot.entry.index)?root.palette.highlightedText:root.palette.mid;horizontalAlignment:Text.AlignRight}
                            Label{text:artistTrackRoot.row.title||"";Layout.fillWidth:true;elide:Text.ElideRight;color:root.isRowSelected(artistTrackRoot.row,artistTrackRoot.entry.index)?root.palette.highlightedText:root.palette.text}
                            Label{
                                text:{let ms=artistTrackRoot.row.duration_ms;return ms==null?"":Math.floor(Math.round(ms/1000)/60)+":"+("0"+Math.round(ms/1000)%60).slice(-2)}
                                color:root.isRowSelected(artistTrackRoot.row,artistTrackRoot.entry.index)?root.palette.highlightedText:root.palette.text
                            }
                        }
                        TapHandler{acceptedModifiers:Qt.NoModifier
                            onTapped:root.selectTracks(artistTrackRoot.entry.index,"single")
                            onDoubleTapped:root.chooseAndPlay(artistTrackRoot.entry.index)
                        }
                        TapHandler{acceptedModifiers:Qt.ControlModifier;onTapped:root.selectTracks(artistTrackRoot.entry.index,"toggle")}
                        TapHandler{acceptedModifiers:Qt.ShiftModifier;onTapped:root.selectTracks(artistTrackRoot.entry.index,"range")}
                        TapHandler{acceptedButtons:Qt.RightButton;onTapped:{if(!root.isRowSelected(artistTrackRoot.row,artistTrackRoot.entry.index))root.selectTracks(artistTrackRoot.entry.index,"single");else root.artistSelectedIndex=artistTrackRoot.entry.index;trackMenu.popup()}}
                    }
                }
                Rectangle {
                    Layout.fillWidth:true;Layout.fillHeight:true;visible:root.facetView&&!root.artistView
                    color:backend.mediaCategory==="albums"?root.palette.base:"transparent"
                    WapitiFlow{
                        id:wapitiFlow;anchors.fill:parent;visible:root.flowActive
                        albumCount:visible?backend.facetCount:0
                        rowProvider:function(i){return root.facetRow(i)}
                        thumbnailProvider:function(row){return root.albumThumbs["album:"+String(row.representative||"")]||""}
                        thumbnailResolved:function(row){return Object.prototype.hasOwnProperty.call(root.albumThumbs,"album:"+String(row.representative||""))}
                        requestThumbnail:function(row){if(row&&row.representative)backend.requestAlbumThumbnail(row.representative)}
                        onSelectionChanged:{if(selectedIndex>=0)root.lastFlowIndex=selectedIndex;flowFacetPrefetch.restart();root.scheduleAlbumPrefetch()}
                        onOpenRequested:function(i){
                            if(!root.flowActive)return
                            const row=root.facetRowSync(i);if(row)root.openFacet("albums",row.key,row.secondary,row.name)
                        }
                    }
                    GridView {
                        id:facetGrid;anchors.fill:parent;clip:true;visible:!root.flowActive
                        property bool albumMode:backend.mediaCategory==="albums"
                        // Legacy album browser: 186 px square with 24 px
                        // horizontal gutter at normal scale. On narrow panes
                        // the square and both captions shrink together.
                        cellWidth:albumMode?Math.min(root.albumViewSettings.cover_size+root.albumViewSettings.spacing,Math.max(80,width)):170
                        cellHeight:albumMode?cellWidth+42+(root.albumViewSettings.group!=="none"?20:0):190
                        model:root.continuousFacets?backend.facetCount:root.facetRows
                        cacheBuffer:albumMode?Math.min(1600,Math.max(cellHeight*2,height)):120
                        onContentYChanged:{if(Math.abs(contentY-root.previousAlbumY)>1)root.albumScrollDirection=contentY>root.previousAlbumY?1:-1;root.previousAlbumY=contentY;facetPrefetch.restart();root.scheduleAlbumPrefetch()}
                        onHeightChanged:{facetPrefetch.restart();root.scheduleAlbumPrefetch()}
                        onWidthChanged:root.scheduleAlbumPrefetch()
                        onVisibleChanged:root.scheduleAlbumPrefetch();onAlbumModeChanged:root.scheduleAlbumPrefetch()
                        Keys.onReturnPressed:root.activateFacet(currentIndex);Keys.onEnterPressed:root.activateFacet(currentIndex)
                        delegate:ItemDelegate {
                            id:facetTile;required property var modelData;required property int index
                            readonly property var group:root.continuousFacets?(root.facetRow(index)||({})):modelData
                            enabled:group.key!==undefined
                            property alias coverRect:albumCoverRect
                            property alias coverImage:albumArt
                            property alias titleCaption:albumTitleCaption
                            property alias artistCaption:albumArtistCaption
                            property bool albumMode:facetGrid.albumMode
                            width:albumMode?facetGrid.cellWidth:162;height:albumMode?facetGrid.cellHeight:182
                            leftPadding:albumMode?root.albumViewSettings.spacing/2:6;rightPadding:albumMode?root.albumViewSettings.spacing/2:6;topPadding:albumMode?8:6;bottomPadding:albumMode?8:6
                            background:Rectangle{color:facetTile.albumMode?(facetTile.hovered?root.palette.alternateBase:root.palette.base):root.palette.base}
                            Accessible.name:albumMode?((group.name||"")+" · "+(group.detail||qsTranslate("WapitituneUI", "Artiste inconnu"))):(group.name||"")
                            ToolTip.visible:hovered;ToolTip.delay:700;ToolTip.text:albumMode?((group.name||"")+"\n"+(group.detail||qsTranslate("WapitituneUI", "Artiste inconnu"))):(group.name||"")
                            function groupingKey(row){if(!row)return "";return root.albumViewSettings.group==="artist"?String(row.secondary||""):root.albumViewSettings.group==="year"?String(row.year||"0"):""}
                            readonly property bool showGroupLabel:albumMode&&root.albumViewSettings.group!=="none"&&(index===0||groupingKey(root.facetRow(index-1))!==groupingKey(group))
                            readonly property string groupLabel:root.albumViewSettings.group==="year"?(group.year&&group.year!=="0"?group.year:"Année inconnue"):(group.secondary||"Artiste inconnu")
                            readonly property string coverKey:"album:"+String(group.representative||"")
                            readonly property bool inViewport:visible&&y+height>facetGrid.contentY&&y<facetGrid.contentY+facetGrid.height
                            contentItem:Column {
                                spacing:facetTile.albumMode?2:6
                                Label{visible:facetTile.albumMode&&root.albumViewSettings.group!=="none";width:parent.width;height:18;elide:Text.ElideRight;font.bold:true;font.pixelSize:12;color:root.palette.text;text:facetTile.showGroupLabel?facetTile.groupLabel:""}
                                Rectangle {
                                    id:albumCoverRect;width:facetTile.albumMode?parent.width:134;height:width;radius:2;color:root.palette.alternateBase;clip:true
                                    Image {id:albumArt;anchors.fill:parent;asynchronous:true;source:facetTile.albumMode?(root.albumThumbs[facetTile.coverKey]||""):"";fillMode:Image.PreserveAspectCrop;cache:false}
                                    Image{anchors.centerIn:parent;visible:albumArt.status!==Image.Ready;source:"qrc:/wapititune/icons/placeholder-"+(backend.mediaCategory==="artists"?"artists":facetTile.albumMode?"disc":"music")+".svg";width:Math.min(parent.width*.42,64);height:width;sourceSize.width:64;sourceSize.height:64}
                                }
                                Item{width:parent.width;height:4;visible:facetTile.albumMode}
                                Label {
                                    id:albumTitleCaption;width:facetTile.albumMode?parent.width:145;height:facetTile.albumMode?17:implicitHeight
                                    text:(group.name||"");elide:Text.ElideRight;wrapMode:Text.NoWrap;maximumLineCount:1
                                    font.bold:!facetTile.albumMode;font.pixelSize:facetTile.albumMode?13:root.font.pixelSize
                                    color:root.palette.text;verticalAlignment:Text.AlignVCenter
                                }
                                Label {
                                    id:albumArtistCaption;width:facetTile.albumMode?parent.width:145;height:facetTile.albumMode?17:implicitHeight
                                    text:facetTile.albumMode?(root.albumViewSettings.group==="year"?(group.year&&group.year!=="0"?group.year+" · ":qsTranslate("WapitituneUI", "Année inconnue · ")):"")+(group.detail||qsTranslate("WapitituneUI", "Artiste inconnu")):((group.detail||"").length?group.detail+" · ":"")+(group.count||0)+qsTranslate("WapitituneUI", " morceaux")
                                    elide:Text.ElideRight;wrapMode:Text.NoWrap;maximumLineCount:1;font.bold:false;font.pixelSize:facetTile.albumMode?12:root.font.pixelSize
                                    color:facetTile.albumMode?root.palette.text:root.palette.mid;opacity:facetTile.albumMode?0.76:1;verticalAlignment:Text.AlignVCenter
                                }
                            }
                            onClicked:root.activateFacet(index)
                        }
                        ScrollBar.vertical:ScrollBar{}
                    }
                }
                RowLayout {
                    Layout.fillWidth:true;Layout.preferredHeight:175;Layout.minimumHeight:160;Layout.maximumHeight:190;Layout.fillHeight:false;visible:root.columnBrowser&&!root.facetView;spacing:2
                    Repeater {
                        id:columnPanes
                        model:root.columnDimensions
                        delegate:GroupBox {
                            id:columnPane
                            required property var modelData
                            title:modelData.name;Layout.fillWidth:true;Layout.fillHeight:true
                            property var dataPage:({})
                            property alias groupList:columnList
                            property var windows:({})
                            function loadPage(p){
                                if(p<0||p*100>=Number(dataPage.count||0))return []
                                let rows=windows[String(p)];if(rows)return rows
                                rows=JSON.parse(backend.columnGroups(modelData.key,JSON.stringify(root.earlierColumns(modelData.key)),p*100)).rows||[]
                                let n=Object.assign({},windows);n[String(p)]=rows;windows=n;return rows
                            }
                            function rowAt(i){const r=windows[String(Math.floor(i/100))];return r?r[i%100]||null:null}
                            function reload(){if(root.columnBrowser&&backend.catalog.length){
                                dataPage=JSON.parse(backend.columnGroups(modelData.key,JSON.stringify(root.earlierColumns(modelData.key)),0))
                                windows={"0":dataPage.rows||[]};columnList.positionViewAtBeginning();columnLoad.restart()
                            }}
                            function prefetch(){
                                const count=Number(dataPage.count||0);if(!count)return
                                const first=Math.floor(Math.max(0,columnList.contentY-columnList.originY)/24),last=Math.min(count-1,first+Math.ceil(columnList.height/24)+2)
                                const lo=Math.max(0,Math.floor(first/100)-1),hi=Math.min(Math.floor((count-1)/100),Math.floor(last/100)+1)
                                let next={};for(let p=lo;p<=hi;p++)next[String(p)]=loadPage(p);windows=next
                            }
                            Timer{id:columnLoad;interval:12;onTriggered:columnPane.prefetch()}
                            Connections {target:root;function onColumnRefreshChanged(){columnPane.reload()}}
                            Connections {target:backend;function onRowsChanged(){if(root.columnBrowser)columnPane.reload()}}
                            Component.onCompleted:reload()
                            ColumnLayout {
                                anchors.fill:parent;spacing:2
                                ItemDelegate {text:qsTranslate("WapitituneUI", "Tous");Layout.fillWidth:true;implicitHeight:24;highlighted:!root.columnFilters.hasOwnProperty(columnPane.modelData.key);onClicked:root.pickColumn(columnPane.modelData.key,null)}
                                ListView {
                                    id:columnList;Layout.fillWidth:true;Layout.fillHeight:true;clip:true;model:Number(columnPane.dataPage.count||0)
                                    cacheBuffer:80;onContentYChanged:columnLoad.restart();onHeightChanged:columnLoad.restart()
                                    delegate:ItemDelegate {
                                        required property var modelData;required property int index
                                        readonly property var group:columnPane.rowAt(index)||({})
                                        enabled:group.key!==undefined
                                        width:ListView.view.width;height:24
                                        text:(group.name||"")+(columnPane.modelData.key==="album"&&group.secondary?" · "+group.secondary:"")
                                        highlighted:root.columnFilters[columnPane.modelData.key]===group.key&&(columnPane.modelData.key!=="album"||root.columnFilters.album_artist===group.secondary)
                                        onClicked:root.pickColumn(columnPane.modelData.key,group)
                                    }
                                    ScrollBar.vertical:ScrollBar{}
                                }
                                Label{Layout.fillWidth:true;text:String(columnPane.dataPage.count||0);horizontalAlignment:Text.AlignHCenter}
                            }
                        }
                    }
                }
                Rectangle {
                    visible:!root.facetView&&!root.artworkListMode
                    Layout.fillWidth:true;Layout.preferredHeight:24;clip:true;color:root.palette.alternateBase
                    RowLayout {
                        x:14-songTable.contentX;y:0;width:root.tableContentWidth-24;height:parent.height;spacing:5
                        Repeater{model:root.visibleTableColumns;delegate:SortHeader{required property var modelData;key:modelData.key;label:modelData.label}}
                        Item{Layout.fillWidth:true}
                    }
                    TapHandler{acceptedButtons:Qt.RightButton;onTapped:viewOptions.open()}
                }
                ListView {
                    id: songTable
                    Layout.fillWidth: true; Layout.fillHeight: true; clip: true; visible:!root.facetView
                    model: root.continuousTracks?backend.trackCount:root.trackRows
                    cacheBuffer: 120
                    onContentYChanged:{if(root.continuousTracks)virtualPrefetch.restart();if(contentY!==root.previousTrackY)root.trackScrollDirection=contentY>root.previousTrackY?1:-1;root.previousTrackY=contentY;if(root.artworkListMode)root.scheduleAlbumPrefetch()}
                    onHeightChanged:{if(root.continuousTracks)virtualPrefetch.restart();if(root.artworkListMode)root.scheduleAlbumPrefetch()}
                    onCountChanged:if(root.artworkListMode)root.scheduleAlbumPrefetch()
                    onVisibleChanged:if(visible&&root.artworkListMode)root.scheduleAlbumPrefetch()
                    Keys.priority:Keys.BeforeItem
                    Keys.onPressed:function(event){root.handleSongKey(event)}
                    contentWidth:root.artworkListMode?width:root.tableContentWidth;flickableDirection:root.artworkListMode?Flickable.VerticalFlick:Flickable.HorizontalAndVerticalFlick
                    delegate: Rectangle {
                        id: rowItem
                        required property var modelData; required property int index
                        readonly property var rowData:root.continuousTracks?(root.virtualRow(index)||({})):modelData
                        readonly property bool loaded:!!rowData.track_id
                        width:root.artworkListMode?ListView.view.width:root.tableContentWidth;height:root.artworkListMode?54:Number(root.tableLayout.row_height||22)
                        color: root.isRowSelected(rowData,index) ? root.palette.highlight : (root.artworkListMode?root.palette.base:index % 2 ? root.palette.alternateBase : root.palette.base)
                        readonly property bool albumStart:root.groupedArtworkMode&&root.groupStarts(index,rowData)
                        function requestCover(){if(rowData.track_id&&root.artworkListMode)root.scheduleAlbumPrefetch()}
                        onAlbumStartChanged:requestCover()
                        Component.onCompleted:requestCover()
                        onRowDataChanged:requestCover()
                        Connections{target:root;function onPlaylistArtworkModeChanged(){rowItem.requestCover()} function onGroupedArtworkModeChanged(){rowItem.requestCover()}}
                        Connections{target:backend;function onThumbEpochChanged(){rowItem.requestCover()}}
                        Loader{id:trackRowPresentation;anchors.fill:parent;sourceComponent:root.artworkListMode?playlistArtworkRow:denseTrackRow}
                        readonly property bool artworkReady:root.artworkListMode&&trackRowPresentation.item?.art?.status===Image.Ready
                        Component{id:playlistArtworkRow
                        RowLayout{
                            property alias art:rowArt
                            anchors.fill:parent;anchors.leftMargin:18;anchors.rightMargin:18;spacing:12
                            readonly property color ink:root.isRowSelected(rowItem.rowData,rowItem.index)?root.palette.highlightedText:root.palette.text
                            Item{
                                Layout.preferredWidth:root.groupedArtworkMode?Math.max(128,Math.min(215,rowItem.width*.22)):43;Layout.preferredHeight:43
                                RowLayout{anchors.fill:parent;spacing:8;visible:!root.groupedArtworkMode||rowItem.albumStart
                                    Rectangle{Layout.preferredWidth:43;Layout.preferredHeight:43;color:root.palette.alternateBase;clip:true
                                        Image{id:rowArt;anchors.fill:parent;source:root.groupedArtworkMode?(rowItem.albumStart?(root.albumThumbs["album:"+rowItem.rowData.track_id]||""):""):(root.albumThumbs[rowItem.rowData.track_id]||"");fillMode:Image.PreserveAspectCrop;cache:false;asynchronous:true}
                                        Image{anchors.centerIn:parent;source:"qrc:/wapititune/icons/placeholder-music.svg";width:23;height:width;visible:rowArt.status!==Image.Ready}
                                    }
                                    ColumnLayout{visible:root.groupedArtworkMode;Layout.fillWidth:true;spacing:1
                                        Label{text:rowItem.rowData.album||qsTranslate("WapitituneUI", "Album inconnu");font.bold:true;Layout.fillWidth:true;elide:Text.ElideRight;color:rowItem.color===root.palette.highlight?root.palette.highlightedText:root.palette.text}
                                        Label{text:rowItem.rowData.album_artist||rowItem.rowData.artist||qsTranslate("WapitituneUI", "Artiste inconnu");Layout.fillWidth:true;elide:Text.ElideRight;font.pixelSize:11;color:root.palette.mid}
                                    }
                                }
                            }
                            Label{text:(root.playingTrackId===rowItem.rowData.track_id&&player.playbackState!==MediaPlayer.StoppedState?"▶ ":"")+(rowItem.rowData.title||"");color:parent.ink;Layout.fillWidth:true;Layout.minimumWidth:90;elide:Text.ElideRight}
                            Label{text:rowItem.rowData.artist||"";color:parent.ink;Layout.preferredWidth:Math.max(105,rowItem.width*0.16);elide:Text.ElideRight}
                            Label{visible:!root.groupedArtworkMode;text:rowItem.rowData.album||"";color:parent.ink;Layout.preferredWidth:Math.max(100,rowItem.width*0.14);elide:Text.ElideRight}
                            Label{visible:rowItem.width>770;text:rowItem.rowData.year||"";color:parent.ink;Layout.preferredWidth:45}
                            Label{visible:rowItem.width>900;text:rowItem.rowData.genre||"";color:parent.ink;Layout.preferredWidth:90;elide:Text.ElideRight}
                            Label{text:root.timeText(rowItem.rowData.duration_ms);color:parent.ink;Layout.preferredWidth:43;horizontalAlignment:Text.AlignRight}
                        }}
                        Rectangle{visible:root.playlistArtworkMode||rowItem.albumStart;anchors.left:parent.left;anchors.right:parent.right;anchors.top:root.groupedArtworkMode?parent.top:undefined;anchors.bottom:root.groupedArtworkMode?undefined:parent.bottom;height:1;color:root.palette.mid;opacity:0.22}
                        Component{id:denseTrackRow
                        RowLayout{
                            anchors.fill:parent;anchors.leftMargin:14;anchors.rightMargin:10;spacing:5
                            Repeater{
                                model:root.visibleTableColumns
                                delegate:Label{
                                    required property var modelData
                                    visible:root.columnVisible(modelData.key)
                                    Layout.preferredWidth:root.columnWidth(modelData.key);Layout.minimumWidth:root.columnWidth(modelData.key);Layout.maximumWidth:root.columnWidth(modelData.key)
                                    color:root.isRowSelected(rowItem.rowData,rowItem.index)?root.palette.highlightedText:root.palette.text
                                    elide:Text.ElideRight;font.bold:modelData.key==="title"&&rowItem.ListView.isCurrentItem
                                    text:{
                                        const r=rowItem.rowData;let key=modelData.key
                                        if(key==="duration")return r.duration_ms==null?"":root.timeText(r.duration_ms)
                                        if(key==="rating")return r.rating==null?"":"★".repeat(Math.round(Math.min(100,r.rating)/20))+"☆".repeat(5-Math.round(Math.min(100,r.rating)/20))
                                        if(key==="plays")return r.play_count==null?"":String(r.play_count)
                                        if(key==="date_added"||key==="last_played")return r[key]==null?"":String(r[key]).slice(0,10)
                                        if(key==="size")return r.size==null?"":(Number(r.size)/1048576).toFixed(2)+" Mio"
                                        if(key==="bit_rate")return r.bit_rate==null?"":String(r.bit_rate)+" kb/s"
                                        if(key==="sample_rate")return r.sample_rate==null?"":String(r.sample_rate)+" Hz"
                                        if(key==="title"&&root.playingTrackId===r.track_id&&player.playbackState!==MediaPlayer.StoppedState)return (player.playbackState===MediaPlayer.PlayingState?"▶ ":"Ⅱ ")+r.title
                                        return r[key]==null?"":String(r[key])
                                    }
                                }
                            }
                            Item{Layout.fillWidth:true}
                        }}
                        DragHandler {
                            id:dragHandler;target:null;enabled:rowItem.loaded&&root.canOrganizePlaylists&&root.editablePlaylists.length>0;acceptedButtons:Qt.LeftButton
                            acceptedDevices:PointerDevice.Mouse|PointerDevice.TouchPad
                            property int serial:0
                            property bool cancelled:false
                            function position(){return rowItem.mapToItem(root.contentItem,centroid.position.x,centroid.position.y)}
                            onActiveChanged:{
                                if(active){cancelled=false;serial=root.beginPlaylistDrag(rowData,index,position())}
                                else if(serial){const ending=serial;Qt.callLater(()=>root.finishPlaylistDrag(ending,cancelled))}
                            }
                            onActiveTranslationChanged:if(active&&serial)root.movePlaylistDrag(serial,position())
                            onCanceled:{cancelled=true;root.finishPlaylistDrag(serial,true)}
                        }
                        TapHandler {
                            enabled:rowItem.loaded;acceptedModifiers:Qt.NoModifier
                            onTapped:root.selectTracks(index,"single")
                            onDoubleTapped: root.chooseAndPlay(index)
                        }
                        TapHandler{enabled:rowItem.loaded;acceptedModifiers:Qt.ControlModifier;onTapped:root.selectTracks(index,"toggle")}
                        TapHandler{enabled:rowItem.loaded;acceptedModifiers:Qt.ShiftModifier;onTapped:root.selectTracks(index,"range")}
                        TapHandler { enabled:rowItem.loaded;acceptedButtons:Qt.RightButton; onTapped:{if(!root.isRowSelected(rowData,index))root.selectTracks(index,"single");else songTable.currentIndex=index;trackMenu.popup()} }
                    }
                    ScrollBar.vertical: ScrollBar {}
                    ScrollBar.horizontal:ScrollBar{}
                }
                RowLayout {
                    Layout.fillWidth: true; Layout.margins: root.continuousTracks?0:12
                    visible:!backend.catalog.length
                    Item { Layout.fillWidth: true }
                    Label { text: backend.catalog.length ? "" : qsTranslate("WapitituneUI", "Ajoutez de la musique via le menu Fichier."); color: root.palette.mid }
                }
                }
                DropArea{
                    id:externalMediaDrop;anchors.fill:parent;z:40
                    enabled:!root.deviceView&&!backend.busy&&backend.catalog.length>0&&(!backend.directReadonly||backend.nativeEditable)
                    onEntered:function(drag){if(drag.hasUrls&&(drag.supportedActions&Qt.CopyAction))drag.accept(Qt.CopyAction);else drag.accepted=false}
                    onDropped:function(drop){
                        drop.accepted=false
                        if(!drop.hasUrls||!(drop.supportedActions&Qt.CopyAction))return
                        const urls=drop.urls.map(u=>u.toString()),payload=JSON.stringify(urls)
                        if(backend.nativeEditable&&backend.copyMode){
                            if(backend.validateNativeManagedDrop(payload)){
                                root.appendSources=urls;root.appendIsFolder=false;root.appendBrowsedSource="";root.appendSourceError="";appendConfirm.open();drop.accept(Qt.CopyAction)
                            }
                        }else if(backend.appendDroppedPaths(payload))drop.accept(Qt.CopyAction)
                    }
                    Rectangle{
                        anchors.fill:parent;visible:externalMediaDrop.containsDrag
                        color:"transparent";border.width:3;border.color:root.palette.highlight
                        Label{
                            anchors.centerIn:parent;padding:12
                            text:backend.nativeEditable&&backend.copyMode?qsTranslate("WapitituneUI", "Déposer pour confirmer les copies ITL"):backend.copyMode?qsTranslate("WapitituneUI", "Déposer pour copier dans la bibliothèque"):qsTranslate("WapitituneUI", "Déposer pour référencer dans la bibliothèque")
                            color:root.palette.highlightedText
                            background:Rectangle{color:root.palette.highlight;radius:5}
                        }
                    }
                }
            }
            SmartMixMosaic{
                id:smartMixMosaic;Layout.fillWidth:true;Layout.fillHeight:true
                catalogue:backend.catalog;playlists:root.playlistRows;thumbnails:root.albumThumbs
                results:backend.mixTiles.length?JSON.parse(backend.mixTiles):({});loading:backend.mixTilesPending
                allLists:root.centralAllPlaylists;folderPid:root.currentPlaylistFolder;query:root.centralView==="playlists"?searchBox.text:""
                listMode:root.sectionView("playlists").mode==="artwork-list"
                onFilterRequested:all=>root.centralAllPlaylists=all
                onModeRequested:mode=>root.setSectionView("playlists",{mode:mode?"artwork-list":"standard"})
                onRequestPage:ids=>backend.requestMixTiles(JSON.stringify(ids))
                onRequestCover:id=>backend.requestThumbnail(id)
                onChooseMix:(ordinal,name)=>root.openPlaylist(ordinal,name)
                onChooseFolder:pid=>root.openPlaylistFolder(pid)
                onShowRequested:root.openPlaylistBrowser(false)
                onLeaveRequested:root.closeCentralView()
            }
            Item{id:centralVisualHost;Layout.fillWidth:true;Layout.fillHeight:true}
            Pane {
                Layout.fillWidth:true; Layout.fillHeight:true
                ColumnLayout {
                    anchors.fill:parent; spacing:12
                    RowLayout {
                        Layout.fillWidth:true
                        Label { text:qsTranslate("WapitituneUI", "Gestion des appareils"); font.pixelSize:24; font.bold:true }
                        Item { Layout.fillWidth:true }
                        Label { text:"●  "+root.usbStatus; color: root.palette.mid }
                    }
                    RowLayout {
                        Layout.fillWidth:true;Layout.fillHeight:true; spacing:18
                        ColumnLayout {
                            Layout.preferredWidth:190;Layout.alignment:Qt.AlignTop
                            Label { text:qsTranslate("WapitituneUI", "RÉGLAGES"); font.bold:true }
                            Repeater {
                                model:[{label:qsTranslate("WapitituneUI", "Résumé"),key:"summary"},{label:qsTranslate("WapitituneUI", "Musique"),key:"music"},{label:qsTranslate("WapitituneUI", "Films")},{label:qsTranslate("WapitituneUI", "Séries TV")},{label:qsTranslate("WapitituneUI", "Podcasts")},{label:qsTranslate("WapitituneUI", "Livres audio")},{label:qsTranslate("WapitituneUI", "Photos")},{label:qsTranslate("WapitituneUI", "Infos")},{label:qsTranslate("WapitituneUI", "Partage de fichiers")}]
                                delegate: ItemDelegate { required property var modelData; text:modelData.label; enabled:!!modelData.key; highlighted:root.deviceSection===modelData.key; Layout.fillWidth:true; onClicked:root.deviceSection=modelData.key }
                            }
                            ItemDelegate { text:qsTranslate("WapitituneUI", "Importer un CD audio"); Layout.fillWidth:true; highlighted:root.deviceSection==="cdimport"; onClicked:root.deviceSection="cdimport" }
                            ItemDelegate { text:qsTranslate("WapitituneUI", "Android / Musicolet"); Layout.fillWidth:true; highlighted:root.deviceSection==="android"; onClicked:root.deviceSection="android" }
                            Label { text:qsTranslate("WapitituneUI", "PARCOURS HORS LIGNE"); font.bold:true }
                            ItemDelegate { text:qsTranslate("WapitituneUI", "Copie Music iOS (expérimental)");Layout.fillWidth:true;highlighted:root.deviceSection==="iossnapshot";onClicked:root.deviceSection="iossnapshot" }
                            ItemDelegate { text:qsTranslate("WapitituneUI", "Import des listes iPad");Layout.fillWidth:true; highlighted:root.deviceSection==="bridge";onClicked:root.deviceSection="bridge" }
                            ItemDelegate { text:qsTranslate("WapitituneUI", "Laboratoire (simulation)");Layout.fillWidth:true; highlighted:root.deviceSection==="lab";onClicked:root.deviceSection="lab" }
                            Item {Layout.fillHeight:true}
                        }
                        ScrollView {
                            Layout.fillWidth:true;Layout.fillHeight:true;clip:true
                            ColumnLayout {
                                width:parent.width; spacing:14
                                ColumnLayout {
                                    visible:root.deviceSection==="summary";Layout.fillWidth:true
                                    Label { text:qsTranslate("WapitituneUI", "Résumé");font.bold:true;font.pixelSize:22 }
                                    Label { Layout.fillWidth:true; text:qsTranslate("WapitituneUI", "Détection USB explicite, sans appairage ni session. Les options de synchronisation restent bloquées."); wrapMode:Text.WordWrap }
                                    Button {text:qsTranslate("WapitituneUI", "Rechercher les appareils USB");enabled:!backend.busy;onClicked:backend.discoverUsb()}
                                    Label{text:root.usbStatus;Layout.fillWidth:true}
                                    Label{text:root.usbReport.reason||"";visible:root.usbReport.status==="unavailable";Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                    Repeater {
                                        model:root.usbReport.devices||[]
                                        delegate:RowLayout{
                                            required property var modelData
                                            Label{text:modelData.label}
                                            Button{text:qsTranslate("WapitituneUI", "Lire modèle et version");enabled:!backend.busy;onClicked:backend.inspectUsb(modelData.fingerprint)}
                                        }
                                    }
                                    GroupBox {
                                        title:qsTranslate("WapitituneUI", "Informations de l’appareil");Layout.fillWidth:true
                                        ColumnLayout {anchors.fill:parent
                                            Label{text:qsTranslate("WapitituneUI", "Modèle : ")+(root.usbModel.product_type||qsTranslate("WapitituneUI", "non disponible"))}
                                            Label{text:qsTranslate("WapitituneUI", "Version du système : ")+(root.usbModel.os_version||qsTranslate("WapitituneUI", "non disponible"))}
                                            Label{text:root.usbModel.test_gate==="target_ipod_touch_ios15_unverified"?qsTranslate("WapitituneUI", "iPod touch iOS 15 : cible de test prioritaire, compatibilité non validée"):root.usbModel.test_gate==="new_ios_schema_unverified"?qsTranslate("WapitituneUI", "iOS récent : compatibilité native non validée"):root.usbModel.test_gate?qsTranslate("WapitituneUI", "Ce modèle et cette version restent à valider"):"";Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                            Label{text:qsTranslate("WapitituneUI", "Capacité : non disponible")}
                                            Label{text:qsTranslate("WapitituneUI", "Batterie : non disponible")}
                                            Button{text:qsTranslate("WapitituneUI", "Éjecter");enabled:false}
                                        }
                                    }
                                    CheckBox {text:qsTranslate("WapitituneUI", "Synchroniser par Wi-Fi");enabled:false}
                                    CheckBox {text:qsTranslate("WapitituneUI", "Sauvegarde locale de l’appareil");enabled:false}
                                    Label {text:qsTranslate("WapitituneUI", "Informations sans appairage selon le modèle. Synchronisation réelle non validée.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
                                    GroupBox {
                                        title:qsTranslate("WapitituneUI", "Parcours iPad → ordinateur → iPod");Layout.fillWidth:true
                                        ColumnLayout{anchors.fill:parent
                                            Label{text:qsTranslate("WapitituneUI", "1. Détecter et identifier par USB (lecture seule, sans appairage).");Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                            Label{text:qsTranslate("WapitituneUI", "2. Examiner les copies Music et leur WAL (schéma récent expérimental seulement).");Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                            Label{text:qsTranslate("WapitituneUI", "3. Comparer à la bibliothèque ; importer localement après vérification indépendante.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                            Label{text:qsTranslate("WapitituneUI", "4. Comparer la copie de l’iPod : aperçu uniquement. Aucune écriture matérielle disponible.");font.bold:true;Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                            Button{text:qsTranslate("WapitituneUI", "Examiner les copies Music…");enabled:!backend.busy;onClicked:root.deviceSection="iossnapshot"}
                                        }
                                    }
                                }
                                ColumnLayout {
                                    visible:root.deviceSection==="music";Layout.fillWidth:true
                                    Label {text:qsTranslate("WapitituneUI", "Musique · préparation locale");font.bold:true;font.pixelSize:22}
                                    Label {text:qsTranslate("WapitituneUI", "Choisissez les listes de votre bibliothèque pour préparer une sélection. Aucun appareil cible ni capacité n’est connu.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
                                    RadioButton {text:qsTranslate("WapitituneUI", "Toute la bibliothèque musicale");checked:root.syncAll;onClicked:{root.syncAll=true;root.syncDirty=true}}
                                    RadioButton {text:qsTranslate("WapitituneUI", "Listes, artistes, albums et genres sélectionnés");checked:!root.syncAll;onClicked:{root.syncAll=false;root.syncDirty=true}}
                                    GroupBox {
                                        title:qsTranslate("WapitituneUI", "Aperçu local · pas un transfert");Layout.fillWidth:true;visible:!!root.syncPreview.local_only&&!root.syncDirty
                                        ColumnLayout{
                                            anchors.fill:parent
                                            Label{text:root.syncPreview.unique_tracks+qsTranslate("WapitituneUI", " morceaux uniques · ")+root.syncPreview.playlist_member_count+qsTranslate("WapitituneUI", " entrées de listes")}
                                            Label{text:qsTranslate("WapitituneUI", "Taille connue dans le catalogue : ")+(Number(root.syncPreview.known_catalog_bytes)/1048576).toFixed(2)+qsTranslate("WapitituneUI", " Mio")}
                                            Label{text:(root.syncPreview.unknown_size_tracks||0)+qsTranslate("WapitituneUI", " tailles inconnues · ")+(root.syncPreview.unresolved_playlist_tracks||0)+qsTranslate("WapitituneUI", " références non résolues")}
                                            Label{text:qsTranslate("WapitituneUI", "Capacité et espace réellement nécessaire : inconnus sans appareil cible");wrapMode:Text.WordWrap;Layout.fillWidth:true}
                                        }
                                    }
                                    GridLayout {
                                        Layout.fillWidth:true;columns:2;rowSpacing:8;columnSpacing:8;enabled:!root.syncAll&&!backend.busy
                                        GroupBox {
                                            title:qsTranslate("WapitituneUI", "Listes de lecture");Layout.fillWidth:true;Layout.preferredHeight:151
                                            ListView {
                                                anchors.fill:parent;clip:true;model:root.playlistRows.filter(p=>!p.folder&&p.visible!==false)
                                                delegate:CheckBox {
                                                    required property var modelData;width:ListView.view.width;text:modelData.name+" ("+modelData.count+")"
                                                    checked:!!root.selectedSyncPlaylists[modelData.ordinal]
                                                    onToggled:{let n=Object.assign({},root.selectedSyncPlaylists);if(checked)n[modelData.ordinal]=true;else delete n[modelData.ordinal];root.selectedSyncPlaylists=n;root.syncDirty=true}
                                                }
                                                ScrollBar.vertical:ScrollBar{}
                                            }
                                        }
                                        Repeater {
                                            id:syncFacetGroups
                                            model:[{kind:"artists",title:"Artistes",display:qsTranslate("WapitituneUI", "Artistes")},{kind:"genres",title:"Genres",display:qsTranslate("WapitituneUI", "Genres")},{kind:"albums",title:"Albums",display:qsTranslate("WapitituneUI", "Albums")}]
                                            delegate:GroupBox {
                                                id:syncGroup
                                                required property var modelData
                                                title:modelData.display||modelData.title;Layout.fillWidth:true;Layout.preferredHeight:151
                                                property var dataPage:({})
                                                property alias groupList:syncFacetList
                                                property var windows:({})
                                                function reload(){if(root.deviceSection==="music"&&root.deviceView&&backend.catalog.length){
                                                    dataPage=JSON.parse(backend.syncFacets(modelData.kind,facetSearch.text,0));windows={"0":dataPage.rows||[]}
                                                    syncFacetList.positionViewAtBeginning();syncWindowTimer.restart()
                                                }}
                                                function rowAt(i){const rows=windows[String(Math.floor(i/100))];return rows?rows[i%100]||null:null}
                                                function prefetch(){
                                                    const count=Number(dataPage.count||0);if(!count||!syncFacetList.visible)return
                                                    const h=32,first=Math.floor(Math.max(0,syncFacetList.contentY-syncFacetList.originY)/h),last=Math.min(count-1,first+Math.ceil(syncFacetList.height/h)+2)
                                                    const lo=Math.max(0,Math.floor(first/100)-1),hi=Math.min(Math.floor((count-1)/100),Math.floor(last/100)+1)
                                                    let next={};for(let p=lo;p<=hi;p++)next[String(p)]=windows[String(p)]||JSON.parse(backend.syncFacets(modelData.kind,facetSearch.text,p*100)).rows||[]
                                                    windows=next
                                                }
                                                Timer{id:syncWindowTimer;interval:12;onTriggered:syncGroup.prefetch()}
                                                Component.onCompleted:reload()
                                                Connections {
                                                    target:root
                                                    function onDeviceSectionChanged(){syncGroup.reload()}
                                                    function onDeviceViewChanged(){syncGroup.reload()}
                                                }
                                                Connections {target:backend;function onCatalogChanged(){syncGroup.reload()}}
                                                ColumnLayout {
                                                    anchors.fill:parent;spacing:2
                                                    TextField {id:facetSearch;Layout.fillWidth:true;placeholderText:qsTranslate("WapitituneUI", "Filtrer…");onTextChanged:{facetDebounce.restart()}}
                                                    Timer{id:facetDebounce;interval:180;onTriggered:syncGroup.reload()}
                                                    ListView {
                                                        id:syncFacetList;Layout.fillWidth:true;Layout.fillHeight:true;clip:true;model:Number(syncGroup.dataPage.count||0)
                                                        cacheBuffer:64;onContentYChanged:syncWindowTimer.restart();onHeightChanged:syncWindowTimer.restart()
                                                        delegate:CheckBox {
                                                            required property var modelData;required property int index
                                                            readonly property var group:syncGroup.rowAt(index)||({})
                                                            enabled:group.key!==undefined
                                                            property string selectionId:JSON.stringify([syncGroup.modelData.kind,group.key,group.secondary])
                                                            width:ListView.view.width;height:32;text:(group.name||"")+(group.detail?" · "+group.detail:"")+" ("+(group.count||0)+")"
                                                            checked:!!root.selectedSyncFacets[selectionId]
                                                            onToggled:{if(group.key===undefined)return;let n=Object.assign({},root.selectedSyncFacets);if(checked)n[selectionId]={kind:syncGroup.modelData.kind,key:group.key,secondary:group.secondary};else delete n[selectionId];root.selectedSyncFacets=n;root.syncDirty=true}
                                                        }
                                                        ScrollBar.vertical:ScrollBar{}
                                                    }
                                                    Label{text:(syncGroup.dataPage.count||0)+qsTranslate("WapitituneUI", " résultat(s)");Layout.fillWidth:true}
                                                }
                                            }
                                        }
                                    }
                                    Button{text:qsTranslate("WapitituneUI", "Calculer l’aperçu local");enabled:!backend.busy&&backend.catalog.length>0;onClicked:root.previewSyncSelection()}

                                }
                                AndroidSync {
                                    id:androidDevicePage; visible:root.deviceSection==="android"; Layout.fillWidth:true; catalogPath:backend.catalog
                                    onSmokeResult:function(success,message){backend.smokeLog(message);if(!success){Qt.exit(219);return}root.endSmoke()}
                                }
                                CdImport {
                                    id:cdImportPage;visible:root.deviceSection==="cdimport"; Layout.fillWidth:true
                                    onSmokeResult:function(success,message){backend.smokeLog(message);if(!success){Qt.exit(218);return}root.endSmoke()}
                                    canAddToLibrary:backend.catalog.length>0&&(!backend.directReadonly||backend.nativeEditable)&&!backend.busy
                                    onAddToLibrary:function(folder){
                                        root.appendSources=[folder];root.appendBrowsedSource="";root.appendSourceError="";root.appendIsFolder=true;appendConfirm.open()
                                    }
                                }
                                ColumnLayout {
                                    visible:root.deviceSection==="iossnapshot";Layout.fillWidth:true
                                    Label{text:qsTranslate("WapitituneUI", "Copie Music iOS · expérimental");font.bold:true;font.pixelSize:22}
                                    Label{text:qsTranslate("WapitituneUI", "Fournissez uniquement une copie SQLite et son WAL cohérent. Pas d’accès au téléphone. Les identités de morceaux ne sont pas encore vérifiées.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                    RowLayout{
                                        Button{text:qsTranslate("WapitituneUI", "Choisir la base de l’iPad…");enabled:!backend.busy;onClicked:iosDbPicker.open()}
                                        Button{text:qsTranslate("WapitituneUI", "Choisir le WAL…");enabled:root.iosDbPath.length>0&&!backend.busy;onClicked:iosWalPicker.open()}
                                    }
                                    Label{text:root.iosDbPath.length?qsTranslate("WapitituneUI", "Base choisie"):qsTranslate("WapitituneUI", "Aucune base");Layout.fillWidth:true}
                                    Label{text:root.iosWalPath.length?qsTranslate("WapitituneUI", "WAL choisi"):qsTranslate("WapitituneUI", "Aucun WAL choisi");Layout.fillWidth:true}
                                    CheckBox{id:iosCheckpoint;text:qsTranslate("WapitituneUI", "La copie est checkpointée et ne nécessite pas de WAL");enabled:!root.iosWalPath.length&&!backend.busy;onCheckedChanged:{root.iosExaminedSource="";root.iosRouteCurrent=false;root.iosReviewCurrent=false}}
                                    Button{text:qsTranslate("WapitituneUI", "Examiner la copie");enabled:root.iosDbPath.length>0&&(iosCheckpoint.checked||root.iosWalPath.length>0)&&!backend.busy;onClicked:{root.iosExaminedSource=root.iosDbPath;root.iosRouteCurrent=false;root.iosReviewCurrent=false;backend.inspectIosSnapshot(root.iosDbPath,root.iosWalPath,iosCheckpoint.checked,"")}}
                                    Label{text:root.iosReport.status==="unsupported_schema"?qsTranslate("WapitituneUI", "Version ou schéma non pris en charge : ")+root.iosReport.user_version:root.iosReport.status==="experimental_readonly"?qsTranslate("WapitituneUI", "Version ")+root.iosReport.user_version+" · "+root.iosReport.track_rows+qsTranslate("WapitituneUI", " lignes · copie cohérente, lecture expérimentale"):"";Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                    Label{text:(root.iosReport.missing_fields||[]).join(", ");visible:root.iosReport.status==="unsupported_schema";Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                    ComboBox{id:iosCandidate;Layout.fillWidth:true;model:(root.iosReport.containers||[]).filter(p=>p.ordinary_candidate);textRole:"name";valueRole:"native_container_pid";visible:root.iosReport.status==="experimental_readonly"}
                                    Button{text:qsTranslate("WapitituneUI", "Voir l’ordre de la liste sélectionnée");enabled:iosCandidate.currentIndex>=0&&!backend.busy;visible:root.iosReport.status==="experimental_readonly";onClicked:{root.iosExaminedSource=root.iosDbPath;root.iosRouteCurrent=false;root.iosReviewCurrent=false;backend.inspectIosSnapshot(root.iosDbPath,root.iosWalPath,iosCheckpoint.checked,iosCandidate.currentValue)}}
                                    GroupBox{
                                        title:qsTranslate("WapitituneUI", "Membres de la liste · correspondances à confirmer");Layout.fillWidth:true;visible:!!root.iosReport.selected_playlist;Layout.preferredHeight:205
                                        ListView{
                                            anchors.fill:parent;clip:true;model:root.iosReport.selected_playlist?root.iosReport.selected_playlist.members:[]
                                            delegate:Label{required property var modelData;width:ListView.view.width;text:modelData.position+" · "+modelData.title+" — "+modelData.artist+" · "+(modelData.host_pid_candidate?qsTranslate("WapitituneUI", "identité candidate"):qsTranslate("WapitituneUI", "sans identité hôte"));elide:Text.ElideRight}
                                            ScrollBar.vertical:ScrollBar{}
                                        }
                                    }
                                    Label{text:qsTranslate("WapitituneUI", "Nom de la nouvelle liste dans la copie ITL éditable");visible:backend.nativeEditable&&!!root.iosReport.selected_playlist;Layout.fillWidth:true}
                                    TextField{id:iosNativeName;visible:backend.nativeEditable&&!!root.iosReport.selected_playlist;enabled:!backend.busy;Layout.fillWidth:true;text:root.iosReport.selected_playlist?root.iosReport.selected_playlist.identity.name:"";onTextEdited:root.iosReviewCurrent=false}
                                    Button{text:backend.nativeEditable?qsTranslate("WapitituneUI", "Comparer et préparer l’import dans la copie ITL"):qsTranslate("WapitituneUI", "Comparer à la bibliothèque locale ouverte");enabled:!!root.iosReport.selected_playlist&&root.iosExaminedSource===root.iosDbPath&&root.iosExaminedSource.length>0&&backend.catalog.length>0&&!backend.busy&&(!backend.nativeEditable||iosNativeName.text.trim().length>0);onClicked:{
                                        root.iosReviewCurrent=true;
                                        if(backend.nativeEditable)backend.reviewOwnedIosSnapshot(root.iosDbPath,root.iosWalPath,iosCheckpoint.checked,root.iosReport.selected_playlist.identity.native_container_pid,iosNativeName.text)
                                        else backend.reviewIosSnapshot(root.iosDbPath,root.iosWalPath,iosCheckpoint.checked,root.iosReport.selected_playlist.identity.native_container_pid)
                                    }}
                                    GroupBox{
                                        title:qsTranslate("WapitituneUI", "Rapprochement candidat · vérification requise");Layout.fillWidth:true;visible:root.iosReviewCurrent&&!!root.iosReview.format
                                        ColumnLayout{anchors.fill:parent
                                            Label{text:(root.iosReview.matching_candidates||0)+qsTranslate("WapitituneUI", " correspondances concordantes · ")+(root.iosReview.unresolved||0)+qsTranslate("WapitituneUI", " non résolues")}
                                            Label{text:root.iosReview.host_owned_itl?qsTranslate("WapitituneUI", "Copie ITL d’essai et révision contrôlées. PID + titre + artiste + album + durée (±2 ms) ; identités à vérifier indépendamment."):root.iosReview.host_experimental_itl?qsTranslate("WapitituneUI", "Import bloqué : fidélité ITL non certifiée."):qsTranslate("WapitituneUI", "PID + titre + artiste + album + durée (±2 ms). Aucune identité automatiquement certifiée.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                            Label{visible:root.iosReview.host_owned_itl===true&&((root.iosReview.playlist_conflicts||[]).length>0);text:qsTranslate("WapitituneUI", "Conflit de liste dans l’ITL : ")+(root.iosReview.playlist_conflicts||[]).map(p=>p.name).join(", ");Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                            ListView {
                                                Layout.fillWidth:true;Layout.preferredHeight:100;clip:true;model:root.iosReview.rows||[]
                                                delegate:Label{required property var modelData;width:ListView.view.width;text:modelData.title+" → "+(modelData.host_title||qsTranslate("WapitituneUI", "non résolu"))+" · "+modelData.review_status;elide:Text.ElideRight}
                                                ScrollBar.vertical:ScrollBar{}
                                            }
                                            Button{text:root.iosReview.host_owned_itl?qsTranslate("WapitituneUI", "Créer la liste dans l’ITL après vérification…"):qsTranslate("WapitituneUI", "Créer une copie locale après vérification…");enabled:root.iosReview.local_import_eligible_after_independent_review===true&&!backend.busy&&(root.iosReview.host_owned_itl?backend.nativeEditable:!backend.directReadonly);onClicked:confirmIosImport.open()}
                                        }
                                    }
                                    GroupBox{
                                        title:qsTranslate("WapitituneUI", "Préparer la liste pour l’iPod · deuxième copie");Layout.fillWidth:true;visible:!!root.iosReport.selected_playlist
                                        ColumnLayout{anchors.fill:parent
                                            Label{text:qsTranslate("WapitituneUI", "Comparer les deux instantanés et la bibliothèque. Les correspondances ne sont que des candidates, et les fichiers éventuellement absents ne sont jamais transférés.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                            RowLayout{
                                                Button{text:qsTranslate("WapitituneUI", "Choisir la copie iPod…");enabled:!backend.busy;onClicked:iosTargetDbPicker.open()}
                                                Button{text:qsTranslate("WapitituneUI", "Choisir le WAL…");enabled:root.iosTargetDbPath.length>0&&!backend.busy;onClicked:iosTargetWalPicker.open()}
                                            }
                                            Label{text:root.iosTargetDbPath.length?qsTranslate("WapitituneUI", "Copie iPod choisie"):qsTranslate("WapitituneUI", "Aucune copie iPod")}
                                            Label{text:root.iosTargetWalPath.length?qsTranslate("WapitituneUI", "WAL iPod choisi"):qsTranslate("WapitituneUI", "Aucun WAL iPod")}
                                            CheckBox{id:iosTargetCheckpoint;text:qsTranslate("WapitituneUI", "Copie iPod checkpointée (sans WAL)");enabled:!root.iosTargetWalPath.length&&!backend.busy;onCheckedChanged:root.iosRouteCurrent=false}
                                            Button{text:qsTranslate("WapitituneUI", "Comparer le parcours iPad → iPod");enabled:!backend.busy&&root.iosExaminedSource===root.iosDbPath&&root.iosExaminedSource.length>0&&!!root.iosReport.selected_playlist&&backend.catalog.length>0&&root.iosTargetDbPath.length>0&&(iosTargetCheckpoint.checked||root.iosTargetWalPath.length>0)
                                                onClicked:{root.iosRouteCurrent=true;backend.previewIosRoute(root.iosDbPath,root.iosWalPath,iosCheckpoint.checked,root.iosReport.selected_playlist.identity.native_container_pid,root.iosTargetDbPath,root.iosTargetWalPath,iosTargetCheckpoint.checked)}}
                                            ColumnLayout{visible:root.iosRouteCurrent&&!!root.iosRoute.format;Layout.fillWidth:true
                                                Label{text:(root.iosRoute.already_present_occurrences||0)+qsTranslate("WapitituneUI", " entrées présentes (candidates) · ")+(root.iosRoute.not_observed_distinct_candidates||0)+qsTranslate("WapitituneUI", " morceaux non observés · ")+(root.iosRoute.blocked_occurrences||0)+qsTranslate("WapitituneUI", " bloqués");Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                                Label{text:qsTranslate("WapitituneUI", "Taille source indicative : ")+(Number(root.iosRoute.possible_source_bytes||0)/1048576).toFixed(2)+qsTranslate("WapitituneUI", " Mio · ")+(root.iosRoute.not_observed_unknown_source_size||0)+qsTranslate("WapitituneUI", " tailles inconnues. Capacité cible non vérifiée.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                                Label{text:(root.iosRoute.target_playlist_conflicts||[]).length+qsTranslate("WapitituneUI", " conflit(s) de liste cible · ")+(root.iosRoute.distinct_db_candidates?qsTranslate("WapitituneUI", "Identités distinctes candidates"):qsTranslate("WapitituneUI", "Identités distinctes non établies"));Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                                ListView{Layout.fillWidth:true;Layout.preferredHeight:130;clip:true;model:root.iosRoute.rows||[]
                                                    delegate:Label{required property var modelData;width:ListView.view.width;text:modelData.position+" · "+modelData.title+" — "+modelData.target_review_status;elide:Text.ElideRight}
                                                    ScrollBar.vertical:ScrollBar{}
                                                }
                                                Label{text:qsTranslate("WapitituneUI", "Aperçu seulement. Aucune synchronisation ni modification de l’appareil.");font.bold:true;Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                            }
                                        }
                                    }
                                    Label{text:qsTranslate("WapitituneUI", "La synchronisation matérielle reste bloquée. L’import local n’est jamais automatique.");Layout.fillWidth:true;wrapMode:Text.WordWrap}
                                }
                                ColumnLayout {
                                    visible:root.deviceSection==="bridge";Layout.fillWidth:true
                                    Label {text:qsTranslate("WapitituneUI", "Import des listes iPad · hors ligne");font.bold:true;font.pixelSize:22}
                                    Label {Layout.fillWidth:true;text:qsTranslate("WapitituneUI", "Copie XML + instantané normalisé. Aucun accès à un iPad réel.");wrapMode:Text.WordWrap}
                                    Button {text:qsTranslate("WapitituneUI", "1. Choisir la copie XML");onClicked:bridgeXml.open()}
                                    Button {text:qsTranslate("WapitituneUI", "2. Choisir l’instantané JSON hors ligne");onClicked:bridgeJson.open()}
                                    Button {text:qsTranslate("WapitituneUI", "3. Prévisualiser");enabled:!backend.busy&&root.bridgeSource.length&&root.bridgeSnapshot.length;onClicked:backend.bridgePreview(root.bridgeSource,root.bridgeSnapshot)}
                                    Button {text:qsTranslate("WapitituneUI", "4. Importer vers un nouveau catalogue");enabled:!backend.busy&&backend.canImportBridge;onClicked:{root.operation="bridge";saveCatalog.open()}}
                                    Label {Layout.fillWidth:true;wrapMode:Text.WordWrap;text:root.preview.playlist_title?qsTranslate("WapitituneUI", "Liste : ")+root.preview.playlist_title+qsTranslate("WapitituneUI", "\nMembres : ")+root.preview.member_count+qsTranslate("WapitituneUI", "\nImport : ")+root.preview.local_import+qsTranslate("WapitituneUI", "\nMorceaux à transférer (prévision) : ")+root.preview.unique_host_tracks_requiring_transfer+qsTranslate("WapitituneUI", "\nAction cible : ")+root.preview.target_playlist_action:qsTranslate("WapitituneUI", "Aucun aperçu.")}
                                }
                                ColumnLayout {
                                    visible:root.deviceSection==="lab";Layout.fillWidth:true
                                    Label { text:qsTranslate("WapitituneUI", "Laboratoire de synchronisation");font.bold:true;font.pixelSize:22 }
                                    Label { text:qsTranslate("WapitituneUI", "SIMULATION UNIQUEMENT · aucun appareil réel");font.bold:true;color:root.palette.text }
                                    Label { Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Ce banc d’essai utilise des octets générés en mémoire, pas votre musique. Vérifie capacité, réutilisation, ordre, coupure et reprise.") }
                                    GridLayout{
                                        columns:2;Layout.fillWidth:true;enabled:!backend.busy
                                        Label{text:qsTranslate("WapitituneUI", "Profil cible fictif")}
                                        ComboBox{id:labTarget;Layout.fillWidth:true;textRole:"label";valueRole:"key";model:[{label:qsTranslate("WapitituneUI", "iPod touch (simulation)"),key:"ipod-touch"},{label:qsTranslate("WapitituneUI", "iPad (simulation)"),key:"ipad"},{label:qsTranslate("WapitituneUI", "iPhone (simulation)"),key:"iphone"}]}
                                        Label{text:qsTranslate("WapitituneUI", "Capacité miniature du laboratoire")}
                                        ComboBox{id:labCapacity;Layout.fillWidth:true;textRole:"label";valueRole:"bytes";model:[{label:qsTranslate("WapitituneUI", "Confortable · 4096 octets fictifs"),bytes:4096},{label:qsTranslate("WapitituneUI", "Juste suffisante · 768 octets fictifs"),bytes:768},{label:qsTranslate("WapitituneUI", "Insuffisante · 512 octets fictifs"),bytes:512}]}
                                        Label{text:qsTranslate("WapitituneUI", "Interruption volontaire")}
                                        ComboBox{id:labFault;Layout.fillWidth:true;textRole:"label";valueRole:"key";currentIndex:1;model:[{label:qsTranslate("WapitituneUI", "Aucune interruption"),key:"none"},{label:qsTranslate("WapitituneUI", "Pendant la préparation"),key:"staging"},{label:qsTranslate("WapitituneUI", "Pendant la publication"),key:"publication"},{label:qsTranslate("WapitituneUI", "Après validation de la transaction"),key:"after_commit"}]}
                                    }
                                    Label{text:qsTranslate("WapitituneUI", "Ces volumes réduits ne représentent ni les capacités ni les protocoles d’appareils Apple réels.");Layout.fillWidth:true;wrapMode:Text.WordWrap;opacity:0.8}
                                    Button {text:qsTranslate("WapitituneUI", "Exécuter le scénario de transfert");enabled:!backend.busy;onClicked:backend.runLabProfile(labTarget.currentValue,labCapacity.currentValue,labFault.currentValue)}
                                    GroupBox {title:root.labReport.status==="blocked_capacity"?qsTranslate("WapitituneUI", "Blocage attendu : espace insuffisant (fictionnel)"):qsTranslate("WapitituneUI", "Résultat vérifié (fictionnel)");Layout.fillWidth:true;visible:!!root.labReport.lab_only
                                        ColumnLayout {anchors.fill:parent;spacing:8
                                            Label{text:qsTranslate("WapitituneUI", "Profil LAB : ")+(root.labReport.simulated_device||"")}
                                            Label{text:root.labReport.verified_tracks+qsTranslate("WapitituneUI", " pistes vérifiées · ")+root.labReport.new_unique_tracks+qsTranslate("WapitituneUI", " nouvelles copies")}
                                            Label{text:qsTranslate("WapitituneUI", "Besoin : ")+(root.labReport.bytes_required||0)+qsTranslate("WapitituneUI", " octets · libres au départ : ")+(root.labReport.free_before||0)}
                                            Label{visible:root.labReport.status==="blocked_capacity";text:qsTranslate("WapitituneUI", "Aucun nouveau transfert tenté, aucune révision supplémentaire. Liste existante conservée.");Layout.fillWidth:true;wrapMode:Text.WordWrap;font.bold:true}
                                            Label{visible:root.labReport.status!=="blocked_capacity";text:(root.labReport.playlist_members||[]).length+qsTranslate("WapitituneUI", " entrées · ordre et répétitions conservés")}
                                            Label{visible:root.labReport.status!=="blocked_capacity";text:qsTranslate("WapitituneUI", "Reprise : ")+(root.labReport.resumed==="AlreadyCommitted"?qsTranslate("WapitituneUI", "transaction déjà validée, aucune duplication"):root.labReport.resumed==="Committed"?qsTranslate("WapitituneUI", "transaction reprise et validée"):qsTranslate("WapitituneUI", "non requise"))}
                                            Label{text:qsTranslate("WapitituneUI", "Révision au point de contrôle : ")+root.labReport.revision_while_interrupted+" → "+root.labReport.final_revision}
                                            Label{text:qsTranslate("WapitituneUI", "Liste indépendante conservée : ")+(root.labReport.unrelated_playlist_preserved?"oui":"non")}
                                            ProgressBar {Layout.fillWidth:true;from:0;to:root.labReport.capacity||1;value:root.labReport.used||0}
                                            Label{text:root.labReport.used+" / "+root.labReport.capacity+qsTranslate("WapitituneUI", " octets fictifs")}
                                        }
                                    }
                                    Label {text:qsTranslate("WapitituneUI", "Le résultat ne valide pas les protocoles Apple.");wrapMode:Text.WordWrap;Layout.fillWidth:true}
                                }
                            }
                        }
                    }
                    RowLayout {
                        Layout.fillWidth:true
                        Label {text:qsTranslate("WapitituneUI", "Espace appareil : non disponible");color:root.palette.mid}
                        Item {Layout.fillWidth:true}
                        Button {text:qsTranslate("WapitituneUI", "Synchroniser");enabled:false}
                        Button {text:qsTranslate("WapitituneUI", "Terminé");onClicked:root.openLibrary()}
                    }
                }
            }
            Item {
                id:siwcPlaylist;Layout.fillWidth:true;Layout.fillHeight:true
                readonly property bool opened:root.centralView==="ai-chat"&&!root.deviceView
                function open(){root.openCentralPane("ai-chat")}
                function close(){if(opened)root.closeCentralView()}
                property var ids:[]
        property var models:[]
        property var review:({})
        property string message:""
        property bool loadingModels:false
        property bool waiting:false
        property bool authorized:false
        property string accountKey:""
        property bool discovering:false
        property var catalogueReview:({})
        property var conversation:[]
        property var sources:[]
        property var evidence:({})
        property string pendingPrompt:""
        property string answerText:""
        readonly property bool candidates:!!(catalogueReview.tracks&&catalogueReview.tracks.length)
        readonly property bool proposed:!!(review.tracks&&review.tracks.length)
        readonly property bool engaged:waiting||discovering||loadingModels||candidates||proposed
        function addTurn(prompt,answer){
            let h=conversation.concat([{role:"user",content:prompt},{role:"assistant",content:answer}])
            while(h.length>8||JSON.stringify(h).length>14000){h=h.slice(2)}
            conversation=h
        }
        function appendAnswer(answer){
            if(!answer)return
            if(conversation.length){let h=conversation.slice();let t=h[h.length-1];h[h.length-1]={role:"assistant",content:(t.content+"\n"+answer).slice(0,4000)};conversation=h}
            else answerText=answer
        }
        function clearProposal(){
            backend.aiHelpCancel();review=({});catalogueReview=({});evidence=({});siwcCatalogueConsent.checked=false;if(siwcReviewDialog.opened)siwcReviewDialog.close()
        }
        function reset(){
            clearProposal();conversation=[];sources=[];pendingPrompt="";answerText="";siwcPrompt.text="";message=""
        }
        function sourceFor(id){return evidence[String(id)]||null}
        function loadModels(){
            if(!authorized||loadingModels)return
            const r=JSON.parse(backend.siwcLoadModels(true))
            loadingModels=!!r.pending;message=r.error||"Chargement des modèles…"
        }
        function refreshAccount(){
            const account=JSON.parse(backend.siwcPoll())
            const allowed=backend.aiOptIn&&!!(account.account&&account.account.plan)
            const identity=allowed?String(account.account.email||""):""
            if((authorized&&!allowed)||(accountKey.length&&accountKey!==identity)){reset();models=[];loadingModels=false;waiting=false;discovering=false}
            accountKey=identity;authorized=allowed
        }
        onOpenedChanged:if(opened){
            backend.aiHelpEnable(backend.aiOptIn);ids=root.selectedRows().map(r=>String(r.track_id))
            refreshAccount()
            if(authorized&&!models.length&&!loadingModels)loadModels()
            Qt.callLater(()=>siwcPrompt.forceActiveFocus())
        }else{
            backend.aiHelpEnable(false);ids=[];waiting=false;discovering=false
            clearProposal();pendingPrompt=""
        }
        Connections{target:backend;function onAiOptInChanged(){if(!backend.aiOptIn){siwcPlaylist.reset();siwcPlaylist.models=[];siwcPlaylist.authorized=false;siwcPlaylist.loadingModels=false;siwcPlaylist.waiting=false;siwcPlaylist.discovering=false}}}
        onConversationChanged:if(opened)Qt.callLater(()=>chatMessages.positionViewAtEnd())
        onPendingPromptChanged:if(opened)Qt.callLater(()=>chatMessages.positionViewAtEnd())
        Timer{interval:180;repeat:true;running:siwcPlaylist.opened||preferences.opened||siwcPlaylist.loadingModels;onTriggered:{
            siwcPlaylist.refreshAccount()
            if(!siwcPlaylist.authorized){backend.aiHelpCancel();siwcPlaylist.waiting=false;siwcPlaylist.loadingModels=false;siwcPlaylist.discovering=false;siwcPlaylist.catalogueReview=({});siwcPlaylist.review=({});if(siwcReviewDialog.opened)siwcReviewDialog.close();siwcPlaylist.message=qsTranslate("WapitituneUI","Forfait non autorisé ou session expirée.");return}
            if(siwcPlaylist.loadingModels){const r=JSON.parse(backend.siwcModelsPoll());if(r.error){siwcPlaylist.message=r.error;siwcPlaylist.loadingModels=false}else if(!r.pending){siwcPlaylist.models=r.models||[];siwcModel.currentIndex=siwcPlaylist.models.length?0:-1;siwcPlaylist.loadingModels=false;siwcPlaylist.message=qsTranslate("WapitituneUI","Choisissez un modèle.")}}
            if(siwcPlaylist.discovering){
                const r=JSON.parse(backend.siwcDiscoverPoll())
                if(r.error){siwcPlaylist.message=r.error;siwcPlaylist.discovering=false;siwcPlaylist.pendingPrompt=""}
                else if(r.preview){
                    siwcPlaylist.discovering=false
                    const answer=r.preview.answer||qsTranslate("WapitituneUI","Recherche locale terminée.")
                    siwcPlaylist.addTurn(siwcPlaylist.pendingPrompt,answer);siwcPlaylist.pendingPrompt=""
                    siwcPlaylist.sources=r.preview.sources||[]
                    let e=({});for(const item of (r.preview.evidence||[]))e[String(item.id)]=item
                    siwcPlaylist.evidence=e
                    siwcPlaylist.catalogueReview=(!r.review&&r.preview.tracks&&r.preview.tracks.length)?r.preview:({})
                    siwcCatalogueConsent.checked=false;siwcPrompt.text=""
                    if(r.review){siwcPlaylist.review=r.review;siwcPlaylist.message=qsTranslate("WapitituneUI","Proposition prête. Rien n’a été créé.");siwcReviewDialog.open()}
                    else siwcPlaylist.message=siwcPlaylist.candidates?qsTranslate("WapitituneUI","Candidats locaux. Vérifiez avant l’envoi."):(r.preview.web_completed?qsTranslate("WapitituneUI","Recherche Web effectuée. Aucune liste créée."):qsTranslate("WapitituneUI","Réponse reçue. Aucune liste créée."))
                }
            }
            if(siwcPlaylist.waiting){
                const r=JSON.parse(backend.siwcProposalPoll())
                if(r.error){siwcPlaylist.message=r.error;siwcPlaylist.waiting=false;siwcPlaylist.pendingPrompt=""}
                else if(!r.pending){
                    siwcPlaylist.waiting=false;siwcPlaylist.appendAnswer(r.answer||"");siwcPlaylist.pendingPrompt=""
                    if(r.proposal){const v=JSON.parse(backend.aiHelpReview(r.proposal));if(v.error)siwcPlaylist.message=v.error;else{siwcPlaylist.review=v;siwcPlaylist.message=qsTranslate("WapitituneUI","Proposition reçue. Rien n’a été créé.");siwcReviewDialog.open()}}
                    else{siwcPlaylist.message=qsTranslate("WapitituneUI","Aucune liste proposée.");backend.aiHelpCancel()}
                }
            }
        }}
        ColumnLayout {
            anchors.fill:parent;anchors.margins:18;spacing:8
            RowLayout{Layout.fillWidth:true
                ColumnLayout{Layout.fillWidth:true;spacing:2
                    Label{text:qsTranslate("WapitituneUI", "Aide IA");font.pixelSize:24;font.bold:true}
                    Label{Layout.fillWidth:true;elide:Text.ElideRight;text:siwcPlaylist.authorized?(siwcModel.currentIndex>=0?siwcPlaylist.models[siwcModel.currentIndex].name:qsTranslate("WapitituneUI", "ChatGPT · modèle en attente"))+(siwcWeb.checked?qsTranslate("WapitituneUI", " · Web"):""):qsTranslate("WapitituneUI", "ChatGPT · compte à connecter");color:root.palette.text;opacity:.68}
                }
                Button{text:qsTranslate("WapitituneUI", "Nouvelle discussion");enabled:!siwcPlaylist.engaged;onClicked:siwcPlaylist.reset()}
                ToolButton{icon.source:"qrc:/wapititune/icons/settings.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:qsTranslate("WapitituneUI", "Préférences Aide IA");onClicked:root.openAiPreferences()}
            }
            Rectangle{Layout.fillWidth:true;implicitHeight:1;color:root.palette.mid;opacity:.35}
            // Keep the original mode ID for the guarded internal logic; normal chat always uses /playlist.
            Button{visible:!siwcPlaylist.authorized;Layout.alignment:Qt.AlignHCenter;text:backend.aiOptIn?qsTranslate("WapitituneUI", "Connecter mon compte ChatGPT"):qsTranslate("WapitituneUI", "Activer l’Aide IA");onClicked:root.openAiPreferences()}
            ListView{
                id:chatMessages;Layout.fillWidth:true;Layout.fillHeight:true;Layout.minimumHeight:80;clip:true;spacing:14
                model:siwcPlaylist.conversation.concat(siwcPlaylist.pendingPrompt.length?[{role:"user",content:siwcPlaylist.pendingPrompt}]:[]).concat(siwcPlaylist.answerText.length?[{role:"assistant",content:siwcPlaylist.answerText}]:[])
                onCountChanged:Qt.callLater(()=>positionViewAtEnd())
                ScrollBar.vertical:ScrollBar{}
                delegate:Item{
                    id:turn;required property var modelData
                    width:ListView.view.width;height:bubble.height+4
                    readonly property bool fromUser:modelData.role==="user"
                    TextMetrics{id:measure;text:turn.modelData.content;font.pixelSize:14}
                    Rectangle{
                        id:bubble;width:Math.min(turn.width-28,Math.max(Math.min(150,turn.width-28),Math.min(turn.width*.82,760,measure.advanceWidth+32)))
                        height:turnContent.implicitHeight+26;radius:16
                        anchors.right:turn.fromUser?parent.right:undefined;anchors.left:turn.fromUser?undefined:parent.left
                        anchors.rightMargin:12;anchors.leftMargin:12
                        color:turn.fromUser?Qt.tint(root.palette.base,Qt.rgba(root.palette.highlight.r,root.palette.highlight.g,root.palette.highlight.b,.18)):root.palette.alternateBase
                        border.width:1;border.color:Qt.tint(root.palette.base,Qt.rgba(root.palette.mid.r,root.palette.mid.g,root.palette.mid.b,.25))
                        ColumnLayout{
                            id:turnContent;anchors.left:parent.left;anchors.right:parent.right;anchors.top:parent.top;anchors.margins:13;spacing:6
                            Label{text:turn.fromUser?"Vous":"ChatGPT";font.bold:true;font.pixelSize:12;color:root.palette.text;opacity:.68}
                            TextEdit{Layout.fillWidth:true;readOnly:true;selectByMouse:true;textFormat:TextEdit.PlainText;wrapMode:TextEdit.Wrap;color:root.palette.text;font.pixelSize:14;text:turn.modelData.content}
                        }
                    }
                }
                Column{
                    anchors.centerIn:parent;width:Math.min(parent.width-32,490);spacing:10;visible:chatMessages.count===0
                    Label{width:parent.width;text:qsTranslate("WapitituneUI", "Que veux-tu écouter ?");font.pixelSize:26;font.bold:true;horizontalAlignment:Text.AlignHCenter;wrapMode:Text.WordWrap}
                    Label{width:parent.width;text:qsTranslate("WapitituneUI", "Parlons de musique, de tes goûts et de ta collection. Quand une idée te plaît, écris /playlist pour préparer une liste.");horizontalAlignment:Text.AlignHCenter;wrapMode:Text.WordWrap;color:root.palette.text;opacity:.72;font.pixelSize:14}
                }
            }
            RowLayout{visible:siwcPlaylist.sources.length>0;Layout.fillWidth:true
                Label{text:qsTranslate("WapitituneUI", "Sources citées :");font.bold:true}
                ComboBox{id:sourcePicker;Layout.fillWidth:true;model:siwcPlaylist.sources;enabled:siwcPlaylist.sources.length>0}
                Button{text:qsTranslate("WapitituneUI", "Ouvrir la source");enabled:sourcePicker.currentIndex>=0;onClicked:Qt.openUrlExternally(siwcPlaylist.sources[sourcePicker.currentIndex])}
            }
            Label{visible:siwcPlaylist.candidates;Layout.fillWidth:true;wrapMode:Text.WordWrap;textFormat:Text.PlainText;text:siwcPlaylist.candidates?siwcPlaylist.catalogueReview.tracks.length+qsTranslate("WapitituneUI", " candidats sur ")+siwcPlaylist.catalogueReview.matched_count+qsTranslate("WapitituneUI", " correspondances locales. ")+(siwcPlaylist.catalogueReview.web_completed?qsTranslate("WapitituneUI", "Sources citées, pas d’analyse audio. "):qsTranslate("WapitituneUI", "Métadonnées seules : structure musicale non vérifiée. ")):""}
            ListView{visible:siwcPlaylist.candidates;Layout.fillWidth:true;Layout.preferredHeight:Math.min(140,Math.max(55,model.length*30));clip:true
                model:siwcPlaylist.catalogueReview.tracks||[]
                delegate:RowLayout{required property var modelData;width:ListView.view.width;height:30
                    Label{Layout.fillWidth:true;elide:Text.ElideRight;textFormat:Text.PlainText;text:modelData.title+" — "+modelData.artist}
                    Button{visible:!!siwcPlaylist.sourceFor(modelData.id);text:qsTranslate("WapitituneUI", "Source");onClicked:{const e=siwcPlaylist.sourceFor(modelData.id);if(e)Qt.openUrlExternally(e.url)} ToolTip.visible:hovered;ToolTip.text:siwcPlaylist.sourceFor(modelData.id)?siwcPlaylist.sourceFor(modelData.id).evidence:""}
                }
            }
            CheckBox{id:siwcCatalogueConsent;visible:siwcPlaylist.candidates;text:qsTranslate("WapitituneUI", "J’autorise l’envoi de ces métadonnées et de la discussion pour proposer une liste.");enabled:siwcPlaylist.authorized&&siwcPlaylist.candidates}
            Button{id:siwcCatalogueSend;visible:siwcPlaylist.candidates;text:qsTranslate("WapitituneUI", "Préparer la proposition");enabled:siwcCatalogueConsent.enabled&&siwcCatalogueConsent.checked&&!backend.busy;onClicked:{const r=JSON.parse(backend.siwcCatalogueSend(siwcCatalogueConsent.checked));siwcCatalogueConsent.checked=false;siwcPlaylist.catalogueReview=({});siwcPlaylist.waiting=!!r.pending;siwcPlaylist.message=r.error||"Proposition en cours…"}}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;textFormat:Text.PlainText;text:siwcPlaylist.message}
            RowLayout{Layout.fillWidth:true;visible:siwcPlaylist.engaged&&!siwcPlaylist.loadingModels
                Button{text:siwcPlaylist.candidates||siwcPlaylist.proposed?"Affiner":qsTranslate("WapitituneUI", "Annuler");onClicked:{siwcPlaylist.clearProposal();siwcPlaylist.waiting=false;siwcPlaylist.discovering=false;siwcPlaylist.pendingPrompt="";siwcPlaylist.message=qsTranslate("WapitituneUI","Demande ignorée.")}}
                Item{Layout.fillWidth:true}
            }
            Rectangle{
                Layout.fillWidth:true;implicitHeight:110;radius:15;color:root.palette.base;border.width:1;border.color:root.palette.mid
                ColumnLayout{anchors.fill:parent;anchors.margins:9;spacing:3
                    ScrollView{Layout.fillWidth:true;Layout.fillHeight:true;clip:true
                        TextArea{id:siwcPrompt;enabled:siwcPlaylist.authorized&&!siwcPlaylist.engaged;placeholderText:qsTranslate("WapitituneUI", "Écris un message…");wrapMode:TextEdit.Wrap;textFormat:TextEdit.PlainText;selectByMouse:true;background:Rectangle{color:"transparent"}
                            Keys.onPressed:event=>{if((event.key===Qt.Key_Return||event.key===Qt.Key_Enter)&&(event.modifiers&Qt.ControlModifier)&&siwcSend.enabled){event.accepted=true;siwcSend.clicked()}}
                        }
                    }
                    RowLayout{Layout.fillWidth:true
                        ToolButton{text:qsTranslate("WapitituneUI", "/playlist");enabled:siwcPrompt.enabled;onClicked:{if(!siwcPrompt.text.trim().startsWith("/playlist"))siwcPrompt.text="/playlist "+siwcPrompt.text.trim();siwcPrompt.forceActiveFocus()}}
                        Item{Layout.fillWidth:true}
                        Button{id:siwcSend;text:qsTranslate("WapitituneUI", "Envoyer ↑");highlighted:true;enabled:siwcPlaylist.authorized&&!siwcPlaylist.engaged&&siwcModel.currentIndex>=0&&siwcPrompt.text.trim().length>0&&siwcPrompt.text.length<=8192&&!backend.busy&&(!backend.directReadonly||backend.nativeEditable);onClicked:{
                            siwcPlaylist.review=({});siwcPlaylist.answerText="";const prompt=siwcPrompt.text.trim();siwcPlaylist.pendingPrompt=prompt
                            const model=siwcPlaylist.models[siwcModel.currentIndex].slug
                            const r=JSON.parse(backend.siwcDiscover(prompt,model,JSON.stringify(siwcPlaylist.conversation),siwcWeb.checked,true))
                            siwcPlaylist.discovering=!!r.pending;siwcPlaylist.waiting=false
                            if(r.error){siwcPlaylist.pendingPrompt="";siwcPlaylist.message=r.error}else{siwcPrompt.text="";siwcPlaylist.message=siwcWeb.checked?"Recherche et réponse en cours…":"Réponse en cours…"}
                        }}
                    }
                }
            }
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;font.pixelSize:11;color:root.palette.text;opacity:.72;text:qsTranslate("WapitituneUI", "Envoyer autorise la demande et jusqu’aux quatre derniers échanges affichés")+(siwcWeb.checked?qsTranslate("WapitituneUI", ", avec recherche Web."):".")+qsTranslate("WapitituneUI", " Les demandes utilisent le forfait ChatGPT éligible. /playlist ne crée rien sans confirmation.")}

        }
    }

            Item {
                id:remoteInbox;Layout.fillWidth:true;Layout.fillHeight:true
                readonly property bool opened:root.centralView==="ai-inbox"&&!root.deviceView
                function open(){root.openCentralPane("ai-inbox")}
                function close(){if(opened)root.closeCentralView()}
                property string selectedId:""
        property string message:""
        readonly property var selected:root.remoteDrafts.find(d=>d.id===selectedId)||null
        onOpenedChanged:if(opened){root.refreshRemoteDrafts();selectedId="";inboxConfirm.checked=false;message=""}
        ColumnLayout{
            anchors.fill:parent;anchors.margins:18;spacing:8
            RowLayout{Layout.fillWidth:true;Label{text:qsTranslate("WapitituneUI", "Boîte de propositions");font.pixelSize:24;font.bold:true;Layout.fillWidth:true} Label{text:root.remoteLease.active?qsTranslate("WapitituneUI", "● Distant actif"):qsTranslate("WapitituneUI", "Distant inactif");color:root.palette.mid} ToolButton{icon.source:"qrc:/wapititune/icons/settings.svg";icon.width:18;icon.height:18;display:AbstractButton.IconOnly;Accessible.name:qsTranslate("WapitituneUI", "Paramètres de l’Aide IA");onClicked:root.openAiPreferences()}}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:qsTranslate("WapitituneUI", "Les propositions sont conservées sur cet ordinateur. Une approbation crée une nouvelle liste dans la bibliothèque; vous pouvez aussi les retirer.")}
            Label{visible:root.remoteDrafts.length===0;text:qsTranslate("WapitituneUI", "Aucune proposition en attente.");font.bold:true}
            RowLayout{Layout.fillWidth:true;Layout.fillHeight:true
                ListView{Layout.preferredWidth:Math.min(260,Math.max(145,remoteInbox.width*.33));Layout.fillHeight:true;clip:true;model:root.remoteDrafts
                    delegate:ItemDelegate{required property var modelData;width:ListView.view.width;text:modelData.name+" · "+modelData.tracks.length;highlighted:remoteInbox.selectedId===modelData.id;onClicked:{remoteInbox.selectedId=modelData.id;inboxConfirm.checked=false;remoteInbox.message=""}}
                }
                ColumnLayout{Layout.fillWidth:true;Layout.fillHeight:true
                    Label{Layout.fillWidth:true;elide:Text.ElideRight;font.bold:true;text:remoteInbox.selected?remoteInbox.selected.name:qsTranslate("WapitituneUI", "Choisissez une proposition")}
                    Label{Layout.fillWidth:true;visible:remoteInbox.selected&&remoteInbox.selected.status!=="pending";wrapMode:Text.WordWrap;color:"#b07020";text:qsTranslate("WapitituneUI", "Vérification nécessaire : cette liste a déjà été soumise. Vérifiez la bibliothèque avant de retirer la proposition.")}
                    ListView{Layout.fillWidth:true;Layout.fillHeight:true;clip:true;model:remoteInbox.selected?remoteInbox.selected.tracks:[]
                        delegate:Label{required property var modelData;required property int index;width:ListView.view.width;height:27;text:(index+1)+". "+modelData.title+" — "+modelData.artist;elide:Text.ElideRight;textFormat:Text.PlainText}
                    }
                    CheckBox{id:inboxConfirm;Layout.fillWidth:true;text:qsTranslate("WapitituneUI", "J’approuve la création de cette nouvelle liste.");enabled:!!remoteInbox.selected&&remoteInbox.selected.status==="pending"&&!backend.busy&&backend.nativeEditable}
                    RowLayout{Layout.fillWidth:true
                        Button{id:inboxApprove;text:qsTranslate("WapitituneUI", "Approuver");highlighted:true;enabled:inboxConfirm.checked&&inboxConfirm.enabled;onClicked:{const r=JSON.parse(backend.remoteQueueApprove(remoteInbox.selectedId,true));inboxConfirm.checked=false;remoteInbox.message=r.error||"Création demandée.";root.refreshRemoteDrafts()}}
                        Button{id:inboxReject;text:qsTranslate("WapitituneUI", "Retirer la proposition");enabled:!!remoteInbox.selected&&!backend.busy;onClicked:{const r=JSON.parse(backend.remoteQueueDiscard(remoteInbox.selectedId,true));remoteInbox.message=r.error||"Proposition retirée; bibliothèque intacte.";if(r.ok)remoteInbox.selectedId="";inboxConfirm.checked=false;root.refreshRemoteDrafts()}}
                    }
                }
            }
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;textFormat:Text.PlainText;text:remoteInbox.message}
            Button{text:qsTranslate("WapitituneUI", "Fermer");Layout.alignment:Qt.AlignRight;onClicked:remoteInbox.close()}
        }
    }

            Item {
                id:aiHelpDialog;Layout.fillWidth:true;Layout.fillHeight:true
                readonly property bool opened:root.centralView==="ai-fixture"&&!root.deviceView
                property var fixtureRows:[]
                function open(){
                    if(backend.smokeCapture.length>0&&backend.aiHelpSmokeAllowed()){
                        const selected=root.selectedRows()
                        fixtureRows=selected.length?selected:root.trackRows.slice(0,100)
                        root.openCentralPane("ai-fixture")
                    }
                }
                function close(){if(opened)root.closeCentralView()}
                property var review:({})
        property string journal:""
        property string bridgeDirectory:""
        property bool expert:false
        function clearSession(){
            backend.aiHelpCancel();bridgeDirectory="";aiExport.text="";aiInput.text="";review=({});aiConfirm.checked=false
        }
        function openPreferences(){aiHelpDialog.close();root.openAiPreferences()}
        onOpenedChanged:if(opened){
            backend.aiHelpEnable(backend.aiOptIn);clearSession();aiCatalogMode.checked=false;aiPrompt.text="";expert=false
            journal=backend.aiOptIn?"Préparez une demande locale. Aucun accès actif.":"Aide IA désactivée dans les préférences."
            if(backend.aiOptIn)aiPrompt.forceActiveFocus()
        } else {backend.aiHelpEnable(false);clearSession();aiPrompt.text="";journal=""}
        Connections{target:backend;function onAiOptInChanged(){
            if(aiHelpDialog.opened){aiHelpDialog.bridgeDirectory="";aiExport.text="";aiInput.text="";aiHelpDialog.review=({});aiConfirm.checked=false;aiHelpDialog.journal=backend.aiOptIn?"Préparez une demande locale.":"Accès révoqué : Aide IA désactivée."}
        }}
        ColumnLayout{
            anchors.fill:parent;anchors.margins:18;spacing:8
            Label{Layout.fillWidth:true;font.bold:true;wrapMode:Text.WordWrap;text:backend.aiOptIn?qsTranslate("WapitituneUI", "Votre demande musicale"):qsTranslate("WapitituneUI", "Aide IA désactivée")}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;text:backend.aiOptIn?qsTranslate("WapitituneUI", "Écrivez ce que vous voulez faire (par exemple une liste de rock québécois). Le texte reste local, en attente d’un assistant connecté. Cette demande utilise uniquement le pont local, sans envoyer de données au compte ChatGPT."):qsTranslate("WapitituneUI", "Activez l’option dans Préférences → Aide IA. Vous devrez quand même autoriser chaque demande pendant 5 minutes.")}
            Button{visible:!backend.aiOptIn;text:qsTranslate("WapitituneUI", "Ouvrir les préférences Aide IA…");onClicked:aiHelpDialog.openPreferences()}
            Button{visible:backend.aiOptIn;text:qsTranslate("WapitituneUI", "Compte ChatGPT…");onClicked:{aiHelpDialog.close();siwcAccount.open()}}
            Button{visible:backend.aiOptIn;text:qsTranslate("WapitituneUI", "Demande via mon compte ChatGPT…");onClicked:{const status=JSON.parse(backend.siwcPoll());aiHelpDialog.close();if(status.account&&status.account.plan)siwcPlaylist.open();else siwcAccount.open()}}


            ScrollView{visible:backend.aiOptIn;Layout.fillWidth:true;Layout.preferredHeight:100;clip:true
                TextArea{id:aiPrompt;enabled:backend.aiOptIn&&!aiHelpDialog.bridgeDirectory.length;placeholderText:qsTranslate("WapitituneUI", "Ex. Fais une liste de mes compositions, puis propose-moi une liste de rock des années 70.");wrapMode:TextEdit.Wrap;selectByMouse:true;textFormat:TextEdit.PlainText;Accessible.name:qsTranslate("WapitituneUI", "Demande à l’assistant local")}
            }
            CheckBox{id:aiCatalogMode;visible:backend.aiOptIn;enabled:backend.aiOptIn&&backend.catalog.length>0&&!aiHelpDialog.bridgeDirectory.length;text:qsTranslate("WapitituneUI", "Autoriser la recherche dans les métadonnées de toute la bibliothèque (5 min)");onToggled:{aiHelpDialog.clearSession();aiHelpDialog.journal=checked?"Mode catalogue choisi. Autorisez chaque demande en cliquant sur Envoyer.":"Mode sélection uniquement."}}
            Label{visible:backend.aiOptIn;Layout.fillWidth:true;wrapMode:Text.WordWrap;text:aiCatalogMode.checked?qsTranslate("WapitituneUI", "Catalogue : titre, artiste, album, genre, durée, année, note, nombre d’écoutes et identifiant persistant si disponible. Aucun chemin ni audio."):qsTranslate("WapitituneUI", "Sélection : ")+aiHelpDialog.fixtureRows.length+qsTranslate("WapitituneUI", " morceau(x), titre, artiste, album, genre, durée et alias temporaire. Aucun chemin ni audio.")}
            RowLayout{
                Layout.fillWidth:true;visible:backend.aiOptIn
                Button{id:aiSend;text:qsTranslate("WapitituneUI", "Envoyer à l’assistant local (5 min)");highlighted:true
                    enabled:backend.aiOptIn&&aiPrompt.text.trim().length>0&&aiPrompt.text.length<=8192&&!aiHelpDialog.bridgeDirectory.length&&!backend.busy&&(aiCatalogMode.checked?backend.catalog.length>0:aiHelpDialog.fixtureRows.length>0&&aiHelpDialog.fixtureRows.length<=100)
                    onClicked:{
                        aiHelpDialog.clearSession()
                        const result=JSON.parse(backend.aiBridgeStartPrompt(aiPrompt.text,aiCatalogMode.checked,JSON.stringify(aiHelpDialog.fixtureRows.map(r=>String(r.track_id))),true))
                        if(result.error){aiHelpDialog.journal=result.error;return}
                        aiHelpDialog.bridgeDirectory=result.directory;aiHelpDialog.journal=qsTranslate("WapitituneUI","En attente de l’assistant local. Demande préparée, aucune transmission vers Internet.")
                    }}
                Button{id:aiBridgeRevoke;text:qsTranslate("WapitituneUI", "Révoquer");enabled:aiHelpDialog.bridgeDirectory.length>0;onClicked:{backend.aiBridgeRevoke();aiHelpDialog.clearSession();aiHelpDialog.journal=qsTranslate("WapitituneUI","Accès révoqué.")}}
            }
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;visible:backend.aiOptIn&&!aiHelpDialog.bridgeDirectory.length;text:qsTranslate("WapitituneUI", "Ne saisissez pas de mot de passe ni de clé secrète. L’assistant doit être connecté localement à votre session Linux.")}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;visible:aiHelpDialog.bridgeDirectory.length>0;textFormat:Text.PlainText;text:aiHelpDialog.review.tracks?qsTranslate("WapitituneUI", "Proposition reçue : vérifiez la liste avant de la créer."):qsTranslate("WapitituneUI", "Session privée autorisée · 5 minutes maximum. Demandez à votre assistant local de lire la demande Wapititune.")}
            Timer{interval:220;repeat:true;running:aiHelpDialog.opened&&aiHelpDialog.bridgeDirectory.length>0
                onTriggered:{
                    const result=JSON.parse(backend.aiBridgePoll())
                    if(!result.active){aiHelpDialog.clearSession();aiHelpDialog.journal=qsTranslate("WapitituneUI","Autorisation locale expirée ou révoquée.");return}
                    if(result.proposal){aiInput.text=result.proposal;aiReview.clicked();aiConfirm.checked=false;aiHelpDialog.journal=qsTranslate("WapitituneUI","Proposition reçue. Vérifiez le nom et l’ordre avant de confirmer.")}
                }
            }
            CheckBox{visible:backend.aiOptIn;text:qsTranslate("WapitituneUI", "Détails techniques / copier-coller manuel");checked:aiHelpDialog.expert;onToggled:aiHelpDialog.expert=checked}
            RowLayout{
                visible:aiHelpDialog.expert&&backend.aiOptIn;Layout.fillWidth:true
                Button{id:aiPrepare;text:qsTranslate("WapitituneUI", "Préparer la sélection (JSON)");enabled:backend.aiOptIn&&!aiCatalogMode.checked&&!backend.busy&&aiHelpDialog.fixtureRows.length>0&&aiHelpDialog.fixtureRows.length<=100&&!aiHelpDialog.bridgeDirectory.length;onClicked:{
                    aiHelpDialog.clearSession()
                    const v=JSON.parse(backend.aiHelpExport(JSON.stringify(aiHelpDialog.fixtureRows.map(r=>String(r.track_id)))))
                    if(v.error){aiHelpDialog.journal=v.error;return}
                    aiExport.text=JSON.stringify(v,null,2);aiHelpDialog.journal=v.tracks.length+qsTranslate("WapitituneUI"," métadonnée(s) préparée(s), aucune transmission.")
                }}
                Button{id:aiBridgeStart;text:qsTranslate("WapitituneUI", "Autoriser le pont technique (5 min)");enabled:backend.aiOptIn&&(aiCatalogMode.checked?backend.catalog.length>0:aiExport.text.length>0)&&!aiHelpDialog.bridgeDirectory.length&&!backend.busy;onClicked:{
                    const result=JSON.parse(aiCatalogMode.checked?backend.aiBridgeStartCatalog(true):backend.aiBridgeStart())
                    if(result.error){aiHelpDialog.journal=result.error;return}
                    aiHelpDialog.bridgeDirectory=result.directory;aiHelpDialog.journal=qsTranslate("WapitituneUI","Pont local autorisé. La création reste à confirmer ici.")
                }}
            }
            Label{visible:aiHelpDialog.expert&&aiHelpDialog.bridgeDirectory.length>0;Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;textFormat:Text.PlainText;text:qsTranslate("WapitituneUI", "Session privée : ")+aiHelpDialog.bridgeDirectory}
            ScrollView{visible:aiHelpDialog.expert&&!aiCatalogMode.checked;Layout.fillWidth:true;Layout.fillHeight:true;Layout.minimumHeight:55;clip:true
                TextArea{id:aiExport;readOnly:true;selectByMouse:true;wrapMode:TextEdit.Wrap;textFormat:TextEdit.PlainText;placeholderText:qsTranslate("WapitituneUI", "Sélection JSON. Identifiants temporaires ; aucun chemin.")}
            }
            ScrollView{visible:aiHelpDialog.expert;Layout.fillWidth:true;Layout.fillHeight:true;Layout.minimumHeight:55;clip:true
                TextArea{id:aiInput;enabled:backend.aiOptIn&&(aiExport.text.length>0||aiHelpDialog.bridgeDirectory.length>0);selectByMouse:true;wrapMode:TextEdit.Wrap;textFormat:TextEdit.PlainText;placeholderText:qsTranslate("WapitituneUI", "Proposition JSON (session, name, tracks)");onTextChanged:{aiHelpDialog.review=({});aiConfirm.checked=false}}
            }
            Button{id:aiReview;visible:aiHelpDialog.expert;text:qsTranslate("WapitituneUI", "Vérifier la proposition JSON");enabled:aiInput.enabled&&aiInput.text.length>0&&aiInput.text.length<=32768&&!backend.busy;onClicked:{
                aiConfirm.checked=false
                const v=JSON.parse(backend.aiHelpReview(aiInput.text))
                aiHelpDialog.review=v.error?({}):v
                aiHelpDialog.journal=v.error||("Proposition vérifiée : "+v.tracks.length+" occurrence(s). Aucun changement.")
            }}
            ScrollView{Layout.fillWidth:true;Layout.fillHeight:true;Layout.minimumHeight:55;clip:true;visible:!!aiHelpDialog.review.tracks
                TextArea{id:aiOrder;readOnly:true;selectByMouse:true;textFormat:TextEdit.PlainText;wrapMode:TextEdit.Wrap;text:aiHelpDialog.review.tracks?aiHelpDialog.review.name+"\n"+aiHelpDialog.review.tracks.map((r,i)=>(i+1)+". "+r.title+" — "+r.artist).join("\n"):""}
            }
            Item{Layout.fillHeight:true;visible:!aiHelpDialog.expert&&!aiHelpDialog.review.tracks}
            Label{Layout.fillWidth:true;wrapMode:Text.WordWrap;visible:backend.directReadonly&&!backend.nativeEditable;text:qsTranslate("WapitituneUI", "ITL historique : consultation seulement. Créez une copie modifiable pour enregistrer une liste.")}
            CheckBox{id:aiConfirm;visible:!!aiHelpDialog.review.tracks;text:qsTranslate("WapitituneUI", "J’ai vérifié le nom et l’ordre ; je confirme une nouvelle liste uniquement");enabled:backend.aiOptIn&&!!aiHelpDialog.review.tracks&&(!backend.directReadonly||backend.nativeEditable)}
            Label{Layout.fillWidth:true;textFormat:Text.PlainText;wrapMode:Text.WordWrap;text:aiHelpDialog.journal}
            RowLayout{Layout.fillWidth:true;Item{Layout.fillWidth:true}
                Button{id:aiClose;text:qsTranslate("WapitituneUI", "Fermer");onClicked:aiHelpDialog.close()}
                Button{id:aiCreate;visible:!!aiHelpDialog.review.tracks;text:qsTranslate("WapitituneUI", "Créer la liste");highlighted:true;enabled:aiConfirm.enabled&&aiConfirm.checked&&!backend.busy;onClicked:{
                    const accepted=backend.aiHelpApply(aiConfirm.checked)
                    aiHelpDialog.clearSession()
                    aiHelpDialog.journal=accepted?qsTranslate("WapitituneUI","Création demandée. Consultez l’état de la bibliothèque."):root.displayStatus
                }}
            }
        }
    }

        }
    }
    }
    ResizeGrip{id:bodyLeftGrip;anchors.left:parent.left;anchors.top:parent.top;anchors.bottom:parent.bottom;width:5;resizeEdges:Qt.LeftEdge;cursorShape:Qt.SizeHorCursor}
    ResizeGrip{id:bodyRightGrip;anchors.right:parent.right;anchors.top:parent.top;anchors.bottom:parent.bottom;width:5;resizeEdges:Qt.RightEdge;cursorShape:Qt.SizeHorCursor}
    footer: ToolBar {
        id:chromeFooter
        visible:!root.miniPlayer
        background:Rectangle{color:root.palette.button;radius:root.windowCornerRadius;antialiasing:radius>0}
        implicitHeight:root.miniPlayer?0:Math.max(42,footerContents.implicitHeight+12)
        ResizeGrip{id:bottomWindowGrip;x:8;y:parent.height-5;width:parent.width-16;height:5;resizeEdges:Qt.BottomEdge;cursorShape:Qt.SizeVerCursor}
        ResizeGrip{x:0;y:parent.height-8;width:8;height:8;resizeEdges:Qt.BottomEdge|Qt.LeftEdge;cursorShape:Qt.SizeBDiagCursor}
        ResizeGrip{x:parent.width-8;y:parent.height-8;width:8;height:8;resizeEdges:Qt.BottomEdge|Qt.RightEdge;cursorShape:Qt.SizeFDiagCursor}
        ResizeGrip{x:0;y:0;width:5;height:Math.max(0,parent.height-8);resizeEdges:Qt.LeftEdge;cursorShape:Qt.SizeHorCursor}
        ResizeGrip{x:parent.width-5;y:0;width:5;height:Math.max(0,parent.height-8);resizeEdges:Qt.RightEdge;cursorShape:Qt.SizeHorCursor}
        RowLayout {
            id:footerContents;anchors.fill: parent; anchors.leftMargin:8;anchors.rightMargin:8;anchors.topMargin:6;anchors.bottomMargin:6;spacing:10
            BusyIndicator { running: backend.busy; visible: backend.busy; Layout.preferredWidth: 24; Layout.preferredHeight: 24 }
            Label {Layout.fillWidth:true;text:root.displayStatus;elide:Text.ElideRight;ToolTip.visible:statusHover.hovered;ToolTip.text:root.displayStatus;HoverHandler{id:statusHover}}
            Button {id:cancelScanButton; text: qsTranslate("WapitituneUI", "Annuler"); visible: backend.busy; onClicked: backend.cancel() }
        }
    }
}
