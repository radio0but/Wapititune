// SPDX-License-Identifier: AGPL-3.0-only
//! Native Qt QObject backed entirely by the shared Rust catalog and import
//! engine. QML only renders bounded result pages and interaction controls.
#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("capture.h");
        fn capture_native_window(path: &QString) -> bool;
        fn thumbnail_uri(data:&QString)->QString;
        fn simulate_native_drag(x:f64,y:f64,dx:f64,dy:f64)->bool;
        fn simulate_native_click(x:f64,y:f64,modifiers:i32)->bool;
        fn simulate_native_key(key:i32,modifiers:i32,text:&QString)->bool;
        fn simulate_native_url_drop(x:f64,y:f64,payload:&QString,commit:bool)->bool;
        fn startup_library_modifier_pressed()->bool;
        include!("desktop.h");
        include!("cxx-qt-lib/qqmlapplicationengine.h");
        type QQmlApplicationEngine = cxx_qt_lib::QQmlApplicationEngine;
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
        fn enable_window_alpha();
        fn set_wapititune_application_identity();
        fn refresh_native_shadow()->bool;
        fn load_qml_checked(engine:Pin<&mut QQmlApplicationEngine>,url:&QUrl)->bool;
        fn reveal_local_file(uri:&QString,directory:&QString)->bool;
        fn copy_location_text(text:&QString)->bool;
        fn test_offscreen_clipboard_text()->QString;
        fn native_menu_host_available()->bool;
        fn native_menu_exported()->bool;
    }
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, rows)]
        #[qproperty(QString, playlists)]
        #[qproperty(bool, playlist_artwork_mode, cxx_name="playlistArtworkMode")]
        #[qproperty(QString, playlist_summary, cxx_name="playlistSummary")]
        #[qproperty(bool, playlist_summary_pending, cxx_name="playlistSummaryPending")]
        #[qproperty(QString, status)]
        #[qproperty(QString, heading)]
        #[qproperty(QString, catalog)]
        #[qproperty(QString, bridge_report, cxx_name = "bridgeReport")]
        #[qproperty(QString, lab_report, cxx_name = "labReport")]
        #[qproperty(QString, usb_report, cxx_name = "usbReport")]
        #[qproperty(QString, usb_model, cxx_name = "usbModel")]
        #[qproperty(QString, selection_report, cxx_name = "selectionReport")]
        #[qproperty(QString, ios_snapshot_report, cxx_name = "iosSnapshotReport")]
        #[qproperty(QString, playlist_import_report, cxx_name = "playlistImportReport")]
        #[qproperty(QString, recommendation_report, cxx_name="recommendationReport")]
        #[qproperty(QString, recording_candidates, cxx_name="recordingCandidates")]
        #[qproperty(QString, ios_review_report, cxx_name = "iosReviewReport")]
        #[qproperty(QString, sort_key, cxx_name = "sortKey")]
        #[qproperty(bool, sort_descending, cxx_name = "sortDescending")]
        #[qproperty(QString, album_thumbs, cxx_name = "albumThumbs")]
        #[qproperty(QString, artist_detail, cxx_name = "artistDetail")]
        #[qproperty(bool, thumbs_pending, cxx_name = "thumbsPending")]
        #[qproperty(i32, thumb_epoch, cxx_name="thumbEpoch")]
        #[qproperty(bool, busy)]
        #[qproperty(bool, can_import_bridge, cxx_name = "canImportBridge")]
        #[qproperty(bool, can_previous, cxx_name = "canPrevious")]
        #[qproperty(i32, page_index, cxx_name="pageIndex")]
        #[qproperty(i32, page_count, cxx_name="pageCount")]
        #[qproperty(bool, can_next, cxx_name = "canNext")]
        #[qproperty(QString, smoke_capture, cxx_name = "smokeCapture")]
        #[qproperty(bool, smoke_playback, cxx_name = "smokePlayback")]
        #[qproperty(bool, local_editable, cxx_name = "localEditable")]
        #[qproperty(bool, can_undo_playlist, cxx_name = "canUndoPlaylist")]
        #[qproperty(bool, selected_playlist, cxx_name = "selectedPlaylist")]
        #[qproperty(i32, selected_ordinal, cxx_name = "selectedOrdinal")]
        #[qproperty(QString, playlist_revision, cxx_name="playlistRevision")]
        #[qproperty(bool, smoke_playlist, cxx_name = "smokePlaylist")]
        #[qproperty(QString, media_category, cxx_name = "mediaCategory")]
        #[qproperty(QString, facet_rows, cxx_name = "facetRows")]
        #[qproperty(bool, smoke_facet, cxx_name = "smokeFacet")]
        #[qproperty(bool, copy_mode, cxx_name = "copyMode")]
        #[qproperty(QString, media_parent, cxx_name = "mediaParent")]
        #[qproperty(QString, media_name, cxx_name = "mediaName")]
        #[qproperty(f64, preferred_volume, cxx_name = "preferredVolume")]
        #[qproperty(bool, remember_playback, cxx_name="rememberPlayback")]
        #[qproperty(bool, resume_available, cxx_name="resumeAvailable")]
        #[qproperty(QString, table_layout, cxx_name="tableLayout")]
        #[qproperty(QString, library_name, cxx_name="libraryName")]
        #[qproperty(QString, append_report, cxx_name="appendReport")]
        #[qproperty(QString, location_report, cxx_name="locationReport")]
        #[qproperty(QString, location_result, cxx_name="locationResult")]
        #[qproperty(QString, location_undo, cxx_name="locationUndo")]
        #[qproperty(QString, removal_preview, cxx_name="removalPreview")]
        #[qproperty(QString, removal_result, cxx_name="removalResult")]
        #[qproperty(QString, removal_undo, cxx_name="removalUndo")]
        #[qproperty(QString, triage_summary, cxx_name="triageSummary")]
        #[qproperty(QString, recent_libraries, cxx_name="recentLibraries")]
        #[qproperty(bool, library_chooser_requested, cxx_name="libraryChooserRequested")]
        #[qproperty(QString, smoke_capture_mode, cxx_name = "smokeCaptureMode")]
        #[qproperty(bool, experimental_itl, cxx_name = "experimentalItl")]
        #[qproperty(bool, direct_readonly, cxx_name = "directReadonly")]
        type LibraryController = super::Controller;
        #[qinvokable]
        fn initialize(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="smokeRecommendationSeed"]
        fn smoke_recommendation_seed(&self)->QString;
        #[qinvokable]
        #[cxx_name="generateRecommendationPlaylist"]
        fn generate_recommendation_playlist(self:Pin<&mut Self>,seed:&QString);
        #[qinvokable]
        #[cxx_name="refreshRecommendationPlaylist"]
        fn refresh_recommendation_playlist(self:Pin<&mut Self>,ordinal:i32,seed:&QString,limit:i32);
        #[qinvokable]
        #[cxx_name="displayLocalPath"]
        fn display_local_path(&self,path:&QString)->QString;
        #[qinvokable]
        #[cxx_name="parentLocalPath"]
        fn parent_local_path(&self,path:&QString)->QString;
        #[qinvokable]
        #[cxx_name="nativeWindowShadow"]
        fn native_window_shadow(&self)->bool;
        #[qinvokable]
        #[cxx_name="startupLibraryModifier"]
        fn startup_library_modifier(&self)->bool;
        #[qinvokable]
        #[cxx_name="dismissLibraryChooser"]
        fn dismiss_library_chooser(self:Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="smokeDropPayload"]
        fn smoke_drop_payload(&self)->QString;
        #[qinvokable]
        #[cxx_name="smokeUrlDrop"]
        fn smoke_url_drop(&self,x:f64,y:f64,payload:&QString,commit:bool)->bool;
        #[qinvokable]
        #[cxx_name="smokeFolderChoice"]
        fn smoke_folder_choice(&self)->QString;
        #[qinvokable]
        #[cxx_name="validImportFolder"]
        fn valid_import_folder(&self,path:&QString)->bool;
        #[qinvokable]
        #[cxx_name="previewRecommendations"]
        fn preview_recommendations(self:Pin<&mut Self>,seed:&QString,online:bool);
        #[qinvokable]
        #[cxx_name="createRecommendationPlaylist"]
        fn create_recommendation_playlist(self:Pin<&mut Self>,name:&QString)->bool;
        #[qinvokable]
        #[cxx_name="searchRecordingCandidates"]
        fn search_recording_candidates(self:Pin<&mut Self>,seed:&QString);
        #[qinvokable]
        #[cxx_name="associateRecordingMbid"]
        fn associate_recording_mbid(self:Pin<&mut Self>,seed:&QString,mbid:&QString)->bool;
        #[qinvokable]
        #[cxx_name="clearTriage"]
        fn clear_triage(self:Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="reviewTriage"]
        fn review_triage(self:Pin<&mut Self>,mode:&QString);
        #[qinvokable]
        #[cxx_name="triagePage"]
        fn triage_page(self:Pin<&mut Self>,category:&QString,offset:i32,query:&QString)->QString;
        #[qinvokable]
        #[cxx_name="exportTriage"]
        fn export_triage(self:Pin<&mut Self>,destination:&QString);
        #[qinvokable]
        #[cxx_name="previewTrackRemoval"]
        fn preview_track_removal(self:Pin<&mut Self>,ids:&QString);
        #[qinvokable]
        #[cxx_name="applyTrackRemoval"]
        fn apply_track_removal(self:Pin<&mut Self>,ids:&QString,token:&QString);
        #[qinvokable]
        #[cxx_name="undoTrackRemoval"]
        fn undo_track_removal(self:Pin<&mut Self>,batch:&QString);
        #[qinvokable]
        #[cxx_name = "openCatalog"]
        fn open_catalog(self: Pin<&mut Self>, path: &QString);
        #[qinvokable]
        #[cxx_name="openItlDirect"]
        fn open_itl_direct(self: Pin<&mut Self>, source: &QString, old_prefix: &QString, new_root: &QString);
        #[qinvokable]
        #[cxx_name="createEmptyCatalog"]
        fn create_empty_catalog(self:Pin<&mut Self>,dest:&QString,name:&QString);
        #[qinvokable]
        #[cxx_name="smokeEmptyPath"]
        fn smoke_empty_path(&self)->QString;
        #[qinvokable]
        #[cxx_name="smokeExportPath"]
        fn smoke_export_path(&self)->QString;

        #[qinvokable]
        fn search(self: Pin<&mut Self>, query: &QString);
        #[qinvokable]
        #[cxx_name = "selectPlaylist"]
        fn select_playlist(self: Pin<&mut Self>, ordinal: i32, title: &QString);
        #[qinvokable]
        #[cxx_name="goToPage"]
        fn go_to_page(self:Pin<&mut Self>,index:i32);
        #[qinvokable]
        fn previous(self: Pin<&mut Self>);
        #[qinvokable]
        fn next(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="rememberPosition"]
        fn remember_position(self:Pin<&mut Self>,track:&QString,pid:&QString,position:i32);
        #[qinvokable]
        #[cxx_name="resumeCandidate"]
        fn resume_candidate(self:Pin<&mut Self>)->QString;
        #[qinvokable]
        #[cxx_name="clearResume"]
        fn clear_resume(self:Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "capturePlaybackScope"]
        fn capture_playback_scope(self:Pin<&mut Self>,artist_mode:bool,artist:&QString,artist_offset:i32)->QString;
        #[qinvokable]
        #[cxx_name = "playbackPage"]
        fn playback_page(self:Pin<&mut Self>,offset:i32)->QString;
        #[qinvokable]
        #[cxx_name="beginShuffle"]
        fn begin_shuffle(self:Pin<&mut Self>,index:i32,track:&QString,position:&QString)->QString;
        #[qinvokable]
        #[cxx_name="takeShuffle"]
        fn take_shuffle(self:Pin<&mut Self>,repeat_all:bool)->QString;
        #[qinvokable]
        #[cxx_name="clearShuffle"]
        fn clear_shuffle(self:Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name="navigationSnapshot"]
        fn navigation_snapshot(&self)->QString;
        #[qinvokable]
        #[cxx_name="restoreNavigation"]
        fn restore_navigation(self:Pin<&mut Self>,snapshot:&QString)->bool;


        #[qinvokable]
        #[cxx_name = "createItlFromFolder"]
        fn create_itl_from_folder(self:Pin<&mut Self>,source:&QString,dest:&QString);
        #[qinvokable]
        #[cxx_name = "defaultItlLocation"]
        fn default_itl_location(&self)->QString;
        #[qinvokable]
        #[cxx_name = "createCustomEmptyItl"]
        fn create_custom_empty_itl(self:Pin<&mut Self>,directory:&QString);
        #[qinvokable]
        #[cxx_name = "importFolder"]
        fn import_folder(self: Pin<&mut Self>, source: &QString, dest: &QString);
        #[qinvokable]
        #[cxx_name="appendFolder"]
        fn append_folder(self:Pin<&mut Self>,source:&QString);
        #[qinvokable]
        #[cxx_name="appendFiles"]
        fn append_files(self:Pin<&mut Self>,sources:&QString);
        #[qinvokable]
        #[cxx_name="appendDroppedPaths"]
        fn append_dropped_paths(self:Pin<&mut Self>,sources:&QString)->bool;
        #[qinvokable]
        #[cxx_name="appendManagedFolder"]
        fn append_managed_folder(self:Pin<&mut Self>,source:&QString,parent:&QString,name:&QString);
        #[qinvokable]
        #[cxx_name="appendManagedFiles"]
        fn append_managed_files(self:Pin<&mut Self>,sources:&QString,parent:&QString,name:&QString);


        #[qinvokable]
        #[cxx_name="previewLocations"]
        fn preview_locations(self:Pin<&mut Self>,rules:&QString);
        #[qinvokable]
        #[cxx_name="applyLocations"]
        fn apply_locations(self:Pin<&mut Self>,rules:&QString,token:&QString,replace_existing:bool);
        #[qinvokable]
        #[cxx_name="exportLocationReport"]
        fn export_location_report(self:Pin<&mut Self>,rules:&QString,token:&QString,destination:&QString);
        #[qinvokable]
        #[cxx_name="undoLocations"]
        fn undo_locations(self:Pin<&mut Self>,batch:&QString);
        #[qinvokable]
        #[cxx_name="smokeLocationRules"]
        fn smoke_location_rules(&self)->QString;
        #[qinvokable]
        #[cxx_name="mediaDirectory"]
        fn media_directory(self:Pin<&mut Self>,track:&QString)->QString;
        #[qinvokable]
        #[cxx_name="revealMedia"]
        fn reveal_media(self:Pin<&mut Self>,track:&QString)->bool;
        #[qinvokable]
        #[cxx_name="nativeMenuHost"]
        fn native_menu_host(&self)->bool;
        #[qinvokable]
        #[cxx_name="nativeMenuExported"]
        fn native_menu_exported(&self)->bool;
        #[qinvokable]
        #[cxx_name="copyLocationText"]
        fn copy_location_text(self:Pin<&mut Self>,text:&QString)->bool;
        #[qinvokable]
        #[cxx_name="smokeClipboardText"]
        fn smoke_clipboard_text(&self)->QString;
        #[qinvokable]
        #[cxx_name = "importItl"]
        fn import_itl(
            self: Pin<&mut Self>,
            source: &QString,
            dest: &QString,
            old_prefix: &QString,
            new_root: &QString,
        );
        #[qinvokable]
        #[cxx_name = "importXml"]
        fn import_xml(self: Pin<&mut Self>, source: &QString, dest: &QString);
        #[qinvokable]
        #[cxx_name="importXmlMapped"]
        fn import_xml_mapped(self:Pin<&mut Self>,source:&QString,dest:&QString,old_prefix:&QString,new_root:&QString);

        #[qinvokable]
        #[cxx_name="optimizeSearch"]
        fn optimize_search(self:Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="previewPlaylistXml"]
        fn preview_playlist_xml(self:Pin<&mut Self>,source:&QString);
        #[qinvokable]
        #[cxx_name="applyPlaylistXml"]
        fn apply_playlist_xml(self:Pin<&mut Self>,source:&QString,token:&QString,allow_same_name:bool);
        #[qinvokable]
        #[cxx_name="smokePlaylistXml"]
        fn smoke_playlist_xml(&self)->QString;
        #[qinvokable]
        #[cxx_name="exportPlaylistXml"]
        fn export_playlist_xml(self:Pin<&mut Self>,ordinal:i32,dest:&QString);
        #[qinvokable]
        #[cxx_name = "exportXml"]
        fn export_xml(self: Pin<&mut Self>, dest: &QString);
        #[qinvokable]
        #[cxx_name = "bridgePreview"]
        fn bridge_preview(self: Pin<&mut Self>, source: &QString, snapshot: &QString);
        #[qinvokable]
        #[cxx_name = "bridgeImport"]
        fn bridge_import(
            self: Pin<&mut Self>,
            source: &QString,
            snapshot: &QString,
            dest: &QString,
        );
        #[qinvokable]
        #[cxx_name = "runLab"]
        fn run_lab(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="runLabProfile"]
        fn run_lab_profile(self:Pin<&mut Self>,target:&QString,capacity:i32,fault:&QString);

        #[qinvokable]
        #[cxx_name = "trackInfo"]
        fn track_info(self: Pin<&mut Self>, id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name="metadataSummary"]
        fn metadata_summary(self:Pin<&mut Self>,ids:&QString)->QString;
        #[qinvokable]
        #[cxx_name="undoTrackBatch"]
        fn undo_track_batch(self:Pin<&mut Self>,ids:&QString)->bool;

        #[qinvokable]
        #[cxx_name = "editTrackInfo"]
        fn edit_track_info(self: Pin<&mut Self>, ids: &QString, patch: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "undoTrackInfo"]
        fn undo_track_info(self: Pin<&mut Self>, id: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "coverUri"]
        fn cover_uri(self: Pin<&mut Self>, id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "setCover"]
        fn set_cover(self: Pin<&mut Self>, id: &QString, source: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "removeCover"]
        fn remove_cover(self: Pin<&mut Self>, id: &QString) -> bool;
        #[qinvokable]
        #[cxx_name="restoreCoverDefault"]
        fn restore_cover_default(self:Pin<&mut Self>,id:&QString)->bool;
        #[qinvokable]
        #[cxx_name="refreshArtwork"]
        fn refresh_artwork(self:Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "exportCover"]
        fn export_cover(self: Pin<&mut Self>, id: &QString, dest: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "smokeCoverPath"]
        fn smoke_cover_path(&self) -> QString;
        #[qinvokable]
        #[cxx_name = "tagPreview"]
        fn tag_preview(self: Pin<&mut Self>, id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "exportTaggedCopy"]
        fn export_tagged_copy(self: Pin<&mut Self>,id:&QString,dest:&QString,cover:bool);
        #[qinvokable]
        #[cxx_name = "smokeTagPath"]
        fn smoke_tag_path(&self) -> QString;
        #[qinvokable]
        #[cxx_name="smokeAppendPath"]
        fn smoke_append_path(&self)->QString;
        #[qinvokable]
        #[cxx_name = "discoverUsb"]
        fn discover_usb(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "inspectUsb"]
        fn inspect_usb(self: Pin<&mut Self>, fingerprint:&QString);
        #[qinvokable]
        #[cxx_name = "syncFacets"]
        fn sync_facets(self:Pin<&mut Self>, kind:&QString,query:&QString,offset:i32)->QString;
        #[qinvokable]
        #[cxx_name = "previewMusic"]
        fn preview_music(self:Pin<&mut Self>,selection:&QString);
        #[qinvokable]
        #[cxx_name = "sortTracks"]
        fn sort_tracks(self:Pin<&mut Self>,key:&QString);
        #[qinvokable]
        #[cxx_name = "filterColumns"]
        fn filter_columns(self:Pin<&mut Self>,json:&QString);
        #[qinvokable]
        #[cxx_name = "columnGroups"]
        fn column_groups(self:Pin<&mut Self>,dimension:&QString,filters:&QString,offset:i32)->QString;
        #[qinvokable]
        #[cxx_name = "appendTracks"]
        fn append_tracks(self:Pin<&mut Self>,ordinal:i32,ids:&QString);
        #[qinvokable]
        #[cxx_name = "requestThumbnail"]
        fn request_thumbnail(self:Pin<&mut Self>,id:&QString);
        #[qinvokable]
        #[cxx_name="requestAlbumThumbnail"]
        fn request_album_thumbnail(self:Pin<&mut Self>,id:&QString);
        #[qinvokable]
        #[cxx_name = "pollThumbnails"]
        fn poll_thumbnails(self:Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "smokeDrag"]
        fn smoke_drag(&self,x:f64,y:f64,dx:f64,dy:f64)->bool;
        #[qinvokable]
        #[cxx_name="smokeKey"]
        fn smoke_key(&self,key:i32,modifiers:i32,text:&QString)->bool;
        #[qinvokable]
        #[cxx_name="smokeClick"]
        fn smoke_click(&self,x:f64,y:f64,modifiers:i32)->bool;
        #[qinvokable]
        #[cxx_name = "inspectIosSnapshot"]
        fn inspect_ios_snapshot(self:Pin<&mut Self>,source:&QString,wal:&QString,checkpointed:bool,playlist:&QString);
        #[qinvokable]
        #[cxx_name = "smokeIosDb"]
        fn smoke_ios_db(&self)->QString;
        #[qinvokable]
        #[cxx_name = "smokeIosWal"]
        fn smoke_ios_wal(&self)->QString;
        #[qinvokable]
        #[cxx_name = "reviewIosSnapshot"]
        fn review_ios_snapshot(self:Pin<&mut Self>,source:&QString,wal:&QString,checkpointed:bool,playlist:&QString);
        #[qinvokable]
        #[cxx_name = "importReviewedIos"]
        fn import_reviewed_ios(self:Pin<&mut Self>,source:&QString,wal:&QString,checkpointed:bool,playlist:&QString,token:&QString,name:&QString,confirmed:bool);
        #[qinvokable]
        #[cxx_name="savePlaylistPresentation"]
        fn save_playlist_presentation(self:Pin<&mut Self>,songs:bool);
        #[qinvokable]
        #[cxx_name="pollPlaylistSummary"]
        fn poll_playlist_summary(self:Pin<&mut Self>);
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
        #[qinvokable]
        fn cancel(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "mediaUri"]
        fn media_uri(self: Pin<&mut Self>, track_id: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "captureSmoke"]
        fn capture_smoke(&self) -> bool;
        #[qinvokable]
        #[cxx_name="smokeMonotonicMs"]
        fn smoke_monotonic_ms(&self)->f64;
        #[qinvokable]
        #[cxx_name = "smokeLog"]
        fn smoke_log(&self, message: &QString);
        #[qinvokable]
        #[cxx_name = "createLocalPlaylist"]
        fn create_local_playlist(self: Pin<&mut Self>, name: &QString);
        #[qinvokable]
        #[cxx_name="saveSmartPlaylist"]
        fn save_smart_playlist(self:Pin<&mut Self>,ordinal:i32,name:&QString,parent:&QString,rules:&QString)->bool;
        #[qinvokable]
        #[cxx_name="createPlaylistFolder"]
        fn create_playlist_folder(self:Pin<&mut Self>,name:&QString,parent:&QString);
        #[qinvokable]
        #[cxx_name="createPlaylistInFolder"]
        fn create_playlist_in_folder(self:Pin<&mut Self>,name:&QString,parent:&QString);
        #[qinvokable]
        #[cxx_name="editPlaylistEntry"]
        fn edit_playlist_entry(self:Pin<&mut Self>,ordinal:i32,action:&QString,value:&QString);

        #[qinvokable]
        #[cxx_name = "copyCurrentPlaylist"]
        fn copy_current_playlist(self: Pin<&mut Self>, name: &QString);
        #[qinvokable]
        #[cxx_name = "renameLocalPlaylist"]
        fn rename_local_playlist(self: Pin<&mut Self>, name: &QString);
        #[qinvokable]
        #[cxx_name = "addToLocalPlaylist"]
        fn add_to_local_playlist(self: Pin<&mut Self>, ordinal: i32, track_id: &QString);
        #[qinvokable]
        #[cxx_name = "removeLocalMember"]
        fn remove_local_member(self: Pin<&mut Self>, position: i32, track_id: &QString);
        #[qinvokable]
        #[cxx_name="removePlaylistMembers"]
        fn remove_playlist_members(self:Pin<&mut Self>,members:&QString,revision:&QString);
        #[qinvokable]
        #[cxx_name="movePlaylistMembers"]
        fn move_playlist_members(self:Pin<&mut Self>,members:&QString,revision:&QString,direction:i32);

        #[qinvokable]
        #[cxx_name = "moveLocalMember"]
        fn move_local_member(self: Pin<&mut Self>, position: i32, delta: i32, track_id: &QString);
        #[qinvokable]
        #[cxx_name = "deleteLocalPlaylist"]
        fn delete_local_playlist(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "undoPlaylistEdit"]
        fn undo_playlist_edit(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "browseMedia"]
        fn browse_media(self: Pin<&mut Self>, kind: &QString, title: &QString);
        #[qinvokable]
        #[cxx_name="selectArtist"]
        fn select_artist(self:Pin<&mut Self>,artist:&QString,offset:i32);
        #[qinvokable]
        #[cxx_name = "saveFilePreferences"]
        fn save_file_preferences(
            self: Pin<&mut Self>,
            copy: bool,
            parent: &QString,
            name: &QString,
        );
        #[qinvokable]
        #[cxx_name = "saveVolume"]
        fn save_volume(self: Pin<&mut Self>, volume: f64);
        #[qinvokable]
        #[cxx_name="saveTableLayout"]
        fn save_table_layout(self:Pin<&mut Self>,layout:&QString);
        #[qinvokable]
        #[cxx_name="savePreferences"]
        fn save_preferences(self:Pin<&mut Self>,copy:bool,parent:&QString,media_name:&QString,library_name:&QString,volume:f64,layout:&QString,remember:bool)->bool;
        #[qinvokable]
        #[cxx_name = "importManagedFolder"]
        fn import_managed_folder(
            self: Pin<&mut Self>,
            source: &QString,
            catalog: &QString,
            parent: &QString,
            name: &QString,
        );
        #[qinvokable]
        #[cxx_name = "chooseFacet"]
        fn choose_facet(
            self: Pin<&mut Self>,
            kind: &QString,
            key: &QString,
            secondary: &QString,
            title: &QString,
        );

    }
}
use cxx_qt::CxxQtType;
use cxx_qt_lib::{QString, QUrl};
use serde_json::Value;
use std::{
    path::PathBuf,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};
const PAGE: usize = 100;
enum Event {
    Progress(usize, usize),
    CopyProgress(usize, usize),
    SearchProgress(usize,usize),
    LocationProgress(usize,usize),
    TriageProgress(usize,usize),
    Completed(Result<Outcome, String>),
}
enum Outcome {
    Open(PathBuf, String),
    OpenDirect(PathBuf,String),
    Appended(PathBuf,Value),
    Report(Value, bool, Option<PathBuf>),
    Done(String),
    LabReport(Value),
    UsbReport(Value),
    UsbModel(Value),
    SelectionReport(Value),
    IosSnapshotReport(Value),
    IosReviewReport(Value),
    ImportedNativePlaylist(usize),
    PlaylistImportReport(Value),
    ImportedXmlPlaylist(usize),
    SearchOptimized(PathBuf,Value),
    LocationsPreview(PathBuf,Value),
    LocationsMapped(PathBuf,Value),
    LocationsUndone(PathBuf,Value),
    RemovalPreview(PathBuf,Value),
    RemovalChanged(PathBuf,usize,bool),
    TriageReport(PathBuf,rockdock::triage::Report),
    RecommendationReport(PathBuf,rockdock::recommendations::Report),
    RecommendationPlaylistChanged(PathBuf,usize),
    RecordingCandidates(PathBuf,String,Vec<rockdock::musicbrainz::Candidate>),
}
#[derive(serde::Serialize,serde::Deserialize)]
struct NavigationState {
    category:String, heading:String, query:String, ordinal:Option<usize>, offset:usize,
    facet:Option<(String,String,String)>, filters:rockdock::catalog::ColumnFilters,
    sort:String, descending:bool,
}
#[derive(Clone)]
struct PlaybackScope {
    path:PathBuf, ordinal:Option<usize>, facet:Option<(String,String,String)>,
    recent:bool, filters:rockdock::catalog::ColumnFilters, sort:String,
    descending:bool, query:String, limit:usize,
}
#[derive(Default)]
pub struct Controller {
    playback_scope:Option<PlaybackScope>,
    shuffle_cycle:Option<rockdock::playback::ShuffleCycle>,
    rows: QString,
    playlists: QString,
    playlist_artwork_mode:bool,
    playlist_summary:QString,
    playlist_summary_pending:bool,
    summary_serial:u64,
    summary_target:Option<(PathBuf,usize,u64)>,
    summary_rx:Option<mpsc::Receiver<(u64,Result<Value,String>)>>,

    status: QString,
    heading: QString,
    catalog: QString,
    bridge_report: QString,
    lab_report: QString,
    usb_report: QString,
    usb_model: QString,
    selection_report: QString,
    ios_snapshot_report:QString,
    ios_review_report:QString,
    playlist_import_report:QString,
    recommendation_report:QString,
    recording_candidates:QString,
    reviewed_recommendation:Option<(PathBuf,rockdock::recommendations::Report)>,
    sort_key: QString,
    sort_descending:bool,
    album_thumbs:QString,
    artist_detail:QString,
    thumbs_pending:bool,
    thumb_epoch:i32,
    thumb_tx:Option<mpsc::SyncSender<String>>,
    thumb_rx:Option<mpsc::Receiver<(String,String)>>,
    thumb_waiting:std::collections::BTreeSet<String>,
    thumb_cache:std::collections::BTreeMap<String,String>,
    thumb_order:std::collections::VecDeque<String>,
    column_filter:rockdock::catalog::ColumnFilters,
    busy: bool,
    can_import_bridge: bool,
    can_previous: bool,
    can_next: bool,
    page_index:i32,
    page_count:i32,
    smoke_capture: QString,
    smoke_playback: bool,
    smoke_playlist: bool,
    local_editable: bool,
    selected_playlist: bool,
    selected_ordinal:i32,
    playlist_revision:QString,
    can_undo_playlist: bool,
    last_edited: Option<usize>,
    media_category: QString,
    facet_rows: QString,
    smoke_facet: bool,
    copy_mode: bool,
    media_parent: QString,
    media_name: QString,
    preferred_volume: f64,
    remember_playback:bool,
    resume_available:bool,
    table_layout:QString,
    library_name:QString,
    append_report:QString,
    location_report:QString,
    location_result:QString,
    location_undo:QString,
    removal_preview:QString,
    removal_result:QString,
    removal_undo:QString,
    triage_summary:QString,
    triage_report:Option<Arc<rockdock::triage::Report>>,
    recent_libraries:QString,
    library_chooser_requested:bool,
    smoke_capture_mode: QString,
    experimental_itl: bool,
    direct_readonly: bool,
    settings: rockdock::settings::Settings,

    facet_filter: Option<(String, String, String)>,

    path: Option<PathBuf>,
    query: String,
    ordinal: Option<usize>,
    offset: usize,
    rx: Option<mpsc::Receiver<Event>>,
    cancel: Option<Arc<AtomicBool>>,
}
fn local_path(s: &QString) -> PathBuf {
    let text = s.to_string();
    if text.starts_with("file:") {
        PathBuf::from(
            QUrl::from(text.as_str())
                .to_local_file()
                .map(|s| s.to_string())
                .unwrap_or_default(),
        )
    } else {
        PathBuf::from(text)
    }
}
fn recent_libraries_json(settings:&rockdock::settings::Settings)->QString{
    q(&serde_json::json!(settings.recent_libraries.iter().map(|v|serde_json::json!({
        "path":v.path.to_string_lossy(),"name":v.name,"available":v.path.is_file()
    })).collect::<Vec<_>>()).to_string())
}
fn q(s: &str) -> QString {
    QString::from(s)
}
impl qobject::LibraryController {
    pub fn smoke_monotonic_ms(&self)->f64{
        static START:std::sync::OnceLock<std::time::Instant>=std::sync::OnceLock::new();
        START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()*1000.0
    }
    pub fn smoke_log(&self, message: &QString) {
        if !self.smoke_capture().to_string().is_empty() {
            eprintln!("{}", message);
        }
    }
    pub fn capture_smoke(&self) -> bool {
        let path = self.smoke_capture();
        !path.to_string().is_empty() && qobject::capture_native_window(path)
    }
    pub fn initialize(mut self: Pin<&mut Self>) {
        self.smoke_monotonic_ms();
        let settings = rockdock::settings::settings_path()
            .and_then(|p| rockdock::settings::Settings::load(&p))
            .unwrap_or_default();
        let last = settings.last_catalog.clone();
        self.as_mut().set_copy_mode(settings.copy_files);
        self.as_mut()
            .set_media_parent(q(&settings.media_parent.to_string_lossy()));
        self.as_mut().set_media_name(q(&settings.media_name));
        self.as_mut().set_preferred_volume(settings.volume);self.as_mut().set_remember_playback(settings.remember_playback);
        self.as_mut().set_table_layout(q(&serde_json::to_string(&settings.table_layout).unwrap_or_default()));
        self.as_mut().set_library_name(q(&settings.library_name));
        self.as_mut().set_recent_libraries(recent_libraries_json(&settings));
        self.as_mut().rust_mut().get_mut().settings = settings;
        self.as_mut().set_media_category(q("tracks"));
        self.as_mut().set_sort_key(q("default"));
        self.as_mut().set_facet_rows(q("[]"));
        self.as_mut().set_rows(q("[]"));
        self.as_mut().set_playlists(q("[]"));
        self.as_mut().set_heading(q("Morceaux"));
        self.as_mut()
            .set_status(q("Ouvrez un catalogue ou importez un dossier de musique."));
        self.as_mut()
            .set_smoke_playback(std::env::var("ROCKDOCK_QT_PLAYBACK_TEST").as_deref() == Ok("1"));
        self.as_mut()
            .set_smoke_playlist(std::env::var("ROCKDOCK_QT_PLAYLIST_TEST").as_deref() == Ok("1"));
        self.as_mut()
            .set_smoke_facet(std::env::var("ROCKDOCK_QT_FACET_TEST").as_deref() == Ok("1"));
        self.as_mut().set_smoke_capture_mode(q(
            &std::env::var("ROCKDOCK_QT_CAPTURE_MODE").unwrap_or_default()
        ));
        if let Ok(path) = std::env::var("ROCKDOCK_QT_CAPTURE") {
            self.as_mut().set_smoke_capture(q(&path));
        }
        if let (Ok(source), Ok(dest)) = (
            std::env::var("ROCKDOCK_QT_TEST_SOURCE"),
            std::env::var("ROCKDOCK_QT_TEST_DEST"),
        ) {
            if let Ok(xml)=std::env::var("ROCKDOCK_QT_TEST_XML"){
                let prefix=std::env::var("ROCKDOCK_QT_TEST_XML_OLD").unwrap_or_default();
                let root=std::env::var("ROCKDOCK_QT_TEST_XML_NEW").unwrap_or_default();
                self.as_mut().import_xml_mapped(&q(&xml),&q(&dest),&q(&prefix),&q(&root));
            }
            else if let Ok(itl) = std::env::var("ROCKDOCK_QT_TEST_ITL") {
                let old = std::env::var("ROCKDOCK_QT_TEST_ITL_OLD").unwrap_or_default();
                let new = std::env::var("ROCKDOCK_QT_TEST_ITL_NEW").unwrap_or_default();
                self.as_mut()
                    .import_itl(&q(&itl), &q(&dest), &q(&old), &q(&new));
            } else if let Ok(media) = std::env::var("ROCKDOCK_QT_TEST_MEDIA") {
                let path = PathBuf::from(media);
                if let (Some(parent), Some(name)) = (path.parent(), path.file_name()) {
                    self.as_mut().import_managed_folder(
                        &q(&source),
                        &q(&dest),
                        &q(&parent.to_string_lossy()),
                        &q(&name.to_string_lossy()),
                    );
                }
            } else {
                self.as_mut().import_folder(&q(&source), &q(&dest));
            }
        } else if std::env::args_os().nth(1).is_some_and(|arg|arg=="--choose-library")||qobject::startup_library_modifier_pressed(){
            self.as_mut().set_library_chooser_requested(true);
        } else if let Some(path) = std::env::args_os().nth(1) {
            self.as_mut().open_catalog(&q(&path.to_string_lossy()));
        } else if let Some(path) = last.filter(|p| p.is_file()) {
            self.as_mut().open_catalog(&q(&path.to_string_lossy()));
        } else if self.smoke_capture_mode().to_string()=="itl-create" {
            self.as_mut().set_library_chooser_requested(true);
        } else {
            self.as_mut().start(|cancel,_|{
                if cancel.load(Ordering::Relaxed){return Err("Ouverture annulée".into())}
                let dest=rockdock::itl_constructor::open_or_create_default_empty()?;
                let cache=rockdock::itl::direct_cache_home()?;
                let result=rockdock::itl::direct_index(&dest,&cache,&[],&cancel)?;
                let path=PathBuf::from(result["catalog"].as_str().ok_or("Index ITL introuvable")?);
                Ok(Outcome::OpenDirect(path,"Bibliothèque Wapititune · référence locale · ITL expérimental".into()))
            });
        }

    }
    fn update_playlist_presentation(mut self:Pin<&mut Self>){
        let artwork=self.rust().path.as_ref().zip(self.rust().ordinal).and_then(|(p,o)|rockdock::catalog::playlist_view_key(p,o).ok()).map(|key|!self.rust().settings.playlist_uses_song_view(&key)).unwrap_or(true);
        self.as_mut().set_playlist_artwork_mode(artwork);
    }
    pub fn save_playlist_presentation(mut self:Pin<&mut Self>,songs:bool){
        let Some((path,ordinal))=self.rust().path.clone().zip(self.rust().ordinal)else{return};
        let key=match rockdock::catalog::playlist_view_key(&path,ordinal){Ok(k)=>k,Err(e)=>{self.as_mut().set_status(q(&e));return}};
        let mut s=self.rust().settings.clone();
        if let Err(e)=s.remember_playlist_view(key,songs){self.as_mut().set_status(q(&e));return}
        if self.as_mut().persist_settings(s){self.as_mut().set_playlist_artwork_mode(!songs);}
    }
    fn request_playlist_summary(mut self:Pin<&mut Self>){
        let r=self.as_mut().rust_mut().get_mut();
        r.summary_serial=r.summary_serial.wrapping_add(1);
        r.summary_target=r.path.clone().zip(r.ordinal).map(|(p,o)|(p,o,r.summary_serial));
        self.as_mut().set_playlist_summary(q("{}"));
        self.as_mut().launch_playlist_summary();
    }
    fn launch_playlist_summary(mut self:Pin<&mut Self>){
        if self.rust().summary_rx.is_some(){return}
        let Some((path,ordinal,serial))=self.rust().summary_target.clone()else{
            self.as_mut().set_playlist_summary_pending(false);return
        };
        let (tx,rx)=mpsc::channel();
        self.as_mut().rust_mut().get_mut().summary_rx=Some(rx);
        self.as_mut().set_playlist_summary_pending(true);
        thread::spawn(move||{let _=tx.send((serial,rockdock::catalog::playlist_summary(&path,ordinal)));});
    }
    pub fn poll_playlist_summary(mut self:Pin<&mut Self>){
        let Some(rx)=self.rust().summary_rx.as_ref()else{return};
        let result=match rx.try_recv(){
            Ok(v)=>Some(v),Err(mpsc::TryRecvError::Empty)=>return,Err(mpsc::TryRecvError::Disconnected)=>None
        };
        self.as_mut().rust_mut().get_mut().summary_rx=None;
        if result.is_none(){
            self.as_mut().rust_mut().get_mut().summary_target=None;
            self.as_mut().set_playlist_summary(q(r#"{"error":"Playlist summary worker interrupted"}"#));
        }
        if let Some((serial,value))=result{
            if self.rust().summary_target.as_ref().is_some_and(|(_,_,s)|*s==serial){
                self.as_mut().rust_mut().get_mut().summary_target=None;
                self.as_mut().set_playlist_summary(q(&match value{Ok(v)=>v.to_string(),Err(e)=>serde_json::json!({"error":e}).to_string()}));
            }
        }
        self.as_mut().launch_playlist_summary();
    }
    fn refresh(mut self: Pin<&mut Self>) {
        let r = self.rust();
        let Some(path) = r.path.clone() else { return };
        let (offset, ord, query) = (r.offset, r.ordinal, r.query.clone());
        let category = r.media_category.to_string();
        let facet = r.facet_filter.clone();
        if matches!(
            category.as_str(),
            "artists" | "albums" | "genres" | "composers"
        ) && facet.is_none()
        {
            match rockdock::catalog::facets(&path, &category, PAGE, offset, &query) {
                Ok(v) => {
                    let rows = v["rows"].as_array().map(Vec::len).unwrap_or(0);
                    let count = v["count"].as_u64().unwrap_or(0) as usize;
                    self.as_mut().set_facet_rows(q(&v["rows"].to_string()));
                    self.as_mut().set_playlist_revision(q(""));
                    self.as_mut().set_rows(q("[]"));
                    self.as_mut().set_page_index((offset/PAGE) as i32);self.as_mut().set_page_count(count.div_ceil(PAGE).max(1).min(i32::MAX as usize) as i32);
                    self.as_mut().set_can_previous(offset > 0);
                    self.as_mut()
                        .set_can_next(rows == PAGE && offset + PAGE < count);
                    self.as_mut().set_status(q(&format!(
                        "{count} éléments · page {} · {rows} affiché(s)",
                        offset / PAGE + 1
                    )));
                }
                Err(e) => self.as_mut().set_status(q(&e)),
            }
            return;
        }
        let key=r.sort_key.to_string();
        let data=rockdock::catalog::sorted_tracks(&path,ord,facet.as_ref().map(|(k,v,s)|(k.as_str(),v.as_str(),s.as_str())),
            category=="recent",&r.column_filter,if key.is_empty(){"default"}else{&key},r.sort_descending,PAGE,offset,&query);
        match data {
            Ok(v) => {
                let rows = v["rows"].as_array().map(Vec::len).unwrap_or(0);
                let count = v["library_count"].as_u64().unwrap_or(0) as usize;
                self.as_mut().set_playlist_revision(q(&v["playlist_revision"].as_u64().map(|n|n.to_string()).unwrap_or_default()));
                self.as_mut().set_rows(q(&v["rows"].to_string()));
                self.as_mut().set_page_index((offset/PAGE) as i32);self.as_mut().set_page_count(count.div_ceil(PAGE).max(1).min(i32::MAX as usize) as i32);
                self.as_mut().set_can_previous(offset > 0);
                self.as_mut()
                    .set_can_next(rows == PAGE && offset + PAGE < count);
                self.as_mut().set_status(q(&format!(
                    "{count} morceau(x) · page {} · {rows} affiché(s) · sources protégées",
                    offset / PAGE + 1
                )));
            }
            Err(e) => self.as_mut().set_status(q(&e)),
        }
    }
    pub fn open_catalog(self:Pin<&mut Self>,path:&QString){self.open_catalog_impl(path,false)}
    fn open_catalog_impl(mut self: Pin<&mut Self>, path: &QString, verified_direct:bool) {
        if *self.busy(){return}
        let candidate=local_path(path);
        if candidate.is_dir()||candidate.extension().is_some_and(|e|e.eq_ignore_ascii_case("itl"))||candidate.file_name().is_some_and(|e|e=="iTunes Library"){
            self.as_mut().open_itl_direct(path,&q(""),&q(""));
            return;
        }
        let path=match local_path(path).canonicalize(){Ok(path) if path.is_file()=>path,_=>{self.as_mut().set_status(q("Bibliothèque introuvable."));return}};
        let metadata=match rockdock::catalog::library_metadata(&path){Ok(v)=>v,Err(e)=>{self.as_mut().set_status(q(&e));return}};
        if !verified_direct{
            if let Some(source)=metadata["Wapititune Direct ITL Source"].as_str(){
                let rules=match serde_json::from_value::<Vec<rockdock::media_map::Rule>>(metadata["Wapititune Direct Rules"].clone()){Ok(v)=>v,Err(_)=>{self.as_mut().set_status(q("Index ITL incomplet : rouvrez la source directement."));return}};
                self.as_mut().open_itl_direct_rules(PathBuf::from(source),rules);
                return;
            }
        }
        if self.rust().path.as_ref()==Some(&path){
            self.as_mut().set_library_chooser_requested(false);
            self.as_mut().set_status(q("Cette bibliothèque est déjà ouverte."));
            return;
        }
        match rockdock::catalog::playlists(&path) {
            Ok(lists) => {
                let rust = self.as_mut().rust_mut();
                rust.get_mut().path = Some(path.clone());
                let rust = self.as_mut().rust_mut().get_mut();
                rust.offset = 0;
                rust.playback_scope=None;rust.shuffle_cycle=None;
                rust.ordinal = None;
                rust.query.clear();
                rust.last_edited = None;
                rust.facet_filter = None;
                rust.column_filter=Default::default();
                rust.thumb_tx=None;rust.thumb_rx=None;rust.thumb_waiting.clear();rust.thumb_cache.clear();rust.thumb_order.clear();
                self.as_mut().set_album_thumbs(q("{}"));self.as_mut().set_thumbs_pending(false);
                self.as_mut().set_location_report(q(""));self.as_mut().set_location_result(q(""));
                self.as_mut().refresh_location_undo();
                self.as_mut().set_removal_preview(q(""));self.as_mut().set_removal_result(q(""));self.as_mut().refresh_removal_undo();self.as_mut().clear_triage();
                self.as_mut().set_sort_key(q("default"));self.as_mut().set_sort_descending(false);
                self.as_mut().set_media_category(q("tracks"));
                self.as_mut().set_local_editable(false);
                self.as_mut().set_selected_playlist(false);self.as_mut().set_selected_ordinal(-1);
                self.as_mut().set_can_undo_playlist(false);
                let mut settings = self.rust().settings.clone();
                let display=settings.recent_libraries.iter().find(|v|v.path==path).map(|v|v.name.clone())
                    .or_else(||metadata["RockDock Library Name"].as_str().map(str::to_owned))
                    .or_else(||if settings.last_catalog.as_ref()==Some(&path){Some(settings.library_name.clone())}else{None})
                    .or_else(||path.file_stem().map(|s|s.to_string_lossy().into_owned())).unwrap_or_else(||"Bibliothèque musicale".into());
                let direct_source=metadata["Wapititune Direct ITL Source"].as_str().map(PathBuf::from);
                self.as_mut().set_direct_readonly(direct_source.is_some());
                // Remember the source, not disposable index. For explicit mapping
                // retain the cache entry until a mapping-settings workflow exists.
                let recent_path=if metadata["Wapititune Direct Mapped"].as_u64().unwrap_or(0)==0{direct_source.unwrap_or_else(||path.clone())}else{path.clone()};
                if settings.remember_catalog(recent_path.clone(),display).is_err(){let _=settings.remember_catalog(recent_path,"Bibliothèque musicale".into());}
                self.as_mut().persist_settings(settings);
                let experimental=metadata["RockDock ITL Metadata Fidelity Verified"].as_bool()==Some(false);
                self.as_mut().set_library_chooser_requested(false);
                self.as_mut().set_experimental_itl(experimental);
                self.as_mut().set_catalog(q(&path.to_string_lossy()));
                self.as_mut().set_playlists(q(&lists.to_string()));
                self.as_mut().set_heading(q("Morceaux"));
                self.as_mut().request_playlist_summary();self.as_mut().refresh();
            }
            Err(e) => self.as_mut().set_status(q(&e)),
        }
    }
    pub fn create_empty_catalog(self:Pin<&mut Self>,dest:&QString,name:&QString){
        let dest=local_path(dest);let name=name.to_string();
        self.start(move |cancel,_|{
            if cancel.load(Ordering::Relaxed){return Err("Création annulée".into())}
            rockdock::catalog::create_empty_library(&dest,&name)?;
            Ok(Outcome::Open(dest,"Bibliothèque vide créée sans écraser un fichier existant.".into()))
        })
    }
    pub fn smoke_empty_path(&self)->QString{
        if self.smoke_capture().to_string().is_empty(){return q("")}
        q(&std::env::var("ROCKDOCK_QT_TEST_EMPTY").unwrap_or_default())
    }
    pub fn smoke_export_path(&self)->QString{
        if self.smoke_capture().to_string().is_empty(){return q("")}
        q(&std::env::var("ROCKDOCK_QT_TEST_EXPORT").unwrap_or_default())
    }
    pub fn search(mut self: Pin<&mut Self>, query: &QString) {
        let rust = self.as_mut().rust_mut().get_mut();
        rust.query = query.to_string();
        rust.offset = 0;
        self.refresh();
    }
    pub fn select_playlist(mut self: Pin<&mut Self>, ordinal: i32, title: &QString) {
        let editable=!(*self.direct_readonly())&&usize::try_from(ordinal).ok().zip(self.rust().path.as_ref()).is_some_and(|(n,path)|rockdock::catalog::playlist_editable(path,n).unwrap_or(false));
        let rust = self.as_mut().rust_mut().get_mut();
        rust.ordinal = usize::try_from(ordinal).ok();
        rust.query.clear();
        rust.offset = 0;
        rust.facet_filter = None;rust.column_filter=Default::default();
        self.as_mut().set_sort_key(q("default"));self.as_mut().set_sort_descending(false);
        self.as_mut().set_media_category(q("tracks"));
        self.as_mut()
            .set_local_editable(editable);
        self.as_mut().set_selected_playlist(ordinal >= 0);self.as_mut().set_selected_ordinal(ordinal);
        self.as_mut().set_heading(title.clone());
        self.as_mut().update_playlist_presentation();self.as_mut().request_playlist_summary();self.refresh();
    }
    pub fn select_artist(mut self:Pin<&mut Self>,artist:&QString,offset:i32){
        let Some(path)=self.rust().path.clone()else{return};
        if offset<0{return}
        match rockdock::catalog::artist_detail(&path,&artist.to_string(),offset as usize,500){
            Ok(report)=>self.as_mut().set_artist_detail(q(&report.to_string())),
            Err(reason)=>{self.as_mut().set_artist_detail(q(""));self.as_mut().set_status(q(&reason));}
        }
    }
    pub fn browse_media(mut self: Pin<&mut Self>, kind: &QString, title: &QString) {
        self.as_mut().set_artist_detail(q(""));
        let name = kind.to_string();
        if !matches!(
            name.as_str(),
            "tracks" | "artists" | "albums" | "genres" | "composers" | "recent"
        ) {
            return;
        }
        let r = self.as_mut().rust_mut().get_mut();
        r.ordinal = None;
        r.query.clear();
        r.offset = 0;
        r.facet_filter = None;r.column_filter=Default::default();
        self.as_mut().set_sort_key(q("default"));self.as_mut().set_sort_descending(false);
        self.as_mut().set_media_category(kind.clone());
        self.as_mut().set_heading(title.clone());
        self.as_mut().set_selected_playlist(false);self.as_mut().set_selected_ordinal(-1);
        self.as_mut().set_local_editable(false);
        self.as_mut().request_playlist_summary();self.refresh();
    }
    pub fn choose_facet(
        mut self: Pin<&mut Self>,
        kind: &QString,
        key: &QString,
        secondary: &QString,
        title: &QString,
    ) {
        let name = kind.to_string();
        if !matches!(name.as_str(), "artists" | "albums" | "genres" | "composers") {
            return;
        }
        let r = self.as_mut().rust_mut().get_mut();
        r.column_filter=Default::default();
        r.facet_filter = Some((name, key.to_string(), secondary.to_string()));
        r.query.clear();
        r.offset = 0;
        r.ordinal = None;
        self.as_mut().set_media_category(q("tracks"));
        self.as_mut().set_heading(title.clone());
        self.as_mut().set_selected_playlist(false);self.as_mut().set_selected_ordinal(-1);self.as_mut().set_local_editable(false);
        self.as_mut().request_playlist_summary();self.refresh();
    }
    pub fn go_to_page(mut self:Pin<&mut Self>,index:i32){
        if index<0||index>=*self.page_count(){return}
        self.as_mut().rust_mut().get_mut().offset=(index as usize).saturating_mul(PAGE);
        self.refresh();
    }
    pub fn previous(mut self: Pin<&mut Self>) {
        let rust = self.as_mut().rust_mut().get_mut();
        rust.offset = rust.offset.saturating_sub(PAGE);
        self.refresh()
    }
    pub fn next(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().get_mut().offset += PAGE;
        self.refresh()
    }
    pub fn navigation_snapshot(&self)->QString {
        let r=self.rust();
        let snapshot=NavigationState{category:r.media_category.to_string(),heading:r.heading.to_string(),query:r.query.clone(),
            ordinal:r.ordinal,offset:r.offset,facet:r.facet_filter.clone(),filters:r.column_filter.clone(),sort:r.sort_key.to_string(),descending:r.sort_descending};
        q(&serde_json::to_string(&snapshot).unwrap_or_default())
    }
    pub fn restore_navigation(mut self:Pin<&mut Self>,snapshot:&QString)->bool {
        let Ok(v)=serde_json::from_str::<NavigationState>(&snapshot.to_string())else{return false};
        if self.rust().path.is_none()||!matches!(v.category.as_str(),"tracks"|"recent"|"artists"|"albums"|"genres"|"composers"){return false}
        if v.query.len()>4096||v.offset>10_000_000||v.heading.len()>4096{return false}
        self.as_mut().set_artist_detail(q(""));
        let r=self.as_mut().rust_mut().get_mut();
        r.query=v.query;r.ordinal=v.ordinal;r.offset=v.offset;r.facet_filter=v.facet;r.column_filter=v.filters;
        self.as_mut().set_sort_key(q(&v.sort));self.as_mut().set_sort_descending(v.descending);
        self.as_mut().set_media_category(q(&v.category));self.as_mut().set_heading(q(&v.heading));
        self.as_mut().set_selected_playlist(v.ordinal.is_some());self.as_mut().set_selected_ordinal(v.ordinal.and_then(|n|i32::try_from(n).ok()).unwrap_or(-1));
        let editable=v.ordinal.zip(self.rust().path.as_ref()).is_some_and(|(n,path)|rockdock::catalog::playlist_editable(path,n).unwrap_or(false));
        self.as_mut().set_local_editable(editable);
        self.as_mut().update_playlist_presentation();self.as_mut().request_playlist_summary();self.refresh();
        true
    }
    pub fn capture_playback_scope(mut self:Pin<&mut Self>,artist_mode:bool,artist:&QString,artist_offset:i32)->QString {
        let r=self.rust();
        let Some(path)=r.path.clone() else{return q("{}")};
        let scope=if artist_mode {
            PlaybackScope {path,ordinal:None,facet:Some(("artists".into(),artist.to_string(),"".into())),recent:false,filters:Default::default(),sort:"default".into(),descending:false,query:String::new(),limit:500}
        }else{
            PlaybackScope{path,ordinal:r.ordinal,facet:r.facet_filter.clone(),recent:r.media_category.to_string()=="recent",filters:r.column_filter.clone(),sort:r.sort_key.to_string(),descending:r.sort_descending,query:r.query.clone(),limit:PAGE}
        };
        let offset=if artist_mode{artist_offset.max(0) as usize}else{r.offset};
        let result=serde_json::json!({"offset":offset,"limit":scope.limit});
        self.as_mut().rust_mut().get_mut().playback_scope=Some(scope);
        q(&result.to_string())
    }
    pub fn playback_page(mut self:Pin<&mut Self>,offset:i32)->QString {
        let r=self.rust();
        let Some(scope)=r.playback_scope.as_ref() else{return q("{}")};
        if offset<0||r.path.as_ref()!=Some(&scope.path){return q("{}")}
        match rockdock::catalog::sorted_tracks(&scope.path,scope.ordinal,scope.facet.as_ref().map(|(k,v,s)|(k.as_str(),v.as_str(),s.as_str())),scope.recent,&scope.filters,&scope.sort,scope.descending,scope.limit,offset as usize,&scope.query){
            Ok(v)=>q(&v.to_string()),
            Err(e)=>{self.as_mut().set_status(q(&e));q("{}")}
        }
    }
    pub fn remember_position(mut self:Pin<&mut Self>,track:&QString,pid:&QString,position:i32){
        if !self.rust().settings.remember_playback||position<=0{return}
        let Some(path)=self.rust().path.clone()else{return};
        let Ok((row,identity))=rockdock::catalog::playback_bookmark_row(&path,&track.to_string())else{return};
        if row["persistent_id"].as_str()!=Some(pid.to_string().as_str()){return}
        let mut settings=self.rust().settings.clone();
        settings.playback_bookmark=Some(rockdock::settings::PlaybackBookmark{catalog:path,track_id:track.to_string(),identity,position_ms:position as u64});
        if settings.playback_bookmark==self.rust().settings.playback_bookmark{return}
        self.as_mut().persist_settings(settings);
    }
    pub fn resume_candidate(mut self:Pin<&mut Self>)->QString{
        let Some(b)=self.rust().settings.playback_bookmark.clone()else{return q("{}")};
        if !self.rust().settings.remember_playback||self.rust().path.as_ref()!=Some(&b.catalog){return q("{}")}
        match rockdock::catalog::playback_bookmark_row(&b.catalog,&b.track_id){
            Ok((row,id)) if id==b.identity=>q(&serde_json::json!({"row":row,"position":b.position_ms}).to_string()),
            _=>{self.as_mut().set_status(q("La référence mémorisée a changé; reprise bloquée."));q("{}")}
        }
    }
    pub fn clear_resume(mut self:Pin<&mut Self>){
        let mut settings=self.rust().settings.clone();
        if settings.playback_bookmark.as_ref().is_some_and(|b|self.rust().path.as_ref()==Some(&b.catalog)){
            settings.playback_bookmark=None;self.as_mut().persist_settings(settings);
        }
    }
    pub fn clear_shuffle(mut self:Pin<&mut Self>){self.as_mut().rust_mut().get_mut().shuffle_cycle=None;}
    pub fn begin_shuffle(mut self:Pin<&mut Self>,index:i32,track:&QString,position:&QString)->QString{
        self.as_mut().clear_shuffle();
        let result=(||->Result<(rockdock::playback::ShuffleCycle,Value),String>{
            let r=self.rust();let scope=r.playback_scope.as_ref().ok_or("Aucune sélection de lecture")?;
            if index<0||r.path.as_ref()!=Some(&scope.path){return Err("Bibliothèque changée".into())}
            let expected=rockdock::playback::Occurrence{track_id:track.to_string(),position:position.to_string().parse().ok()};
            let items=rockdock::catalog::playback_occurrences(&scope.path,scope.ordinal,
                scope.facet.as_ref().map(|(k,v,s)|(k.as_str(),v.as_str(),s.as_str())),scope.recent,
                &scope.filters,&scope.sort,scope.descending,&scope.query)?;
            let cycle=rockdock::playback::ShuffleCycle::new(items,index as usize,&expected,rockdock::playback::random_seed()?)?;
            let preview=rockdock::catalog::playback_occurrence_rows(&scope.path,&cycle.preview(12))?;
            let result=serde_json::json!({"ok":true,"preview":preview,"remaining":cycle.remaining()});
            Ok((cycle,result))
        })();
        match result{
            Ok((cycle,v))=>{self.as_mut().rust_mut().get_mut().shuffle_cycle=Some(cycle);q(&v.to_string())}
            Err(e)=>{self.as_mut().set_status(q(&e));q(&serde_json::json!({"ok":false,"error":e}).to_string())}
        }
    }
    pub fn take_shuffle(mut self:Pin<&mut Self>,repeat_all:bool)->QString{
        let result=(||->Result<Value,String>{
            let r=self.as_mut().rust_mut().get_mut();
            let scope=r.playback_scope.as_ref().ok_or("Aucune sélection de lecture")?;
            if r.path.as_ref()!=Some(&scope.path){return Err("Bibliothèque changée".into())}
            let cycle=r.shuffle_cycle.as_mut().ok_or("Lecture aléatoire inactive")?;
            let Some(next)=cycle.take(repeat_all)else{return Ok(serde_json::json!({"ok":true,"row":null,"preview":[],"remaining":0}))};
            let mut requests=vec![next];requests.extend(cycle.preview(12));
            let mut rows=rockdock::catalog::playback_occurrence_rows(&scope.path,&requests)?;
            let row=rows.remove(0);
            Ok(serde_json::json!({"ok":true,"row":row,"preview":rows,"remaining":cycle.remaining()}))
        })();
        match result{Ok(v)=>q(&v.to_string()),Err(e)=>{self.as_mut().set_status(q(&e));q(&serde_json::json!({"ok":false,"error":e}).to_string())}}
    }
    fn start(
        mut self: Pin<&mut Self>,
        work: impl FnOnce(Arc<AtomicBool>, mpsc::Sender<Event>) -> Result<Outcome, String>
        + Send
        + 'static,
    ) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_status(q("Opération en cours…"));
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        let rust = self.as_mut().rust_mut().get_mut();
        rust.cancel = Some(cancel.clone());
        rust.rx = Some(rx);
        thread::spawn(move || {
            let result = work(cancel, tx.clone());
            let _ = tx.send(Event::Completed(result));
        });
    }
    fn persist_settings(mut self: Pin<&mut Self>, settings: rockdock::settings::Settings) -> bool {
        match rockdock::settings::settings_path().and_then(|p| settings.save(&p)) {
            Ok(()) => {
                self.as_mut().set_copy_mode(settings.copy_files);
                self.as_mut()
                    .set_media_parent(q(&settings.media_parent.to_string_lossy()));
                self.as_mut().set_media_name(q(&settings.media_name));
                self.as_mut().set_preferred_volume(settings.volume);self.as_mut().set_remember_playback(settings.remember_playback);
                self.as_mut().set_table_layout(q(&serde_json::to_string(&settings.table_layout).unwrap_or_default()));
                self.as_mut().set_library_name(q(&settings.library_name));
                self.as_mut().set_recent_libraries(recent_libraries_json(&settings));
                let available=settings.remember_playback&&settings.playback_bookmark.as_ref().is_some_and(|b|self.rust().path.as_ref()==Some(&b.catalog)&&rockdock::catalog::playback_bookmark_row(&b.catalog,&b.track_id).is_ok_and(|(_,id)|id==b.identity));
                self.as_mut().set_resume_available(available);
                self.as_mut().rust_mut().get_mut().settings = settings;
                true
            }
            Err(e) => {
                self.as_mut().set_status(q(&format!("Préférences non enregistrées : {e}"))); false
            },
        }
    }
    pub fn save_file_preferences(
        mut self: Pin<&mut Self>,
        copy: bool,
        parent: &QString,
        name: &QString,
    ) {
        let mut settings = self.rust().settings.clone();
        settings.copy_files = copy;
        settings.media_parent = local_path(parent);
        settings.media_name = name.to_string();
        self.as_mut().persist_settings(settings);
    }
    pub fn save_preferences(mut self:Pin<&mut Self>,copy:bool,parent:&QString,media_name:&QString,library_name:&QString,volume:f64,layout:&QString,remember:bool)->bool{
        let Ok(layout)=serde_json::from_str::<rockdock::settings::TableLayout>(&layout.to_string())else{self.as_mut().set_status(q("Disposition invalide"));return false};
        if !volume.is_finite()||!(0.0..=1.0).contains(&volume){return false}
        let mut settings=self.rust().settings.clone();
        settings.copy_files=copy;settings.media_parent=local_path(parent);settings.media_name=media_name.to_string();
        settings.library_name=library_name.to_string();settings.volume=volume;settings.table_layout=layout;settings.remember_playback=remember;if !remember{settings.playback_bookmark=None;}
        if let Some(path)=self.rust().path.clone(){
            if let Err(e)=settings.remember_catalog(path,settings.library_name.clone()){self.as_mut().set_status(q(&e));return false}
        }
        self.as_mut().persist_settings(settings)
    }
    pub fn save_table_layout(mut self:Pin<&mut Self>,layout:&QString){
        let Ok(layout)=serde_json::from_str::<rockdock::settings::TableLayout>(&layout.to_string())else{self.as_mut().set_status(q("Disposition de colonnes invalide"));return};
        if let Err(e)=layout.validate(){self.as_mut().set_status(q(&e));return}
        let mut settings=self.rust().settings.clone();settings.table_layout=layout;self.as_mut().persist_settings(settings);
    }
    pub fn save_volume(mut self: Pin<&mut Self>, volume: f64) {
        if !volume.is_finite() {
            return;
        }
        let mut settings = self.rust().settings.clone();
        settings.volume = volume.clamp(0.0, 1.0);
        self.as_mut().persist_settings(settings);
    }
    pub fn import_managed_folder(
        mut self: Pin<&mut Self>,
        source: &QString,
        catalog: &QString,
        parent: &QString,
        name: &QString,
    ) {
        let (source, catalog, parent) =
            (local_path(source), local_path(catalog), local_path(parent));
        let name = name.to_string();
        let mut options = self.rust().settings.clone();
        options.copy_files = true;
        options.media_parent = parent.clone();
        options.media_name = name.clone();
        if let Err(e) = options.validate() {
            self.as_mut().set_status(q(&e));
            return;
        }
        let media = parent.join(name);
        self.start(move |cancel, tx| {
            let result = rockdock::folder::import_managed(
                &source,
                &media,
                &catalog,
                &cancel,
                |phase, a, b| {
                    if phase == "copy" {
                        if a % 16 == 0 || a == b {
                            let _ = tx.send(Event::CopyProgress(a, b));
                        }
                    } else if a % 16 == 0 {
                        let _ = tx.send(Event::Progress(a, b));
                    }
                },
            )?;
            Ok(Outcome::Open(
                catalog,
                format!(
                    "{} fichiers copiés et vérifiés · originaux conservés · {} MP3 récupérés · {} avertissements",
                    result.imported,
                    result.library["RockDock Metadata Recovery Count"].as_u64().unwrap_or(0),
                    result.warnings.len()
                ),
            ))
        })
    }
    fn append_managed(mut self:Pin<&mut Self>,paths:Vec<PathBuf>,is_folder:bool,parent:&QString,name:&QString){
        if *self.busy(){return}
        let Some(dest)=self.rust().path.clone()else{return};
        let mut options=self.rust().settings.clone();
        options.copy_files=true;options.media_parent=local_path(parent);options.media_name=name.to_string();
        if let Err(e)=options.validate(){self.as_mut().set_status(q(&e));return}
        let media=options.media_parent.join(options.media_name);
        self.as_mut().set_append_report(q(""));
        self.start(move |cancel,tx|{
            let progress=|phase:&str,a,b|{
                if phase=="copy"{if a%16==0||a==b{let _=tx.send(Event::CopyProgress(a,b));}}
                else if a%16==0||a==b{let _=tx.send(Event::Progress(a,b));}
            };
            let report=if is_folder{rockdock::folder::append_managed_folder(&dest,&paths[0],&media,&cancel,progress)?}
                else{rockdock::folder::append_managed_files(&dest,&paths,&media,&cancel,progress)?};
            Ok(Outcome::Appended(dest,report))
        })
    }
    pub fn append_managed_folder(self:Pin<&mut Self>,source:&QString,parent:&QString,name:&QString){
        if *self.direct_readonly(){return}
        self.append_managed(vec![local_path(source)],true,parent,name)
    }
    pub fn append_managed_files(mut self:Pin<&mut Self>,sources:&QString,parent:&QString,name:&QString){
        if *self.direct_readonly(){return}
        let Ok(raw)=serde_json::from_str::<Vec<String>>(&sources.to_string())else{self.as_mut().set_status(q("Sélection de fichiers invalide"));return};
        self.append_managed(raw.iter().map(|v|local_path(&q(v))).collect(),false,parent,name)
    }
    pub fn append_dropped_paths(mut self:Pin<&mut Self>,sources:&QString)->bool{
        if *self.direct_readonly(){return false}
        if *self.busy(){return false}
        let Some(dest)=self.rust().path.clone()else{self.as_mut().set_status(q("Créez ou ouvrez une bibliothèque avant de déposer les fichiers."));return false};
        let Ok(raw)=serde_json::from_str::<Vec<String>>(&sources.to_string())else{return false};
        if raw.is_empty()||raw.len()>1000{return false}
        // Only explicit local file URLs from the desktop. No remote URLs, no
        // shell, no implicit scan when a drag merely hovers over the library.
        let paths=raw.iter().map(|v|{
            if !v.starts_with("file:"){return Err("Déposez uniquement des fichiers ou dossiers locaux.")}
            let url=QUrl::from(v.as_str());let host=url.host_or_default().to_string();
            if !host.is_empty()&&!host.eq_ignore_ascii_case("localhost"){return Err("Un emplacement distant ne peut pas être déposé.")}
            let p=local_path(&q(v));
            if !p.is_absolute(){return Err("Chemin local non valide.")}
            let m=std::fs::symlink_metadata(&p).map_err(|_|"Un élément déposé est introuvable.")?;
            if m.file_type().is_symlink()||!(m.is_dir()||m.is_file()){return Err("Déposez le véritable fichier ou dossier, pas un lien.")}
            Ok(p)
        }).collect::<Result<Vec<_>,_>>();
        let paths=match paths{Ok(v)=>v,Err(e)=>{self.as_mut().set_status(q(e));return false}};
        let options=self.rust().settings.clone();
        // A single folder uses the established recursive scanner directly;
        // multiple folders and files are expanded once into one atomic batch.
        let single_folder=paths.len()==1&&paths[0].is_dir();
        if options.copy_files{if let Err(e)=options.validate(){self.as_mut().set_status(q(&e));return false}}
        let media=options.media_parent.join(&options.media_name);
        self.as_mut().set_append_report(q(""));
        self.start(move|cancel,tx|{
            let progress=|phase:&str,a,b|{
                if phase=="copy"{if a%16==0||a==b{let _=tx.send(Event::CopyProgress(a,b));}}
                else if a%16==0||a==b{let _=tx.send(Event::Progress(a,b));}
            };
            let report=if options.copy_files{
                if single_folder{
                    rockdock::folder::append_managed_folder(&dest,&paths[0],&media,&cancel,progress)?
                }else{
                    let files=rockdock::folder::expand_dropped_paths(&paths,&cancel)?;
                    rockdock::folder::append_managed_files(&dest,&files,&media,&cancel,progress)?
                }
            }else{
                let snapshot=rockdock::catalog::reference_snapshot(&dest)?;
                let scan=if single_folder{
                    rockdock::folder::scan_with_known(&paths[0],&cancel,&snapshot.paths,|a,b|progress("scan",a,b))?
                }else{
                    let files=rockdock::folder::expand_dropped_paths(&paths,&cancel)?;
                    rockdock::folder::scan_files_with_known(&files,&cancel,&snapshot.paths,|a,b|progress("scan",a,b))?
                };
                let mut report=rockdock::catalog::append_media_references_checked(&dest,&scan.library,&cancel,&snapshot)?;
                report["unchanged"]=serde_json::json!(scan.existing_unchanged);report["changed"]=serde_json::json!(scan.existing_changed);
                report["unverified"]=serde_json::json!(scan.existing_unverified);report["warning_count"]=serde_json::json!(scan.warnings.len());
                report["warnings"]=serde_json::json!(scan.warnings.into_iter().take(100).collect::<Vec<_>>());
                report
            };
            Ok(Outcome::Appended(dest,report))
        });
        true
    }
    pub fn append_folder(mut self:Pin<&mut Self>,source:&QString){
        if *self.direct_readonly(){return}
        if *self.busy(){return}
        let Some(dest)=self.rust().path.clone()else{return};
        let source=local_path(source);
        self.as_mut().set_append_report(q(""));
        self.start(move |cancel,tx|{
            let snapshot=rockdock::catalog::reference_snapshot(&dest)?;
            let scan=rockdock::folder::scan_with_known(&source,&cancel,&snapshot.paths,|a,b|{if a%16==0{let _=tx.send(Event::Progress(a,b));}})?;
            let mut report=rockdock::catalog::append_media_references_checked(&dest,&scan.library,&cancel,&snapshot)?;
            report["unchanged"]=serde_json::json!(scan.existing_unchanged);report["changed"]=serde_json::json!(scan.existing_changed);
            report["unverified"]=serde_json::json!(scan.existing_unverified);report["warning_count"]=serde_json::json!(scan.warnings.len());
            report["warnings"]=serde_json::json!(scan.warnings.into_iter().take(100).collect::<Vec<_>>());
            Ok(Outcome::Appended(dest,report))
        })
    }
    pub fn append_files(mut self:Pin<&mut Self>,sources:&QString){
        if *self.direct_readonly(){return}
        if *self.busy(){return}
        let Some(dest)=self.rust().path.clone()else{return};
        let parsed=serde_json::from_str::<Vec<String>>(&sources.to_string());
        let Ok(raw)=parsed else{self.as_mut().set_status(q("Sélection de fichiers invalide"));return};
        let paths=raw.iter().map(|v|local_path(&q(v))).collect::<Vec<_>>();
        self.as_mut().set_append_report(q(""));
        self.start(move |cancel,tx|{
            let snapshot=rockdock::catalog::reference_snapshot(&dest)?;
            let scan=rockdock::folder::scan_files_with_known(&paths,&cancel,&snapshot.paths,|a,b|{let _=tx.send(Event::Progress(a,b));})?;
            let mut report=rockdock::catalog::append_media_references_checked(&dest,&scan.library,&cancel,&snapshot)?;
            report["unchanged"]=serde_json::json!(scan.existing_unchanged);report["changed"]=serde_json::json!(scan.existing_changed);
            report["unverified"]=serde_json::json!(scan.existing_unverified);report["warning_count"]=serde_json::json!(scan.warnings.len());
            report["warnings"]=serde_json::json!(scan.warnings.into_iter().take(100).collect::<Vec<_>>());
            Ok(Outcome::Appended(dest,report))
        })
    }
    pub fn default_itl_location(&self)->QString{
        let active=self.rust().settings.last_catalog.as_ref().filter(|p|rockdock::itl_constructor::is_owned_empty(p)).cloned();
        let resolved=active.map(Ok).unwrap_or_else(rockdock::itunes_folder::default_itl_path);
        let report=match resolved{
            Ok(p)=>serde_json::json!({"path":p.to_string_lossy(),"exists":std::fs::symlink_metadata(&p).is_ok(),"fillable":rockdock::itl_constructor::is_owned_empty(&p),"active":self.rust().settings.last_catalog.as_ref()==Some(&p)}),
            Err(e)=>serde_json::json!({"error":e})
        };q(&report.to_string())
    }
    pub fn create_custom_empty_itl(self:Pin<&mut Self>,directory:&QString){
        let directory=local_path(directory);
        self.start(move|cancel,_|{
            if cancel.load(Ordering::Relaxed){return Err("Création annulée".into())}
            let folder=directory.canonicalize().map_err(|e|e.to_string())?;
            if !folder.is_dir(){return Err("Choisissez un dossier de bibliothèque".into())}
            let dest=rockdock::itl_constructor::create_empty_at(&folder.join("Wapititune Library.itl"))?;
            let result=rockdock::itl::direct_index(&dest,&rockdock::itl::direct_cache_home()?,&[],&cancel)?;
            Ok(Outcome::OpenDirect(PathBuf::from(result["catalog"].as_str().ok_or("Index ITL introuvable")?),"Bibliothèque ITL créée · ajoutez votre musique".into()))
        })
    }
    pub fn create_itl_from_folder(self:Pin<&mut Self>,source:&QString,dest:&QString){
        let source=local_path(source);let default=dest.to_string().is_empty();let dest=local_path(dest);
        let active=self.rust().settings.last_catalog.as_ref().filter(|p|rockdock::itl_constructor::is_owned_empty(p)).cloned();
        self.start(move|cancel,tx|{
            let progress=|a,b|{if a%16==0{let _=tx.send(Event::Progress(a,b));}};
            let (dest,report)=if default{
                if let Some(dest)=active{
                    let report=rockdock::itl_constructor::fill_owned_default(&source,&dest,&cancel,progress)?;(dest,report)
                }else{rockdock::itl_constructor::scan_to_default_itl(&source,&cancel,progress)?}
            }else{let report=rockdock::itl_constructor::scan_to_new_itl(&source,&dest,&cancel,progress)?;(dest,report)};
            let cache=rockdock::itl::direct_cache_home()?;
            let result=rockdock::itl::direct_index(&dest,&cache,&[],&std::sync::atomic::AtomicBool::new(false))?;
            let path=PathBuf::from(result["catalog"].as_str().ok_or("Index ITL introuvable")?);
            Ok(Outcome::OpenDirect(path,format!("ITL expérimental créé · {} morceaux · {} ignorés · {} avertissements · métadonnées non représentées : {} · lecture seule · médias référencés",report["scan"]["imported"],report["scan"]["ignored"],report["scan"]["warning_count"],report["scan"]["omitted_metadata_fields"])))
        })
    }
    pub fn import_folder(self: Pin<&mut Self>, source: &QString, dest: &QString) {
        let (source, dest) = (local_path(source), local_path(dest));
        self.start(move |cancel, tx| {
            let result = rockdock::folder::scan(&source, &cancel, |inspected, imported| {
                if inspected % 16 == 0 {
                    let _ = tx.send(Event::Progress(inspected, imported));
                }
            })?;
            if cancel.load(Ordering::Relaxed) {
                return Err("Import annulé : aucun fichier créé".into());
            }
            rockdock::catalog::build_catalog_cancellable(&result.library, &dest, &cancel)?;
            Ok(Outcome::Open(
                dest,
                format!(
                    "{} morceaux importés · {} ignorés · {} MP3 récupérés · {} avertissements",
                    result.imported,
                    result.ignored,
                    result.library["RockDock Metadata Recovery Count"].as_u64().unwrap_or(0),
                    result.warnings.len()
                ),
            ))
        });
    }
    fn location_rules(rules:&QString)->Result<Vec<rockdock::media_map::Rule>,String>{
        #[derive(serde::Deserialize)]struct Input{source:String,destination:String}
        let raw=serde_json::from_str::<Vec<Input>>(&rules.to_string()).map_err(|_|"Règles d’association invalides")?;
        let rules=raw.into_iter().map(|r|rockdock::media_map::Rule{source:r.source,destination:local_path(&q(&r.destination))}).collect::<Vec<_>>();
        rockdock::media_map::parse_rules(&rules)?;Ok(rules)
    }
    pub fn preview_locations(mut self:Pin<&mut Self>,rules:&QString){
        if *self.busy(){return}
        let Some(path)=self.rust().path.clone()else{return};
        self.as_mut().set_location_report(q(""));self.as_mut().set_location_result(q(""));
        let rules=match Self::location_rules(rules){Ok(v)=>v,Err(e)=>{self.as_mut().set_status(q(&format!("Règle d’association invalide : {e}")));return}};
        self.start(move|cancel,tx|{
            let report=rockdock::catalog::preview_location_mapping(&path,&rules,&cancel,|a,b|{let _=tx.send(Event::LocationProgress(a,b));})?;
            Ok(Outcome::LocationsPreview(path,report))
        })
    }
    pub fn apply_locations(mut self:Pin<&mut Self>,rules:&QString,token:&QString,replace_existing:bool){
        if *self.direct_readonly(){return}
        if *self.busy(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let rules=match Self::location_rules(rules){Ok(v)=>v,Err(e)=>{self.as_mut().set_status(q(&format!("Règle d’association invalide : {e}")));return}};
        let token=token.to_string();
        self.as_mut().set_location_report(q(""));self.as_mut().set_location_result(q(""));
        self.start(move|cancel,tx|{
            let report=rockdock::catalog::apply_location_mapping(&path,&rules,&token,replace_existing,&cancel,|a,b|{let _=tx.send(Event::LocationProgress(a,b));})?;
            Ok(Outcome::LocationsMapped(path,report))
        })
    }
    pub fn export_location_report(mut self:Pin<&mut Self>,rules:&QString,token:&QString,destination:&QString){
        if *self.busy(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let rules=match Self::location_rules(rules){Ok(v)=>v,Err(e)=>{self.as_mut().set_status(q(&format!("Règle d’association invalide : {e}")));return}};
        let (token,dest)=(token.to_string(),local_path(destination));
        self.start(move|cancel,tx|{
            let count=rockdock::catalog::export_location_report(&path,&rules,&token,&dest,&cancel,|a,b|{let _=tx.send(Event::LocationProgress(a,b));})?;
            Ok(Outcome::Done(format!("Rapport local de {count} références exporté · aucun média lu.")))
        })
    }
    pub fn clear_triage(mut self:Pin<&mut Self>){self.as_mut().rust_mut().get_mut().triage_report=None;self.as_mut().set_triage_summary(q(""));}
    pub fn review_triage(mut self:Pin<&mut Self>,mode:&QString){
        if *self.busy(){return}let Some(path)=self.rust().path.clone()else{return};
        let mode=match rockdock::triage::Mode::parse(&mode.to_string()){Ok(v)=>v,Err(e)=>{self.as_mut().set_status(q(&e));return}};
        self.as_mut().clear_triage();self.start(move|cancel,tx|{
            let report=rockdock::triage::review(&path,mode,&cancel,|done,total|{let _=tx.send(Event::TriageProgress(done,total));})?;
            Ok(Outcome::TriageReport(path,report))
        })
    }
    pub fn triage_page(mut self:Pin<&mut Self>,category:&QString,offset:i32,query:&QString)->QString{
        if offset<0{return q("{}")}
        let Some(report)=self.rust().triage_report.as_ref()else{return q("{}")};
        match report.page_filtered(&category.to_string(),offset as usize,PAGE,&query.to_string()){Ok(v)=>q(&v.to_string()),Err(e)=>{self.as_mut().set_status(q(&e));q("{}")}}
    }
    pub fn export_triage(self:Pin<&mut Self>,destination:&QString){
        if *self.busy(){return}let Some(report)=self.rust().triage_report.clone()else{return};let dest=local_path(destination);
        self.start(move|cancel,_|{report.write_new(&dest,&cancel)?;Ok(Outcome::Done("Rapport privé créé · catalogue et fichiers intacts.".into()))})
    }
    fn refresh_removal_undo(mut self:Pin<&mut Self>){
        let state=self.rust().path.as_ref().and_then(|path|rockdock::catalog::last_track_removal(path).ok().flatten()).map(|(id,n)|serde_json::json!({"batch":id.to_string(),"count":n})).unwrap_or(Value::Null);
        self.as_mut().set_removal_undo(q(&state.to_string()));
    }
    pub fn preview_track_removal(mut self:Pin<&mut Self>,ids:&QString){
        if *self.busy(){return}let Some(path)=self.rust().path.clone()else{return};
        let ids=ids.to_string();self.as_mut().set_removal_preview(q(""));self.as_mut().set_removal_result(q(""));
        self.start(move|cancel,_|{
            let ids:Vec<String>=serde_json::from_str(&ids).map_err(|_|"Sélection invalide")?;
            let report=rockdock::catalog::preview_track_removal_cancellable(&path,&ids,&cancel)?;Ok(Outcome::RemovalPreview(path,report))
        })
    }
    pub fn apply_track_removal(mut self:Pin<&mut Self>,ids:&QString,token:&QString){
        if *self.direct_readonly(){return}
        if *self.busy(){return}let Some(path)=self.rust().path.clone()else{return};
        let (ids,token)=(ids.to_string(),token.to_string());self.as_mut().set_removal_result(q(""));self.as_mut().set_removal_preview(q(""));
        self.start(move|cancel,_|{
            let ids:Vec<String>=serde_json::from_str(&ids).map_err(|_|"Sélection invalide")?;
            let n=rockdock::catalog::remove_library_tracks_cancellable(&path,&ids,&token,&cancel)?;Ok(Outcome::RemovalChanged(path,n,false))
        })
    }
    pub fn undo_track_removal(mut self:Pin<&mut Self>,batch:&QString){
        if *self.direct_readonly(){return}
        if *self.busy(){return}let Some(path)=self.rust().path.clone()else{return};
        let Ok(batch)=batch.to_string().parse::<u64>()else{self.as_mut().set_status(q("Lot de retrait invalide"));return};
        self.as_mut().set_removal_result(q(""));self.start(move|cancel,_|{
            let n=rockdock::catalog::undo_track_removal_cancellable(&path,batch,&cancel)?;Ok(Outcome::RemovalChanged(path,n,true))
        })
    }
    fn refresh_after_track_removal(mut self:Pin<&mut Self>,path:&PathBuf){
        if self.rust().path.as_ref()!=Some(path){return}
        let artist=serde_json::from_str::<Value>(&self.artist_detail().to_string()).ok();
        let r=self.as_mut().rust_mut().get_mut();r.playback_scope=None;r.shuffle_cycle=None;r.offset=0;
        self.as_mut().set_selection_report(q(""));self.as_mut().set_bridge_report(q(""));self.as_mut().set_can_import_bridge(false);self.as_mut().set_ios_review_report(q(""));self.as_mut().set_playlist_import_report(q(""));self.as_mut().set_location_report(q(""));self.as_mut().set_location_result(q(""));
        self.as_mut().reset_thumbnails();self.as_mut().refresh_removal_undo();self.as_mut().refresh_location_undo();self.as_mut().clear_triage();
        if let Ok(lists)=rockdock::catalog::playlists(path){self.as_mut().set_playlists(q(&lists.to_string()));}
        self.as_mut().request_playlist_summary();self.as_mut().refresh();
        if self.media_category().to_string()=="artists"{if let Some(a)=artist.as_ref().and_then(|v|v["artist"].as_str()){self.as_mut().select_artist(&q(a),0);}}
        let available=self.rust().settings.remember_playback&&self.rust().settings.playback_bookmark.as_ref().is_some_and(|b|&b.catalog==path&&rockdock::catalog::playback_bookmark_row(path,&b.track_id).is_ok_and(|(_,id)|id==b.identity));
        self.as_mut().set_resume_available(available);
    }
    fn refresh_location_undo(mut self:Pin<&mut Self>){
        let state=self.rust().path.as_ref().and_then(|path|rockdock::catalog::last_location_mapping(path).ok()).unwrap_or(Value::Null);
        self.as_mut().set_location_undo(q(&state.to_string()));
    }
    pub fn undo_locations(mut self:Pin<&mut Self>,batch:&QString){
        if *self.direct_readonly(){return}
        if *self.busy(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let batch=batch.to_string();
        self.as_mut().set_location_report(q(""));self.as_mut().set_location_result(q(""));
        self.start(move|cancel,_|{
            let report=rockdock::catalog::undo_location_mapping(&path,&batch,&cancel)?;
            Ok(Outcome::LocationsUndone(path,report))
        })
    }
    pub fn smoke_location_rules(&self)->QString{
        if self.smoke_capture().to_string().is_empty(){q("")}
        else{q(&std::env::var("ROCKDOCK_QT_TEST_LOCATION_RULES").unwrap_or_default())}
    }
    pub fn media_directory(mut self:Pin<&mut Self>,track:&QString)->QString{
        let Some(path)=self.rust().path.as_ref()else{return q("")};
        match rockdock::catalog::local_media_directory_uri(path,&track.to_string()){
            Ok(uri)=>q(&uri),Err(e)=>{self.as_mut().set_status(q(&e));q("")}
        }
    }
    pub fn reveal_media(mut self:Pin<&mut Self>,track:&QString)->bool{
        let Some(path)=self.rust().path.as_ref()else{return false};
        match rockdock::catalog::local_media_reveal_uris(path,&track.to_string()){
            Ok((uri,directory))=>{
                if qobject::reveal_local_file(&q(&uri),&q(&directory)){
                    self.as_mut().set_status(q("Demande d’affichage du morceau local dans l’explorateur."));true
                }else{self.as_mut().set_status(q("Impossible d’ouvrir l’explorateur local."));false}
            }
            Err(e)=>{self.as_mut().set_status(q(&e));false}
        }
    }
    pub fn native_menu_host(&self)->bool{qobject::native_menu_host_available()}
    pub fn native_menu_exported(&self)->bool{qobject::native_menu_exported()}
    pub fn copy_location_text(mut self:Pin<&mut Self>,text:&QString)->bool{
        if qobject::copy_location_text(text){self.as_mut().set_status(q("Chemin copié dans le presse-papiers local."));true}
        else{self.as_mut().set_status(q("Impossible de copier ce chemin."));false}
    }
    pub fn smoke_clipboard_text(&self)->QString{
        if self.smoke_capture().to_string().is_empty(){q("")}else{qobject::test_offscreen_clipboard_text()}
    }
    pub fn open_itl_direct(self:Pin<&mut Self>,source:&QString,old_prefix:&QString,new_root:&QString){
        let source=local_path(source);let prefix=old_prefix.to_string();let root=local_path(new_root);
        let rules=if prefix.trim().is_empty()&&root.as_os_str().is_empty(){vec![]}else{vec![rockdock::media_map::Rule{source:prefix,destination:root}]};
        self.open_itl_direct_rules(source,rules)
    }
    fn open_itl_direct_rules(self:Pin<&mut Self>,source:PathBuf,rules:Vec<rockdock::media_map::Rule>){
        self.start(move|cancel,_|{
            let cache=rockdock::itl::direct_cache_home()?;
            let result=rockdock::itl::direct_index(&source,&cache,&rules,&cancel)?;
            let path=PathBuf::from(result["catalog"].as_str().ok_or("Index ITL introuvable")?);
            Ok(Outcome::OpenDirect(path,format!("ITL direct · lecture seule · {} · {} chemins associés · aucun média analysé",if result["cache_hit"]==true{"index réutilisé"}else{"index créé"},result["mapped"])))
        })
    }
    pub fn import_itl(
        self: Pin<&mut Self>,
        source: &QString,
        dest: &QString,
        old_prefix: &QString,
        new_root: &QString,
    ) {
        let (source, dest) = (local_path(source), local_path(dest));
        let prefix = old_prefix.to_string();
        let root = local_path(new_root);
        self.start(move|cancel,_|{
            let mut lib=rockdock::itl::import_experimental(&source)?;
            let mapped=if prefix.trim().is_empty(){0}else{
                let map=rockdock::media_map::PathMap::new(&prefix,&root)?;
                rockdock::media_map::apply(&mut lib,&[map])?
            };
            if cancel.load(Ordering::Relaxed){return Err("Import annulé".into())}
            rockdock::catalog::build_catalog_cancellable(&lib,&dest,&cancel)?;
            Ok(Outcome::Open(dest,format!("ITL expérimental · {mapped} chemins associés · copie source intacte · fidélité non certifiée")))
        })
    }
    pub fn import_xml(self:Pin<&mut Self>,source:&QString,dest:&QString){
        self.import_xml_mapped(source,dest,&q(""),&q(""))
    }
    pub fn import_xml_mapped(self:Pin<&mut Self>,source:&QString,dest:&QString,old_prefix:&QString,new_root:&QString){
        let (source,dest)=(local_path(source),local_path(dest));let prefix=old_prefix.to_string();let root=local_path(new_root);
        self.start(move |cancel,_|{
            let mut library=rockdock::import_xml(&source)?;
            let mapped=if prefix.trim().is_empty()&&root.as_os_str().is_empty(){0}
                else if prefix.trim().is_empty()||root.as_os_str().is_empty(){return Err("Précisez le préfixe ancien et le dossier correspondant".into())}
                else{let map=rockdock::media_map::PathMap::new(&prefix,&root)?;rockdock::media_map::apply(&mut library,&[map])?};
            if cancel.load(Ordering::Relaxed){return Err("Import annulé : aucun fichier créé".into())}
            rockdock::catalog::build_catalog_cancellable(&library,&dest,&cancel)?;
            Ok(Outcome::Open(dest,format!("Catalogue XML importé · {mapped} chemins associés explicitement · source intacte")))
        })
    }
    pub fn smoke_playlist_xml(&self)->QString{
        if self.smoke_capture().to_string().is_empty(){return q("")}
        q(&std::env::var("ROCKDOCK_QT_TEST_PLAYLIST_XML").unwrap_or_default())
    }
    pub fn optimize_search(self:Pin<&mut Self>){
        if *self.direct_readonly(){return}
        if *self.busy(){return}
        let Some(path)=self.rust().path.clone()else{return};
        self.start(move|cancel,tx|{
            let report=rockdock::catalog::optimize_catalog_search(&path,&cancel,|done,total|{let _=tx.send(Event::SearchProgress(done,total));})?;
            Ok(Outcome::SearchOptimized(path,report))
        })
    }
    pub fn preview_playlist_xml(mut self:Pin<&mut Self>,source:&QString){
        if *self.busy(){return}
        let Some(catalog)=self.rust().path.clone()else{return};
        self.as_mut().set_playlist_import_report(q(""));
        let source=local_path(source);
        self.start(move |cancel,_|{
            if cancel.load(Ordering::Relaxed){return Err("Prévisualisation annulée".into())}
            let mut report=rockdock::catalog::preview_playlist_import(&catalog,&source)?;
            // Bound the UI preview. Token covers the complete report; apply
            // recomputes every mapping under the write transaction.
            if let Some(rows)=report["rows"].as_array_mut(){
                let total=rows.len();
                if total>200{rows.sort_by_key(|r|r["status"]=="exact_pid_and_metadata");rows.truncate(200);}
                report["displayed_rows"]=serde_json::json!(total.min(200));
            }
            if let Some(obj)=report.as_object_mut(){obj.remove("mapping");}
            Ok(Outcome::PlaylistImportReport(report))
        })
    }
    pub fn apply_playlist_xml(self:Pin<&mut Self>,source:&QString,token:&QString,allow_same_name:bool){
        if *self.direct_readonly(){return}
        if *self.busy(){return}
        let Some(catalog)=self.rust().path.clone()else{return};
        let (source,token)=(local_path(source),token.to_string());
        self.start(move |cancel,_|{
            if cancel.load(Ordering::Relaxed){return Err("Import annulé".into())}
            Ok(Outcome::ImportedXmlPlaylist(rockdock::catalog::apply_playlist_import(&catalog,&source,&token,allow_same_name)?))
        })
    }
    pub fn export_playlist_xml(self:Pin<&mut Self>,ordinal:i32,dest:&QString){
        let Some(path)=self.rust().path.clone()else{return};
        let Ok(ordinal)=usize::try_from(ordinal)else{return};
        let dest=local_path(dest);
        self.start(move |cancel,_|{
            let lib=rockdock::catalog::export_playlist(&path,ordinal)?;
            if cancel.load(Ordering::Relaxed){return Err("Export annulé".into())}
            rockdock::export::write_xml_new(&lib,&dest)?;
            Ok(Outcome::Done("Liste XML exportée, sources intactes. iTunes peut créer une nouvelle liste de même nom.".into()))
        })
    }
    pub fn export_xml(mut self: Pin<&mut Self>, dest: &QString) {
        let Some(path) = self.rust().path.clone() else {
            self.as_mut()
                .set_status(q("Ouvrez un catalogue avant d’exporter."));
            return;
        };
        let dest = local_path(dest);
        self.start(move |cancel, _| {
            let lib = rockdock::catalog::export_library(&path)?;
            if cancel.load(Ordering::Relaxed) {
                return Err("Export annulé".into());
            }
            rockdock::export::write_xml_new(&lib, &dest)?;
            Ok(Outcome::Done(
                "Export XML créé · ce n’est pas un fichier ITL binaire.".into(),
            ))
        });
    }
    pub fn smoke_ios_db(&self)->QString{q(&std::env::var("ROCKDOCK_QT_TEST_IOS_DB").unwrap_or_default())}
    pub fn smoke_ios_wal(&self)->QString{q(&std::env::var("ROCKDOCK_QT_TEST_IOS_WAL").unwrap_or_default())}
    pub fn review_ios_snapshot(mut self:Pin<&mut Self>,source:&QString,wal:&QString,checkpointed:bool,playlist:&QString){
        if *self.busy(){return}
        let Some(catalog)=self.rust().path.clone()else{return};
        self.as_mut().set_ios_review_report(q(""));
        let (source,wal,playlist)=(local_path(source),local_path(wal),playlist.to_string());
        self.start(move |_,_|{
            let mode=if !wal.as_os_str().is_empty(){rockdock::ios_snapshot::SnapshotMode::WithWal(&wal)}
                else if checkpointed{rockdock::ios_snapshot::SnapshotMode::ConfirmedCheckpointed}else{return Err("Choisir copie WAL ou confirmer base checkpointée".into())};
            Ok(Outcome::IosReviewReport(rockdock::ios_snapshot::review_candidates(&source,mode,&playlist,&catalog)?))
        })
    }
    pub fn import_reviewed_ios(self:Pin<&mut Self>,source:&QString,wal:&QString,checkpointed:bool,playlist:&QString,token:&QString,name:&QString,confirmed:bool){
        if *self.direct_readonly(){return}
        if *self.busy(){return}
        let Some(catalog)=self.rust().path.clone()else{return};
        let (source,wal,playlist,token,name)=(local_path(source),local_path(wal),playlist.to_string(),token.to_string(),name.to_string());
        self.start(move |cancel,_|{
            if cancel.load(Ordering::Relaxed){return Err("Import annulé".into())}
            let mode=if !wal.as_os_str().is_empty(){rockdock::ios_snapshot::SnapshotMode::WithWal(&wal)}
                else if checkpointed{rockdock::ios_snapshot::SnapshotMode::ConfirmedCheckpointed}else{return Err("Choisir copie WAL ou confirmer base checkpointée".into())};
            Ok(Outcome::ImportedNativePlaylist(rockdock::ios_snapshot::import_independently_reviewed(&source,mode,&playlist,&catalog,&token,&name,confirmed)?))
        })
    }
    pub fn inspect_ios_snapshot(mut self:Pin<&mut Self>,source:&QString,wal:&QString,checkpointed:bool,playlist:&QString){
        if *self.busy(){return}
        self.as_mut().set_ios_snapshot_report(q(""));self.as_mut().set_ios_review_report(q(""));
        let (source,wal,playlist)=(local_path(source),local_path(wal),playlist.to_string());
        self.start(move |_,_|{
            let mode=if !wal.as_os_str().is_empty(){rockdock::ios_snapshot::SnapshotMode::WithWal(&wal)}
                else if checkpointed{rockdock::ios_snapshot::SnapshotMode::ConfirmedCheckpointed}else{return Err("Choisir copie WAL ou confirmer base checkpointée".into())};
            Ok(Outcome::IosSnapshotReport(rockdock::ios_snapshot::inspect(&source,mode,(!playlist.is_empty()).then_some(playlist.as_str()))?))
        })
    }
    pub fn smoke_key(&self,key:i32,modifiers:i32,text:&QString)->bool{
        !self.smoke_capture().to_string().is_empty()&&qobject::simulate_native_key(key,modifiers,text)
    }
    pub fn smoke_click(&self,x:f64,y:f64,modifiers:i32)->bool{!self.smoke_capture().to_string().is_empty()&&qobject::simulate_native_click(x,y,modifiers)}
    pub fn smoke_drag(&self,x:f64,y:f64,dx:f64,dy:f64)->bool{
        !self.smoke_capture().to_string().is_empty()&&qobject::simulate_native_drag(x,y,dx,dy)
    }
    pub fn append_tracks(mut self:Pin<&mut Self>,ordinal:i32,ids:&QString){
        if *self.direct_readonly(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let Ok(id)=usize::try_from(ordinal)else{return};
        let result=(||{let ids=serde_json::from_str::<Vec<String>>(&ids.to_string()).map_err(|e|e.to_string())?;
            let count=ids.len();rockdock::catalog::edit_playlist(&path,id,rockdock::catalog::PlaylistEdit::AppendMany(ids))?;Ok::<usize,String>(count)})();
        match result{
            Ok(n)=>{self.as_mut().update_playlist_ui(id,false);self.as_mut().set_status(q(&format!("{n} morceau(x) ajouté(s), sans recopier les fichiers")))}
            Err(e)=>self.as_mut().set_status(q(&e))
        }
    }
    pub fn request_thumbnail(self:Pin<&mut Self>,id:&QString){self.request_thumbnail_key(id.to_string())}
    pub fn request_album_thumbnail(self:Pin<&mut Self>,id:&QString){
        if id.to_string().is_empty(){return}
        self.request_thumbnail_key(format!("album:{}",id))
    }
    fn request_thumbnail_key(mut self:Pin<&mut Self>,id:String){
        let Some(path)=self.rust().path.clone()else{return};
        if id.is_empty(){return}
        let r=self.as_mut().rust_mut().get_mut();
        // A visible cache hit renews its recency. Queue remains bounded;
        // viewport delegates retry only while a key is actually visible.
        if r.thumb_cache.contains_key(&id){
            r.thumb_order.retain(|old|old!=&id);r.thumb_order.push_back(id);return
        }
        if r.thumb_waiting.contains(&id)||r.thumb_waiting.len()>=32{return}
        if r.thumb_tx.is_none(){
            let (tx,rx)=mpsc::sync_channel::<String>(32);let (result_tx,result_rx)=mpsc::channel();
            thread::spawn(move ||{
                let mut sidecars=rockdock::catalog::SidecarCache::default();
                while let Ok(id)=rx.recv(){
                    let art=if let Some(rep)=id.strip_prefix("album:"){rockdock::catalog::album_artwork_data_uri_cached(&path,rep,&mut sidecars)}else{rockdock::catalog::artwork_data_uri_cached(&path,&id,&mut sidecars)};
                    let thumb=art.ok().filter(|s|!s.is_empty()).map(|s|qobject::thumbnail_uri(&q(&s)).to_string()).unwrap_or_default();
                    if result_tx.send((id,thumb)).is_err(){break}
                }
            });
            r.thumb_tx=Some(tx);r.thumb_rx=Some(result_rx);
        }
        if r.thumb_tx.as_ref().is_some_and(|tx|tx.try_send(id.clone()).is_ok()){
            r.thumb_waiting.insert(id);self.as_mut().set_thumbs_pending(true)
        }
    }
    pub fn poll_thumbnails(mut self:Pin<&mut Self>){
        let mut changed=false;let r=self.as_mut().rust_mut().get_mut();
        if let Some(rx)=&r.thumb_rx{
            while let Ok((id,thumbnail))=rx.try_recv(){
                r.thumb_waiting.remove(&id);r.thumb_order.push_back(id.clone());r.thumb_cache.insert(id,thumbnail);changed=true;
                while r.thumb_order.len()>128{if let Some(old)=r.thumb_order.pop_front(){r.thumb_cache.remove(&old);}}
            }
        }
        let pending=!r.thumb_waiting.is_empty();
        let encoded=if changed{serde_json::to_string(&r.thumb_cache).ok()}else{None};
        if let Some(data)=encoded{self.as_mut().set_album_thumbs(q(&data))}
        self.as_mut().set_thumbs_pending(pending)
    }
    pub fn sort_tracks(mut self:Pin<&mut Self>,key:&QString){
        let key=key.to_string();
        if !matches!(key.as_str(),"default"|"position"|"title"|"artist"|"album"|"duration"|"genre"|"year"|"rating"|"plays"){return}
        if key=="position"&&self.rust().ordinal.is_none(){return}
        let descending=self.sort_key().to_string()==key&&!*self.sort_descending()&&key!="position"&&key!="default";
        self.as_mut().set_sort_key(q(&key));self.as_mut().set_sort_descending(descending);
        self.as_mut().rust_mut().get_mut().offset=0;self.refresh()
    }
    pub fn filter_columns(mut self:Pin<&mut Self>,filter:&QString){
        let result=serde_json::from_str::<rockdock::catalog::ColumnFilters>(&filter.to_string());
        match result{
            Ok(f)=>{let r=self.as_mut().rust_mut().get_mut();r.column_filter=f;r.offset=0;self.refresh()}
            Err(e)=>self.as_mut().set_status(q(&e.to_string()))
        }
    }
    pub fn column_groups(mut self:Pin<&mut Self>,dimension:&QString,filters:&QString,offset:i32)->QString{
        let Some(path)=self.rust().path.clone()else{return q("{}")};
        if offset<0{return q("{}")}
        let result=(||{let f=serde_json::from_str(&filters.to_string()).map_err(|e|e.to_string())?;
            rockdock::catalog::column_groups(&path,&dimension.to_string(),&f,100,offset as usize,&self.rust().query)})();
        match result{Ok(v)=>q(&v.to_string()),Err(e)=>{self.as_mut().set_status(q(&e));q("{}")}}
    }
    pub fn sync_facets(mut self:Pin<&mut Self>,kind:&QString,query:&QString,offset:i32)->QString{
        let Some(path)=self.rust().path.clone()else{return q("{}")};
        if offset<0{return q("{}")}
        match rockdock::catalog::facets(&path,&kind.to_string(),100,offset as usize,&query.to_string()){
            Ok(v)=>q(&v.to_string()),Err(e)=>{self.as_mut().set_status(q(&e));q("{}")}
        }
    }
    pub fn preview_music(mut self:Pin<&mut Self>,selection:&QString){
        if *self.busy(){return}
        let Some(path)=self.rust().path.clone()else{return};
        self.as_mut().set_selection_report(q(""));
        let selection=selection.to_string();
        self.start(move |_,_|{
            let s:rockdock::catalog::MusicSelection=serde_json::from_str(&selection).map_err(|e|e.to_string())?;
            Ok(Outcome::SelectionReport(rockdock::catalog::music_selection_preview(&path,&s)?))
        })
    }
    pub fn discover_usb(mut self:Pin<&mut Self>){
        if *self.busy(){return}
        self.as_mut().set_usb_model(q(""));
        self.as_mut().set_usb_report(q(""));
        self.start(|_,_|Ok(Outcome::UsbReport(rockdock::ios_discovery::discover())));
    }
    pub fn inspect_usb(mut self:Pin<&mut Self>,fingerprint:&QString){
        if *self.busy(){return}
        self.as_mut().set_usb_model(q(""));
        let fingerprint=fingerprint.to_string();
        self.start(move |_,_|Ok(Outcome::UsbModel(rockdock::ios_discovery::inspect_model(&fingerprint)?)));
    }
    pub fn smoke_append_path(&self)->QString{
        if self.smoke_capture().to_string().is_empty(){return q("")}
        q(&std::env::var("ROCKDOCK_QT_TEST_APPEND").unwrap_or_default())
    }
    pub fn smoke_tag_path(&self)->QString{q(&std::env::var("ROCKDOCK_QT_TEST_TAG_DEST").unwrap_or_default())}
    pub fn tag_preview(mut self:Pin<&mut Self>,id:&QString)->QString{
        let Some(path)=self.rust().path.clone()else{return q("{}")};
        match rockdock::tags::preview(&path,&id.to_string()){
            Ok(data)=>q(&data.to_string()),Err(e)=>{self.as_mut().set_status(q(&e));q("{}")}
        }
    }
    pub fn export_tagged_copy(self:Pin<&mut Self>,id:&QString,dest:&QString,cover:bool){
        let Some(path)=self.rust().path.clone()else{return};
        let id=id.to_string();let dest=local_path(dest);
        self.start(move |cancel,_| {
            if cancel.load(Ordering::Relaxed){return Err("Export annulé".into())}
            let report=rockdock::tags::export_copy_with_art(&path,&id,&dest,cover)?;
            Ok(Outcome::Done(format!("Nouvelle copie étiquetée vérifiée · données audio et original intacts · {}",report["destination"].as_str().unwrap_or(""))))
        })
    }
    pub fn smoke_cover_path(&self)->QString{q(&std::env::var("ROCKDOCK_QT_TEST_COVER").unwrap_or_default())}
    pub fn cover_uri(mut self:Pin<&mut Self>,id:&QString)->QString{
        let Some(path)=self.rust().path.clone()else{return q("")};
        match rockdock::catalog::artwork_data_uri(&path,&id.to_string()){
            Ok(uri)=>q(&uri),Err(e)=>{self.as_mut().set_status(q(&e));q("")}
        }
    }
    fn reset_thumbnails(mut self:Pin<&mut Self>){
        let r=self.as_mut().rust_mut().get_mut();
        r.thumb_tx=None;r.thumb_rx=None;r.thumb_waiting.clear();r.thumb_cache.clear();r.thumb_order.clear();
        let epoch=self.thumb_epoch().wrapping_add(1);
        self.as_mut().set_album_thumbs(q("{}"));self.as_mut().set_thumbs_pending(false);self.as_mut().set_thumb_epoch(epoch);
    }
    pub fn set_cover(mut self:Pin<&mut Self>,id:&QString,source:&QString)->bool{
        if *self.direct_readonly(){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        match rockdock::catalog::set_artwork(&path,&id.to_string(),&local_path(source)){
            Ok(())=>{self.as_mut().reset_thumbnails();self.as_mut().set_status(q("Pochette locale ajoutée. Médias intacts."));true},
            Err(e)=>{self.as_mut().set_status(q(&e));false}
        }
    }
    pub fn restore_cover_default(mut self:Pin<&mut Self>,id:&QString)->bool{
        if *self.direct_readonly(){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        match rockdock::catalog::restore_artwork_default(&path,&id.to_string()){
            Ok(())=>{self.as_mut().reset_thumbnails();self.as_mut().set_status(q("Pochette d’origine ou de dossier rétablie. Fichiers intacts."));true},
            Err(e)=>{self.as_mut().set_status(q(&e));false}
        }
    }
    pub fn refresh_artwork(mut self:Pin<&mut Self>){self.as_mut().reset_thumbnails();self.as_mut().set_status(q("Pochettes locales visibles actualisées, sans scan complet."));}
    pub fn remove_cover(mut self:Pin<&mut Self>,id:&QString)->bool{
        if *self.direct_readonly(){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        match rockdock::catalog::remove_artwork(&path,&id.to_string()){
            Ok(())=>{self.as_mut().reset_thumbnails();self.as_mut().set_status(q("Pochette masquée dans Wapititune. Média intact."));true},
            Err(e)=>{self.as_mut().set_status(q(&e));false}
        }
    }
    pub fn export_cover(mut self:Pin<&mut Self>,id:&QString,dest:&QString)->bool{
        let Some(path)=self.rust().path.clone()else{return false};
        match rockdock::catalog::export_artwork(&path,&id.to_string(),&local_path(dest)){
            Ok(())=>{self.as_mut().set_status(q("Pochette exportée sans écrasement."));true},
            Err(e)=>{self.as_mut().set_status(q(&e));false}
        }
    }
    pub fn track_info(mut self: Pin<&mut Self>,id:&QString)->QString{
        let Some(path)=self.rust().path.clone() else{return q("{}")};
        match rockdock::catalog::track_metadata(&path,&id.to_string()) {
            Ok(raw)=>q(&raw.to_string()),
            Err(e)=>{self.as_mut().set_status(q(&e));q("{}")}
        }
    }
    pub fn metadata_summary(mut self:Pin<&mut Self>,ids:&QString)->QString{
        let Some(path)=self.rust().path.clone()else{return q("{}")};
        let r=(||{let ids:Vec<String>=serde_json::from_str(&ids.to_string()).map_err(|e|e.to_string())?;rockdock::catalog::metadata_batch_summary(&path,&ids)})();
        match r{Ok(v)=>q(&v.to_string()),Err(e)=>{self.as_mut().set_status(q(&e));q("{}")}}
    }
    pub fn undo_track_batch(mut self:Pin<&mut Self>,ids:&QString)->bool{
        if *self.direct_readonly(){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        let r=(||{let ids:Vec<String>=serde_json::from_str(&ids.to_string()).map_err(|e|e.to_string())?;rockdock::catalog::undo_track_metadata_batch(&path,&ids)})();
        match r{Ok(n)=>{self.as_mut().request_playlist_summary();self.as_mut().refresh();self.as_mut().set_status(q(&format!("Modification groupée annulée : {n} morceau(x).")));true},Err(e)=>{self.as_mut().set_status(q(&e));false}}
    }
    pub fn edit_track_info(mut self: Pin<&mut Self>,ids:&QString,patch:&QString)->bool{
        if *self.direct_readonly(){self.as_mut().set_status(q("ITL direct : consultation en lecture seule."));return false}
        let Some(path)=self.rust().path.clone() else{return false};
        let r=(||{
            let ids:Vec<String>=serde_json::from_str(&ids.to_string()).map_err(|e|e.to_string())?;
            let patch:Value=serde_json::from_str(&patch.to_string()).map_err(|e|e.to_string())?;
            rockdock::catalog::edit_track_metadata(&path,&ids,&patch)
        })();
        match r{
            Ok(n)=>{self.as_mut().request_playlist_summary();self.as_mut().refresh();self.as_mut().set_status(q(&format!("{n} morceau(x) modifié(s) dans la bibliothèque. Fichiers audio intacts.")));true}
            Err(e)=>{self.as_mut().set_status(q(&e));false}
        }
    }
    pub fn undo_track_info(mut self: Pin<&mut Self>,id:&QString)->bool{
        if *self.direct_readonly(){return false}
        let Some(path)=self.rust().path.clone() else{return false};
        match rockdock::catalog::undo_track_metadata(&path,&id.to_string()){
            Ok(())=>{self.as_mut().request_playlist_summary();self.as_mut().refresh();self.as_mut().set_status(q("Dernière modification locale annulée."));true}
            Err(e)=>{self.as_mut().set_status(q(&e));false}
        }
    }
    pub fn run_lab(self:Pin<&mut Self>){
        self.run_lab_profile(&q("ipod-touch"),4096,&q("staging"))
    }
    pub fn run_lab_profile(mut self:Pin<&mut Self>,target:&QString,capacity:i32,fault:&QString){
        if *self.busy(){return}
        let target=target.to_string();let fault=fault.to_string();
        let Ok(capacity)=u64::try_from(capacity)else{self.as_mut().set_status(q("Capacité fictive invalide."));return};
        self.as_mut().set_lab_report(q(""));
        self.start(move |_,_| {
            use std::os::unix::fs::DirBuilderExt;
            static NEXT: std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
            let root=loop {
                let p=std::env::temp_dir().join(format!("rockdock-lab-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
                match std::fs::DirBuilder::new().mode(0o700).create(&p) {
                    Ok(())=>break p,
                    Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,
                    Err(e)=>return Err(e.to_string())
                }
            };
            let result=rockdock::device_lab::demo_profile(&root.join("fixture"),&target,capacity,&fault);
            std::fs::remove_dir_all(&root).map_err(|e|e.to_string())?;
            Ok(Outcome::LabReport(result?))
        });
    }
    pub fn bridge_preview(mut self: Pin<&mut Self>, source: &QString, snapshot: &QString) {
        let (source, snapshot) = (local_path(source), local_path(snapshot));
        self.as_mut().set_can_import_bridge(false);
        self.as_mut().start(move |_, _| {
            let plan = rockdock::bridge::plan_from_files(&source, &snapshot)?;
            Ok(Outcome::Report(
                plan.report,
                plan.derived_library.is_some(),
                None,
            ))
        });
    }
    pub fn bridge_import(
        self: Pin<&mut Self>,
        source: &QString,
        snapshot: &QString,
        dest: &QString,
    ) {
        let (source, snapshot, dest) = (local_path(source), local_path(snapshot), local_path(dest));
        self.start(move |cancel, _| {
            let plan = rockdock::bridge::plan_from_files(&source, &snapshot)?;
            let lib = plan
                .derived_library
                .as_ref()
                .ok_or("Import bloqué : aucune modification")?;
            if cancel.load(Ordering::Relaxed) {
                return Err("Import annulé".into());
            }
            rockdock::catalog::build_catalog_cancellable(lib, &dest, &cancel)?;
            Ok(Outcome::Report(plan.report, true, Some(dest)))
        });
    }
    fn update_playlist_ui(mut self:Pin<&mut Self>,edited:usize,select:bool){
        let Some(path)=self.rust().path.clone()else{return};
        match rockdock::catalog::playlists(&path){
            Ok(lists)=>{
                let entry=lists.as_array().and_then(|a|a.iter().find(|p|p["ordinal"].as_str().and_then(|s|s.parse::<usize>().ok())==Some(edited)));
                let title=entry.and_then(|p|p["name"].as_str()).map(str::to_owned);
                let folder=entry.is_some_and(|p|p["folder"]==true);
                self.as_mut().set_playlists(q(&lists.to_string()));
                self.as_mut().rust_mut().get_mut().last_edited=Some(edited);
                self.as_mut().set_can_undo_playlist(true);
                if select&&!folder{
                    if let Some(title)=title{self.as_mut().select_playlist(edited as i32,&q(&title))}
                    else if self.rust().ordinal==Some(edited){self.as_mut().select_playlist(-1,&q("Morceaux"))}
                    else{self.as_mut().refresh()}
                }else{if self.rust().ordinal==Some(edited){self.as_mut().request_playlist_summary()}self.as_mut().refresh()}
            },
            Err(e)=>self.as_mut().set_status(q(&e))
        }
    }
    pub fn save_smart_playlist(mut self:Pin<&mut Self>,ordinal:i32,name:&QString,parent:&QString,rules:&QString)->bool{
        if *self.direct_readonly(){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        let parsed=match serde_json::from_str::<rockdock::catalog::SmartRules>(&rules.to_string()){
            Ok(v)=>v,Err(e)=>{self.as_mut().set_status(q(&format!("Règles invalides : {e}")));return false}
        };
        let result=if ordinal<0{
            rockdock::catalog::create_local_smart_playlist(&path,&name.to_string(),&parent.to_string(),parsed)
        }else{
            let id=ordinal as usize;
            rockdock::catalog::edit_playlist(&path,id,rockdock::catalog::PlaylistEdit::UpdateSmartRules(parsed)).map(|_|id)
        };
        match result{
            Ok(id)=>{self.as_mut().update_playlist_ui(id,true);self.as_mut().set_status(q("Liste intelligente locale recalculée."));true},
            Err(e)=>{self.as_mut().set_status(q(&e));false}
        }
    }
    pub fn create_playlist_folder(mut self:Pin<&mut Self>,name:&QString,parent:&QString){
        if *self.direct_readonly(){return}
        let Some(path)=self.rust().path.clone()else{return};
        match rockdock::catalog::create_local_folder(&path,&name.to_string(),&parent.to_string()){
            Ok(id)=>{self.as_mut().update_playlist_ui(id,false);self.as_mut().set_status(q("Dossier local créé, aucun média déplacé."))},
            Err(e)=>self.as_mut().set_status(q(&e))
        }
    }
    pub fn create_playlist_in_folder(mut self:Pin<&mut Self>,name:&QString,parent:&QString){
        if *self.direct_readonly(){return}
        let Some(path)=self.rust().path.clone()else{return};
        match rockdock::catalog::create_local_playlist_in_folder(&path,&name.to_string(),&parent.to_string(),&[]){
            Ok(id)=>{self.as_mut().update_playlist_ui(id,true);self.as_mut().set_status(q("Liste locale créée dans le dossier."))},
            Err(e)=>self.as_mut().set_status(q(&e))
        }
    }
    pub fn edit_playlist_entry(mut self:Pin<&mut Self>,ordinal:i32,action:&QString,value:&QString){
        if *self.direct_readonly(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let Ok(id)=usize::try_from(ordinal)else{return};
        let (edit,message)=match action.to_string().as_str(){
            "rename"=>(rockdock::catalog::PlaylistEdit::Rename(value.to_string()),"Nom modifié localement."),
            "move"=>(rockdock::catalog::PlaylistEdit::MoveInto(value.to_string()),"Liste ou dossier réorganisé localement, fichiers intacts."),
            "delete"=>(rockdock::catalog::PlaylistEdit::Delete,"Entrée retirée du catalogue local; fichiers intacts."),
            _=>{self.as_mut().set_status(q("Action de liste inconnue."));return}
        };
        let select=self.rust().ordinal==Some(id);
        match rockdock::catalog::edit_playlist(&path,id,edit){
            Ok(())=>{self.as_mut().update_playlist_ui(id,select);self.as_mut().set_status(q(message))},
            Err(e)=>self.as_mut().set_status(q(&e))
        }
    }
    pub fn display_local_path(&self,path:&QString)->QString{
        q(&local_path(path).to_string_lossy())
    }
    pub fn native_window_shadow(&self)->bool{qobject::refresh_native_shadow()}
    pub fn startup_library_modifier(&self)->bool{qobject::startup_library_modifier_pressed()}
    pub fn dismiss_library_chooser(mut self:Pin<&mut Self>){
        self.as_mut().set_library_chooser_requested(false);
        if self.rust().path.is_none(){
            let last=self.rust().settings.last_catalog.clone();
            if let Some(path)=last.filter(|p|p.is_file()){
                self.as_mut().open_catalog(&q(&path.to_string_lossy()));
            }
        }
    }
    pub fn parent_local_path(&self,path:&QString)->QString{
        let p=local_path(path);
        if p.is_absolute(){q(&p.parent().map(|v|v.to_string_lossy().into_owned()).unwrap_or_default())}else{q("")}
    }
    pub fn smoke_drop_payload(&self)->QString{
        if self.smoke_capture().to_string().is_empty(){q("")}else{q(&std::env::var("ROCKDOCK_QT_DROP_PAYLOAD").unwrap_or_default())}
    }
    pub fn smoke_url_drop(&self,x:f64,y:f64,payload:&QString,commit:bool)->bool{
        !self.smoke_capture().to_string().is_empty()&&qobject::simulate_native_url_drop(x,y,payload,commit)
    }
    pub fn smoke_folder_choice(&self)->QString{
        if self.smoke_capture().to_string().is_empty(){q("")}else{q(&std::env::var("ROCKDOCK_QT_FOLDER_CHOICE").unwrap_or_default())}
    }
    pub fn valid_import_folder(&self,path:&QString)->bool{
        let p=local_path(path);
        p.is_absolute()&&std::fs::symlink_metadata(&p).is_ok_and(|m|m.is_dir()&&!m.file_type().is_symlink())
    }
    pub fn smoke_recommendation_seed(&self)->QString{
        if self.smoke_capture().to_string().is_empty(){q("")}else{q(&std::env::var("ROCKDOCK_QT_RECOMMEND_SEED").unwrap_or_default())}
    }
    pub fn generate_recommendation_playlist(mut self:Pin<&mut Self>,seed:&QString){
        if *self.direct_readonly(){return}
        if *self.busy(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let seed=seed.to_string();
        self.as_mut().start(move |cancel,_|{
            let report=rockdock::recommendations::preview(&path,&seed,false,&cancel)?;
            if cancel.load(Ordering::Relaxed){return Err("Création annulée".into())}
            let name=report.seed_title.chars().filter(|c|!c.is_control()).take(120).collect::<String>();
            let ord=rockdock::recommendations::create_playlist(&path,&report,&name)?;
            Ok(Outcome::RecommendationPlaylistChanged(path,ord))
        });
    }
    pub fn refresh_recommendation_playlist(mut self:Pin<&mut Self>,ordinal:i32,seed:&QString,limit:i32){
        if *self.direct_readonly(){return}
        if *self.busy()||ordinal<0||*self.selected_ordinal()!=ordinal{return}
        let Some(path)=self.rust().path.clone()else{return};
        let Ok(revision)=self.playlist_revision().to_string().parse::<usize>()else{return};
        let seed=seed.to_string();let limit=limit.max(0) as usize;
        self.as_mut().start(move |cancel,_|{
            let report=rockdock::recommendations::preview_limit(&path,&seed,false,limit,&cancel)?;
            if cancel.load(Ordering::Relaxed){return Err("Actualisation annulée".into())}
            rockdock::catalog::refresh_recommendation_playlist(&path,ordinal as usize,revision,&report)?;
            Ok(Outcome::RecommendationPlaylistChanged(path,ordinal as usize))
        });
    }
    pub fn preview_recommendations(mut self:Pin<&mut Self>,seed:&QString,online:bool){
        if *self.busy(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let seed=seed.to_string();
        self.as_mut().rust_mut().get_mut().reviewed_recommendation=None;
        self.as_mut().set_recommendation_report(q(""));
        self.as_mut().set_recording_candidates(q(""));
        self.as_mut().start(move |cancel,_|{
            let report=rockdock::recommendations::preview(&path,&seed,online,&cancel)?;
            Ok(Outcome::RecommendationReport(path,report))
        });
    }
    pub fn create_recommendation_playlist(mut self:Pin<&mut Self>,name:&QString)->bool{
        if *self.direct_readonly(){return false}
        if *self.busy(){return false}
        let Some((path,report))=self.rust().reviewed_recommendation.clone()else{return false};
        if self.rust().path.as_ref()!=Some(&path){self.as_mut().set_status(q("Bibliothèque différente de l’aperçu."));return false}
        match rockdock::recommendations::create_playlist(&path,&report,&name.to_string()){
            Ok(id)=>{
                self.as_mut().rust_mut().get_mut().reviewed_recommendation=None;
                self.as_mut().set_recommendation_report(q(""));
                self.as_mut().update_playlist_ui(id,true);
                self.as_mut().set_status(q("Liste de recommandations locale créée · aucun fichier modifié."));true
            }
            Err(e)=>{self.as_mut().set_status(q(&e));false}
        }
    }
    pub fn search_recording_candidates(mut self:Pin<&mut Self>,seed:&QString){
        if *self.busy(){return}
        let Some((path,report))=self.rust().reviewed_recommendation.as_ref()else{return};
        if self.rust().path.as_ref()!=Some(path)||report.seed_id!=seed.to_string(){return}
        let path=path.clone();let seed=seed.to_string();
        self.as_mut().set_recording_candidates(q(""));
        self.as_mut().start(move |cancel,_|{
            let values=rockdock::musicbrainz::search(&path,&seed,&cancel)?;
            Ok(Outcome::RecordingCandidates(path,seed,values))
        })
    }
    pub fn associate_recording_mbid(mut self:Pin<&mut Self>,seed:&QString,mbid:&QString)->bool{
        if *self.direct_readonly(){return false}
        if *self.busy(){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        let Some(mbid)=rockdock::recommendations::mbid(&mbid.to_string())else{
            self.as_mut().set_status(q("Identifiant MusicBrainz invalide."));return false;
        };
        match rockdock::catalog::edit_track_metadata(&path,&[seed.to_string()],&serde_json::json!({"MusicBrainz Recording ID":mbid})){
            Ok(_)=>{self.as_mut().set_status(q("Identifiant enregistré dans le catalogue uniquement."));true}
            Err(e)=>{self.as_mut().set_status(q(&e));false}
        }
    }
    pub fn create_local_playlist(mut self: Pin<&mut Self>, name: &QString) {
        if *self.direct_readonly(){return}
        let Some(path) = self.rust().path.clone() else {
            return;
        };
        match rockdock::catalog::create_local_playlist(&path, &name.to_string(), &[]) {
            Ok(id) => {
                self.as_mut().update_playlist_ui(id, true);
                self.as_mut().set_status(q("Liste locale créée."));
            }
            Err(e) => self.as_mut().set_status(q(&e)),
        }
    }
    pub fn copy_current_playlist(mut self: Pin<&mut Self>, name: &QString) {
        if *self.direct_readonly(){return}
        let r = self.rust();
        let (Some(path), Some(ordinal)) = (r.path.clone(), r.ordinal) else {
            return;
        };
        match rockdock::catalog::copy_playlist(&path, ordinal, &name.to_string()) {
            Ok(id) => {
                self.as_mut().update_playlist_ui(id, true);
                self.as_mut()
                    .set_status(q("Copie locale modifiable créée."))
            }
            Err(e) => self.as_mut().set_status(q(&e)),
        }
    }
    fn current_edit(mut self: Pin<&mut Self>, action: rockdock::catalog::PlaylistEdit) {
        let r = self.rust();
        let (Some(path), Some(id)) = (r.path.clone(), r.ordinal) else {
            return;
        };
        match rockdock::catalog::edit_playlist(&path, id, action) {
            Ok(()) => self.as_mut().update_playlist_ui(id, true),
            Err(e) => self.as_mut().set_status(q(&e)),
        }
    }
    pub fn rename_local_playlist(self: Pin<&mut Self>, name: &QString) {
        if *self.direct_readonly(){return}
        self.current_edit(rockdock::catalog::PlaylistEdit::Rename(name.to_string()))
    }
    pub fn delete_local_playlist(self: Pin<&mut Self>) {
        if *self.direct_readonly(){return}
        self.current_edit(rockdock::catalog::PlaylistEdit::Delete)
    }
    pub fn remove_playlist_members(mut self:Pin<&mut Self>,members:&QString,revision:&QString){
        if *self.direct_readonly(){return}
        let parsed=(||{let members:Vec<rockdock::catalog::PlaylistOccurrence>=serde_json::from_str(&members.to_string()).map_err(|e|e.to_string())?;
            let expected_revision=revision.to_string().parse::<usize>().map_err(|_|"Playlist revision missing".to_string())?;
            Ok::<_,String>(rockdock::catalog::PlaylistEdit::RemoveMany{members,expected_revision})})();
        match parsed{Ok(edit)=>self.current_edit(edit),Err(e)=>self.as_mut().set_status(q(&e))}
    }
    pub fn move_playlist_members(mut self:Pin<&mut Self>,members:&QString,revision:&QString,direction:i32){
        if *self.direct_readonly(){return}
        let parsed=(||{let members:Vec<rockdock::catalog::PlaylistOccurrence>=serde_json::from_str(&members.to_string()).map_err(|e|e.to_string())?;
            let expected_revision=revision.to_string().parse::<usize>().map_err(|_|"Playlist revision missing".to_string())?;
            let direction=i8::try_from(direction).map_err(|_|"Invalid move direction".to_string())?;
            Ok::<_,String>(rockdock::catalog::PlaylistEdit::MoveMany{members,expected_revision,direction})})();
        match parsed{Ok(edit)=>self.current_edit(edit),Err(e)=>self.as_mut().set_status(q(&e))}
    }
    pub fn remove_local_member(self: Pin<&mut Self>, position: i32, track_id: &QString) {
        if *self.direct_readonly(){return}
        if let Ok(position) = usize::try_from(position) {
            self.current_edit(rockdock::catalog::PlaylistEdit::Remove {
                position,
                expected_track: track_id.to_string(),
            })
        }
    }
    pub fn move_local_member(self: Pin<&mut Self>, position: i32, delta: i32, track_id: &QString) {
        if *self.direct_readonly(){return}
        if let (Ok(from), Ok(to)) = (
            usize::try_from(position),
            usize::try_from(position.saturating_add(delta)),
        ) {
            self.current_edit(rockdock::catalog::PlaylistEdit::Move {
                from,
                to,
                expected_track: track_id.to_string(),
            })
        }
    }
    pub fn add_to_local_playlist(mut self: Pin<&mut Self>, ordinal: i32, track_id: &QString) {
        if *self.direct_readonly(){return}
        let Some(path) = self.rust().path.clone() else {
            return;
        };
        let Ok(id) = usize::try_from(ordinal) else {
            return;
        };
        match rockdock::catalog::edit_playlist(
            &path,
            id,
            rockdock::catalog::PlaylistEdit::Append(track_id.to_string()),
        ) {
            Ok(()) => {
                self.as_mut().update_playlist_ui(id, false);
                self.as_mut().set_status(q(
                    "Morceau ajouté localement à la liste, sans recopier le fichier.",
                ))
            }
            Err(e) => self.as_mut().set_status(q(&e)),
        }
    }
    pub fn undo_playlist_edit(mut self: Pin<&mut Self>) {
        if *self.direct_readonly(){return}
        let r = self.rust();
        let (Some(path), Some(id)) = (r.path.clone(), r.last_edited) else {
            return;
        };
        match rockdock::catalog::edit_playlist(
            &path,
            id,
            rockdock::catalog::PlaylistEdit::Undo,
        ) {
            Ok(()) => {
                self.as_mut().update_playlist_ui(id, true);
                self.as_mut()
                    .set_status(q("Dernière modification annulée."))
            }
            Err(e) => self.as_mut().set_status(q(&e)),
        }
    }
    pub fn media_uri(mut self: Pin<&mut Self>, track_id: &QString) -> QString {
        let Some(path) = self.rust().path.clone() else {
            return q("");
        };
        match rockdock::catalog::media_uri(&path, &track_id.to_string()) {
            Ok(uri) => q(&uri),
            Err(e) => {
                self.as_mut().set_status(q(&e));
                q("")
            }
        }
    }
    pub fn cancel(mut self: Pin<&mut Self>) {
        if let Some(c) = &self.rust().cancel {
            c.store(true, Ordering::Relaxed)
        }
        self.as_mut().set_status(q(
            "Annulation demandée · vérification à la prochaine étape…",
        ));
    }
    pub fn poll(mut self: Pin<&mut Self>) {
        // Coalesce progress notifications: a fast 40k import must not
        // artificially wait for thousands of UI timer ticks after completion.
        let event = match &self.rust().rx {
            Some(rx) => {
                let mut latest = None;
                loop {
                    match rx.try_recv() {
                        Ok(done @ Event::Completed(_)) => {
                            latest = Some(done);
                            break;
                        }
                        Ok(progress) => latest = Some(progress),
                        Err(mpsc::TryRecvError::Empty) => break,
                        Err(mpsc::TryRecvError::Disconnected) => {
                            latest = Some(Event::Completed(Err("Opération interrompue".into())));
                            break;
                        }
                    }
                }
                latest
            }
            None => None,
        };
        match event {
            Some(Event::TriageProgress(a,b))=>self.as_mut().set_status(q(&format!("Diagnostic local : {a}/{b} référence(s) · aucun fichier audio lu…"))),
            Some(Event::LocationProgress(a,b))=>self.as_mut().set_status(q(&format!("Références examinées : {a}/{b} · aucun média lu…"))),
            Some(Event::SearchProgress(a,b))=>self.as_mut().set_status(q(&format!("Indexation des métadonnées locales : {a}/{b} · aucun fichier audio lu…"))),
            Some(Event::CopyProgress(a, b)) => self.as_mut().set_status(q(&format!(
                "Copie vérifiée : {a} / {b} fichiers · les originaux sont conservés…"
            ))),
            Some(Event::Progress(a, b)) => self.as_mut().set_status(q(&format!(
                "{a} fichiers examinés · {b} morceaux reconnus…"
            ))),
            Some(Event::Completed(result)) => {
                let r = self.as_mut().rust_mut().get_mut();
                r.rx = None;
                r.cancel = None;
                self.as_mut().set_busy(false);
                match result {
                    Ok(Outcome::Open(path, message)) => {
                        self.as_mut().open_catalog(&q(&path.to_string_lossy()));
                        self.as_mut().set_status(q(&message));
                    }
                    Ok(Outcome::OpenDirect(path,message))=>{
                        self.as_mut().open_catalog_impl(&q(&path.to_string_lossy()),true);
                        self.as_mut().set_status(q(&message));
                    }
                    Ok(Outcome::Appended(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){
                            if let Ok(lists)=rockdock::catalog::playlists(&path){self.as_mut().set_playlists(q(&lists.to_string()));}
                            let artist=serde_json::from_str::<Value>(&self.artist_detail().to_string()).ok();
                            self.as_mut().request_playlist_summary();self.as_mut().refresh();
                            if self.media_category().to_string()=="artists"{
                                if let Some(v)=artist{
                                    if let Some(a)=v["artist"].as_str(){self.as_mut().select_artist(&q(a),v["offset"].as_u64().unwrap_or(0).min(i32::MAX as u64) as i32);}
                                }
                            }
                            self.as_mut().set_append_report(q(&report.to_string()));
                        }
                        let label=if report["mode"]=="copy-organized"{"copie(s) vérifiée(s)"}else{"ajout(s)"};
                        self.as_mut().set_status(q(&format!("{} {label} · {} inchangé(s) · {} modifié(s) détecté(s) · {} anciennes références à vérifier · {} avertissements",
                            report["added"],report["unchanged"],report["changed"],report["unverified"],report["warning_count"])));
                    }
                    Ok(Outcome::PlaylistImportReport(report))=>{self.as_mut().set_playlist_import_report(q(&report.to_string()));self.as_mut().set_status(q("Prévisualisation XML terminée · aucun fichier audio modifié."));}
                    Ok(Outcome::TriageReport(path,report))=>{
                        let locations=report.summary()["mode"]=="locations";
                        if self.rust().path.as_ref()==Some(&path){let summary=report.summary().to_string();self.as_mut().rust_mut().get_mut().triage_report=Some(Arc::new(report));self.as_mut().set_triage_summary(q(&summary));}
                        self.as_mut().set_status(q(if locations{"Diagnostic terminé · présence / taille uniquement, aucun fichier audio lu."}else{"Diagnostic terminé · indices de doublons, aucune suppression automatique."}));
                    }
                    Ok(Outcome::RemovalPreview(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().set_removal_preview(q(&report.to_string()));}
                        self.as_mut().set_status(q("Aperçu du retrait local prêt · aucun fichier modifié."));
                    }
                    Ok(Outcome::RemovalChanged(path,count,undo))=>{
                        if self.rust().path.as_ref()==Some(&path){
                            self.as_mut().refresh_after_track_removal(&path);
                            self.as_mut().set_removal_result(q(&serde_json::json!({"count":count,"undo":undo}).to_string()));
                        }
                        self.as_mut().set_status(q(&format!("{count} morceau(x) {} · fichiers et identités préservés.",if undo{"rétabli(s)"}else{"retiré(s) de la bibliothèque"})));
                    }
                    Ok(Outcome::RecordingCandidates(path,seed,values))=>{
                        if self.rust().path.as_ref()==Some(&path)&&self.rust().reviewed_recommendation.as_ref().is_some_and(|(_,report)|report.seed_id==seed){
                            self.as_mut().set_recording_candidates(q(&serde_json::to_string(&values).unwrap_or_default()));
                        }
                        self.as_mut().set_status(q("Résultats MusicBrainz consultés · aucun identifiant associé automatiquement."));
                    }
                    Ok(Outcome::RecommendationPlaylistChanged(path,ordinal))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().update_playlist_ui(ordinal,true);}
                        self.as_mut().set_status(q("Liste de morceaux similaires prête · fichiers intacts."));
                    }
                    Ok(Outcome::RecommendationReport(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){
                            self.as_mut().set_recommendation_report(q(&serde_json::to_string(&report).unwrap_or_default()));
                            self.as_mut().rust_mut().get_mut().reviewed_recommendation=Some((path,report));
                        }
                        self.as_mut().set_status(q("Aperçu des recommandations prêt · aucune lecture lancée."));
                    }
                    Ok(Outcome::LocationsPreview(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().set_location_report(q(&report.to_string()));}
                        self.as_mut().set_status(q("Aperçu des emplacements prêt · présence des fichiers uniquement, aucun audio lu."));
                    }
                    Ok(Outcome::LocationsMapped(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){
                            let r=self.as_mut().rust_mut().get_mut();r.thumb_tx=None;r.thumb_rx=None;r.thumb_waiting.clear();r.thumb_cache.clear();r.thumb_order.clear();
                            self.as_mut().set_album_thumbs(q("{}"));self.as_mut().set_thumbs_pending(false);
                            self.as_mut().request_playlist_summary();self.as_mut().refresh();self.as_mut().refresh_location_undo();self.as_mut().set_location_result(q(&report.to_string()));
                        }
                        self.as_mut().set_status(q(&format!("{} référence(s) associée(s) · {} inchangée(s) · médias et source d’origine intacts.",report["updated"],report["untouched"])));
                    }
                    Ok(Outcome::LocationsUndone(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){
                            let r=self.as_mut().rust_mut().get_mut();r.thumb_tx=None;r.thumb_rx=None;r.thumb_waiting.clear();r.thumb_cache.clear();r.thumb_order.clear();
                            self.as_mut().set_album_thumbs(q("{}"));self.as_mut().set_thumbs_pending(false);
                            self.as_mut().request_playlist_summary();self.as_mut().refresh();self.as_mut().refresh_location_undo();self.as_mut().set_location_result(q(&report.to_string()));
                        }
                        self.as_mut().set_status(q(&format!("{} ancienne(s) référence(s) restaurée(s) · métadonnées et médias conservés.",report["restored"])));
                    }
                    Ok(Outcome::SearchOptimized(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().refresh()}
                        self.as_mut().set_status(q(&format!("Index de recherche optimisé · {} métadonnées · aucun fichier audio lu ou modifié.",report["metadata_records"])))
                    }
                    Ok(Outcome::ImportedXmlPlaylist(id))=>{self.as_mut().update_playlist_ui(id,true);self.as_mut().set_status(q("Liste XML disponible dans le catalogue local, sans recopier les morceaux."));}
                    Ok(Outcome::ImportedNativePlaylist(id))=>{self.as_mut().update_playlist_ui(id,true);self.as_mut().set_status(q("Liste copiée dans la bibliothèque locale. Aucun appareil ni fichier audio modifié."));}
                    Ok(Outcome::IosReviewReport(report))=>{self.as_mut().set_ios_review_report(q(&report.to_string()));self.as_mut().set_status(q("Correspondances candidates calculées · vérification indépendante requise"));}
                    Ok(Outcome::IosSnapshotReport(report))=>{self.as_mut().set_ios_snapshot_report(q(&report.to_string()));self.as_mut().set_status(q("Copie Music examinée · aucune identité ni synchronisation matérielle validée"));}
                    Ok(Outcome::SelectionReport(report))=>{self.as_mut().set_selection_report(q(&report.to_string()));self.as_mut().set_status(q("Aperçu local calculé · aucun appareil cible ni transfert"));}
                    Ok(Outcome::UsbReport(report))=>{
                        self.as_mut().set_usb_report(q(&report.to_string()));
                        self.as_mut().set_status(q("Recherche USB terminée · aucun appairage ni session"));
                    }
                    Ok(Outcome::UsbModel(model))=>{
                        self.as_mut().set_usb_model(q(&model.to_string()));
                        self.as_mut().set_status(q("Informations modèle/OS en lecture seule · synchronisation bloquée"));
                    }
                    Ok(Outcome::LabReport(report)) => {
                        self.as_mut().set_lab_report(q(&report.to_string()));
                        self.as_mut().set_status(q("Laboratoire terminé · aucun appareil physique consulté"));
                    }
                    Ok(Outcome::Done(message)) => self.as_mut().set_status(q(&message)),
                    Ok(Outcome::Report(report, allowed, dest)) => {
                        self.as_mut().set_bridge_report(q(&report.to_string()));
                        self.as_mut().set_can_import_bridge(allowed);
                        if let Some(path) = dest {
                            self.as_mut().open_catalog(&q(&path.to_string_lossy()))
                        }
                    }
                    Err(e) => self.as_mut().set_status(q(&e)),
                }
            }
            None => (),
        }
    }
}
