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
        fn install_wapititune_translations();
        fn current_ui_language()->QString;
        fn translate_ui_status(source:&QString)->QString;
        fn ui_language_preference()->QString;
        fn ui_languages_json()->QString;
        fn save_ui_language_preference(language:&QString)->bool;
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
        #[qproperty(QString, mix_tiles, cxx_name="mixTiles")]
        #[qproperty(bool, mix_tiles_pending, cxx_name="mixTilesPending")]
        #[qproperty(QString, status)]
        #[qproperty(QString, status_presentation, cxx_name="statusPresentation")]
        #[qproperty(QString, direct_open_failure, cxx_name="directOpenFailure")]
        #[qproperty(QString, heading)]
        #[qproperty(bool, system_heading, cxx_name="systemHeading")]
        #[qproperty(QString, catalog)]
        #[qproperty(QString, bridge_report, cxx_name = "bridgeReport")]
        #[qproperty(QString, lab_report, cxx_name = "labReport")]
        #[qproperty(QString, usb_report, cxx_name = "usbReport")]
        #[qproperty(QString, usb_model, cxx_name = "usbModel")]
        #[qproperty(QString, selection_report, cxx_name = "selectionReport")]
        #[qproperty(QString, ios_snapshot_report, cxx_name = "iosSnapshotReport")]
        #[qproperty(QString, playlist_import_report, cxx_name = "playlistImportReport")]
        #[qproperty(QString, recommendation_report, cxx_name="recommendationReport")]
        #[qproperty(QString, native_static_review, cxx_name="nativeStaticReview")]
        #[qproperty(QString, metadata_candidates, cxx_name="metadataCandidates")]
        #[qproperty(QString, recording_candidates, cxx_name="recordingCandidates")]
        #[qproperty(QString, ios_route_report, cxx_name = "iosRouteReport")]
        #[qproperty(QString, ios_review_report, cxx_name = "iosReviewReport")]
        #[qproperty(QString, sort_key, cxx_name = "sortKey")]
        #[qproperty(bool, sort_descending, cxx_name = "sortDescending")]
        #[qproperty(QString, file_text_review, cxx_name="fileTextReview")]
        #[qproperty(QString, file_text_result, cxx_name="fileTextResult")]
        #[qproperty(QString, file_artwork_review, cxx_name="fileArtworkReview")]
        #[qproperty(QString, file_artwork_result, cxx_name="fileArtworkResult")]
        #[qproperty(QString,native_media_review,cxx_name="nativeMediaReview")]
        #[qproperty(QString, local_audio_details, cxx_name="localAudioDetails")]
        #[qproperty(QString, album_thumbs, cxx_name = "albumThumbs")]
        #[qproperty(QString, artist_detail, cxx_name = "artistDetail")]
        #[qproperty(bool, thumbs_pending, cxx_name = "thumbsPending")]
        #[qproperty(i32, thumb_epoch, cxx_name="thumbEpoch")]
        #[qproperty(bool, import_preview_active, cxx_name="importPreviewActive")]
        #[qproperty(bool, import_preview_committed, cxx_name="importPreviewCommitted")]
        #[qproperty(QString, import_preview_rows, cxx_name="importPreviewRows")]
        #[qproperty(QString, import_preview_art, cxx_name="importPreviewArt")]
        #[qproperty(QString, import_preview_message, cxx_name="importPreviewMessage")]
        #[qproperty(QString, import_preview_presentation, cxx_name="importPreviewPresentation")]
        #[qproperty(i32, import_preview_total, cxx_name="importPreviewTotal")]
        #[qproperty(bool, busy)]
        #[qproperty(bool, can_import_bridge, cxx_name = "canImportBridge")]
        #[qproperty(bool, can_previous, cxx_name = "canPrevious")]
        #[qproperty(i32, page_index, cxx_name="pageIndex")]
        #[qproperty(i32, facet_count, cxx_name="facetCount")]
        #[qproperty(i32, track_count, cxx_name="trackCount")]
        #[qproperty(i32, browse_epoch, cxx_name="browseEpoch")]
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
        #[qproperty(bool, ai_opt_in, cxx_name = "aiOptIn")]
        #[qproperty(bool, copy_mode, cxx_name = "copyMode")]
        #[qproperty(QString, media_parent, cxx_name = "mediaParent")]
        #[qproperty(QString, media_name, cxx_name = "mediaName")]
        #[qproperty(f64, preferred_volume, cxx_name = "preferredVolume")]
        #[qproperty(bool, remember_playback, cxx_name="rememberPlayback")]
        #[qproperty(bool, resume_available, cxx_name="resumeAvailable")]
        #[qproperty(QString, section_view_settings, cxx_name="sectionViewSettings")]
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
        #[qproperty(bool, native_editable, cxx_name = "nativeEditable")]
        #[qproperty(QString, native_undo_review, cxx_name="nativeUndoReview")]
        #[qproperty(QString, native_undo_result, cxx_name="nativeUndoResult")]
        type LibraryController = super::Controller;
        #[qinvokable]
        #[cxx_name="uiLanguagePreference"]
        fn ui_language_preference(&self)->QString;
        #[qinvokable]
        #[cxx_name="uiLanguages"]
        fn ui_languages(&self)->QString;
        #[qinvokable]
        #[cxx_name="saveUiLanguagePreference"]
        fn save_ui_language_preference(&self,language:QString)->bool;
        #[qinvokable]
        fn initialize(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="smokeRecommendationSeed"]
        fn smoke_recommendation_seed(&self)->QString;
        #[qinvokable]
        #[cxx_name="smokeMprisLoadRequested"]
        fn smoke_mpris_load_requested(&self)->bool;
        #[qinvokable]
        #[cxx_name="smokeNativeMetadataFixture"]
        fn smoke_native_metadata_fixture(&self)->bool;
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
        #[cxx_name="searchMetadataCandidates"]
        fn search_metadata_candidates(self:Pin<&mut Self>,id:&QString,fields:&QString);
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
        #[cxx_name="createNativeEditableCopy"]
        fn create_native_editable_copy(self:Pin<&mut Self>,dest:&QString);
        #[qinvokable]
        #[cxx_name="previewNativeUndo"]
        fn preview_native_undo(self:Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="applyNativeUndo"]
        fn apply_native_undo(self:Pin<&mut Self>,token:&QString,confirmed:bool);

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
        #[cxx_name="trackWindow"]
        fn track_window(self:Pin<&mut Self>,offset:i32)->QString;
        #[qinvokable]
        #[cxx_name="facetWindow"]
        fn facet_window(self:Pin<&mut Self>,offset:i32)->QString;
        #[qinvokable]
        #[cxx_name="artistWindow"]
        fn artist_window(self:Pin<&mut Self>,artist:&QString,offset:i32)->QString;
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
        #[cxx_name = "previewFirstManagedImport"]
        fn preview_first_managed_import(&self,source:&QString,dest:&QString,parent:&QString,name:&QString)->QString;
        #[qinvokable]
        #[cxx_name = "createFirstItlFromFolder"]
        fn create_first_itl_from_folder(self:Pin<&mut Self>,source:&QString,dest:&QString,copy:bool,parent:&QString,name:&QString,remember:bool);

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
        #[cxx_name="previewImportPage"]
        fn preview_import_page(self:Pin<&mut Self>,kind:&QString,key:&QString,secondary:&QString,offset:i32);
        #[qinvokable]
        #[cxx_name="previewImportWindow"]
        fn preview_import_window(&self,offset:i32)->QString;
        #[qinvokable]
        #[cxx_name="previewImportUri"]
        fn preview_import_uri(self:Pin<&mut Self>,id:&QString)->QString;
        #[qinvokable]
        #[cxx_name="previewImportArtwork"]
        fn preview_import_artwork(self:Pin<&mut Self>,id:&QString);

        #[qinvokable]
        #[cxx_name="previewNativeMedia"]
        fn preview_native_media(self:Pin<&mut Self>,sources:&QString,recursive:bool);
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
        #[cxx_name="validateNativeManagedDrop"]
        fn validate_native_managed_drop(self:Pin<&mut Self>,sources:&QString)->bool;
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
        #[cxx_name="previewCurrentFileArtwork"]
        fn preview_current_file_artwork(self:Pin<&mut Self>,id:&QString);
        #[qinvokable]
        #[cxx_name="previewFileArtwork"]
        fn preview_file_artwork(self:Pin<&mut Self>,id:&QString,source:&QString);
        #[qinvokable]
        #[cxx_name="applyFileArtwork"]
        fn apply_file_artwork(self:Pin<&mut Self>,id:&QString,source:&QString,token:&QString,confirmed:bool);
        #[qinvokable]
        #[cxx_name="discardFileArtworkReview"]
        fn discard_file_artwork_review(self:Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="fileTextEligible"]
        fn file_text_eligible(&self,id:&QString)->bool;
        #[qinvokable]
        #[cxx_name="previewFileText"]
        fn preview_file_text(self:Pin<&mut Self>,id:&QString,patch:&QString,expected_catalog:&QString);
        #[qinvokable]
        #[cxx_name="applyFileText"]
        fn apply_file_text(self:Pin<&mut Self>,id:&QString,patch:&QString,expected_catalog:&QString,token:&QString,confirmed:bool);
        #[qinvokable]
        #[cxx_name="discardFileTextReview"]
        fn discard_file_text_review(self:Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "exportCover"]
        fn export_cover(self: Pin<&mut Self>, id: &QString, dest: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "smokeCoverPath"]
        fn smoke_cover_path(&self) -> QString;
        #[qinvokable]
        #[cxx_name = "inspectLocalAudio"]
        fn inspect_local_audio(self:Pin<&mut Self>,id:&QString);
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
        #[cxx_name = "prioritizeTrackThumbnails"]
        fn prioritize_track_thumbnails(self:Pin<&mut Self>,ids:&QString);
        #[qinvokable]
        #[cxx_name = "prioritizeAlbumThumbnails"]
        fn prioritize_album_thumbnails(self:Pin<&mut Self>,ids:&QString);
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
        #[cxx_name = "previewIosRoute"]
        fn preview_ios_route(self:Pin<&mut Self>,source:&QString,source_wal:&QString,source_checkpointed:bool,playlist:&QString,target:&QString,target_wal:&QString,target_checkpointed:bool);
        #[qinvokable]
        #[cxx_name = "reviewIosSnapshot"]
        fn review_ios_snapshot(self:Pin<&mut Self>,source:&QString,wal:&QString,checkpointed:bool,playlist:&QString);
        #[qinvokable]
        #[cxx_name = "reviewOwnedIosSnapshot"]
        fn review_owned_ios_snapshot(self:Pin<&mut Self>,source:&QString,wal:&QString,checkpointed:bool,playlist:&QString,name:&QString);
        #[qinvokable]
        #[cxx_name = "importReviewedOwnedIos"]
        fn import_reviewed_owned_ios(self:Pin<&mut Self>,source:&QString,wal:&QString,checkpointed:bool,playlist:&QString,token:&QString,name:&QString,confirmed:bool);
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
        #[cxx_name="requestMixTiles"]
        fn request_mix_tiles(self:Pin<&mut Self>,ordinals:&QString);
        #[qinvokable]
        #[cxx_name="pollMixTiles"]
        fn poll_mix_tiles(self:Pin<&mut Self>);
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
        #[qinvokable]
        fn cancel(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "mediaUri"]
        fn media_uri(self: Pin<&mut Self>, track_id: &QString) -> QString;
        #[qinvokable]
        #[cxx_name="bookUri"]
        fn book_uri(self: Pin<&mut Self>, track_id: &QString) -> QString;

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
        #[cxx_name="createSelectionPlaylist"]
        fn create_selection_playlist(self:Pin<&mut Self>,name:&QString,ids:&QString,expected_catalog:&QString,expected_ordinal:i32,expected_revision:&QString)->bool;

        #[qinvokable]
        #[cxx_name="aiHelpSmokeAllowed"]
        fn ai_help_smoke_allowed(&self)->bool;
        #[qinvokable]
        #[cxx_name="remoteEnable"]
        fn remote_enable(self:Pin<&mut Self>,confirmed:bool)->QString;
        #[qinvokable]
        #[cxx_name="remoteEnableDeferred"]
        fn remote_enable_deferred(self:Pin<&mut Self>,confirmed:bool)->QString;
        #[qinvokable]
        #[cxx_name="remoteQueueList"]
        fn remote_queue_list(&self)->QString;
        #[qinvokable]
        #[cxx_name="remoteQueueApprove"]
        fn remote_queue_approve(self:Pin<&mut Self>,id:&QString,confirmed:bool)->QString;
        #[qinvokable]
        #[cxx_name="remoteQueueDiscard"]
        fn remote_queue_discard(self:Pin<&mut Self>,id:&QString,confirmed:bool)->QString;
        #[qinvokable]
        #[cxx_name="remoteStop"]
        fn remote_stop(self:Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="remotePoll"]
        fn remote_poll(self:Pin<&mut Self>)->QString;
        #[qinvokable]
        #[cxx_name="siwcProfiles"]
        fn siwc_profiles(&self)->QString;
        #[qinvokable]
        #[cxx_name="siwcStart"]
        fn siwc_start(self:Pin<&mut Self>,profile:i32,plan:bool,confirmed:bool)->QString;
        #[qinvokable]
        #[cxx_name="siwcPoll"]
        fn siwc_poll(self:Pin<&mut Self>)->QString;
        #[qinvokable]
        #[cxx_name="siwcLoadModels"]
        fn siwc_load_models(self:Pin<&mut Self>,confirmed:bool)->QString;
        #[qinvokable]
        #[cxx_name="siwcModelsPoll"]
        fn siwc_models_poll(self:Pin<&mut Self>)->QString;
        #[qinvokable]
        #[cxx_name="siwcPropose"]
        fn siwc_propose(self:Pin<&mut Self>,prompt:&QString,model:&QString,ids:&QString,confirmed:bool)->QString;
        #[qinvokable]
        #[cxx_name="siwcDiscover"]
        fn siwc_discover(self:Pin<&mut Self>,prompt:&QString,model:&QString,history:&QString,web:bool,confirmed:bool)->QString;
        #[qinvokable]
        #[cxx_name="siwcDiscoverPoll"]
        fn siwc_discover_poll(self:Pin<&mut Self>)->QString;
        #[qinvokable]
        #[cxx_name="siwcCatalogueSend"]
        fn siwc_catalogue_send(self:Pin<&mut Self>,confirmed:bool)->QString;
        #[qinvokable]
        #[cxx_name="siwcProposalPoll"]
        fn siwc_proposal_poll(self:Pin<&mut Self>)->QString;
        #[qinvokable]
        #[cxx_name="siwcCancel"]
        fn siwc_cancel(self:Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="siwcSignOut"]
        fn siwc_sign_out(self:Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="saveAiOptIn"]
        fn save_ai_opt_in(self:Pin<&mut Self>,enabled:bool)->bool;
        #[qinvokable]
        #[cxx_name="aiBridgeStartPrompt"]
        fn ai_bridge_start_prompt(self:Pin<&mut Self>,prompt:&QString,catalog:bool,ids:&QString,confirmed:bool)->QString;
        #[qinvokable]
        #[cxx_name="aiHelpEnable"]
        fn ai_help_enable(self:Pin<&mut Self>,enabled:bool);
        #[qinvokable]
        #[cxx_name="aiHelpExport"]
        fn ai_help_export(self:Pin<&mut Self>,ids:&QString)->QString;
        #[qinvokable]
        #[cxx_name="aiHelpReview"]
        fn ai_help_review(self:Pin<&mut Self>,input:&QString)->QString;
        #[qinvokable]
        #[cxx_name="aiHelpApply"]
        fn ai_help_apply(self:Pin<&mut Self>,confirmed:bool)->bool;
        #[qinvokable]
        #[cxx_name="aiBridgeSmokeSwitch"]
        fn ai_bridge_smoke_switch(self:Pin<&mut Self>,restore:bool)->bool;
        #[qinvokable]
        #[cxx_name="aiBridgeStart"]
        fn ai_bridge_start(self:Pin<&mut Self>)->QString;
        #[qinvokable]
        #[cxx_name="aiBridgeStartCatalog"]
        fn ai_bridge_start_catalog(self:Pin<&mut Self>,confirmed:bool)->QString;
        #[qinvokable]
        #[cxx_name="aiBridgePoll"]
        fn ai_bridge_poll(self:Pin<&mut Self>)->QString;
        #[qinvokable]
        #[cxx_name="aiBridgeRevoke"]
        fn ai_bridge_revoke(self:Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name="aiHelpCancel"]
        fn ai_help_cancel(self:Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name="saveSmartPlaylist"]
        fn save_smart_playlist(self:Pin<&mut Self>,ordinal:i32,name:&QString,parent:&QString,rules:&QString)->bool;
        #[qinvokable]
        #[cxx_name="previewNativeStaticSmart"]
        fn preview_native_static_smart(self:Pin<&mut Self>,name:&QString,field:&QString,value:&QString)->bool;
        #[qinvokable]
        #[cxx_name="applyNativeStaticSmart"]
        fn apply_native_static_smart(self:Pin<&mut Self>,name:&QString,field:&QString,value:&QString,token:&QString,confirmed:bool)->bool;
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
        #[cxx_name="organizeNativePlaylist"]
        fn organize_native_playlist(self:Pin<&mut Self>,pid:&QString,previous_parent:&QString,previous_name:&QString,action:&QString,value:&QString);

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
        #[cxx_name="saveSectionView"]
        fn save_section_view(self:Pin<&mut Self>,section:&QString,view:&QString)->bool;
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
    path::{Path,PathBuf},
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
    ImportPreview(std::sync::Arc<rockdock::import_preview::PreviewIndex>,usize),
    ImportPublished,
    CopyProgress(usize, usize),
    SearchProgress(usize,usize),
    LocationProgress(usize,usize),
    TriageProgress(usize,usize),
    Completed(Result<Outcome, String>),
}
enum Outcome {
    Open(PathBuf, crate::localization::Message),
    OpenDirect(PathBuf,crate::localization::Message),
    DirectOpenFailed(Value),
    FirstImportCommitted(Result<PathBuf,String>,crate::localization::Message,Option<(bool,PathBuf,String)>,Option<Value>),
    FirstImportNoOp(Value,crate::localization::Message),
    NativeMediaReview(Value),
    NativeEdited(PathBuf,String,Option<String>),
    RemoteNativeEdited(PathBuf,String,Option<String>,String,String,usize),
    QueuedNativeEdited(PathBuf,String,Option<String>),
    NativeUndoReview(Value),
    NativeUndoApplied(Result<PathBuf,String>,Value,Option<String>),
    NativeUndoFailed(String),
    NativeAppended(PathBuf,Value),
    Appended(PathBuf,Value),
    Report(Value, bool, Option<PathBuf>),
    FileTextPreview(PathBuf,Value),
    FileTextApplied(PathBuf,Value),
    FileTextFailed(PathBuf,String),
    FileArtworkPreview(PathBuf,Value,Option<ArtworkStage>),
    FileArtworkApplied(PathBuf,Value),
    LocalAudioInspected(PathBuf,Value),
    Done(crate::localization::Message),
    LabReport(Value),
    UsbReport(Value),
    UsbModel(Value),
    SelectionReport(Value),
    IosSnapshotReport(Value),
    IosReviewReport(Value),
    NativeStaticSmartReview(Value),
    IosRouteReport(Value),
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
    MetadataCandidates(PathBuf,String,Vec<rockdock::musicbrainz::Candidate>),
    RecordingCandidates(PathBuf,String,Vec<rockdock::musicbrainz::Candidate>),
}
#[derive(Clone)]
struct NativeContext{source:PathBuf,sha:String,rules:Vec<rockdock::media_map::Rule>}
struct RemotePending{session:String,scope:rockdock::ai_help::Session,ctx:NativeContext}
struct RemoteBound{index:PathBuf,source:PathBuf,pid:String}
struct QueuedTx{id:String,source:PathBuf,library_pid:String,name:String}

fn native_capability(meta:&Value)->bool{
    let (Some(path),Some(sha),Some(pid))=(meta["Wapititune Direct ITL Source"].as_str(),meta["Wapititune Direct Source SHA256"].as_str(),meta["Library Persistent ID"].as_str())else{return false};
    rockdock::itl_constructor::is_native_editable_revision(std::path::Path::new(path),sha,pid)
}
fn native_context(path:&std::path::Path)->Result<NativeContext,String>{
    let m=rockdock::catalog::library_metadata(path)?;
    let source=PathBuf::from(m["Wapititune Direct ITL Source"].as_str().ok_or("Pas de source ITL")?);
    let sha=m["Wapititune Direct Source SHA256"].as_str().ok_or("Révision ITL absente")?.to_owned();
    let rules=serde_json::from_value(m["Wapititune Direct Rules"].clone()).map_err(|_|"Règles de chemins invalides")?;
    Ok(NativeContext{source,sha,rules})
}
fn native_apply(ctx:NativeContext,edit:rockdock::itl_constructor::NativeEdit,select:bool,cancel:&AtomicBool)->Result<Outcome,String>{
    if cancel.load(Ordering::Relaxed){return Err("Modification annulée".into())}
    let report=rockdock::itl_constructor::edit_native_candidate(&ctx.source,&ctx.sha,edit)?;
    let pid=if select{report["playlist_pid"].as_str().map(str::to_owned)}else{None};
    let cache=rockdock::itl::direct_cache_home()?;
    // Commit has already happened; finish refreshing the read-only index
    // even if the user pressed cancel after the atomic transaction.
    let result=rockdock::itl::direct_index(&ctx.source,&cache,&ctx.rules,&AtomicBool::new(false))
        .map_err(|e|format!("ITL enregistré et sauvegarde conservée; rouvrez la bibliothèque pour reconstruire l’index: {e}"))?;
    let path=PathBuf::from(result["catalog"].as_str().ok_or("Index ITL introuvable après modification")?);
    Ok(Outcome::NativeEdited(path,crate::localization::status_template("ITL expérimental enregistré · sauvegarde de la révision précédente · médias intacts").into(),pid))
}
fn static_smart_ui_rule(field:&QString,value:&QString)->Result<rockdock::itl_constructor::StaticSmartRule,String>{
    use rockdock::itl_constructor::StaticSmartRule as R;
    let value=value.to_string();
    match field.to_string().as_str(){
        "genre_is"=>Ok(R::GenreIs{value}),
        "year_greater_than"=>Ok(R::YearGreaterThan{value:value.parse::<u16>().map_err(|_|"Année invalide")?}),
        _=>Err("Seules les règles Genre est et Année supérieure à sont vérifiées".into())
    }
}
fn native_ordinary(path:&std::path::Path,id:usize)->Result<(String,Vec<u32>),String>{
    let p=rockdock::catalog::imported_playlist_snapshot(path,id)?;
    if id<14||p["RockDock ITL System Candidate"]==true||p["Folder"]==true||p.get("Smart Info").is_some(){return Err("Liste protégée".into())}
    let pid=p["Playlist Persistent ID"].as_str().ok_or("Identité de liste absente")?.to_owned();
    let members=p["Playlist Items"].as_array().ok_or("Membres introuvables")?.iter().map(|m|m["Track ID"].as_u64().and_then(|n|u32::try_from(n).ok()).ok_or("ID de piste invalide".to_owned())).collect::<Result<Vec<_>,_>>()?;
    Ok((pid,members))
}
// The mock provider is reachable only in an isolated, marked temp fixture,
// exact capture mode, offscreen, exact ITL path, and three synthetic paths.
fn valid_native_metadata_smoke(catalog:&std::path::Path)->bool{
    let Some(target)=crate::smoke_device_fixture::target("native-recommendation-mock","recommendation-target")else{return false};
    let Some(root)=target.parent()else{return false};
    if std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).as_deref()!=Some(&root.join("cache")){return false}
    let Ok(meta)=rockdock::catalog::library_metadata(catalog)else{return false};
    if meta["Wapititune Direct ITL Source"].as_str().map(std::path::Path::new)!=Some(target.join("owned.itl").as_path()){return false}
    let Ok(page)=rockdock::catalog::page(catalog,4,0,"")else{return false};
    let Some(rows)=page["rows"].as_array().filter(|r|r.len()==3)else{return false};
    let mut paths=std::collections::BTreeSet::new();
    for row in rows{
        let Some(id)=row["track_id"].as_str()else{return false};
        let Ok(raw)=rockdock::catalog::track_metadata(catalog,id)else{return false};
        let Some(uri)=raw["Location"].as_str()else{return false};
        let Ok(path)=rockdock::catalog::decode_local_file_uri(uri)else{return false};
        paths.insert(path);
    }
    paths==["a.wav","b.wav","c.wav"].iter().map(|name|root.join("source").join(name)).collect()
}
fn native_track_ids(ids:Vec<String>)->Result<Vec<u32>,String>{ids.into_iter().map(|id|id.parse::<u32>().map_err(|_|"ID de piste invalide".into())).collect()}
fn native_playlist_action(path:&std::path::Path,id:usize,action:rockdock::catalog::PlaylistEdit)->Result<rockdock::itl_constructor::NativeEdit,String>{
    use rockdock::catalog::PlaylistEdit as E;use rockdock::itl_constructor::NativeEdit as N;
    let (pid,expected)=native_ordinary(path,id)?;
    let mut members=expected.clone();
    let mut positions=(0..expected.len()).collect::<Vec<_>>();
    let check=|p:usize,id:&str|expected.get(p).is_some_and(|v|v.to_string()==id);
    Ok(match action{
        E::Rename(name)=>N::RenamePlaylist{pid,name},
        E::Delete=>N::DeletePlaylist{pid},
        E::Append(i)=>{members.extend(native_track_ids(vec![i])?);N::ReplacePlaylistMembers{pid,expected,members}},
        E::AppendMany(ids)=>{members.extend(native_track_ids(ids)?);N::ReplacePlaylistMembers{pid,expected,members}},
        E::Remove{position,expected_track}=>{if !check(position,&expected_track){return Err("Occurrence changée".into())}positions.remove(position);N::ReorderOccurrences{pid,expected,positions}},
        E::Move{from,to,expected_track}=>{if !check(from,&expected_track)||to>=positions.len(){return Err("Occurrence changée".into())}let p=positions.remove(from);positions.insert(to,p);N::ReorderOccurrences{pid,expected,positions}},
        E::RemoveMany{members,expected_revision}=>{
            if expected_revision!=0||members.is_empty()||members.len()>1000{return Err("Révision de liste périmée".into())}
            let mut selected=std::collections::BTreeSet::new();
            for m in members{if !check(m.position,&m.expected_track)||!selected.insert(m.position){return Err("Occurrence changée".into())}}
            positions.retain(|p|!selected.contains(p));N::ReorderOccurrences{pid,expected,positions}
        }
        E::MoveMany{members,direction,expected_revision}=>{
            if expected_revision!=0||members.is_empty()||members.len()>1000{return Err("Révision de liste périmée".into())}
            let mut selected=std::collections::BTreeSet::new();
            for m in members{if !check(m.position,&m.expected_track)||!selected.insert(m.position){return Err("Occurrence changée".into())}}
            if direction==-1{for p in 1..positions.len(){if selected.contains(&positions[p])&&!selected.contains(&positions[p-1]){positions.swap(p,p-1)}}}
            else if direction==1{for p in (0..positions.len().saturating_sub(1)).rev(){if selected.contains(&positions[p])&&!selected.contains(&positions[p+1]){positions.swap(p,p+1)}}}
            else{return Err("Direction invalide".into())}
            N::ReorderOccurrences{pid,expected,positions}
        }
        _=>return Err("Action non disponible pour une copie ITL expérimentale".into())
    })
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
    mix_tiles:QString,
    mix_tiles_pending:bool,
    mix_target:Option<(PathBuf,Vec<usize>)>,
    mix_worker:Option<(PathBuf,Arc<AtomicBool>,mpsc::Receiver<(usize,Value)>)>,
    mix_results:serde_json::Map<String,Value>,

    status: QString,
    status_presentation:QString,
    direct_open_failure: QString,
    heading: QString,
    system_heading:bool,
    catalog: QString,
    bridge_report: QString,
    lab_report: QString,
    usb_report: QString,
    usb_model: QString,
    selection_report: QString,
    ios_snapshot_report:QString,
    ios_review_report:QString,
    ios_route_report:QString,
    playlist_import_report:QString,
    recommendation_report:QString,
    native_static_review:QString,
    recording_candidates:QString,
    metadata_candidates:QString,
    ai_help_enabled:bool,
    ai_help_session:Option<rockdock::ai_help::Session>,
    ai_help_snapshot:Option<Value>,
    ai_bridge:Option<rockdock::local_assistant::LocalBridge>,
    remote_bridge:Option<rockdock::local_assistant::LocalBridge>,
    remote_bound:Option<RemoteBound>,
    remote_pending:Option<RemotePending>,
    remote_tx:Option<String>,
    queued_tx:Option<QueuedTx>,
    remote_reopen:bool,
    siwc_login:Option<rockdock::siwc_browser::BrowserLogin>,
    siwc_session:Option<rockdock::siwc_browser::Session>,
    siwc_logout:Option<mpsc::Receiver<Result<(),&'static str>>>,
    siwc_message:String,
    siwc_models:Vec<Value>,
    siwc_models_rx:Option<mpsc::Receiver<Result<Vec<Value>,&'static str>>>,
    siwc_proposal_rx:Option<mpsc::Receiver<Result<rockdock::siwc_protocol::ModelReply,&'static str>>>,
    siwc_direct:bool,
    siwc_discover_rx:Option<mpsc::Receiver<Result<rockdock::siwc_browser::CatalogPreview,String>>>,
    siwc_catalogue_preview:Option<rockdock::siwc_browser::CatalogPreview>,
    reviewed_recommendation:Option<(PathBuf,rockdock::recommendations::Report)>,
    sort_key: QString,
    sort_descending:bool,
    file_text_review:QString,
    file_text_result:QString,
    file_artwork_review:QString,
    file_artwork_stage:Option<ArtworkStage>,
    file_artwork_result:QString,
    native_media_review:QString,
    local_audio_details:QString,
    album_thumbs:QString,
    artist_detail:QString,
    thumbs_pending:bool,
    thumb_epoch:i32,
    thumb_tx:Option<mpsc::SyncSender<()>>,
    thumb_queue:Option<std::sync::Arc<std::sync::Mutex<std::collections::VecDeque<(String,bool)>>>>,
    thumb_rx:Option<mpsc::Receiver<(String,String)>>,
    thumb_waiting:std::collections::BTreeSet<String>,
    thumb_cache:std::collections::BTreeMap<String,String>,
    thumb_order:std::collections::VecDeque<String>,
    thumb_cache_limit:usize,
    column_filter:rockdock::catalog::ColumnFilters,
    import_preview_active:bool,
    import_preview_committed:bool,
    import_preview_rows:QString,
    import_preview_art:QString,
    import_preview_message:QString,
    import_preview_presentation:QString,
    import_preview_total:i32,
    preview_index:Option<Arc<rockdock::import_preview::PreviewIndex>>,
    preview_filter:(String,String,String,usize),
    preview_art_tx:Option<mpsc::SyncSender<String>>,
    preview_art_rx:Option<mpsc::Receiver<(String,String)>>,
    preview_art_cache:std::collections::BTreeMap<String,String>,
    preview_art_order:std::collections::VecDeque<String>,
    preview_art_waiting:std::collections::BTreeSet<String>,
    busy: bool,
    can_import_bridge: bool,
    can_previous: bool,
    can_next: bool,
    page_index:i32,
    page_count:i32,
    facet_count:i32,
    track_count:i32,
    browse_epoch:i32,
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
    ai_opt_in: bool,
    copy_mode: bool,
    media_parent: QString,
    media_name: QString,
    preferred_volume: f64,
    remember_playback:bool,
    resume_available:bool,
    table_layout:QString,
    section_view_settings:QString,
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
    native_editable:bool,
    native_undo_review:QString,
    native_undo_result:QString,
    settings: rockdock::settings::Settings,

    facet_filter: Option<(String, String, String)>,

    path: Option<PathBuf>,
    query: String,
    ordinal: Option<usize>,
    offset: usize,
    rx: Option<mpsc::Receiver<Event>>,
    cancel: Option<Arc<AtomicBool>>,
}
/// Owns the exact copy of the reviewed, selected library cover. A failed
/// review, cancellation, completed write or controller shutdown removes it.
struct ArtworkStage{dir:PathBuf,image:PathBuf}
impl ArtworkStage{
    fn create(catalog:&std::path::Path,id:&str)->Result<Self,String>{
        use std::os::unix::fs::DirBuilderExt;
        static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
        let dir=loop{
            let name=format!("wapititune-cover-review-{}-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos(),NEXT.fetch_add(1,Ordering::Relaxed));
            let dir=std::env::temp_dir().join(name);
            match std::fs::DirBuilder::new().mode(0o700).create(&dir){Ok(())=>break dir,Err(e)if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,Err(e)=>return Err(e.to_string())}
        };
        let stage=Self{image:dir.join("cover.image"),dir};rockdock::catalog::export_artwork(catalog,id,&stage.image)?;Ok(stage)
    }
}
impl Drop for ArtworkStage{fn drop(&mut self){let _=std::fs::remove_file(&self.image);let _=std::fs::remove_dir(&self.dir);}}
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
fn ensure_thumbnail_worker(r:&mut Controller,path:PathBuf){
        if r.thumb_tx.is_some(){return}
        let (tx,rx)=mpsc::sync_channel::<()>(1);let (result_tx,result_rx)=mpsc::sync_channel(32);
        let queue=std::sync::Arc::new(std::sync::Mutex::new(std::collections::VecDeque::<(String,bool)>::new()));
        let work=queue.clone();
        thread::spawn(move ||{
            let mut sidecars=rockdock::catalog::SidecarCache::default();
            while rx.recv().is_ok(){
                loop{
                    let Some((id,_))=work.lock().unwrap().pop_front()else{break};
                    let art=if let Some(rep)=id.strip_prefix("album:"){rockdock::catalog::album_artwork_data_uri_cached(&path,rep,&mut sidecars)}else{rockdock::catalog::artwork_data_uri_cached(&path,&id,&mut sidecars)};
                    let thumb=art.ok().filter(|s|!s.is_empty()).map(|s|qobject::thumbnail_uri(&q(&s)).to_string()).unwrap_or_default();
                    if result_tx.send((id,thumb)).is_err(){return}
                }
            }
        });
        r.thumb_tx=Some(tx);r.thumb_queue=Some(queue);r.thumb_rx=Some(result_rx);
    }
impl qobject::LibraryController {
    // Raw status is retained for legacy event/control flow and diagnostics.
    // Display text is separate, with structured arguments never retranslated.
    fn set_local_status(mut self:Pin<&mut Self>,raw:QString){
        let presentation=crate::localization::status(&raw);
        self.as_mut().set_status_presentation(presentation);
        self.as_mut().set_status(raw);
    }
    fn set_format_status(mut self:Pin<&mut Self>,raw:QString,template:&str,args:&[String]){
        let presentation=crate::localization::formatted_status(template,args);
        self.as_mut().set_status_presentation(presentation);
        self.as_mut().set_status(raw);
    }

    fn set_worker_status(mut self:Pin<&mut Self>,message:crate::localization::Message){
        let (raw,presentation)=message.into_display();
        self.as_mut().set_status_presentation(presentation);
        self.as_mut().set_status(raw);
    }
    fn set_import_preview_ui(mut self:Pin<&mut Self>,raw:QString){
        self.as_mut().set_import_preview_presentation(crate::localization::status(&raw));
        self.as_mut().set_import_preview_message(raw);
    }
    fn set_import_preview_format(mut self:Pin<&mut Self>,raw:QString,template:&str,args:&[String]){
        self.as_mut().set_import_preview_presentation(crate::localization::formatted_status(template,args));
        self.as_mut().set_import_preview_message(raw);
    }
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
        self.as_mut().set_ai_opt_in(settings.ai_help_opt_in);
        self.as_mut().set_copy_mode(settings.copy_files);
        self.as_mut()
            .set_media_parent(q(&settings.media_parent.to_string_lossy()));
        self.as_mut().set_media_name(q(&settings.media_name));
        self.as_mut().set_preferred_volume(settings.volume);self.as_mut().set_remember_playback(settings.remember_playback);
        self.as_mut().set_table_layout(q(&serde_json::to_string(&settings.table_layout).unwrap_or_default()));
        self.as_mut().set_section_view_settings(q(&serde_json::to_string(&settings.section_views).unwrap_or_default()));
        self.as_mut().set_library_name(q(&settings.library_name));
        self.as_mut().set_recent_libraries(recent_libraries_json(&settings));
        self.as_mut().rust_mut().get_mut().settings = settings;
        self.as_mut().set_media_category(q("tracks"));
        self.as_mut().set_sort_key(q("default"));
        self.as_mut().set_facet_rows(q("[]"));
        self.as_mut().set_rows(q("[]"));
        self.as_mut().set_playlists(q("[]"));
        self.as_mut().set_system_heading(true);self.as_mut().set_heading(q("Tous les médias"));
        self.as_mut()
            .set_local_status(q("Ouvrez un catalogue ou importez un dossier de musique."));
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
                Ok(Outcome::OpenDirect(path,crate::localization::status_template("Bibliothèque Wapititune · référence locale · ITL expérimental").into()))
            });
        }

    }
    fn update_playlist_presentation(mut self:Pin<&mut Self>){
        let artwork=self.rust().path.as_ref().zip(self.rust().ordinal).and_then(|(p,o)|rockdock::catalog::playlist_view_key(p,o).ok()).map(|key|!self.rust().settings.playlist_uses_song_view(&key)).unwrap_or(true);
        self.as_mut().set_playlist_artwork_mode(artwork);
    }
    pub fn save_playlist_presentation(mut self:Pin<&mut Self>,songs:bool){
        let Some((path,ordinal))=self.rust().path.clone().zip(self.rust().ordinal)else{return};
        let key=match rockdock::catalog::playlist_view_key(&path,ordinal){Ok(k)=>k,Err(e)=>{self.as_mut().set_local_status(q(&e));return}};
        let mut s=self.rust().settings.clone();
        if let Err(e)=s.remember_playlist_view(key,songs){self.as_mut().set_local_status(q(&e));return}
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
    pub fn request_mix_tiles(mut self:Pin<&mut Self>,ordinals:&QString){
        let ids=serde_json::from_str::<Vec<usize>>(&ordinals.to_string()).unwrap_or_default();
        let target=self.rust().path.clone().filter(|_|!ids.is_empty()&&ids.len()<=12).map(|p|(p,ids));
        let r=self.as_mut().rust_mut().get_mut();
        if let Some((_,cancel,_))=&r.mix_worker{cancel.store(true,Ordering::Relaxed)}
        r.mix_target=target;r.mix_results.clear();
        self.as_mut().set_mix_tiles(q("{}"));
        self.as_mut().launch_mix_tiles();
    }
    fn launch_mix_tiles(mut self:Pin<&mut Self>){
        if self.rust().mix_worker.is_some(){return}
        let Some((path,ids))=self.as_mut().rust_mut().get_mut().mix_target.take()else{
            self.as_mut().set_mix_tiles_pending(false);return
        };
        let (tx,rx)=mpsc::channel();let cancel=Arc::new(AtomicBool::new(false));
        self.as_mut().rust_mut().get_mut().mix_worker=Some((path.clone(),cancel.clone(),rx));
        self.as_mut().set_mix_tiles_pending(true);
        thread::spawn(move||{
            for ordinal in ids {
                if cancel.load(Ordering::Relaxed){break}
                let result=match rockdock::catalog::playlist_summary(&path,ordinal){
                    Ok(v)=>serde_json::json!({"cover_ids":v["cover_ids"],"member_count":v["member_count"]}),
                    Err(_)=>serde_json::json!({"error":true}),
                };
                if cancel.load(Ordering::Relaxed)||tx.send((ordinal,result)).is_err(){break}
            }
        });
    }
    pub fn poll_mix_tiles(mut self:Pin<&mut Self>){
        let mut changed=false;let mut finished=false;
        {
            let r=self.as_mut().rust_mut().get_mut();
            let Some((path,cancel,rx))=&r.mix_worker else{return};
            let active=!cancel.load(Ordering::Relaxed)&&r.path.as_ref()==Some(path);
            loop {match rx.try_recv(){
                Ok((ordinal,v))=>if active{r.mix_results.insert(ordinal.to_string(),v);changed=true},
                Err(mpsc::TryRecvError::Empty)=>break,
                Err(mpsc::TryRecvError::Disconnected)=>{finished=true;break}
            }}
            if finished{r.mix_worker=None;}
        }
        if changed{let data=serde_json::to_string(&self.rust().mix_results).unwrap_or_default();self.as_mut().set_mix_tiles(q(&data));}
        if finished{self.as_mut().launch_mix_tiles();}
    }
    fn refresh(mut self: Pin<&mut Self>) {
        let section=self.media_category().to_string();
        let layout=if self.rust().ordinal.is_none(){self.rust().settings.section_table_layouts.get(&section).unwrap_or(&self.rust().settings.table_layout)}else{&self.rust().settings.table_layout};
        let encoded=q(&serde_json::to_string(layout).unwrap_or_default());if *self.table_layout()!=encoded{self.as_mut().set_table_layout(encoded)}
        let group=self.rust().ordinal.is_none()&&self.rust().settings.section_views.get(&section).is_some_and(|v|v.mode=="artwork-list");
        if group{self.as_mut().set_sort_key(q("album-group"));self.as_mut().set_sort_descending(false);}
        else if self.sort_key().to_string()=="album-group"{self.as_mut().set_sort_key(q("default"));self.as_mut().set_sort_descending(false);}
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
            match rockdock::catalog::facets_ordered(&path, &format!("music-{category}"), PAGE, offset, &query,&r.settings.section_views.get(&category).cloned().unwrap_or_default()) {
                Ok(v) => {
                    let rows = v["rows"].as_array().map(Vec::len).unwrap_or(0);
                    let count = v["count"].as_u64().unwrap_or(0) as usize;
                    self.as_mut().set_facet_rows(q(&v["rows"].to_string()));
                    self.as_mut().set_playlist_revision(q(""));
                    self.as_mut().set_rows(q("[]"));
                    self.as_mut().set_track_count(0);self.as_mut().set_facet_count(count.min(i32::MAX as usize) as i32);
                    self.as_mut().set_page_index((offset/PAGE) as i32);self.as_mut().set_page_count(count.div_ceil(PAGE).max(1).min(i32::MAX as usize) as i32);
                    self.as_mut().set_can_previous(offset > 0);
                    self.as_mut()
                        .set_can_next(rows == PAGE && offset + PAGE < count);
                    self.as_mut().set_format_status(q(&format!("{count} éléments · sources protégées")),crate::localization::status_template("%1 éléments · sources protégées"),&[count.to_string()]);
                    let epoch=self.browse_epoch().wrapping_add(1);self.as_mut().set_browse_epoch(epoch);
                }
                Err(e) => self.as_mut().set_local_status(q(&e)),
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
                self.as_mut().set_track_count(count.min(i32::MAX as usize) as i32);self.as_mut().set_facet_count(0);
                self.as_mut().set_page_index((offset/PAGE) as i32);self.as_mut().set_page_count(count.div_ceil(PAGE).max(1).min(i32::MAX as usize) as i32);
                self.as_mut().set_can_previous(offset > 0);
                self.as_mut()
                    .set_can_next(rows == PAGE && offset + PAGE < count);
                self.as_mut().set_format_status(q(&format!("{count} morceau(x) · sources protégées")),crate::localization::status_template("%1 morceau(x) · sources protégées"),&[count.to_string()]);
                let epoch=self.browse_epoch().wrapping_add(1);self.as_mut().set_browse_epoch(epoch);
            }
            Err(e) => self.as_mut().set_local_status(q(&e)),
        }
    }
    pub fn open_catalog(self:Pin<&mut Self>,path:&QString){self.open_catalog_impl(path,false)}
    fn open_catalog_impl(mut self: Pin<&mut Self>, path: &QString, verified_direct:bool) {
        if *self.busy(){return}
        self.as_mut().ai_help_cancel();if !self.rust().remote_reopen{self.as_mut().remote_stop();}
        let candidate=local_path(path);
        if candidate.is_dir()||candidate.extension().is_some_and(|e|e.eq_ignore_ascii_case("itl"))||candidate.file_name().is_some_and(|e|e=="iTunes Library"){
            self.as_mut().open_itl_direct(path,&q(""),&q(""));
            return;
        }
        let path=match local_path(path).canonicalize(){Ok(path) if path.is_file()=>path,_=>{self.as_mut().set_local_status(q("Bibliothèque introuvable."));return}};
        let metadata=match rockdock::catalog::library_metadata(&path){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return}};
        if !verified_direct{
            if let Some(source)=metadata["Wapititune Direct ITL Source"].as_str(){
                let rules=match serde_json::from_value::<Vec<rockdock::media_map::Rule>>(metadata["Wapititune Direct Rules"].clone()){Ok(v)=>v,Err(_)=>{self.as_mut().set_local_status(q("Index ITL incomplet : rouvrez la source directement."));return}};
                self.as_mut().open_itl_direct_rules(PathBuf::from(source),rules);
                return;
            }
        }
        self.as_mut().set_native_undo_review(q(""));self.as_mut().set_native_undo_result(q(""));
        self.as_mut().set_file_text_review(q(""));self.as_mut().set_file_text_result(q(""));
        if self.rust().path.as_ref()==Some(&path){
            // This direct source was freshly hashed by direct_index even
            // when its cache key did not change. Recheck the small marker.
            let native=native_capability(&metadata);
            if *self.native_editable()!=native{
                self.as_mut().set_native_editable(native);
                let selected=self.rust().ordinal;
                let editable=native&&selected.is_some_and(|n|rockdock::catalog::playlist_editable(&path,n).unwrap_or(false));
                self.as_mut().set_local_editable(editable);
                if let Ok(mut lists)=rockdock::catalog::playlists(&path){
                    if *self.direct_readonly()&&!native{if let Some(rows)=lists.as_array_mut(){for p in rows{p["editable"]=serde_json::json!(false);}}}
                    self.as_mut().set_playlists(q(&lists.to_string()));
                }
            }
            self.as_mut().set_library_chooser_requested(false);
            self.as_mut().set_local_status(q("Cette bibliothèque est déjà ouverte."));
            return;
        }
        match rockdock::catalog::playlists(&path) {
            Ok(mut lists) => {
                let rust = self.as_mut().rust_mut();
                rust.get_mut().path = Some(path.clone());
                let rust = self.as_mut().rust_mut().get_mut();
                rust.offset = 0;
                rust.ai_bridge=None;rust.ai_help_snapshot=None;rust.ai_help_session=None;rust.siwc_proposal_rx=None;rust.siwc_direct=false;rust.siwc_discover_rx=None;rust.siwc_catalogue_preview=None;
                rust.playback_scope=None;rust.shuffle_cycle=None;
                rust.ordinal = None;
                rust.query.clear();
                rust.last_edited = None;
                rust.facet_filter = None;
                rust.column_filter=Default::default();
                rust.thumb_tx=None;rust.thumb_queue=None;rust.thumb_rx=None;rust.thumb_waiting.clear();rust.thumb_cache.clear();rust.thumb_order.clear();
                self.as_mut().set_album_thumbs(q("{}"));self.as_mut().set_thumbs_pending(false);
                self.as_mut().set_native_static_review(q(""));self.as_mut().set_location_report(q(""));self.as_mut().set_location_result(q(""));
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
                let native=native_capability(&metadata);
                self.as_mut().set_native_editable(native);
                if direct_source.is_some()&&!native{if let Some(rows)=lists.as_array_mut(){for p in rows{p["editable"]=serde_json::json!(false);}}}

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
                self.as_mut().set_system_heading(true);self.as_mut().set_heading(q("Tous les médias"));
                self.as_mut().request_playlist_summary();self.as_mut().refresh();
            }
            Err(e) => self.as_mut().set_local_status(q(&e)),
        }
    }
    pub fn create_native_editable_copy(mut self:Pin<&mut Self>,dest:&QString){
        if *self.busy(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let ctx=match native_context(&path){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return}};
        let dest=local_path(dest);
        self.start(move|cancel,_|{
            if cancel.load(Ordering::Relaxed){return Err("Création annulée".into())}
            rockdock::itl_constructor::create_native_editable_copy(&ctx.source,&dest)?;
            let r=rockdock::itl::direct_index(&dest,&rockdock::itl::direct_cache_home()?,&ctx.rules,&AtomicBool::new(false))?;
            Ok(Outcome::OpenDirect(PathBuf::from(r["catalog"].as_str().ok_or("Index ITL introuvable")?),crate::localization::status_template("Copie ITL d’essai éditable · original intact · synchronisation interdite").into()))
        })
    }
    fn native_undo_context(&self)->Result<NativeContext,String>{
        if !*self.native_editable(){return Err("Annulation ITL indisponible : bibliothèque historique ou non détenue par Wapititune.".into())}
        let path=self.rust().path.as_ref().ok_or("Aucune bibliothèque ouverte")?;
        let ctx=native_context(path)?;
        if !ctx.rules.is_empty(){return Err("Annulation ITL indisponible avec un mappage de chemins actif.".into())}
        Ok(ctx)
    }
    fn native_undo_error(mut self:Pin<&mut Self>,e:&str){
        self.as_mut().set_native_undo_review(q(""));
        self.as_mut().set_native_undo_result(q(&serde_json::json!({"error":e}).to_string()));
        self.as_mut().set_format_status(q(&format!("Annulation ITL : {e}")),crate::localization::status_template("Annulation ITL : %1"),&[e.to_string()]);
    }
    pub fn preview_native_undo(mut self:Pin<&mut Self>){
        if *self.busy(){return}
        self.as_mut().set_native_undo_review(q(""));self.as_mut().set_native_undo_result(q(""));
        let ctx=match self.native_undo_context(){Ok(v)=>v,Err(e)=>{self.as_mut().native_undo_error(&e);return}};
        self.start(move|cancel,_|{
            if cancel.load(Ordering::Relaxed){return Ok(Outcome::NativeUndoFailed("Aperçu annulé".into()))}
            let report=rockdock::itl_constructor::preview_native_undo(&ctx.source,&ctx.sha);
            if cancel.load(Ordering::Relaxed){return Ok(Outcome::NativeUndoFailed("Aperçu annulé".into()))}
            Ok(match report{
                Ok(mut v)=>{v["library_path"]=serde_json::json!(ctx.source);Outcome::NativeUndoReview(v)},
                Err(e)=>Outcome::NativeUndoFailed(e)
            })
        });
    }
    pub fn apply_native_undo(mut self:Pin<&mut Self>,token:&QString,confirmed:bool){
        if *self.busy()||!confirmed{return}
        let ctx=match self.native_undo_context(){Ok(v)=>v,Err(e)=>{self.as_mut().native_undo_error(&e);return}};
        let review:Value=serde_json::from_str(&self.native_undo_review().to_string()).unwrap_or_default();
        let token=token.to_string();
        if token.is_empty()||review["review_token"]!=token||review["sha256"]!=ctx.sha||review["library_path"].as_str()!=ctx.source.to_str(){
            self.as_mut().native_undo_error("Aperçu périmé ou confirmation invalide. Recalculez l’aperçu.");return
        }
        let ordinal=*self.selected_ordinal();
        let keep=if *self.selected_playlist(){serde_json::from_str::<Value>(&self.playlists().to_string()).ok().and_then(|v|v.as_array()?.iter().find(|p|p["ordinal"].as_str().and_then(|s|s.parse::<i32>().ok())==Some(ordinal)).and_then(|p|p["persistent_id"].as_str()).map(str::to_owned))}else{None};
        self.start(move|cancel,_|{
            let report=match rockdock::itl_constructor::apply_reviewed_native_undo(&ctx.source,&ctx.sha,&token,confirmed,&cancel){
                Ok(r)=>r,Err(e)=>return Ok(Outcome::NativeUndoFailed(e))
            };
            // Authoritative rollback already published: finish refreshing even
            // when the user requested cancellation after the atomic exchange.
            let result=rockdock::itl::direct_cache_home().and_then(|cache|rockdock::itl::direct_index(&ctx.source,&cache,&ctx.rules,&AtomicBool::new(false)))
                .and_then(|v|v["catalog"].as_str().map(PathBuf::from).ok_or("Index introuvable".into()));
            Ok(Outcome::NativeUndoApplied(result,report,keep))
        });
    }
    fn submit_native(mut self:Pin<&mut Self>,edit:rockdock::itl_constructor::NativeEdit,select:bool)->bool{
        if *self.busy()||!*self.native_editable(){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        let ctx=match native_context(&path){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return false}};
        // Metadata edits do not select a new playlist. Preserve the stable
        // current playlist PID across replacement of the derived index, so
        // Get Info behaves like an edit in place rather than a navigation.
        let keep=if matches!(&edit,rockdock::itl_constructor::NativeEdit::TrackMetadata{..})&&*self.selected_playlist(){
            let ordinal=*self.selected_ordinal();
            serde_json::from_str::<Value>(&self.playlists().to_string()).ok().and_then(|v|v.as_array()?.iter().find(|p|p["ordinal"].as_str().and_then(|s|s.parse::<i32>().ok())==Some(ordinal)).and_then(|p|p["persistent_id"].as_str()).map(str::to_owned))
        }else{None};
        self.start(move|cancel,_|{
            let result=native_apply(ctx,edit,select,&cancel)?;
            Ok(match result{Outcome::NativeEdited(path,message,None)=>Outcome::NativeEdited(path,message,keep),other=>other})
        });true
    }
    fn submit_native_playlist_action(mut self:Pin<&mut Self>,ordinal:usize,action:rockdock::catalog::PlaylistEdit,select:bool){
        if *self.busy()||!*self.native_editable(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let ctx=match native_context(&path){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return}};
        self.start(move|cancel,_|{
            let edit=native_playlist_action(&path,ordinal,action)?;
            native_apply(ctx,edit,select,&cancel)
        })
    }
    pub fn create_empty_catalog(self:Pin<&mut Self>,dest:&QString,name:&QString){
        let dest=local_path(dest);let name=name.to_string();
        self.start(move |cancel,_|{
            if cancel.load(Ordering::Relaxed){return Err("Création annulée".into())}
            rockdock::catalog::create_empty_library(&dest,&name)?;
            Ok(Outcome::Open(dest,crate::localization::status_template("Bibliothèque vide créée sans écraser un fichier existant.").into()))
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
        let editable=(!(*self.direct_readonly())||*self.native_editable())&&usize::try_from(ordinal).ok().zip(self.rust().path.as_ref()).is_some_and(|(n,path)|rockdock::catalog::playlist_editable(path,n).unwrap_or(false));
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
        self.as_mut().set_system_heading(ordinal < 0);self.as_mut().set_heading(title.clone());
        self.as_mut().update_playlist_presentation();self.as_mut().request_playlist_summary();self.refresh();
    }
    pub fn select_artist(mut self:Pin<&mut Self>,artist:&QString,offset:i32){
        let Some(path)=self.rust().path.clone()else{return};
        if offset<0{return}
        match rockdock::catalog::artist_detail_scoped(&path,&artist.to_string(),offset as usize,500,true){
            Ok(report)=>self.as_mut().set_artist_detail(q(&report.to_string())),
            Err(reason)=>{self.as_mut().set_artist_detail(q(""));self.as_mut().set_local_status(q(&reason));}
        }
    }
    pub fn browse_media(mut self: Pin<&mut Self>, kind: &QString, title: &QString) {
        self.as_mut().set_artist_detail(q(""));
        let name = kind.to_string();
        if !matches!(
            name.as_str(),
            "tracks" | "artists" | "albums" | "genres" | "composers" | "recent"
        ) && !rockdock::media_categories::is_view_category(&name) {
            return;
        }
        let r = self.as_mut().rust_mut().get_mut();
        r.ordinal = None;
        r.query.clear();
        r.offset = 0;
        r.facet_filter = if rockdock::media_categories::is_view_category(&name){Some(("media".into(),name.clone(),"".into()))}else if name=="recent"{Some(("media".into(),"music".into(),"".into()))}else{None};r.column_filter=Default::default();
        self.as_mut().set_sort_key(q("default"));self.as_mut().set_sort_descending(false);
        self.as_mut().set_media_category(kind.clone());
        self.as_mut().set_system_heading(true);self.as_mut().set_heading(title.clone());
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
        r.facet_filter = Some((format!("music-{name}"), key.to_string(), secondary.to_string()));
        r.query.clear();
        r.offset = 0;
        r.ordinal = None;
        self.as_mut().set_media_category(q("music"));
        self.as_mut().set_system_heading(false);self.as_mut().set_heading(title.clone());
        self.as_mut().set_selected_playlist(false);self.as_mut().set_selected_ordinal(-1);self.as_mut().set_local_editable(false);
        self.as_mut().request_playlist_summary();self.refresh();
    }
    /// A bounded metadata-only row window, for the current browse scope.
    /// Never changes navigation, selection, or the captured playback scope.
    pub fn track_window(self:Pin<&mut Self>,offset:i32)->QString {
        if offset<0||offset as usize%PAGE!=0||offset>=*self.track_count(){return q("[]")}
        let r=self.rust();let Some(path)=r.path.as_ref()else{return q("[]")};
        let key=r.sort_key.to_string();
        let result=rockdock::catalog::sorted_tracks(path,r.ordinal,r.facet_filter.as_ref().map(|(k,v,s)|(k.as_str(),v.as_str(),s.as_str())),r.media_category.to_string()=="recent",&r.column_filter,if key.is_empty(){"default"}else{&key},r.sort_descending,PAGE,offset as usize,&r.query);
        match result {Ok(v)=>q(&v["rows"].to_string()),Err(_)=>q("[]")}
    }
    pub fn facet_window(self:Pin<&mut Self>,offset:i32)->QString {
        if offset<0||offset as usize%PAGE!=0||offset>=*self.facet_count(){return q("[]")}
        let r=self.rust();let Some(path)=r.path.as_ref()else{return q("[]")};
        let kind=r.media_category.to_string();
        if !matches!(kind.as_str(),"artists"|"albums"|"genres"|"composers")||r.facet_filter.is_some(){return q("[]")}
        match rockdock::catalog::facets_ordered(path,&format!("music-{kind}"),PAGE,offset as usize,&r.query,&r.settings.section_views.get(&kind).cloned().unwrap_or_default()){Ok(v)=>q(&v["rows"].to_string()),Err(_)=>q("[]")}
    }
    pub fn artist_window(self:Pin<&mut Self>,artist:&QString,offset:i32)->QString {
        if offset<0||offset as usize%PAGE!=0||self.media_category().to_string()!="artists"{return q("[]")}
        let r=self.rust();let Some(path)=r.path.as_ref()else{return q("[]")};
        match rockdock::catalog::sorted_tracks(path,None,Some(("music-artists",&artist.to_string(),"")),false,&Default::default(),"default",false,PAGE,offset as usize,""){Ok(v)=>q(&v["rows"].to_string()),Err(_)=>q("[]")}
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
        if self.rust().path.is_none()||(!matches!(v.category.as_str(),"tracks"|"recent"|"artists"|"albums"|"genres"|"composers")&&!rockdock::media_categories::is_view_category(&v.category)){return false}
        if v.query.len()>4096||v.offset>10_000_000||v.heading.len()>4096{return false}
        if v.ordinal.is_some(){if v.category!="tracks"||v.facet.is_some(){return false}}
        else if rockdock::media_categories::is_view_category(&v.category){
            let valid=v.facet.as_ref().is_some_and(|(kind,key,secondary)|{
                (kind=="media"&&key==&v.category&&secondary.is_empty())||
                (v.category=="music"&&matches!(kind.as_str(),"music-artists"|"music-albums"|"music-genres"|"music-composers"))
            });
            if !valid{return false}
        }else if v.category=="recent"{
            if !v.facet.as_ref().is_some_and(|(kind,key,secondary)|kind=="media"&&key=="music"&&secondary.is_empty()){return false}
        }else if v.facet.is_some(){return false}
        self.as_mut().set_artist_detail(q(""));
        let r=self.as_mut().rust_mut().get_mut();
        r.query=v.query;r.ordinal=v.ordinal;r.offset=v.offset;r.facet_filter=v.facet;r.column_filter=v.filters;
        self.as_mut().set_sort_key(q(&v.sort));self.as_mut().set_sort_descending(v.descending);
        self.as_mut().set_media_category(q(&v.category));let is_system=v.ordinal.is_none()&&self.rust().facet_filter.as_ref().is_none_or(|(kind,_,_)|kind=="media");self.as_mut().set_system_heading(is_system);self.as_mut().set_heading(q(&v.heading));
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
            PlaybackScope {path,ordinal:None,facet:Some(("music-artists".into(),artist.to_string(),"".into())),recent:false,filters:Default::default(),sort:"default".into(),descending:false,query:String::new(),limit:if serde_json::from_str::<Value>(&self.artist_detail().to_string()).ok().and_then(|v|v["library_count"].as_u64()).unwrap_or(0)>500{PAGE}else{500}}
        }else{
            PlaybackScope{path,ordinal:r.ordinal,facet:r.facet_filter.clone(),recent:r.media_category.to_string()=="recent",filters:r.column_filter.clone(),sort:r.sort_key.to_string(),descending:r.sort_descending,query:r.query.clone(),limit:PAGE}
        };
        let offset=if artist_mode{artist_offset.max(0) as usize}else if artist_offset>=0{artist_offset as usize}else{r.offset};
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
            Err(e)=>{self.as_mut().set_local_status(q(&e));q("{}")}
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
            _=>{self.as_mut().set_local_status(q("La référence mémorisée a changé; reprise bloquée."));q("{}")}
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
            Err(e)=>{self.as_mut().set_local_status(q(&e));q(&serde_json::json!({"ok":false,"error":e}).to_string())}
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
        match result{Ok(v)=>q(&v.to_string()),Err(e)=>{self.as_mut().set_local_status(q(&e));q(&serde_json::json!({"ok":false,"error":e}).to_string())}}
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
        self.as_mut().set_local_status(q("Opération en cours…"));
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
                let ai_opt_in=settings.ai_help_opt_in;
                self.as_mut().set_copy_mode(settings.copy_files);
                self.as_mut()
                    .set_media_parent(q(&settings.media_parent.to_string_lossy()));
                self.as_mut().set_media_name(q(&settings.media_name));
                self.as_mut().set_preferred_volume(settings.volume);self.as_mut().set_remember_playback(settings.remember_playback);
                let section=self.media_category().to_string();let layout=if self.rust().ordinal.is_none(){settings.section_table_layouts.get(&section).unwrap_or(&settings.table_layout)}else{&settings.table_layout};
                self.as_mut().set_table_layout(q(&serde_json::to_string(layout).unwrap_or_default()));
        self.as_mut().set_section_view_settings(q(&serde_json::to_string(&settings.section_views).unwrap_or_default()));
                self.as_mut().set_library_name(q(&settings.library_name));
                self.as_mut().set_recent_libraries(recent_libraries_json(&settings));
                let available=settings.remember_playback&&settings.playback_bookmark.as_ref().is_some_and(|b|self.rust().path.as_ref()==Some(&b.catalog)&&rockdock::catalog::playback_bookmark_row(&b.catalog,&b.track_id).is_ok_and(|(_,id)|id==b.identity));
                self.as_mut().set_resume_available(available);
                self.as_mut().rust_mut().get_mut().settings = settings;
                self.as_mut().set_ai_opt_in(ai_opt_in);
                true
            }
            Err(e) => {
                self.as_mut().set_format_status(q(&format!("Préférences non enregistrées : {e}")),crate::localization::status_template("Préférences non enregistrées : %1"),&[e.to_string()]); false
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
        let Ok(layout)=serde_json::from_str::<rockdock::settings::TableLayout>(&layout.to_string())else{self.as_mut().set_local_status(q("Disposition invalide"));return false};
        if !volume.is_finite()||!(0.0..=1.0).contains(&volume){return false}
        let mut settings=self.rust().settings.clone();
        settings.copy_files=copy;settings.media_parent=local_path(parent);settings.media_name=media_name.to_string();
        settings.library_name=library_name.to_string();settings.volume=volume;settings.table_layout=layout;settings.remember_playback=remember;if !remember{settings.playback_bookmark=None;}
        if let Some(path)=self.rust().path.clone(){
            if let Err(e)=settings.remember_catalog(path,settings.library_name.clone()){self.as_mut().set_local_status(q(&e));return false}
        }
        self.as_mut().persist_settings(settings)
    }
    pub fn save_section_view(mut self:Pin<&mut Self>,section:&QString,view:&QString)->bool{
        let section=section.to_string();let Ok(view)=serde_json::from_str::<rockdock::settings::SectionView>(&view.to_string())else{self.as_mut().set_local_status(q("Options d’affichage invalides"));return false};
        if let Err(e)=view.validate(&section){self.as_mut().set_local_status(q(&e));return false}
        let mut settings=self.rust().settings.clone();let previous=settings.section_views.get(&section).cloned().unwrap_or_default();
        if previous==view{return true}
        let refresh=section==self.media_category().to_string()&&self.rust().ordinal.is_none()&&(previous.mode=="artwork-list"||view.mode=="artwork-list"||previous.sort!=view.sort||previous.group!=view.group||previous.descending!=view.descending);
        settings.section_views.insert(section,view);
        if !self.as_mut().persist_settings(settings){return false}
        if refresh{self.as_mut().rust_mut().get_mut().offset=0;self.refresh()}
        true
    }
    pub fn save_table_layout(mut self:Pin<&mut Self>,layout:&QString){
        let Ok(layout)=serde_json::from_str::<rockdock::settings::TableLayout>(&layout.to_string())else{self.as_mut().set_local_status(q("Disposition de colonnes invalide"));return};
        if let Err(e)=layout.validate(){self.as_mut().set_local_status(q(&e));return}
        let mut settings=self.rust().settings.clone();let section=self.media_category().to_string();
        if self.rust().ordinal.is_none()&&rockdock::settings::SectionView::default().validate(&section).is_ok(){
            // Legacy All Media preferences retain their established global
            // default for uncustomized sections and ordinary playlists.
            if section=="tracks"{settings.table_layout=layout.clone()}
            settings.section_table_layouts.insert(section,layout);
        }else{settings.table_layout=layout}
        self.as_mut().persist_settings(settings);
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
            self.as_mut().set_local_status(q(&e));
            return;
        }
        let media = parent.join(name);
        if !self.as_mut().begin_import_preview(){return}
        self.start(move |cancel, tx| {
            let preview_tx=tx.clone();
            let mut preview=rockdock::import_preview::PreviewSession::start(cancel.clone(),move|index,n|{let _=preview_tx.send(Event::ImportPreview(index,n));})?;
            let result = rockdock::folder::import_managed_observed(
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
                |row|preview.observe(row),
            )?;
            Ok(Outcome::Open(
                catalog,
                crate::localization::Message::formatted(format!(
                    "{} fichiers copiés et vérifiés · originaux conservés · {} MP3 récupérés · {} avertissements",
                    result.imported,
                    result.library["RockDock Metadata Recovery Count"].as_u64().unwrap_or(0),
                    result.warnings.len()
                ),crate::localization::status_template("%1 fichiers copiés et vérifiés · originaux conservés · %2 MP3 récupérés · %3 avertissements"),vec![result.imported.to_string(),result.library["RockDock Metadata Recovery Count"].as_u64().unwrap_or(0).to_string(),result.warnings.len().to_string()]),
            ))
        })
    }
    fn append_native_references(mut self:Pin<&mut Self>,paths:Vec<PathBuf>,recursive:bool)->bool{
        if *self.busy()||!*self.native_editable(){return false}
        let Some(index)=self.rust().path.clone()else{return false};
        let ctx=match native_context(&index){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return false}};
        if !ctx.rules.is_empty(){self.as_mut().set_local_status(q("Ajout ITL indisponible avec un mappage de chemins actif. Ouvrez la bibliothèque Wapititune locale éditable sans mappage."));return false}
        self.as_mut().set_append_report(q(""));self.as_mut().set_native_media_review(q(""));
        self.start(move|cancel,tx|{
            let report=rockdock::itl_constructor::append_native_references(&ctx.source,&ctx.sha,&paths,recursive,&cancel,|a,b|{if a%16==0||a==b{let _=tx.send(Event::Progress(a,b));}})?;
            if report["no_op"]==true{return Ok(Outcome::NativeAppended(index,report))}
            // Native revision has been published; ensure the read-only
            // derived index is refreshed even if cancellation was requested
            // after the atomic swap. An index failure is not a write failure.
            let result=rockdock::itl::direct_index(&ctx.source,&rockdock::itl::direct_cache_home()?,&ctx.rules,&AtomicBool::new(false))
                .map_err(|e|format!("Ajout enregistré dans l’ITL avec sauvegarde; rouvrez la bibliothèque pour rafraîchir l’index : {e}"))?;
            let path=PathBuf::from(result["catalog"].as_str().ok_or("Index ITL introuvable après ajout")?);
            Ok(Outcome::NativeAppended(path,report))
        });true
    }
    fn append_native_managed(mut self:Pin<&mut Self>,paths:Vec<PathBuf>,recursive:bool,parent:&QString,name:&QString){
        if *self.busy()||!*self.native_editable(){return}
        let Some(index)=self.rust().path.clone()else{return};
        let ctx=match native_context(&index){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return}};
        if !ctx.rules.is_empty(){self.as_mut().set_local_status(q("Copier/organiser indisponible avec un mappage de chemins actif."));return}
        let mut options=self.rust().settings.clone();
        options.copy_files=true;options.media_parent=local_path(parent);options.media_name=name.to_string();
        if let Err(e)=options.validate(){self.as_mut().set_local_status(q(&e));return}
        let media=options.media_parent.join(options.media_name);
        self.as_mut().set_append_report(q(""));self.as_mut().set_native_media_review(q(""));
        self.start(move|cancel,tx|{
            let report=rockdock::itl_constructor::append_native_managed(&ctx.source,&ctx.sha,&paths,recursive,&media,&cancel,|phase,a,b|{
                if a%16==0||a==b{if phase=="copy"{let _=tx.send(Event::CopyProgress(a,b));}else{let _=tx.send(Event::Progress(a,b));}}
            }).map_err(|e|if e.starts_with("Native media selection refused:"){e}else{format!("Copie ITL arrêtée : {e}")})?;
            if report["no_op"]==true{return Ok(Outcome::NativeAppended(index,report))}
            let result=rockdock::itl::direct_index(&ctx.source,&rockdock::itl::direct_cache_home()?,&ctx.rules,&AtomicBool::new(false))
                .map_err(|e|format!("Copie et ITL enregistrés avec sauvegarde; rouvrez la bibliothèque pour rafraîchir l’index : {e}"))?;
            let path=PathBuf::from(result["catalog"].as_str().ok_or("Index ITL introuvable après copie")?);
            Ok(Outcome::NativeAppended(path,report))
        });
    }
    fn append_managed(mut self:Pin<&mut Self>,paths:Vec<PathBuf>,is_folder:bool,parent:&QString,name:&QString){
        if *self.busy(){return}
        let Some(dest)=self.rust().path.clone()else{return};
        let mut options=self.rust().settings.clone();
        options.copy_files=true;options.media_parent=local_path(parent);options.media_name=name.to_string();
        if let Err(e)=options.validate(){self.as_mut().set_local_status(q(&e));return}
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
        if *self.native_editable(){self.append_native_managed(vec![local_path(source)],true,parent,name);return}
        if *self.direct_readonly(){return}
        self.append_managed(vec![local_path(source)],true,parent,name)
    }
    pub fn append_managed_files(mut self:Pin<&mut Self>,sources:&QString,parent:&QString,name:&QString){
        if *self.direct_readonly()&&!*self.native_editable(){return}
        let Ok(raw)=serde_json::from_str::<Vec<String>>(&sources.to_string())else{self.as_mut().set_local_status(q("Sélection de fichiers invalide"));return};
        let paths=raw.iter().map(|v|local_path(&q(v))).collect();
        if *self.native_editable(){self.append_native_managed(paths,false,parent,name);return}
        self.append_managed(paths,false,parent,name)
    }
    fn checked_drop_paths(sources:&QString)->Result<Vec<PathBuf>,&'static str>{
        let raw=serde_json::from_str::<Vec<String>>(&sources.to_string()).map_err(|_|"Sélection invalide.")?;
        if raw.is_empty()||raw.len()>1000{return Err("Sélection vide ou trop grande.")}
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
        paths
    }
    pub fn validate_native_managed_drop(mut self:Pin<&mut Self>,sources:&QString)->bool{
        if *self.busy()||!*self.native_editable()||self.rust().path.is_none(){return false}
        match Self::checked_drop_paths(sources){Ok(_)=>true,Err(e)=>{self.as_mut().set_local_status(q(e));false}}
    }
    pub fn append_dropped_paths(mut self:Pin<&mut Self>,sources:&QString)->bool{
        if *self.direct_readonly()&&!*self.native_editable(){return false}
        if *self.busy(){return false}
        let Some(dest)=self.rust().path.clone()else{self.as_mut().set_local_status(q("Créez ou ouvrez une bibliothèque avant de déposer les fichiers."));return false};
        let paths=match Self::checked_drop_paths(sources){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(e));return false}};
        let options=self.rust().settings.clone();
        // A single folder uses the established recursive scanner directly;
        // multiple folders and files are expanded once into one atomic batch.
        let single_folder=paths.len()==1&&paths[0].is_dir();
        if *self.native_editable(){if options.copy_files{self.as_mut().set_local_status(q("Copier/organiser : confirmez explicitement les sources et le dossier média avant la copie ITL."));return false}return self.append_native_references(paths,single_folder)}
        if options.copy_files{if let Err(e)=options.validate(){self.as_mut().set_local_status(q(&e));return false}}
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
    pub fn preview_native_media(mut self:Pin<&mut Self>,sources:&QString,recursive:bool){
        if *self.busy(){return}
        self.as_mut().set_native_media_review(q(""));
        let paths=(||->Result<Vec<PathBuf>,String>{
            let inputs=serde_json::from_str::<Vec<String>>(&sources.to_string()).map_err(|_|"Sélection invalide")?;
            if inputs.is_empty()||inputs.len()>1000||(recursive&&inputs.len()!=1){return Err("Choisissez un dossier ou des fichiers locaux".into())}
            inputs.into_iter().map(|item|{
                let p=if item.starts_with("file:"){rockdock::catalog::decode_local_file_uri(&item)?}else{PathBuf::from(item)};
                if !p.is_absolute(){return Err("Seuls les chemins locaux absolus sont acceptés".into())}
                let meta=std::fs::symlink_metadata(&p).map_err(|e|e.to_string())?;
                if meta.file_type().is_symlink()||!(meta.is_file()||meta.is_dir()){return Err("Choisissez le véritable fichier/dossier local".into())}
                Ok(p)
            }).collect()
        })();
        let paths=match paths{Ok(p)=>p,Err(e)=>{self.as_mut().set_native_media_review(q(&serde_json::json!({"error":e}).to_string()));return}};
        self.start(move|cancel,tx|{
            let report=match rockdock::itl_constructor::preview_native_media(&paths,recursive,&cancel,|a,b|{if a%32==0{let _=tx.send(Event::Progress(a,b));}}){
                Ok(r)=>r,Err(e)=>serde_json::json!({"error":e}),
            };
            Ok(Outcome::NativeMediaReview(report))
        });
    }
    pub fn append_folder(mut self:Pin<&mut Self>,source:&QString){
        if *self.native_editable(){self.append_native_references(vec![local_path(source)],true);return}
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
        if *self.direct_readonly()&&!*self.native_editable(){return}
        if *self.busy(){return}
        let Some(dest)=self.rust().path.clone()else{return};
        let parsed=serde_json::from_str::<Vec<String>>(&sources.to_string());
        let Ok(raw)=parsed else{self.as_mut().set_local_status(q("Sélection de fichiers invalide"));return};
        let paths=raw.iter().map(|v|local_path(&q(v))).collect::<Vec<_>>();
        if *self.native_editable(){self.append_native_references(paths,false);return}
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
            Ok(Outcome::OpenDirect(PathBuf::from(result["catalog"].as_str().ok_or("Index ITL introuvable")?),crate::localization::status_template("Bibliothèque ITL créée · ajoutez votre musique").into()))
        })
    }
    fn begin_import_preview(mut self:Pin<&mut Self>)->bool{
        if *self.busy(){return false}
        self.as_mut().clear_import_preview();
        self.as_mut().rust_mut().get_mut().preview_filter=("tracks".into(),String::new(),String::new(),0);
        self.as_mut().set_import_preview_ui(q("Lecture des métadonnées locales… aperçu non enregistré."));
        self.as_mut().set_import_preview_active(true);
        true
    }
    fn clear_import_preview(mut self:Pin<&mut Self>){
        let r=self.as_mut().rust_mut().get_mut();
        r.preview_art_tx=None;r.preview_art_rx=None;r.preview_art_waiting.clear();r.preview_art_cache.clear();r.preview_art_order.clear();
        r.preview_index=None;
        self.as_mut().set_import_preview_active(false);
        self.as_mut().set_import_preview_committed(false);
        self.as_mut().set_import_preview_rows(q("{}"));
        self.as_mut().set_import_preview_art(q("{}"));
        self.as_mut().set_import_preview_total(0);
    }
    fn refresh_import_preview(mut self:Pin<&mut Self>){
        let Some(index)=self.rust().preview_index.clone()else{return};
        let (kind,key,secondary,offset)=self.rust().preview_filter.clone();
        match index.page(&kind,&key,&secondary,offset){
            Ok(page)=>self.as_mut().set_import_preview_rows(q(&page.to_string())),
            Err(e)=>self.as_mut().set_import_preview_format(q(&format!("Aperçu momentanément indisponible : {e}")),crate::localization::status_template("Aperçu momentanément indisponible : %1"),&[e.to_string()]),
        }
    }
    pub fn preview_import_page(mut self:Pin<&mut Self>,kind:&QString,key:&QString,secondary:&QString,offset:i32){
        if !*self.import_preview_active(){return}
        let kind=kind.to_string();if !matches!(kind.as_str(),"tracks"|"artists"|"albums"|"artist-tracks"|"album-tracks"){return}
        self.as_mut().rust_mut().get_mut().preview_filter=(kind,key.to_string(),secondary.to_string(),offset.max(0) as usize);
        self.as_mut().refresh_import_preview();
    }
    pub fn preview_import_window(&self,offset:i32)->QString{
        if !*self.import_preview_active()||offset<0||offset as usize%PAGE!=0{return q("{}")}
        let Some(index)=self.rust().preview_index.as_ref()else{return q("{}")};
        let (kind,key,secondary,_)=&self.rust().preview_filter;
        match index.page(kind,key,secondary,offset as usize){Ok(v)=>q(&v.to_string()),Err(_)=>q("{}")}
    }
    pub fn preview_import_uri(mut self:Pin<&mut Self>,id:&QString)->QString{
        if !*self.import_preview_active(){return q("")}
        let Some(index)=self.rust().preview_index.clone()else{return q("")};
        match index.media_uri(&id.to_string()){
            Ok(uri)=>q(&uri),Err(e)=>{self.as_mut().set_import_preview_ui(q(&e));q("")}
        }
    }
    pub fn preview_import_artwork(mut self:Pin<&mut Self>,id:&QString){
        if !*self.import_preview_active(){return}
        let Some(index)=self.rust().preview_index.clone()else{return};
        let id=id.to_string();if id.is_empty(){return}
        let state=self.as_mut().rust_mut().get_mut();
        if state.preview_art_cache.contains_key(&id){state.preview_art_order.retain(|old|old!=&id);state.preview_art_order.push_back(id);return}
        if state.preview_art_waiting.contains(&id)||state.preview_art_waiting.len()>=12{return}
        if state.preview_art_tx.is_none(){
            let (tx,rx)=mpsc::sync_channel::<String>(12);let (out,input)=mpsc::channel();
            let cancel=state.cancel.clone();
            thread::spawn(move||{
                let mut sidecars=rockdock::catalog::SidecarCache::default();
                while let Ok(id)=rx.recv(){
                    if cancel.as_ref().is_some_and(|v|v.load(Ordering::Relaxed)){break}
                    let art=rockdock::catalog::artwork_data_uri_cached(index.path(),&id,&mut sidecars);
                    let thumb=art.ok().filter(|s|!s.is_empty()).map(|s|qobject::thumbnail_uri(&q(&s)).to_string()).unwrap_or_default();
                    if out.send((id,thumb)).is_err(){break}
                }
            });
            state.preview_art_tx=Some(tx);state.preview_art_rx=Some(input);
        }
        if state.preview_art_tx.as_ref().is_some_and(|tx|tx.try_send(id.clone()).is_ok()){state.preview_art_waiting.insert(id);}
    }
    fn poll_import_preview_art(mut self:Pin<&mut Self>){
        let state=self.as_mut().rust_mut().get_mut();let mut changed=false;
        if let Some(rx)=&state.preview_art_rx{
            while let Ok((id,thumb))=rx.try_recv(){
                state.preview_art_waiting.remove(&id);state.preview_art_order.push_back(id.clone());state.preview_art_cache.insert(id,thumb);changed=true;
                while state.preview_art_order.len()>64{if let Some(old)=state.preview_art_order.pop_front(){state.preview_art_cache.remove(&old);}}
            }
        }
        let json=if changed{serde_json::to_string(&state.preview_art_cache).ok()}else{None};
        if let Some(json)=json{self.as_mut().set_import_preview_art(q(&json))}
    }
    fn first_managed_context(&self,source:&QString,dest:&QString,parent:&QString,name:&QString)->Result<(NativeContext,PathBuf,PathBuf),String>{
        if *self.busy()||!*self.direct_readonly()||*self.native_editable(){return Err("Ouvrez une bibliothèque ITL vide créée par Wapititune.".into())}
        let index=self.rust().path.as_ref().ok_or("Bibliothèque vide absente")?;
        let ctx=native_context(index)?;
        if !ctx.rules.is_empty()||self.rust().settings.last_catalog.as_ref()!=Some(&ctx.source)||local_path(dest)!=ctx.source{
            return Err("La bibliothèque vide active a changé ou possède un mappage.".into())
        }
        let mut options=self.rust().settings.clone();
        options.copy_files=true;options.media_parent=local_path(parent);options.media_name=name.to_string();
        options.validate()?;
        let media=options.media_parent.join(&options.media_name);let source=local_path(source);
        rockdock::itl_constructor::preview_owned_managed_default(&source,&ctx.source,&ctx.sha,&media)?;
        Ok((ctx,source,media))
    }
    pub fn preview_first_managed_import(&self,source:&QString,dest:&QString,parent:&QString,name:&QString)->QString{
        q(&self.first_managed_context(source,dest,parent,name).err().unwrap_or_default())
    }
    pub fn create_first_itl_from_folder(mut self:Pin<&mut Self>,source:&QString,dest:&QString,copy:bool,parent:&QString,name:&QString,remember:bool){
        if *self.busy(){return}
        self.as_mut().set_native_media_review(q(""));
        if !copy{
            let preference=remember.then(||(false,self.rust().settings.media_parent.clone(),self.rust().settings.media_name.clone()));
            // Active default/custom empty target is resolved only if it is
            // still the exact selected target. Never fall back to another ITL.
            let loc:Value=serde_json::from_str(&self.default_itl_location().to_string()).unwrap_or_default();
            if loc["path"].as_str()==local_path(dest).to_str()&&((loc["fillable"]==true&&loc["active"]==true)||loc["exists"]==false){
                self.start_reference_import(source,&q(""),preference);
            }else{
                self.start_reference_import(source,dest,preference);
            }
            return
        }
        let (ctx,source,media)=match self.first_managed_context(source,dest,parent,name){
            Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return}
        };
        let preference=remember.then(||(true,local_path(parent),name.to_string()));
        if !self.as_mut().begin_import_preview(){return}
        self.start(move|cancel,tx|{
            let preview_tx=tx.clone();
            let mut preview=rockdock::import_preview::PreviewSession::start(cancel.clone(),move|index,n|{let _=preview_tx.send(Event::ImportPreview(index,n));})?;
            let mut report=rockdock::itl_constructor::fill_owned_managed_default_observed(&source,&ctx.source,&ctx.sha,&media,&cancel,|phase,a,b|{
                if a%16==0||a==b{if phase=="copy"{let _=tx.send(Event::CopyProgress(a,b));}else{let _=tx.send(Event::Progress(a,b));}}
            },|row|preview.observe(row))?;
            report["initial_import"]=serde_json::json!(true);
            if report["no_op"]==true{return Ok(Outcome::FirstImportNoOp(report,crate::localization::status_template("Aucun média compatible ajouté · bibliothèque et préférences intactes").into()))}
            let _=tx.send(Event::ImportPublished);
            let path=rockdock::itl::direct_cache_home().and_then(|cache|rockdock::itl::direct_index(&ctx.source,&cache,&[],&AtomicBool::new(false)))
                .and_then(|r|r["catalog"].as_str().map(PathBuf::from).ok_or("Index introuvable".into()));
            let message=crate::localization::Message::formatted(format!("{} morceaux copiés et vérifiés · {} élément(s) ignoré(s) · {} avertissement(s) · originaux conservés · ITL sauvegardé",report["added"],report["ignored_entries"],report["warning_count"]),crate::localization::status_template("%1 morceaux copiés et vérifiés · %2 élément(s) ignoré(s) · %3 avertissement(s) · originaux conservés · ITL sauvegardé"),vec![report["added"].to_string(),report["ignored_entries"].to_string(),report["warning_count"].to_string()]);
            let warnings=(report["warning_count"].as_u64().unwrap_or(0)>0).then_some(report);
            Ok(Outcome::FirstImportCommitted(path,message,preference,warnings))
        })
    }
    pub fn create_itl_from_folder(self:Pin<&mut Self>,source:&QString,dest:&QString){
        self.start_reference_import(source,dest,None)
    }
    fn start_reference_import(mut self:Pin<&mut Self>,source:&QString,dest:&QString,preference:Option<(bool,PathBuf,String)>){
        if !self.as_mut().begin_import_preview(){return}
        self.as_mut().set_native_media_review(q(""));
        let source=local_path(source);let default=dest.to_string().is_empty();let dest=local_path(dest);
        let active=self.rust().settings.last_catalog.as_ref().filter(|p|rockdock::itl_constructor::is_owned_empty(p)).cloned();
        self.start(move|cancel,tx|{
            let progress=|a,b|{if a%16==0{let _=tx.send(Event::Progress(a,b));}};
            let preview_tx=tx.clone();
            let mut preview=rockdock::import_preview::PreviewSession::start(cancel.clone(),move|index,n|{let _=preview_tx.send(Event::ImportPreview(index,n));})?;
            let observe=|row:Option<&Value>|preview.observe(row);
            let (dest,report)=if default{
                if let Some(dest)=active{
                    let report=rockdock::itl_constructor::fill_owned_default_observed(&source,&dest,&cancel,progress,observe)?;(dest,report)
                }else{rockdock::itl_constructor::scan_to_default_itl_observed(&source,&cancel,progress,observe)?}
            }else{let report=rockdock::itl_constructor::scan_to_new_itl_observed(&source,&dest,&cancel,progress,observe)?;(dest,report)};
            let _=tx.send(Event::ImportPublished);
            let path=rockdock::itl::direct_cache_home().and_then(|cache|rockdock::itl::direct_index(&dest,&cache,&[],&AtomicBool::new(false)))
                .and_then(|r|r["catalog"].as_str().map(PathBuf::from).ok_or("Index introuvable".into()));
            let mode=if report["native_editable"]==true{crate::localization::status_template("édition ITL native expérimentale").to_owned()}else{format!("lecture seule · {}",report["native_edit_warning"].as_str().unwrap_or("propriété non vérifiée"))};
            let warning_report=(report["scan"]["warning_count"].as_u64().unwrap_or(0)>0).then(||serde_json::json!({"mode":"native-reference","added":report["scan"]["imported"],"ignored_entries":report["scan"]["ignored"],"other_unscanned_files":report["scan"]["other_unscanned_files"],"warning_count":report["scan"]["warning_count"],"warnings":report["scan"]["warnings"],"omitted_metadata_fields":report["scan"]["omitted_metadata_fields"],"initial_import":true}));
            Ok(Outcome::FirstImportCommitted(path,crate::localization::Message::formatted(format!("ITL expérimental créé · {} morceaux · {} ignorés · {} avertissements · métadonnées non représentées : {} · {mode} · médias référencés",report["scan"]["imported"],report["scan"]["ignored"],report["scan"]["warning_count"],report["scan"]["omitted_metadata_fields"]),crate::localization::status_template("ITL expérimental créé · %1 morceaux · %2 ignorés · %3 avertissements · métadonnées non représentées : %4 · %5 · médias référencés"),vec![report["scan"]["imported"].to_string(),report["scan"]["ignored"].to_string(),report["scan"]["warning_count"].to_string(),report["scan"]["omitted_metadata_fields"].to_string(),mode.clone()]).localized_terms(&[4]),preference,warning_report))
        })
    }
    pub fn import_folder(mut self: Pin<&mut Self>, source: &QString, dest: &QString) {
        if !self.as_mut().begin_import_preview(){return}
        let (source, dest) = (local_path(source), local_path(dest));
        self.start(move |cancel, tx| {
            let preview_tx=tx.clone();
            let mut preview=rockdock::import_preview::PreviewSession::start(cancel.clone(),move|index,n|{let _=preview_tx.send(Event::ImportPreview(index,n));})?;
            let result = rockdock::folder::scan_observed(&source, &cancel, |inspected, imported| {
                if inspected % 16 == 0 {
                    let _ = tx.send(Event::Progress(inspected, imported));
                }
            },|row|preview.observe(row))?;
            if cancel.load(Ordering::Relaxed) {
                return Err(crate::localization::status_template("Import annulé : aucun fichier créé").into());
            }
            rockdock::catalog::build_catalog_cancellable(&result.library, &dest, &cancel)?;
            Ok(Outcome::Open(
                dest,
                crate::localization::Message::formatted(format!(
                    "{} morceaux importés · {} ignorés · {} MP3 récupérés · {} avertissements",
                    result.imported,
                    result.ignored,
                    result.library["RockDock Metadata Recovery Count"].as_u64().unwrap_or(0),
                    result.warnings.len()
                ),crate::localization::status_template("%1 morceaux importés · %2 ignorés · %3 MP3 récupérés · %4 avertissements"),vec![result.imported.to_string(),result.ignored.to_string(),result.library["RockDock Metadata Recovery Count"].as_u64().unwrap_or(0).to_string(),result.warnings.len().to_string()]),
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
        let rules=match Self::location_rules(rules){Ok(v)=>v,Err(e)=>{self.as_mut().set_format_status(q(&format!("Règle d’association invalide : {e}")),crate::localization::status_template("Règle d’association invalide : %1"),&[e.to_string()]);return}};
        let direct=*self.direct_readonly();
        let historical=direct&&!*self.native_editable();
        self.start(move|cancel,tx|{
            let progress=|a,b|{let _=tx.send(Event::LocationProgress(a,b));};
            let mut report=if historical{rockdock::itl::historical_mapping_preview(&path,&rules,&cancel,progress)?}
                else{rockdock::catalog::preview_location_mapping(&path,&rules,&cancel,progress)?};
            if direct&&!historical{report["can_apply"]=serde_json::json!(false);}
            Ok(Outcome::LocationsPreview(path,report))
        })
    }
    pub fn apply_locations(mut self:Pin<&mut Self>,rules:&QString,token:&QString,replace_existing:bool){
        if *self.busy(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let rules=match Self::location_rules(rules){Ok(v)=>v,Err(e)=>{self.as_mut().set_format_status(q(&format!("Règle d’association invalide : {e}")),crate::localization::status_template("Règle d’association invalide : %1"),&[e.to_string()]);return}};
        let token=token.to_string();
        let direct=*self.direct_readonly();
        if direct&&*self.native_editable(){return}
        self.as_mut().set_location_report(q(""));self.as_mut().set_location_result(q(""));
        self.start(move|cancel,tx|{
            if direct{
                let cache=rockdock::itl::direct_cache_home()?;
                let r=rockdock::itl::historical_mapping_open(&path,&cache,&rules,&token,&cancel,|a,b|{let _=tx.send(Event::LocationProgress(a,b));})?;
                return Ok(Outcome::OpenDirect(PathBuf::from(r["catalog"].as_str().ok_or("Index ITL introuvable")?),crate::localization::Message::formatted(format!("ITL historique lecture seule · {} chemins associés · original intact, aucun média lu",r["mapped"]),crate::localization::status_template("ITL historique lecture seule · %1 chemins associés · original intact, aucun média lu"),vec![r["mapped"].to_string()])))
            }
            let report=rockdock::catalog::apply_location_mapping(&path,&rules,&token,replace_existing,&cancel,|a,b|{let _=tx.send(Event::LocationProgress(a,b));})?;
            Ok(Outcome::LocationsMapped(path,report))
        })
    }
    pub fn export_location_report(mut self:Pin<&mut Self>,rules:&QString,token:&QString,destination:&QString){
        if *self.busy(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let rules=match Self::location_rules(rules){Ok(v)=>v,Err(e)=>{self.as_mut().set_format_status(q(&format!("Règle d’association invalide : {e}")),crate::localization::status_template("Règle d’association invalide : %1"),&[e.to_string()]);return}};
        let (token,dest)=(token.to_string(),local_path(destination));
        self.start(move|cancel,tx|{
            let count=rockdock::catalog::export_location_report(&path,&rules,&token,&dest,&cancel,|a,b|{let _=tx.send(Event::LocationProgress(a,b));})?;
            Ok(Outcome::Done(crate::localization::Message::formatted(format!("Rapport local de {count} références exporté · aucun média lu."),crate::localization::status_template("Rapport local de %1 références exporté · aucun média lu."),vec![count.to_string()])))
        })
    }
    pub fn clear_triage(mut self:Pin<&mut Self>){self.as_mut().rust_mut().get_mut().triage_report=None;self.as_mut().set_triage_summary(q(""));}
    pub fn review_triage(mut self:Pin<&mut Self>,mode:&QString){
        if *self.busy(){return}let Some(path)=self.rust().path.clone()else{return};
        let mode=match rockdock::triage::Mode::parse(&mode.to_string()){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return}};
        self.as_mut().clear_triage();self.start(move|cancel,tx|{
            let report=rockdock::triage::review(&path,mode,&cancel,|done,total|{let _=tx.send(Event::TriageProgress(done,total));})?;
            Ok(Outcome::TriageReport(path,report))
        })
    }
    pub fn triage_page(mut self:Pin<&mut Self>,category:&QString,offset:i32,query:&QString)->QString{
        if offset<0{return q("{}")}
        let Some(report)=self.rust().triage_report.as_ref()else{return q("{}")};
        match report.page_filtered(&category.to_string(),offset as usize,PAGE,&query.to_string()){Ok(v)=>q(&v.to_string()),Err(e)=>{self.as_mut().set_local_status(q(&e));q("{}")}}
    }
    pub fn export_triage(self:Pin<&mut Self>,destination:&QString){
        if *self.busy(){return}let Some(report)=self.rust().triage_report.clone()else{return};let dest=local_path(destination);
        self.start(move|cancel,_|{report.write_new(&dest,&cancel)?;Ok(Outcome::Done(crate::localization::status_template("Rapport privé créé · catalogue et fichiers intacts.").into()))})
    }
    fn refresh_removal_undo(mut self:Pin<&mut Self>){
        let state=self.rust().path.as_ref().and_then(|path|rockdock::catalog::last_track_removal(path).ok().flatten()).map(|(id,n)|serde_json::json!({"batch":id.to_string(),"count":n})).unwrap_or(Value::Null);
        self.as_mut().set_removal_undo(q(&state.to_string()));
    }
    pub fn preview_track_removal(mut self:Pin<&mut Self>,ids:&QString){
        if *self.direct_readonly(){self.as_mut().set_local_status(q("Le retrait de morceaux du catalogue ITL natif ou historique n’est pas disponible."));return}
        if *self.busy(){return}let Some(path)=self.rust().path.clone()else{return};
        let ids=ids.to_string();self.as_mut().set_removal_preview(q(""));self.as_mut().set_removal_result(q(""));
        self.start(move|cancel,_|{
            let ids:Vec<String>=serde_json::from_str(&ids).map_err(|_|"Sélection invalide")?;
            let report=rockdock::catalog::preview_track_removal_cancellable(&path,&ids,&cancel)?;Ok(Outcome::RemovalPreview(path,report))
        })
    }
    pub fn apply_track_removal(mut self:Pin<&mut Self>,ids:&QString,token:&QString){
        if *self.direct_readonly(){self.as_mut().set_local_status(q("Retrait indisponible pour une bibliothèque ITL."));return}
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
        let Ok(batch)=batch.to_string().parse::<u64>()else{self.as_mut().set_local_status(q("Lot de retrait invalide"));return};
        self.as_mut().set_removal_result(q(""));self.start(move|cancel,_|{
            let n=rockdock::catalog::undo_track_removal_cancellable(&path,batch,&cancel)?;Ok(Outcome::RemovalChanged(path,n,true))
        })
    }
    fn refresh_after_track_removal(mut self:Pin<&mut Self>,path:&PathBuf){
        if self.rust().path.as_ref()!=Some(path){return}
        let artist=serde_json::from_str::<Value>(&self.artist_detail().to_string()).ok();
        let r=self.as_mut().rust_mut().get_mut();r.playback_scope=None;r.shuffle_cycle=None;r.offset=0;
        self.as_mut().set_selection_report(q(""));self.as_mut().set_bridge_report(q(""));self.as_mut().set_can_import_bridge(false);self.as_mut().set_ios_review_report(q(""));self.as_mut().set_ios_route_report(q(""));self.as_mut().set_playlist_import_report(q(""));self.as_mut().set_location_report(q(""));self.as_mut().set_location_result(q(""));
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
            Ok(uri)=>q(&uri),Err(e)=>{self.as_mut().set_local_status(q(&e));q("")}
        }
    }
    pub fn reveal_media(mut self:Pin<&mut Self>,track:&QString)->bool{
        let Some(path)=self.rust().path.as_ref()else{return false};
        match rockdock::catalog::local_media_reveal_uris(path,&track.to_string()){
            Ok((uri,directory))=>{
                if qobject::reveal_local_file(&q(&uri),&q(&directory)){
                    self.as_mut().set_local_status(q("Demande d’affichage du morceau local dans l’explorateur."));true
                }else{self.as_mut().set_local_status(q("Impossible d’ouvrir l’explorateur local."));false}
            }
            Err(e)=>{self.as_mut().set_local_status(q(&e));false}
        }
    }
    pub fn native_menu_host(&self)->bool{qobject::native_menu_host_available()}
    pub fn native_menu_exported(&self)->bool{qobject::native_menu_exported()}
    pub fn copy_location_text(mut self:Pin<&mut Self>,text:&QString)->bool{
        if qobject::copy_location_text(text){self.as_mut().set_local_status(q("Chemin copié dans le presse-papiers local."));true}
        else{self.as_mut().set_local_status(q("Impossible de copier ce chemin."));false}
    }
    pub fn smoke_clipboard_text(&self)->QString{
        if self.smoke_capture().to_string().is_empty(){q("")}else{qobject::test_offscreen_clipboard_text()}
    }
    pub fn open_itl_direct(self:Pin<&mut Self>,source:&QString,old_prefix:&QString,new_root:&QString){
        let source=local_path(source);let prefix=old_prefix.to_string();let root=local_path(new_root);
        let rules=if prefix.trim().is_empty()&&root.as_os_str().is_empty(){vec![]}else{vec![rockdock::media_map::Rule{source:prefix,destination:root}]};
        self.open_itl_direct_rules(source,rules)
    }
    fn open_itl_direct_rules(mut self:Pin<&mut Self>,source:PathBuf,rules:Vec<rockdock::media_map::Rule>){
        if *self.busy(){return}
        self.as_mut().remote_stop();
        self.as_mut().set_direct_open_failure(q(""));
        self.start(move|cancel,_|{
            let cache=rockdock::itl::direct_cache_home()?;
            let result=match rockdock::itl::direct_index_diagnostic(&source,&cache,&rules,&cancel){
                Ok(result)=>result,
                Err(e)=>{
                    use rockdock::itl::DirectOpenError::*;
                    let report=match e {
                        UnsupportedVersion(version)=>serde_json::json!({"kind":"unsupported_version","version":version,"supported":rockdock::itl::TESTED_HEADER_VERSION}),
                        InvalidHeader(_)=>serde_json::json!({"kind":"invalid_header"}),
                        InvalidStructure(_)=>serde_json::json!({"kind":"invalid_structure","version":rockdock::itl::TESTED_HEADER_VERSION}),
                        Other(reason)=>return Err(reason),
                    };
                    return Ok(Outcome::DirectOpenFailed(report));
                }
            };
            let path=PathBuf::from(result["catalog"].as_str().ok_or("Index ITL introuvable")?);
            Ok(Outcome::OpenDirect(path,crate::localization::Message::formatted(format!("ITL direct · {} · {} · {} chemins associés · aucun média analysé",if result["native_editable"]==true{"copie d’essai éditable"}else{"lecture seule"},if result["cache_hit"]==true{"index réutilisé"}else{"index créé"},result["mapped"]),crate::localization::status_template("ITL direct · %1 · %2 · %3 chemins associés · aucun média analysé"),vec![if result["native_editable"]==true{crate::localization::status_template("copie d’essai éditable").into()}else{crate::localization::status_template("lecture seule").into()},if result["cache_hit"]==true{crate::localization::status_template("index réutilisé").into()}else{crate::localization::status_template("index créé").into()},result["mapped"].to_string()]).localized_terms(&[0,1])))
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
            Ok(Outcome::Open(dest,crate::localization::Message::formatted(format!("ITL expérimental · {mapped} chemins associés · copie source intacte · fidélité non certifiée"),crate::localization::status_template("ITL expérimental · %1 chemins associés · copie source intacte · fidélité non certifiée"),vec![mapped.to_string()])))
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
            if cancel.load(Ordering::Relaxed){return Err(crate::localization::status_template("Import annulé : aucun fichier créé").into())}
            rockdock::catalog::build_catalog_cancellable(&library,&dest,&cancel)?;
            Ok(Outcome::Open(dest,crate::localization::Message::formatted(format!("Catalogue XML importé · {mapped} chemins associés explicitement · source intacte"),crate::localization::status_template("Catalogue XML importé · %1 chemins associés explicitement · source intacte"),vec![mapped.to_string()])))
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
            if cancel.load(Ordering::Relaxed){return Err(crate::localization::status_template("Export annulé").into())}
            rockdock::export::write_xml_new(&lib,&dest)?;
            let warning=if rockdock::catalog::smart_xml_export_count(&lib)>0{
                crate::localization::status_template(" Liste intelligente/Genius : membres enregistrés et données de règles disponibles conservés ; recalcul ou réimportation dans iTunes non validés.")
            }else{""};
            Ok(Outcome::Done(crate::localization::Message::formatted(format!("Liste XML exportée, sources intactes. iTunes peut créer une nouvelle liste de même nom.{warning}"),crate::localization::status_template("Liste XML exportée, sources intactes. iTunes peut créer une nouvelle liste de même nom.%1"),vec![warning.to_string()]).localized_terms(&[0])))
        })
    }
    pub fn export_xml(mut self: Pin<&mut Self>, dest: &QString) {
        let Some(path) = self.rust().path.clone() else {
            self.as_mut()
                .set_local_status(q("Ouvrez un catalogue avant d’exporter."));
            return;
        };
        let dest = local_path(dest);
        self.start(move |cancel, _| {
            let lib = rockdock::catalog::export_library(&path)?;
            if cancel.load(Ordering::Relaxed) {
                return Err(crate::localization::status_template("Export annulé").into());
            }
            rockdock::export::write_xml_new(&lib, &dest)?;
            let smart=rockdock::catalog::smart_xml_export_count(&lib);
            let mut message:crate::localization::Message=crate::localization::status_template("Export XML créé · ce n’est pas un fichier ITL binaire.").into();
            if smart>0{
                message.append(&format!(" · {smart} liste(s) intelligente(s)/Genius : instantané des membres et données de règles disponibles ; recalcul/réimportation iTunes non validés."),crate::localization::status_template(" · %1 liste(s) intelligente(s)/Genius : instantané des membres et données de règles disponibles ; recalcul/réimportation iTunes non validés."),vec![smart.to_string()]);
            }
            Ok(Outcome::Done(message))
        });
    }
    pub fn smoke_ios_db(&self)->QString{q(&std::env::var("ROCKDOCK_QT_TEST_IOS_DB").unwrap_or_default())}
    pub fn smoke_ios_wal(&self)->QString{q(&std::env::var("ROCKDOCK_QT_TEST_IOS_WAL").unwrap_or_default())}
    pub fn preview_ios_route(mut self:Pin<&mut Self>,source:&QString,source_wal:&QString,source_checkpointed:bool,playlist:&QString,target:&QString,target_wal:&QString,target_checkpointed:bool){
        if *self.busy(){return}
        let Some(catalog)=self.rust().path.clone()else{return};
        self.as_mut().set_ios_route_report(q(""));
        let (source,source_wal,playlist,target,target_wal)=(local_path(source),local_path(source_wal),playlist.to_string(),local_path(target),local_path(target_wal));
        self.start(move |_,_| {
            use rockdock::ios_snapshot::SnapshotMode;
            let source_mode=if !source_wal.as_os_str().is_empty(){SnapshotMode::WithWal(&source_wal)}
                else if source_checkpointed{SnapshotMode::ConfirmedCheckpointed}else{return Err("Choisir le WAL source ou confirmer la copie checkpointée".into())};
            let target_mode=if !target_wal.as_os_str().is_empty(){SnapshotMode::WithWal(&target_wal)}
                else if target_checkpointed{SnapshotMode::ConfirmedCheckpointed}else{return Err("Choisir le WAL cible ou confirmer la copie checkpointée".into())};
            Ok(Outcome::IosRouteReport(rockdock::ios_snapshot::preview_two_device_route(&source,source_mode,&playlist,&target,target_mode,&catalog)?))
        })
    }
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
    pub fn review_owned_ios_snapshot(mut self:Pin<&mut Self>,source:&QString,wal:&QString,checkpointed:bool,playlist:&QString,name:&QString){
        if *self.busy()||!*self.native_editable(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let ctx=match native_context(&path){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return}};
        self.as_mut().set_ios_review_report(q(""));
        let (source,wal,playlist,name)=(local_path(source),local_path(wal),playlist.to_string(),name.to_string());
        self.start(move |_,_|{
            let mode=if !wal.as_os_str().is_empty(){rockdock::ios_snapshot::SnapshotMode::WithWal(&wal)}
                else if checkpointed{rockdock::ios_snapshot::SnapshotMode::ConfirmedCheckpointed}else{return Err("Choisir copie WAL ou confirmer base checkpointée".into())};
            Ok(Outcome::IosReviewReport(rockdock::ios_snapshot::review_owned_itl_playlist(&source,mode,&playlist,&ctx.source,&ctx.sha,&name)?))
        })
    }
    pub fn import_reviewed_owned_ios(mut self:Pin<&mut Self>,source:&QString,wal:&QString,checkpointed:bool,playlist:&QString,token:&QString,name:&QString,confirmed:bool){
        if *self.busy()||!*self.native_editable(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let ctx=match native_context(&path){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return}};
        let (source,wal,playlist,token,name)=(local_path(source),local_path(wal),playlist.to_string(),token.to_string(),name.to_string());
        self.start(move |cancel,_|{
            let mode=if !wal.as_os_str().is_empty(){rockdock::ios_snapshot::SnapshotMode::WithWal(&wal)}
                else if checkpointed{rockdock::ios_snapshot::SnapshotMode::ConfirmedCheckpointed}else{return Err("Choisir copie WAL ou confirmer base checkpointée".into())};
            let report=rockdock::ios_snapshot::import_reviewed_owned_itl_playlist(&source,mode,&playlist,&ctx.source,&ctx.sha,&name,&token,confirmed,&cancel)?;
            let pid=report["playlist_pid"].as_str().map(str::to_owned);
            // Commit already happened; refresh read-only derived index even if
            // cancellation followed the actual native transaction.
            let cache=rockdock::itl::direct_cache_home()?;
            let result=rockdock::itl::direct_index(&ctx.source,&cache,&ctx.rules,&AtomicBool::new(false))
                .map_err(|e|format!("ITL enregistré et sauvegarde conservée; rouvrez la bibliothèque pour reconstruire l’index : {e}"))?;
            let path=PathBuf::from(result["catalog"].as_str().ok_or("Index ITL introuvable après import")?);
            Ok(Outcome::NativeEdited(path,crate::localization::status_template("Liste Music importée dans la copie ITL · révision précédente sauvegardée · aucun appareil ni média modifié").into(),pid))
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
        if *self.native_editable(){
            let Ok(ord)=usize::try_from(ordinal)else{return};let ids:Vec<String>=match serde_json::from_str(&ids.to_string()){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e.to_string()));return}};
            self.submit_native_playlist_action(ord,rockdock::catalog::PlaylistEdit::AppendMany(ids),true);return
        }

        if *self.direct_readonly(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let Ok(id)=usize::try_from(ordinal)else{return};
        let result=(||{let ids=serde_json::from_str::<Vec<String>>(&ids.to_string()).map_err(|e|e.to_string())?;
            let count=ids.len();rockdock::catalog::edit_playlist(&path,id,rockdock::catalog::PlaylistEdit::AppendMany(ids))?;Ok::<usize,String>(count)})();
        match result{
            Ok(n)=>{self.as_mut().update_playlist_ui(id,false);self.as_mut().set_format_status(q(&format!("{n} morceau(x) ajouté(s), sans recopier les fichiers")),crate::localization::status_template("%1 morceau(x) ajouté(s), sans recopier les fichiers"),&[n.to_string()])}
            Err(e)=>self.as_mut().set_local_status(q(&e))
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
        if r.thumb_cache.contains_key(&id){r.thumb_order.retain(|old|old!=&id);r.thumb_order.push_back(id);return}
        if r.thumb_waiting.contains(&id)||r.thumb_waiting.len()>=96{return}
        // Direct callers (now playing, playlist rows, Info) retain a bounded
        // independent request queue. Only the scrolling batch is replaceable.
        ensure_thumbnail_worker(r,path);
        let mut queue=r.thumb_queue.as_ref().unwrap().lock().unwrap();
        if queue.iter().filter(|(_,batch)|!*batch).count()>=32{return}
        queue.push_back((id.clone(),false));r.thumb_waiting.insert(id);drop(queue);
        let _=r.thumb_tx.as_ref().unwrap().try_send(());self.as_mut().set_thumbs_pending(true)
    }
    pub fn prioritize_album_thumbnails(self:Pin<&mut Self>,ids:&QString){
        let Ok(ids)=serde_json::from_str::<Vec<String>>(&ids.to_string())else{return};
        self.prioritize_thumbnail_keys(ids.into_iter().filter(|s|!s.is_empty()).map(|id|format!("album:{id}")).collect())
    }
    pub fn prioritize_track_thumbnails(self:Pin<&mut Self>,ids:&QString){
        let Ok(ids)=serde_json::from_str::<Vec<String>>(&ids.to_string())else{return};
        self.prioritize_thumbnail_keys(ids)
    }
    fn prioritize_thumbnail_keys(mut self:Pin<&mut Self>,ids:Vec<String>){
        let Some(path)=self.rust().path.clone()else{return};
        if ids.len()>192||ids.iter().any(|id|id.len()>128||id.chars().any(char::is_control)){return}
        let r=self.as_mut().rust_mut().get_mut();
        if ids.is_empty()&&r.thumb_queue.is_none(){return}
        r.thumb_cache_limit=(ids.len()+32).clamp(128,256);
        ensure_thumbnail_worker(r,path);
        let mut queue=r.thumb_queue.as_ref().unwrap().lock().unwrap();
        // Remove queued obsolete scrolling work. Any one already decoding (or
        // completed but awaiting poll) is allowed to finish. Keep direct jobs.
        let mut direct=std::collections::VecDeque::new();
        while let Some((id,batch))=queue.pop_front(){if batch{r.thumb_waiting.remove(&id);}else{direct.push_back((id,false));}}
        for id in ids{
            if id.is_empty(){continue}
            if r.thumb_cache.contains_key(&id){r.thumb_order.retain(|old|old!=&id);r.thumb_order.push_back(id);continue}
            if r.thumb_waiting.contains(&id){
                if let Some(i)=direct.iter().position(|(key,_)|key==&id){direct.remove(i);queue.push_back((id,true));}
                continue
            }
            if r.thumb_waiting.len()>=96{break}
            r.thumb_waiting.insert(id.clone());queue.push_back((id,true));
        }
        queue.append(&mut direct);drop(queue);
        let pending=!r.thumb_waiting.is_empty();let _=r.thumb_tx.as_ref().unwrap().try_send(());self.as_mut().set_thumbs_pending(pending)
    }
    pub fn poll_thumbnails(mut self:Pin<&mut Self>){
        let mut changed=false;let r=self.as_mut().rust_mut().get_mut();
        if let Some(rx)=&r.thumb_rx{
            while let Ok((id,thumbnail))=rx.try_recv(){
                r.thumb_waiting.remove(&id);r.thumb_order.push_back(id.clone());r.thumb_cache.insert(id,thumbnail);changed=true;
                while r.thumb_order.len()>r.thumb_cache_limit.max(128){if let Some(old)=r.thumb_order.pop_front(){r.thumb_cache.remove(&old);}}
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
            Err(e)=>self.as_mut().set_local_status(q(&e.to_string()))
        }
    }
    pub fn column_groups(mut self:Pin<&mut Self>,dimension:&QString,filters:&QString,offset:i32)->QString{
        let Some(path)=self.rust().path.clone()else{return q("{}")};
        if offset<0{return q("{}")}
        let result=(||{let f=serde_json::from_str(&filters.to_string()).map_err(|e|e.to_string())?;
            let r=self.rust();
            let scope=if r.ordinal.is_some(){None}else{r.facet_filter.as_ref().and_then(|(kind,key,_)|{
                if kind=="media"&&rockdock::media_categories::is_view_category(key){Some(key.as_str())}
                else if matches!(kind.as_str(),"music-artists"|"music-albums"|"music-genres"|"music-composers"){Some("music")}
                else{None}
            })};
            rockdock::catalog::column_groups_scoped(&path,&dimension.to_string(),&f,100,offset as usize,&r.query,scope)})();
        match result{Ok(v)=>q(&v.to_string()),Err(e)=>{self.as_mut().set_local_status(q(&e));q("{}")}}
    }
    pub fn sync_facets(mut self:Pin<&mut Self>,kind:&QString,query:&QString,offset:i32)->QString{
        let Some(path)=self.rust().path.clone()else{return q("{}")};
        if offset<0{return q("{}")}
        match rockdock::catalog::facets(&path,&kind.to_string(),100,offset as usize,&query.to_string()){
            Ok(v)=>q(&v.to_string()),Err(e)=>{self.as_mut().set_local_status(q(&e));q("{}")}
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
    pub fn inspect_local_audio(mut self:Pin<&mut Self>,id:&QString){
        if *self.busy(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let id=id.to_string();
        self.as_mut().set_local_audio_details(q(""));
        self.start(move |cancel,_|{
            let report=match rockdock::local_audio_details::inspect_track(&path,&id,&cancel){
                Ok(report)=>report,
                Err(e)=>serde_json::json!({"track_id":id,"error":e}),
            };
            Ok(Outcome::LocalAudioInspected(path,report))
        })
    }
    pub fn tag_preview(mut self:Pin<&mut Self>,id:&QString)->QString{
        let Some(path)=self.rust().path.clone()else{return q("{}")};
        match rockdock::tags::preview(&path,&id.to_string()){
            Ok(data)=>q(&data.to_string()),Err(e)=>{self.as_mut().set_local_status(q(&e));q("{}")}
        }
    }
    pub fn export_tagged_copy(self:Pin<&mut Self>,id:&QString,dest:&QString,cover:bool){
        let Some(path)=self.rust().path.clone()else{return};
        let id=id.to_string();let dest=local_path(dest);
        self.start(move |cancel,_| {
            if cancel.load(Ordering::Relaxed){return Err(crate::localization::status_template("Export annulé").into())}
            let report=rockdock::tags::export_copy_with_art(&path,&id,&dest,cover)?;
            Ok(Outcome::Done(crate::localization::Message::formatted(format!("Nouvelle copie étiquetée vérifiée · données audio et original intacts · {}",report["destination"].as_str().unwrap_or("")),crate::localization::status_template("Nouvelle copie étiquetée vérifiée · données audio et original intacts · %1"),vec![report["destination"].as_str().unwrap_or("").to_string()])))
        })
    }
    pub fn smoke_cover_path(&self)->QString{q(&std::env::var("ROCKDOCK_QT_TEST_COVER").unwrap_or_default())}
    pub fn cover_uri(mut self:Pin<&mut Self>,id:&QString)->QString{
        let Some(path)=self.rust().path.clone()else{return q("")};
        match rockdock::catalog::artwork_data_uri(&path,&id.to_string()){
            Ok(uri)=>q(&uri),Err(e)=>{self.as_mut().set_local_status(q(&e));q("")}
        }
    }
    pub fn file_text_eligible(&self,id:&QString)->bool{
        !*self.direct_readonly()&&self.rust().path.as_ref().is_some_and(|path|rockdock::artwork_write::text_candidate(path,&id.to_string()))
    }
    pub fn discard_file_text_review(mut self:Pin<&mut Self>){
        if *self.busy(){return}
        self.as_mut().set_file_text_review(q(""));self.as_mut().set_file_text_result(q(""));
    }
    fn file_text_error(mut self:Pin<&mut Self>,message:&str){
        self.as_mut().set_file_text_review(q(""));
        self.as_mut().set_file_text_result(q(&serde_json::json!({"error":message}).to_string()));
        self.as_mut().set_local_status(q(message));
    }
    fn file_text_context(&self,id:&QString,expected_catalog:&QString,patch:&QString)->Result<(PathBuf,String,Value),String>{
        if *self.direct_readonly(){return Err("Balises physiques indisponibles pour les bibliothèques ITL.".into())}
        let path=self.rust().path.as_ref().filter(|p|p.as_path()==local_path(expected_catalog).as_path()).ok_or("La bibliothèque a changé; recommencez l’aperçu.")?.clone();
        let id=id.to_string();
        if !rockdock::artwork_write::text_candidate(&path,&id){return Err("Fichier FLAC ou MP3 local ordinaire requis; bibliothèques ITL et copies organisées exclues.".into())}
        let patch=patch.to_string();
        if patch.len()>32*1024{return Err("Sélection de champs trop grande".into())}
        let patch=serde_json::from_str::<Value>(&patch).map_err(|_|"Sélection de champs invalide")?;
        Ok((path,id,patch))
    }
    pub fn preview_file_text(mut self:Pin<&mut Self>,id:&QString,patch:&QString,expected_catalog:&QString){
        if *self.busy(){return}
        self.as_mut().discard_file_text_review();
        let (path,id,patch)=match self.file_text_context(id,expected_catalog,patch){
            Ok(v)=>v,Err(e)=>{self.as_mut().file_text_error(&e);return}
        };
        self.start(move|cancel,_|{
            Ok(match rockdock::artwork_write::reviewed_text_preview_cancellable(&path,&id,&patch,None,&cancel){
                Ok(mut review)=>{review["requested_patch"]=patch;Outcome::FileTextPreview(path,review)},
                Err(e)=>Outcome::FileTextFailed(path,e)
            })
        })
    }
    pub fn apply_file_text(mut self:Pin<&mut Self>,id:&QString,patch:&QString,expected_catalog:&QString,token:&QString,confirmed:bool){
        if *self.busy()||!confirmed{return}
        let (path,id,patch)=match self.file_text_context(id,expected_catalog,patch){
            Ok(v)=>v,Err(e)=>{self.as_mut().file_text_error(&e);return}
        };
        let review:Value=serde_json::from_str(&self.file_text_review().to_string()).unwrap_or_default();
        let token=token.to_string();
        if token.is_empty()||review["token"].as_str()!=Some(token.as_str())||review["track_id"].as_str()!=Some(id.as_str())||
            review["catalog"].as_str().map(Path::new)!=Some(path.as_path())||review["requested_patch"]!=patch{
            self.as_mut().file_text_error("Aperçu périmé; aucune modification physique. Recalculez l’aperçu.");return
        }
        self.as_mut().discard_file_text_review();
        self.start(move|cancel,_|{
            Ok(match rockdock::artwork_write::reviewed_text_apply_cancellable(&path,&id,&patch,None,&token,true,&cancel){
                Ok(report)=>Outcome::FileTextApplied(path,report),Err(e)=>Outcome::FileTextFailed(path,e)
            })
        })
    }
    pub fn discard_file_artwork_review(mut self:Pin<&mut Self>){
        self.as_mut().rust_mut().get_mut().file_artwork_stage=None;
        self.as_mut().set_file_artwork_review(q(""));
    }
    pub fn preview_current_file_artwork(mut self:Pin<&mut Self>,id:&QString){
        if *self.busy()||(*self.direct_readonly()&&!*self.native_editable()){return}
        let Some(path)=self.rust().path.clone()else{return};let id=id.to_string();
        self.as_mut().discard_file_artwork_review();self.as_mut().set_file_artwork_result(q(""));
        self.start(move|cancel,_|{
            if cancel.load(Ordering::Relaxed){return Err("Aperçu annulé; fichier intact".into())}
            let stage=ArtworkStage::create(&path,&id)?;
            let mut report=rockdock::artwork_write::preview(&path,&id,&stage.image,None)?;
            if cancel.load(Ordering::Relaxed){return Err("Aperçu annulé; fichier intact".into())}
            report["catalog_review_path"]=serde_json::json!(path);
            Ok(Outcome::FileArtworkPreview(path,report,Some(stage)))
        })
    }
    pub fn preview_file_artwork(mut self:Pin<&mut Self>,id:&QString,source:&QString){
        if *self.busy()||(*self.direct_readonly()&&!*self.native_editable()){return}
        let Some(path)=self.rust().path.clone()else{return};
        let id=id.to_string();let image=local_path(source);
        self.as_mut().discard_file_artwork_review();self.as_mut().set_file_artwork_result(q(""));
        self.start(move|cancel,_|{
            if cancel.load(Ordering::Relaxed){return Err("Aperçu annulé; fichier intact".into())}
            let mut report=rockdock::artwork_write::preview(&path,&id,&image,None)?;
            if cancel.load(Ordering::Relaxed){return Err("Aperçu annulé; fichier intact".into())}
            report["catalog_review_path"]=serde_json::json!(path);
            Ok(Outcome::FileArtworkPreview(path,report,None))
        })
    }
    pub fn apply_file_artwork(mut self:Pin<&mut Self>,id:&QString,source:&QString,token:&QString,confirmed:bool){
        if !confirmed||*self.busy()||(*self.direct_readonly()&&!*self.native_editable()){return}
        let Some(path)=self.rust().path.clone()else{return};
        let id=id.to_string();let image=local_path(source);let token=token.to_string();
        let review:Value=serde_json::from_str(&self.file_artwork_review().to_string()).unwrap_or_default();
        if review["catalog_review_path"].as_str().map(Path::new)!=Some(path.as_path())||review["track_id"].as_str()!=Some(id.as_str())||review["token"].as_str()!=Some(token.as_str())||review["new_cover"]["path"].as_str().map(Path::new)!=Some(image.as_path()){
            self.as_mut().set_local_status(q("Aperçu périmé; aucun fichier modifié."));return
        }
        let stage=self.as_mut().rust_mut().get_mut().file_artwork_stage.take();
        self.as_mut().set_file_artwork_review(q(""));self.as_mut().set_file_artwork_result(q(""));
        self.start(move|cancel,_|{
            let _stage=stage;
            if cancel.load(Ordering::Relaxed){return Err("Modification annulée; fichier intact".into())}
            // Once the final atomic exchange begins, finish and verify it
            // even if Cancel is pressed. Never report a completed edit as cancelled.
            let report=rockdock::artwork_write::apply_cancellable(&path,&id,&image,None,&token,true,&cancel)?;
            Ok(Outcome::FileArtworkApplied(path,report))
        })
    }
    fn reset_thumbnails(mut self:Pin<&mut Self>){
        let r=self.as_mut().rust_mut().get_mut();
        r.thumb_tx=None;r.thumb_queue=None;r.thumb_rx=None;r.thumb_waiting.clear();r.thumb_cache.clear();r.thumb_order.clear();
        let epoch=self.thumb_epoch().wrapping_add(1);
        self.as_mut().set_album_thumbs(q("{}"));self.as_mut().set_thumbs_pending(false);self.as_mut().set_thumb_epoch(epoch);
    }
    pub fn set_cover(mut self:Pin<&mut Self>,id:&QString,source:&QString)->bool{
        if *self.busy()||(*self.direct_readonly()&&!*self.native_editable()){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        match rockdock::catalog::set_artwork(&path,&id.to_string(),&local_path(source)){
            Ok(())=>{self.as_mut().reset_thumbnails();self.as_mut().set_local_status(q("Pochette locale ajoutée. Médias intacts."));true},
            Err(e)=>{self.as_mut().set_local_status(q(&e));false}
        }
    }
    pub fn restore_cover_default(mut self:Pin<&mut Self>,id:&QString)->bool{
        if *self.busy()||(*self.direct_readonly()&&!*self.native_editable()){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        match rockdock::catalog::restore_artwork_default(&path,&id.to_string()){
            Ok(())=>{self.as_mut().reset_thumbnails();self.as_mut().set_local_status(q("Pochette d’origine ou de dossier rétablie. Fichiers intacts."));true},
            Err(e)=>{self.as_mut().set_local_status(q(&e));false}
        }
    }
    pub fn refresh_artwork(mut self:Pin<&mut Self>){self.as_mut().reset_thumbnails();self.as_mut().set_local_status(q("Pochettes locales visibles actualisées, sans scan complet."));}
    pub fn remove_cover(mut self:Pin<&mut Self>,id:&QString)->bool{
        if *self.busy()||(*self.direct_readonly()&&!*self.native_editable()){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        match rockdock::catalog::remove_artwork(&path,&id.to_string()){
            Ok(())=>{self.as_mut().reset_thumbnails();self.as_mut().set_local_status(q("Pochette masquée dans Wapititune. Média intact."));true},
            Err(e)=>{self.as_mut().set_local_status(q(&e));false}
        }
    }
    pub fn export_cover(mut self:Pin<&mut Self>,id:&QString,dest:&QString)->bool{
        let Some(path)=self.rust().path.clone()else{return false};
        match rockdock::catalog::export_artwork(&path,&id.to_string(),&local_path(dest)){
            Ok(())=>{self.as_mut().set_local_status(q("Pochette exportée sans écrasement."));true},
            Err(e)=>{self.as_mut().set_local_status(q(&e));false}
        }
    }
    pub fn track_info(mut self: Pin<&mut Self>,id:&QString)->QString{
        let Some(path)=self.rust().path.clone() else{return q("{}")};
        match rockdock::catalog::track_metadata(&path,&id.to_string()) {
            Ok(raw)=>q(&raw.to_string()),
            Err(e)=>{self.as_mut().set_local_status(q(&e));q("{}")}
        }
    }
    pub fn metadata_summary(mut self:Pin<&mut Self>,ids:&QString)->QString{
        let Some(path)=self.rust().path.clone()else{return q("{}")};
        let r=(||{let ids:Vec<String>=serde_json::from_str(&ids.to_string()).map_err(|e|e.to_string())?;rockdock::catalog::metadata_batch_summary(&path,&ids)})();
        match r{Ok(v)=>q(&v.to_string()),Err(e)=>{self.as_mut().set_local_status(q(&e));q("{}")}}
    }
    pub fn undo_track_batch(mut self:Pin<&mut Self>,ids:&QString)->bool{
        if *self.direct_readonly(){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        let r=(||{let ids:Vec<String>=serde_json::from_str(&ids.to_string()).map_err(|e|e.to_string())?;rockdock::catalog::undo_track_metadata_batch(&path,&ids)})();
        match r{Ok(n)=>{self.as_mut().request_playlist_summary();self.as_mut().refresh();self.as_mut().set_format_status(q(&format!("Modification groupée annulée : {n} morceau(x).")),crate::localization::status_template("Modification groupée annulée : %1 morceau(x)."),&[n.to_string()]);true},Err(e)=>{self.as_mut().set_local_status(q(&e));false}}
    }
    pub fn edit_track_info(mut self: Pin<&mut Self>,ids:&QString,patch:&QString)->bool{
        if *self.native_editable(){
            let r=(||{let ids=serde_json::from_str::<Vec<String>>(&ids.to_string()).map_err(|e|e.to_string())?;let patch:Value=serde_json::from_str(&patch.to_string()).map_err(|e|e.to_string())?;
                Ok::<_,String>(rockdock::itl_constructor::NativeEdit::TrackMetadata{ids:native_track_ids(ids)?,patch})})();
            return match r{Ok(edit)=>self.submit_native(edit,false),Err(e)=>{self.as_mut().set_local_status(q(&e));false}}
        }

        if *self.direct_readonly(){self.as_mut().set_local_status(q("ITL direct : consultation en lecture seule."));return false}
        let Some(path)=self.rust().path.clone() else{return false};
        let r=(||{
            let ids:Vec<String>=serde_json::from_str(&ids.to_string()).map_err(|e|e.to_string())?;
            let patch:Value=serde_json::from_str(&patch.to_string()).map_err(|e|e.to_string())?;
            rockdock::catalog::edit_track_metadata(&path,&ids,&patch)
        })();
        match r{
            Ok(n)=>{self.as_mut().request_playlist_summary();self.as_mut().refresh();self.as_mut().set_format_status(q(&format!("{n} morceau(x) modifié(s) dans la bibliothèque. Fichiers audio intacts.")),crate::localization::status_template("%1 morceau(x) modifié(s) dans la bibliothèque. Fichiers audio intacts."),&[n.to_string()]);true}
            Err(e)=>{self.as_mut().set_local_status(q(&e));false}
        }
    }
    pub fn undo_track_info(mut self: Pin<&mut Self>,id:&QString)->bool{
        if *self.direct_readonly(){return false}
        let Some(path)=self.rust().path.clone() else{return false};
        match rockdock::catalog::undo_track_metadata(&path,&id.to_string()){
            Ok(())=>{self.as_mut().request_playlist_summary();self.as_mut().refresh();self.as_mut().set_local_status(q("Dernière modification locale annulée."));true}
            Err(e)=>{self.as_mut().set_local_status(q(&e));false}
        }
    }
    pub fn run_lab(self:Pin<&mut Self>){
        self.run_lab_profile(&q("ipod-touch"),4096,&q("staging"))
    }
    pub fn run_lab_profile(mut self:Pin<&mut Self>,target:&QString,capacity:i32,fault:&QString){
        if *self.busy(){return}
        let target=target.to_string();let fault=fault.to_string();
        let Ok(capacity)=u64::try_from(capacity)else{self.as_mut().set_local_status(q("Capacité fictive invalide."));return};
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
                    else if self.rust().ordinal==Some(edited){self.as_mut().select_playlist(-1,&q("Tous les médias"))}
                    else{self.as_mut().refresh()}
                }else{if self.rust().ordinal==Some(edited){self.as_mut().request_playlist_summary()}self.as_mut().refresh()}
            },
            Err(e)=>self.as_mut().set_local_status(q(&e))
        }
    }
    pub fn save_smart_playlist(mut self:Pin<&mut Self>,ordinal:i32,name:&QString,parent:&QString,rules:&QString)->bool{
        if *self.direct_readonly(){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        let parsed=match serde_json::from_str::<rockdock::catalog::SmartRules>(&rules.to_string()){
            Ok(v)=>v,Err(e)=>{self.as_mut().set_format_status(q(&format!("Règles invalides : {e}")),crate::localization::status_template("Règles invalides : %1"),&[e.to_string()]);return false}
        };
        let result=if ordinal<0{
            rockdock::catalog::create_local_smart_playlist(&path,&name.to_string(),&parent.to_string(),parsed)
        }else{
            let id=ordinal as usize;
            rockdock::catalog::edit_playlist(&path,id,rockdock::catalog::PlaylistEdit::UpdateSmartRules(parsed)).map(|_|id)
        };
        match result{
            Ok(id)=>{self.as_mut().update_playlist_ui(id,true);self.as_mut().set_local_status(q("Liste intelligente locale recalculée."));true},
            Err(e)=>{self.as_mut().set_local_status(q(&e));false}
        }
    }
    pub fn preview_native_static_smart(mut self:Pin<&mut Self>,name:&QString,field:&QString,value:&QString)->bool{
        if *self.busy()||!*self.native_editable(){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        let ctx=match native_context(&path){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return false}};
        self.as_mut().set_native_static_review(q(""));
        let rule=match static_smart_ui_rule(field,value){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return false}};let name=name.to_string();
        self.start(move|cancel,_|{
            if cancel.load(Ordering::Relaxed){return Err("Aperçu annulé".into())}
            Ok(Outcome::NativeStaticSmartReview(rockdock::itl_constructor::preview_native_static_smart(&ctx.source,&ctx.sha,&name,&rule)?))
        });true
    }
    pub fn apply_native_static_smart(mut self:Pin<&mut Self>,name:&QString,field:&QString,value:&QString,token:&QString,confirmed:bool)->bool{
        if *self.busy()||!*self.native_editable()||!confirmed{return false}
        let Some(path)=self.rust().path.clone()else{return false};
        let ctx=match native_context(&path){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return false}};
        let rule=match static_smart_ui_rule(field,value){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return false}};
        let (name,token)=(name.to_string(),token.to_string());self.as_mut().set_native_static_review(q(""));
        self.start(move|cancel,_|{
            let report=rockdock::itl_constructor::apply_reviewed_native_static_smart(&ctx.source,&ctx.sha,&name,rule,&token,true,&cancel)?;
            let pid=report["playlist_pid"].as_str().map(str::to_owned);
            let index=rockdock::itl::direct_index(&ctx.source,&rockdock::itl::direct_cache_home()?,&ctx.rules,&AtomicBool::new(false))
                .map_err(|e|format!("Liste figée enregistrée et sauvegarde conservée; rouvrez l’ITL pour reconstruire l’index: {e}"))?;
            let path=PathBuf::from(index["catalog"].as_str().ok_or("Index ITL introuvable après modification")?);
            Ok(Outcome::NativeEdited(path,format!("Liste intelligente figée · {} morceau(x) · ne s’actualise pas automatiquement · sauvegarde ITL conservée",report["member_count"]),pid))
        });true
    }
    pub fn create_playlist_folder(mut self:Pin<&mut Self>,name:&QString,parent:&QString){
        if *self.native_editable(){
            let parent=parent.to_string();
            self.submit_native(rockdock::itl_constructor::NativeEdit::CreatePlaylistFolder{name:name.to_string(),parent:(!parent.is_empty()).then_some(parent)},false);return
        }
        if *self.direct_readonly(){return}
        let Some(path)=self.rust().path.clone()else{return};
        match rockdock::catalog::create_local_folder(&path,&name.to_string(),&parent.to_string()){
            Ok(id)=>{self.as_mut().update_playlist_ui(id,false);self.as_mut().set_local_status(q("Dossier local créé, aucun média déplacé."))},
            Err(e)=>self.as_mut().set_local_status(q(&e))
        }
    }
    pub fn create_playlist_in_folder(mut self:Pin<&mut Self>,name:&QString,parent:&QString){
        if *self.direct_readonly(){return}
        let Some(path)=self.rust().path.clone()else{return};
        match rockdock::catalog::create_local_playlist_in_folder(&path,&name.to_string(),&parent.to_string(),&[]){
            Ok(id)=>{self.as_mut().update_playlist_ui(id,true);self.as_mut().set_local_status(q("Liste locale créée dans le dossier."))},
            Err(e)=>self.as_mut().set_local_status(q(&e))
        }
    }
    // Native parent edits must bind the persistent ID rather than sidebar ordinal:
    // offsets can change during hierarchy preorder. The source hash/marker and
    // native transaction independently reject stale/external/unsupported graphs.
    pub fn organize_native_playlist(mut self:Pin<&mut Self>,pid:&QString,previous_parent:&QString,previous_name:&QString,action:&QString,value:&QString){
        if *self.busy()||!*self.native_editable(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let ctx=match native_context(&path){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return}};
        let (pid,old,name,action,value)=(pid.to_string(),previous_parent.to_string(),previous_name.to_string(),action.to_string(),value.to_string());
        self.start(move|cancel,_|{
            use rockdock::itl_constructor::NativeEdit as N;
            let lists=rockdock::catalog::playlists(&path)?;
            let rows=lists.as_array().ok_or("Listes indisponibles")?;
            let matching=rows.iter().filter(|r|r["persistent_id"].as_str()==Some(pid.as_str())).collect::<Vec<_>>();
            if pid.is_empty()||matching.len()!=1{return Err("Identité de liste ambiguë".into())}
            let row=matching[0];
            if row["system"]==true||row["visible"]==false||row["local"]==true||!(row["folder"]==true||row["editable"]==true)||row["parent_id"].as_str()!=Some(old.as_str())||row["name"].as_str()!=Some(name.as_str()){return Err("Liste protégée ou modifiée; rechargez la bibliothèque".into())}
            let edit=match action.as_str(){
                "rename"=>N::RenamePlaylist{pid,name:value},
                "move"=>N::MovePlaylist{pid,expected_parent:(!old.is_empty()).then_some(old),parent:(!value.is_empty()).then_some(value)},
                _=>return Err("Action de dossier ITL non autorisée".into())
            };
            native_apply(ctx,edit,row["folder"]!=true,&cancel)
        });
    }
    pub fn edit_playlist_entry(mut self:Pin<&mut Self>,ordinal:i32,action:&QString,value:&QString){
        if *self.native_editable(){let Ok(ord)=usize::try_from(ordinal)else{return};let edit=match action.to_string().as_str(){"rename"=>rockdock::catalog::PlaylistEdit::Rename(value.to_string()),"delete"=>rockdock::catalog::PlaylistEdit::Delete,_=>{self.as_mut().set_local_status(q("Action ITL non disponible."));return}};self.submit_native_playlist_action(ord,edit,true);return}

        if *self.direct_readonly(){return}
        let Some(path)=self.rust().path.clone()else{return};
        let Ok(id)=usize::try_from(ordinal)else{return};
        let (edit,message)=match action.to_string().as_str(){
            "rename"=>(rockdock::catalog::PlaylistEdit::Rename(value.to_string()),"Nom modifié localement."),
            "move"=>(rockdock::catalog::PlaylistEdit::MoveInto(value.to_string()),"Liste ou dossier réorganisé localement, fichiers intacts."),
            "delete"=>(rockdock::catalog::PlaylistEdit::Delete,"Entrée retirée du catalogue local; fichiers intacts."),
            _=>{self.as_mut().set_local_status(q("Action de liste inconnue."));return}
        };
        let select=self.rust().ordinal==Some(id);
        match rockdock::catalog::edit_playlist(&path,id,edit){
            Ok(())=>{self.as_mut().update_playlist_ui(id,select);self.as_mut().set_local_status(q(message))},
            Err(e)=>self.as_mut().set_local_status(q(&e))
        }
    }
    pub fn display_local_path(&self,path:&QString)->QString{
        q(&local_path(path).to_string_lossy())
    }
    pub fn ui_languages(&self)->QString{qobject::ui_languages_json()}
    pub fn ui_language_preference(&self)->QString{qobject::ui_language_preference()}
    pub fn save_ui_language_preference(&self,language:QString)->bool{qobject::save_ui_language_preference(&language)}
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
    pub fn smoke_native_metadata_fixture(&self)->bool{
        self.rust().path.as_ref().is_some_and(|p|valid_native_metadata_smoke(p))
    }
    // Test-only explicit request to load a synthetic fixture, never a
    // production startup action. Same marker/temp/catalog guard as CD tests.
    pub fn smoke_mpris_load_requested(&self)->bool{
        let Some(target)=crate::smoke_device_fixture::target("mpris-smoke","mpris-target")else{return false};
        let Some(catalog)=self.rust().path.as_ref()else{return false};
        if !crate::smoke_device_fixture::catalog_matches(&target,catalog){return false}
        let request=target.join("load-request");
        let Ok(meta)=std::fs::symlink_metadata(&request)else{return false};
        if !meta.is_file()||meta.file_type().is_symlink()||meta.len()>64{return false}
        std::fs::read_to_string(request).ok().as_deref()==Some("Load synthetic track\n")
    }
    pub fn smoke_recommendation_seed(&self)->QString{
        if self.smoke_capture().to_string().is_empty(){q("")}else{q(&std::env::var("ROCKDOCK_QT_RECOMMEND_SEED").unwrap_or_default())}
    }
    pub fn generate_recommendation_playlist(mut self:Pin<&mut Self>,seed:&QString){
        if *self.native_editable(){
            let Some(path)=self.rust().path.clone()else{return};let ctx=match native_context(&path){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return}};let seed=seed.to_string();
            self.start(move|cancel,_|{
                let report=rockdock::recommendations::preview(&path,&seed,false,&cancel)?;
                if report.items.len()<2{return Err("Aucun autre morceau similaire local".into())}
                let name=report.seed_title.chars().filter(|c|!c.is_control()).take(120).collect::<String>();
                let members=native_track_ids(rockdock::recommendations::reviewed_ids(&path,&report)?)?;
                native_apply(ctx,rockdock::itl_constructor::NativeEdit::CreatePlaylist{name,members},true,&cancel)
            });return
        }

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
        let confirmed=if online{
            let Some((reviewed_path,reviewed))=self.rust().reviewed_recommendation.as_ref()else{return};
            if reviewed_path!=&path||reviewed.seed_id!=seed{return}
            let Some(id)=reviewed.seed_mbid.clone()else{return};Some(id)
        }else{None};
        self.as_mut().rust_mut().get_mut().reviewed_recommendation=None;
        self.as_mut().set_recommendation_report(q(""));
        self.as_mut().set_recording_candidates(q(""));
        let mock_mode=self.smoke_capture_mode().to_string()=="native-recommendation-mock";
        let mock=mock_mode&&valid_native_metadata_smoke(&path);
        if mock_mode&&!mock{self.as_mut().set_local_status(q("Fixture native de recommandations invalide"));return}
        self.as_mut().start(move |cancel,_|{
            let report=if let Some(id)=confirmed{
                if mock{
                    if id!="11111111-1111-1111-1111-111111111111"{return Err("Fixture seed not confirmed".into())}
                    let body=serde_json::json!([{"reference_mbid":id,"recording_mbid":"33333333-3333-3333-3333-333333333333","score":20},{"reference_mbid":id,"recording_mbid":"22222222-2222-2222-2222-222222222222","score":10}]);
                    rockdock::recommendations::preview_confirmed_response(&path,&seed,&id,body.to_string().as_bytes(),&cancel)?
                }else{rockdock::recommendations::preview_confirmed_seed(&path,&seed,&id,&cancel)?}
            }else{rockdock::recommendations::preview(&path,&seed,false,&cancel)?};
            Ok(Outcome::RecommendationReport(path,report))
        });
    }
    pub fn create_recommendation_playlist(mut self:Pin<&mut Self>,name:&QString)->bool{
        if *self.native_editable(){
            if *self.busy(){return false}
            let Some((path,report))=self.rust().reviewed_recommendation.clone()else{return false};
            if self.rust().path.as_ref()!=Some(&path)||report.items.len()<2{return false}
            let ctx=match native_context(&path){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return false}};
            let name=name.to_string();
            self.as_mut().rust_mut().get_mut().reviewed_recommendation=None;self.as_mut().set_recommendation_report(q(""));
            self.start(move|cancel,_|{
                let members=native_track_ids(rockdock::recommendations::reviewed_ids(&path,&report)?)?;
                native_apply(ctx,rockdock::itl_constructor::NativeEdit::CreatePlaylist{name,members},true,&cancel)
            });return true
        }

        if *self.direct_readonly(){return false}
        if *self.busy(){return false}
        let Some((path,report))=self.rust().reviewed_recommendation.clone()else{return false};
        if self.rust().path.as_ref()!=Some(&path){self.as_mut().set_local_status(q("Bibliothèque différente de l’aperçu."));return false}
        match rockdock::recommendations::create_playlist(&path,&report,&name.to_string()){
            Ok(id)=>{
                self.as_mut().rust_mut().get_mut().reviewed_recommendation=None;
                self.as_mut().set_recommendation_report(q(""));
                self.as_mut().update_playlist_ui(id,true);
                self.as_mut().set_local_status(q("Liste de recommandations locale créée · aucun fichier modifié."));true
            }
            Err(e)=>{self.as_mut().set_local_status(q(&e));false}
        }
    }
    pub fn search_metadata_candidates(mut self:Pin<&mut Self>,id:&QString,fields:&QString){
        if *self.busy()||(*self.direct_readonly()&&!*self.native_editable()){return}
        let Some(path)=self.rust().path.clone()else{return};let id=id.to_string();
        if rockdock::catalog::track_metadata(&path,&id).is_err(){return}
        let Ok(fields)=serde_json::from_str::<Vec<String>>(&fields.to_string())else{return};
        if fields.len()!=3{return}
        self.as_mut().set_metadata_candidates(q(""));
        let smoke=self.smoke_capture_mode().to_string()=="metadata-release-picker";
        let fixture=crate::smoke_device_fixture::target("metadata-release-picker","metadata-target").is_some_and(|p|crate::smoke_device_fixture::catalog_matches(&p,&path));
        self.start(move |cancel,_|{
            let result=if smoke{
                if !fixture{return Err("Invalid isolated metadata test fixture".into())}
                let body=serde_json::json!({"recordings":[{"id":"11111111-1111-1111-1111-111111111111","title":"Fictional recording","artist-credit":[{"name":"Fictional artist"}],"length":3000,"releases":[{"id":"22222222-2222-2222-2222-222222222222","title":"First edition","date":"1978","country":"CA","media-count":1,"media":[{"format":"CD","position":1,"track-count":8,"track":[{"position":2,"title":"Fictional recording"}]}]},{"id":"33333333-3333-3333-3333-333333333333","title":"Remaster edition","date":"2001","country":"US","media":[{"format":"CD","position":1,"track-count":10,"track":[{"position":4,"title":"Fictional recording"}]}]}]}]});
                rockdock::musicbrainz::parse(body.to_string().as_bytes())?
            }else{rockdock::musicbrainz::search_fields(&fields[0],&fields[1],&fields[2],&cancel)?};
            Ok(Outcome::MetadataCandidates(path,id,result))
        })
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
        if *self.native_editable(){
            if *self.busy(){return false}
            let Some(path)=self.rust().path.clone()else{return false};
            match rockdock::native_recording_ids::associate(&path,&seed.to_string(),&mbid.to_string()){
                Ok(())=>{self.as_mut().set_local_status(q("Identifiant associé à cette piste dans le registre privé Wapititune; ITL et média intacts."));return true}
                Err(e)=>{self.as_mut().set_local_status(q(&e));return false}
            }
        }
        if *self.direct_readonly(){return false}
        if *self.busy(){return false}
        let Some(path)=self.rust().path.clone()else{return false};
        let Some(mbid)=rockdock::recommendations::mbid(&mbid.to_string())else{
            self.as_mut().set_local_status(q("Identifiant MusicBrainz invalide."));return false;
        };
        match rockdock::catalog::edit_track_metadata(&path,&[seed.to_string()],&serde_json::json!({"MusicBrainz Recording ID":mbid})){
            Ok(_)=>{self.as_mut().set_local_status(q("Identifiant enregistré dans le catalogue uniquement."));true}
            Err(e)=>{self.as_mut().set_local_status(q(&e));false}
        }
    }
    pub fn ai_help_smoke_allowed(&self)->bool{
        let Some(target)=crate::smoke_device_fixture::target("ai-help","ai-target").or_else(||crate::smoke_device_fixture::target("ai-help-bridge","ai-target")).or_else(||crate::smoke_device_fixture::target("ai-catalog-bridge","ai-target")).or_else(||crate::smoke_device_fixture::target("siwc-browser","ai-target")).or_else(||crate::smoke_device_fixture::target("remote-assistant","ai-target"))else{return false};
        let Some(root)=target.parent()else{return false};
        let Some(path)=self.rust().path.as_ref()else{return false};
        if self.smoke_capture_mode().to_string()=="ai-catalog-bridge"&&path==&root.join("catalog.sqlite"){
            let Ok(page)=rockdock::catalog::page(path,1,0,"")else{return false};
            return page["library_count"].as_u64()==Some(40000)&&rockdock::catalog::track_metadata(path,"1").is_ok_and(|r|r["Name"]=="Synthetic catalogue item 00001"&&r["Artist"]=="Étoile Fiction")&&
                rockdock::catalog::track_metadata(path,"40000").is_ok_and(|r|r["Name"]=="Synthetic catalogue item 40000");
        }
        let Ok(meta)=rockdock::catalog::library_metadata(path)else{return false};
        let source=meta["Wapititune Direct ITL Source"].as_str().map(PathBuf::from);
        if source.as_ref()!=Some(&target.join("owned.itl"))&&source.as_ref()!=Some(&target.join("historical.itl")){return false}
        let Ok(page)=rockdock::catalog::page(path,4,0,"")else{return false};
        let Some(rows)=page["rows"].as_array().filter(|v|v.len()==3)else{return false};
        let mut paths=std::collections::BTreeSet::new();
        for row in rows{
            let Some(id)=row["track_id"].as_str()else{return false};
            let Ok(raw)=rockdock::catalog::track_metadata(path,id)else{return false};
            let Some(uri)=raw["Location"].as_str()else{return false};
            let Ok(p)=rockdock::catalog::decode_local_file_uri(uri)else{return false};
            paths.insert(p);
        }
        paths==["a.wav","b.wav","c.wav"].iter().map(|name|root.join("source").join(name)).collect()
    }
    pub fn remote_enable(self:Pin<&mut Self>,confirmed:bool)->QString{self.remote_enable_mode(confirmed,false)}
    pub fn remote_enable_deferred(self:Pin<&mut Self>,confirmed:bool)->QString{self.remote_enable_mode(confirmed,true)}
    fn remote_enable_mode(mut self:Pin<&mut Self>,confirmed:bool,deferred:bool)->QString{
        let result=(||{if !confirmed||!self.rust().settings.ai_help_opt_in||!*self.native_editable()||*self.busy()||self.rust().remote_bridge.is_some(){return Err("Consentement distant distinct et ITL détenu requis.".to_owned())}
            let path=self.rust().path.clone().ok_or("Bibliothèque absente")?;let m=rockdock::catalog::library_metadata(&path)?;if !native_capability(&m){return Err("Autorité ITL invalide.".into())}
            let ctx=native_context(&path)?;let pid=m["Library Persistent ID"].as_str().ok_or("Identité bibliothèque absente")?.to_owned();
            let bridge=if deferred{rockdock::local_assistant::LocalBridge::start_deferred_catalog(&path)?}else{rockdock::local_assistant::LocalBridge::start_remote_catalog(&path)?};
            let ui=bridge.remote_ui_state();let r=self.as_mut().rust_mut().get_mut();r.remote_bound=Some(RemoteBound{index:path,source:ctx.source,pid});r.remote_bridge=Some(bridge);Ok::<Value,String>(ui)
        })();match result{Ok(v)=>q(&v.to_string()),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    fn queue_context(&self)->Result<(PathBuf,NativeContext,String),String>{
        let path=self.rust().path.clone().ok_or("Bibliothèque absente")?;
        let m=rockdock::catalog::library_metadata(&path)?;
        Ok((path.clone(),native_context(&path)?,m["Library Persistent ID"].as_str().ok_or("Identité bibliothèque absente")?.to_owned()))
    }
    pub fn remote_queue_list(&self)->QString{
        let result=(||{let(_,ctx,pid)=self.queue_context()?;rockdock::pending_playlists::list(&ctx.source,&pid)})();
        match result{Ok(v)=>q(&serde_json::json!({"drafts":v}).to_string()),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn remote_queue_discard(mut self:Pin<&mut Self>,id:&QString,confirmed:bool)->QString{
        let result=(||{if !confirmed||*self.busy(){return Err("Confirmation locale requise.".into())}let(_,ctx,pid)=self.queue_context()?;rockdock::pending_playlists::discard(&ctx.source,&pid,&id.to_string())})();
        match result{Ok(())=>q("{\"ok\":true}"),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn remote_queue_approve(mut self:Pin<&mut Self>,id:&QString,confirmed:bool)->QString{
        let result=(||{if !confirmed||!*self.native_editable()||*self.busy()||self.rust().queued_tx.is_some(){return Err("Confirmation locale et bibliothèque éditable requises.".to_owned())}
            let(path,ctx,pid)=self.queue_context()?;if !native_capability(&rockdock::catalog::library_metadata(&path)?){return Err("Révision ITL invalide.".into())}
            let paused=if let Some(b)=self.rust().remote_bridge.as_ref(){if !b.remote_pause_for_local_approval(){return Err("Terminez la demande distante en cours ou révoquez le hook avant d’approuver.".into())}true}else{false};
            let id=id.to_string();let claim=rockdock::pending_playlists::claim(&ctx.source,&pid,&path,&id,confirmed);
            let(name,ids)=match claim{Ok(v)=>v,Err(e)=>{if paused{if let Some(b)=self.rust().remote_bridge.as_ref(){b.remote_resume_after_local_approval(&path);}}return Err(e)}};
            let members=match native_track_ids(ids){Ok(v)=>v,Err(e)=>{let _=rockdock::pending_playlists::finish(&ctx.source,&pid,&id,false);if paused{if let Some(b)=self.rust().remote_bridge.as_ref(){b.remote_resume_after_local_approval(&path);}}return Err(e)}};
            self.as_mut().rust_mut().get_mut().queued_tx=Some(QueuedTx{id,source:ctx.source.clone(),library_pid:pid,name:name.clone()});
            self.as_mut().start(move|cancel,_|match native_apply(ctx,rockdock::itl_constructor::NativeEdit::CreatePlaylist{name,members},true,&cancel)?{Outcome::NativeEdited(p,m,pid)=>Ok(Outcome::QueuedNativeEdited(p,m,pid)),_=>Err("Résultat de la boîte inattendu".into())});
            Ok::<_,String>(())
        })();match result{Ok(())=>q("{\"ok\":true}"),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn remote_stop(mut self:Pin<&mut Self>){let r=self.as_mut().rust_mut().get_mut();if r.remote_tx.is_some(){if let Some(cancel)=r.cancel.as_ref(){cancel.store(true,Ordering::Relaxed)}}r.remote_bridge=None;r.remote_pending=None;r.remote_bound=None;r.remote_tx=None;}
    pub fn remote_poll(mut self:Pin<&mut Self>)->QString{
        if !self.rust().settings.ai_help_opt_in||!self.rust().remote_bridge.as_ref().is_some_and(|b|b.active())||!self.rust().remote_bound.as_ref().is_some_and(|b|self.rust().path.as_ref()==Some(&b.index)){
            self.as_mut().remote_stop();return q("{\"active\":false}")
        }
        if !*self.busy(){
            let received=self.rust().remote_bridge.as_ref().and_then(|b|b.take_proposal());
            if let Some(received)=received{
                let session=serde_json::from_str::<Value>(&received.json).ok().and_then(|v|v["session"].as_str().map(str::to_owned)).unwrap_or_default();
                let prepared=(||{let path=self.rust().path.clone().ok_or("Bibliothèque absente")?;let m=rockdock::catalog::library_metadata(&path)?;
                    if !*self.native_editable()||!native_capability(&m){return Err("Autorité ITL invalide".to_owned())}let ctx=native_context(&path)?;
                    let mut scope=received.scope.ok_or("Périmètre absent")?;let review=scope.review(&path,&received.json)?;Ok::<_,String>((scope,ctx,review))})();
                match prepared{Ok((scope,ctx,review))=>{
                    if self.rust().remote_bridge.as_ref().is_some_and(|b|b.remote_deferred()){
                        let queued=(||{let path=self.rust().path.as_ref().ok_or("Bibliothèque absente")?;let bound=self.rust().remote_bound.as_ref().ok_or("Bibliothèque distante absente")?;
                            if ctx.source!=bound.source{return Err("Bibliothèque changée".into())}
                            let (name,ids)=scope.deferred_snapshot(path)?;
                            rockdock::pending_playlists::enqueue(&ctx.source,&bound.pid,path,&session,name,ids)
                        })();
                        match queued{Ok(receipt)=>{if let Some(b)=self.rust().remote_bridge.as_ref(){b.remote_publish_queued(&session,receipt);}},Err(e)=>{if let Some(b)=self.rust().remote_bridge.as_ref(){b.remote_fail(&session)}self.as_mut().set_local_status(q(&e));}}
                    }else if self.rust().remote_bridge.as_ref().is_some_and(|b|b.remote_publish_review(&session,review,&ctx.sha)){self.as_mut().rust_mut().get_mut().remote_pending=Some(RemotePending{session,scope,ctx});}
                },Err(_)=>{if let Some(b)=self.rust().remote_bridge.as_ref(){b.remote_fail(&session)}}}
            }
            let confirmed=self.rust().remote_bridge.as_ref().and_then(|b|b.remote_take_confirmed());
            if let Some(session)=confirmed{
                let pending=self.as_mut().rust_mut().get_mut().remote_pending.take();
                let prepared=(||{let p=pending.ok_or("Revue distante absente")?;if p.session!=session||!*self.native_editable(){return Err("Revue distante invalide".to_owned())}
                    let path=self.rust().path.clone().ok_or("Bibliothèque absente")?;let m=rockdock::catalog::library_metadata(&path)?;let fresh=native_context(&path)?;
                    if !native_capability(&m)||fresh.source!=p.ctx.source||fresh.sha!=p.ctx.sha{return Err("Révision ITL changée".to_owned())}
                    let (name,ids)=p.scope.consume(&path,true)?;let members=native_track_ids(ids)?;Ok::<_,String>((p.ctx,name,members))})();
                match prepared{Ok((ctx,name,members))=>{let count=members.len();let request=session.clone();let title=name.clone();self.as_mut().rust_mut().get_mut().remote_tx=Some(session);self.as_mut().start(move|cancel,_|{
                    match native_apply(ctx,rockdock::itl_constructor::NativeEdit::CreatePlaylist{name,members},true,&cancel)?{Outcome::NativeEdited(path,message,pid)=>Ok(Outcome::RemoteNativeEdited(path,message,pid,request,title,count)),_=>Err("Résultat distant inattendu".into())}
                });},Err(_)=>{if let Some(b)=self.rust().remote_bridge.as_ref(){b.remote_fail(&session)}}}
            }
        }
        let state=self.rust().remote_bridge.as_ref().map(|b|b.remote_ui_state()).unwrap_or(serde_json::json!({"active":false}));if matches!(state["status"].as_str(),Some("idle"|"search"|"cancelled"|"created"|"verification_required")){self.as_mut().rust_mut().get_mut().remote_pending=None;}q(&state.to_string())
    }
    pub fn siwc_profiles(&self)->QString{
        match rockdock::siwc_browser::profiles(){Ok(v)=>q(&serde_json::json!({"profiles":v}).to_string()),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn siwc_start(mut self:Pin<&mut Self>,profile:i32,plan:bool,confirmed:bool)->QString{
        let result=(||{
            if !confirmed||!self.rust().settings.ai_help_opt_in||self.rust().siwc_login.is_some()||self.rust().siwc_session.is_some()||self.rust().siwc_logout.is_some(){return Err("Connexion explicite requise; terminez la session en cours.")}
            let (login,url)=rockdock::siwc_browser::begin_with_language(if profile<0{None}else{Some(profile as usize)},plan,&qobject::current_ui_language().to_string())?;
            let r=self.as_mut().rust_mut().get_mut();r.siwc_login=Some(login);r.siwc_message="En attente de la réponse du navigateur.".into();Ok(serde_json::json!({"url":url}))
        })();match result{Ok(v)=>q(&v.to_string()),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn siwc_cancel(mut self:Pin<&mut Self>){let r=self.as_mut().rust_mut().get_mut();if r.siwc_login.take().is_some(){r.siwc_message="Connexion annulée.".into()}}
    pub fn siwc_sign_out(mut self:Pin<&mut Self>){self.as_mut().siwc_cancel();self.as_mut().ai_help_cancel();let r=self.as_mut().rust_mut().get_mut();r.siwc_models.clear();r.siwc_models_rx=None;if let Some(s)=r.siwc_session.take(){r.siwc_logout=Some(rockdock::siwc_browser::sign_out(s));r.siwc_message="Déconnexion en cours.".into()}}
    pub fn siwc_poll(mut self:Pin<&mut Self>)->QString{
        let r=self.as_mut().rust_mut().get_mut();if let Some(result)=r.siwc_login.as_ref().and_then(|s|s.poll()){
            r.siwc_login=None;match result{Ok(s)=>{r.siwc_session=Some(s);r.siwc_message="Identité vérifiée. Aucune demande IA envoyée.".into()},Err(e)=>r.siwc_message=if e.starts_with("invalid_client")||e.starts_with("invalid_grant"){e.into()}else{"Connexion refusée, annulée ou non disponible. Aucune session activée.".into()}}
        }
        if let Some(result)=r.siwc_logout.as_ref().and_then(|rx|match rx.try_recv(){Ok(r)=>Some(r),Err(mpsc::TryRecvError::Disconnected)=>Some(Err("Déconnexion interrompue")),Err(_)=>None}){r.siwc_logout=None;r.siwc_message=if result.is_ok(){"Déconnecté localement."}else{"Déconnecté localement. Révocation distante non confirmée; consultez les paramètres ChatGPT."}.into()}
        let summary=r.siwc_session.as_ref().map(|s|s.summary()).unwrap_or(serde_json::json!({"connected":false}));
        q(&serde_json::json!({"pending":r.siwc_login.is_some(),"disconnecting":r.siwc_logout.is_some(),"has_session":r.siwc_session.is_some(),"account":summary,"message":r.siwc_message}).to_string())
    }
    fn siwc_plan_allowed(&self)->bool {self.rust().settings.ai_help_opt_in&&self.rust().siwc_session.as_ref().is_some_and(|s|s.summary()["plan"]==true)}
    pub fn siwc_load_models(mut self:Pin<&mut Self>,confirmed:bool)->QString{
        let r=(||{if !confirmed||!self.siwc_plan_allowed()||self.rust().siwc_models_rx.is_some(){return Err("Forfait non autorisé ou demande en cours")};let rx=self.rust().siwc_session.as_ref().ok_or("Compte absent")?.models()?;let r=self.as_mut().rust_mut().get_mut();r.siwc_models.clear();r.siwc_models_rx=Some(rx);Ok(serde_json::json!({"pending":true}))})();match r{Ok(v)=>q(&v.to_string()),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn siwc_models_poll(mut self:Pin<&mut Self>)->QString{
        if !self.siwc_plan_allowed(){let r=self.as_mut().rust_mut().get_mut();r.siwc_models.clear();r.siwc_models_rx=None;return q("{\"error\":\"Forfait non autorisé ou expiré\"}")}
        let r=self.as_mut().rust_mut().get_mut();if let Some(result)=r.siwc_models_rx.as_ref().and_then(|rx|match rx.try_recv(){Ok(v)=>Some(v),Err(mpsc::TryRecvError::Disconnected)=>Some(Err("Requête interrompue")),Err(_)=>None}){r.siwc_models_rx=None;match result{Ok(v)=>r.siwc_models=v,Err(e)=>return q(&serde_json::json!({"error":e}).to_string())}}
        q(&serde_json::json!({"pending":r.siwc_models_rx.is_some(),"models":r.siwc_models}).to_string())
    }
    pub fn siwc_propose(mut self:Pin<&mut Self>,prompt:&QString,model:&QString,ids:&QString,confirmed:bool)->QString{
        let result=(||{if !confirmed||!self.siwc_plan_allowed()||!self.rust().ai_help_enabled||*self.busy()||self.rust().siwc_proposal_rx.is_some()||self.rust().ai_bridge.is_some(){return Err("Consentement explicite, forfait et sélection requis".to_owned())}
            if *self.direct_readonly()&&!*self.native_editable(){return Err("ITL historique en lecture seule.".into())}
            let model=model.to_string();if !self.rust().siwc_models.iter().any(|m|m["slug"]==model){return Err("Choisissez un modèle renvoyé pour ce compte.".into())}
            let path=self.rust().path.clone().ok_or("Bibliothèque absente")?;let ids=serde_json::from_str::<Vec<String>>(&ids.to_string()).map_err(|_|"Sélection invalide")?;
            let (session,export)=rockdock::ai_help::Session::create(&path,&ids)?;
            let request=rockdock::siwc_protocol::ScopedRequest::build_prompt(&export.to_string(),&model,&prompt.to_string())?;
            self.as_mut().ai_help_cancel();let rx=self.rust().siwc_session.as_ref().ok_or("Compte absent")?.propose(request)?;
            let r=self.as_mut().rust_mut().get_mut();r.ai_help_session=Some(session);r.siwc_proposal_rx=Some(rx);r.siwc_direct=true;Ok::<Value,String>(serde_json::json!({"pending":true}))
        })();match result{Ok(v)=>q(&v.to_string()),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn siwc_discover(mut self:Pin<&mut Self>,prompt:&QString,model:&QString,history:&QString,web:bool,confirmed:bool)->QString{
        let result=(||{if !confirmed||!self.siwc_plan_allowed()||!self.rust().ai_help_enabled||*self.busy()||self.rust().siwc_discover_rx.is_some()||self.rust().siwc_proposal_rx.is_some()||self.rust().ai_bridge.is_some(){return Err("Consentement explicite et forfait requis".to_owned())}
            if *self.direct_readonly()&&!*self.native_editable(){return Err("ITL historique en lecture seule.".into())}
            let model=model.to_string();if !self.rust().siwc_models.iter().any(|m|m["slug"]==model){return Err("Choisissez un modèle renvoyé pour ce compte.".into())}
            let prompt=rockdock::local_assistant::validate_prompt(&prompt.to_string())?;let history=rockdock::siwc_protocol::validate_history(&history.to_string())?;let path=self.rust().path.clone().ok_or("Bibliothèque absente")?;
            self.as_mut().ai_help_cancel();let rx=self.rust().siwc_session.as_ref().ok_or("Compte absent")?.discover(path,prompt,model,history,web)?;
            self.as_mut().rust_mut().get_mut().siwc_discover_rx=Some(rx);Ok::<Value,String>(serde_json::json!({"pending":true}))
        })();match result{Ok(v)=>q(&v.to_string()),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn siwc_discover_poll(mut self:Pin<&mut Self>)->QString{
        if !self.siwc_plan_allowed(){self.as_mut().ai_help_cancel();return q("{\"error\":\"Forfait non autorisé ou expiré\"}")}
        let r=self.as_mut().rust_mut().get_mut();if let Some(result)=r.siwc_discover_rx.as_ref().and_then(|rx|match rx.try_recv(){Ok(v)=>Some(v),Err(mpsc::TryRecvError::Disconnected)=>Some(Err("Recherche interrompue".into())),Err(_)=>None}){r.siwc_discover_rx=None;return match result{Ok(mut v) if r.path.as_ref().is_some_and(|p|v.matches(p))=>{let preview=v.summary();match v.discussed_review(){
            Ok(Some((session,review)))=>{r.ai_help_session=Some(session);r.siwc_direct=true;q(&serde_json::json!({"pending":false,"preview":preview,"review":review}).to_string())},
            Ok(None)=>{if v.has_candidates(){r.siwc_catalogue_preview=Some(v);}q(&serde_json::json!({"pending":false,"preview":preview}).to_string())},
            Err(e)=>q(&serde_json::json!({"error":e}).to_string())
        }},Ok(_)=>q("{\"error\":\"Bibliothèque changée ou recherche expirée\"}"),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}}
        q(&serde_json::json!({"pending":r.siwc_discover_rx.is_some()}).to_string())
    }
    pub fn siwc_catalogue_send(mut self:Pin<&mut Self>,confirmed:bool)->QString{
        let result=(||{if !confirmed||!self.siwc_plan_allowed()||!self.rust().ai_help_enabled||*self.busy()||self.rust().siwc_proposal_rx.is_some()||self.rust().ai_bridge.is_some(){return Err("Consentement distinct des métadonnées requis".to_owned())}
            if *self.direct_readonly()&&!*self.native_editable(){return Err("ITL historique en lecture seule.".into())}
            let path=self.rust().path.clone().ok_or("Bibliothèque absente")?;let r=self.as_mut().rust_mut().get_mut();let preview=r.siwc_catalogue_preview.take().ok_or("Aucun résultat vérifié")?;
            let (session,rx)=r.siwc_session.as_ref().ok_or("Compte absent")?.propose_catalogue(preview,&path,confirmed)?;
            r.ai_help_session=Some(session);r.siwc_proposal_rx=Some(rx);r.siwc_direct=true;Ok::<Value,String>(serde_json::json!({"pending":true}))
        })();match result{Ok(v)=>q(&v.to_string()),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn siwc_proposal_poll(mut self:Pin<&mut Self>)->QString{
        if !self.siwc_plan_allowed(){self.as_mut().ai_help_cancel();return q("{\"error\":\"Forfait non autorisé ou expiré\"}")}
        let r=self.as_mut().rust_mut().get_mut();if let Some(result)=r.siwc_proposal_rx.as_ref().and_then(|rx|match rx.try_recv(){Ok(v)=>Some(v),Err(mpsc::TryRecvError::Disconnected)=>Some(Err("Requête interrompue")),Err(_)=>None}){r.siwc_proposal_rx=None;return match result{Ok(v)=>q(&serde_json::json!({"pending":false,"proposal":v.proposal,"answer":v.answer}).to_string()),Err(e)=>{self.as_mut().ai_help_cancel();q(&serde_json::json!({"error":e}).to_string())}}}
        q(&serde_json::json!({"pending":r.siwc_proposal_rx.is_some()}).to_string())
    }
    pub fn save_ai_opt_in(mut self:Pin<&mut Self>,enabled:bool)->bool{
        let mut settings=self.rust().settings.clone();
        settings.ai_help_opt_in=enabled;
        if !enabled{
            // Privacy first, revoke immediately even if saving preferences fails.
            self.as_mut().ai_help_enable(false);
            self.as_mut().siwc_sign_out();
            self.as_mut().remote_stop();
            self.as_mut().rust_mut().get_mut().settings.ai_help_opt_in=false;
            self.as_mut().set_ai_opt_in(false);
        }
        self.as_mut().persist_settings(settings)
    }
    pub fn ai_help_enable(mut self:Pin<&mut Self>,enabled:bool){
        let rust=self.as_mut().rust_mut().get_mut();
        rust.ai_help_enabled=enabled&&rust.settings.ai_help_opt_in;
        rust.ai_bridge=None;rust.ai_help_snapshot=None;rust.ai_help_session=None;rust.siwc_proposal_rx=None;rust.siwc_direct=false;rust.siwc_discover_rx=None;rust.siwc_catalogue_preview=None;
    }
    pub fn ai_bridge_start_prompt(mut self:Pin<&mut Self>,prompt:&QString,catalog:bool,ids:&QString,confirmed:bool)->QString{
        let result=(||{
            if !confirmed||!self.rust().settings.ai_help_opt_in||!self.rust().ai_help_enabled||*self.busy(){return Err("Autorisation locale explicite requise.".to_owned())}
            if self.rust().ai_bridge.is_some(){return Err("Révoquez la demande avant de recommencer.".into())}
            let text=rockdock::local_assistant::validate_prompt(&prompt.to_string())?;
            let path=self.rust().path.clone().ok_or("Bibliothèque absente.")?;
            self.as_mut().ai_help_cancel();
            let (bridge,session,export)=if catalog{
                (rockdock::local_assistant::LocalBridge::start_catalog_prompt(&path,&text)?,None,None)
            }else{
                let ids=serde_json::from_str::<Vec<String>>(&ids.to_string()).map_err(|_|"Sélection invalide.")?;
                let (session,export)=rockdock::ai_help::Session::create(&path,&ids)?;
                (rockdock::local_assistant::LocalBridge::start_prompt(export.clone(),&text)?,Some(session),Some(export))
            };
            let response=serde_json::json!({"directory":bridge.directory().to_string_lossy(),"expires_seconds":300,"scope":if catalog{"catalog"}else{"selection"}});
            let rust=self.as_mut().rust_mut().get_mut();rust.ai_bridge=Some(bridge);rust.ai_help_session=session;rust.ai_help_snapshot=export;
            Ok::<Value,String>(response)
        })();
        match result{Ok(v)=>q(&v.to_string()),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn ai_help_cancel(mut self:Pin<&mut Self>){
        let rust=self.as_mut().rust_mut().get_mut();
        rust.ai_bridge=None;rust.ai_help_snapshot=None;rust.ai_help_session=None;rust.siwc_proposal_rx=None;rust.siwc_direct=false;rust.siwc_discover_rx=None;rust.siwc_catalogue_preview=None;
    }
    pub fn ai_bridge_smoke_switch(mut self:Pin<&mut Self>,restore:bool)->bool{
        let Some(target)=crate::smoke_device_fixture::target("ai-help-bridge","ai-target").or_else(||crate::smoke_device_fixture::target("remote-assistant","ai-target"))else{return false};
        let Some(root)=target.parent()else{return false};
        if !restore&&!self.ai_help_smoke_allowed(){return false}
        let path=if restore{target.join("owned.itl")}else{root.join("other.sqlite")};
        if !std::fs::symlink_metadata(&path).is_ok_and(|m|m.is_file()&&!m.file_type().is_symlink()){return false}
        self.as_mut().open_catalog(&q(&path.to_string_lossy()));true
    }
    pub fn ai_bridge_revoke(mut self:Pin<&mut Self>){self.as_mut().ai_help_cancel();}
    pub fn ai_bridge_start(mut self:Pin<&mut Self>)->QString{
        let result=(||{
            if !self.rust().settings.ai_help_opt_in||!self.rust().ai_help_enabled||*self.busy(){return Err("Aide IA désactivée ou bibliothèque occupée.".to_owned())}
            if self.rust().ai_bridge.is_some(){return Err("Révoquez la session avant de recommencer.".into())}
            if self.rust().ai_help_session.is_none(){return Err("Préparez d'abord une sélection.".into())}
            let export=self.rust().ai_help_snapshot.clone().ok_or("Préparez d'abord une sélection.")?;
            let bridge=rockdock::local_assistant::LocalBridge::start(export)?;
            let response=serde_json::json!({"directory":bridge.directory().to_string_lossy(),"expires_seconds":300});
            self.as_mut().rust_mut().get_mut().ai_bridge=Some(bridge);
            Ok::<Value,String>(response)
        })();
        match result{Ok(v)=>q(&v.to_string()),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn ai_bridge_start_catalog(mut self:Pin<&mut Self>,confirmed:bool)->QString{
        let result=(||{
            if !confirmed||!self.rust().settings.ai_help_opt_in||!self.rust().ai_help_enabled||*self.busy(){return Err("Autorisation catalogue explicite requise.".to_owned())}
            if self.rust().ai_bridge.is_some(){return Err("Révoquez la session avant de recommencer.".into())}
            let path=self.rust().path.clone().ok_or("Bibliothèque absente.")?;
            self.as_mut().ai_help_cancel();
            let bridge=rockdock::local_assistant::LocalBridge::start_catalog(&path)?;
            let response=serde_json::json!({"directory":bridge.directory().to_string_lossy(),"expires_seconds":300,"scope":"catalog"});
            self.as_mut().rust_mut().get_mut().ai_bridge=Some(bridge);
            Ok::<Value,String>(response)
        })();
        match result{Ok(v)=>q(&v.to_string()),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn ai_bridge_poll(mut self:Pin<&mut Self>)->QString{
        if !self.rust().settings.ai_help_opt_in||!self.rust().ai_help_enabled{return q("{\"active\":false}")}
        if self.rust().ai_bridge.as_ref().is_some_and(|b|!b.active()){
            self.as_mut().ai_help_cancel();return q("{\"active\":false}")
        }
        let Some(b)=self.rust().ai_bridge.as_ref()else{return q("{\"active\":false}")};
        let received=b.take_proposal();
        let proposal=received.map(|r|{
            if let Some(scope)=r.scope{self.as_mut().rust_mut().get_mut().ai_help_session=Some(scope);}
            r.json
        });
        q(&serde_json::json!({"active":true,"proposal":proposal}).to_string())
    }
    pub fn ai_help_export(mut self:Pin<&mut Self>,ids:&QString)->QString{
        self.as_mut().ai_help_cancel();
        let result=(||{
            if !self.rust().settings.ai_help_opt_in||!self.rust().ai_help_enabled||*self.busy(){return Err("Aide IA désactivée ou bibliothèque occupée.".into())}
            let path=self.rust().path.clone().ok_or("Bibliothèque absente.")?;
            let ids=serde_json::from_str::<Vec<String>>(&ids.to_string()).map_err(|_|"Sélection invalide.")?;
            let (session,export)=rockdock::ai_help::Session::create(&path,&ids)?;
            let rust=self.as_mut().rust_mut().get_mut();rust.ai_help_session=Some(session);rust.ai_help_snapshot=Some(export.clone());
            Ok::<Value,String>(export)
        })();
        match result{Ok(v)=>q(&v.to_string()),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn ai_help_review(mut self:Pin<&mut Self>,input:&QString)->QString{
        if self.rust().siwc_direct&&!self.siwc_plan_allowed(){self.as_mut().ai_help_cancel();return q("{\"error\":\"Autorisation ChatGPT expirée.\"}")}
        if self.rust().ai_bridge.as_ref().is_some_and(|b|!b.active()){self.as_mut().ai_help_cancel();return q("{\"error\":\"Autorisation locale expirée.\"}")}
        let result=(||{
            if !self.rust().settings.ai_help_opt_in||!self.rust().ai_help_enabled||*self.busy(){return Err("Aide IA désactivée ou bibliothèque occupée.".into())}
            let path=self.rust().path.clone().ok_or("Bibliothèque absente.")?;
            self.as_mut().rust_mut().get_mut().ai_help_session.as_mut().ok_or("Aucune session active.")?.review(&path,&input.to_string())
        })();
        match result{Ok(v)=>q(&v.to_string()),Err(e)=>q(&serde_json::json!({"error":e}).to_string())}
    }
    pub fn ai_help_apply(mut self:Pin<&mut Self>,confirmed:bool)->bool{
        if self.rust().siwc_direct&&!self.siwc_plan_allowed(){self.as_mut().ai_help_cancel();self.as_mut().set_local_status(q("Autorisation ChatGPT expirée."));return false}
        if self.rust().ai_bridge.as_ref().is_some_and(|b|!b.active()){self.as_mut().ai_help_cancel();self.as_mut().set_local_status(q("Autorisation locale expirée."));return false}
        let rust=self.as_mut().rust_mut().get_mut();rust.ai_bridge=None;rust.ai_help_snapshot=None;rust.siwc_proposal_rx=None;rust.siwc_direct=false;rust.siwc_discover_rx=None;rust.siwc_catalogue_preview=None;let session=rust.ai_help_session.take();
        let result=(||{
            if !self.rust().settings.ai_help_opt_in||!self.rust().ai_help_enabled||*self.busy(){return Err("Aide IA désactivée ou bibliothèque occupée.".into())}
            if *self.direct_readonly()&&!*self.native_editable(){return Err("ITL historique en lecture seule.".into())}
            let path=self.rust().path.clone().ok_or("Bibliothèque absente.")?;
            session.ok_or("Aucune session active.")?.consume(&path,confirmed)
        })();
        let (name,ids)=match result{Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return false}};
        let catalog=self.catalog().clone();let ordinal=*self.selected_ordinal();let revision=self.playlist_revision().clone();
        self.create_selection_playlist(&q(&name),&q(&serde_json::to_string(&ids).unwrap_or_default()),&catalog,ordinal,&revision)
    }

    pub fn create_selection_playlist(mut self:Pin<&mut Self>,name:&QString,ids:&QString,expected_catalog:&QString,expected_ordinal:i32,expected_revision:&QString)->bool{
        if *self.busy(){return false}
        if *self.direct_readonly()&&!*self.native_editable(){self.as_mut().set_local_status(q("Bibliothèque historique en lecture seule. Créez une copie ITL détenue par Wapititune."));return false}
        let Some(path)=self.rust().path.clone()else{return false};
        if path!=local_path(expected_catalog)||*self.selected_ordinal()!=expected_ordinal||self.playlist_revision().to_string()!=expected_revision.to_string(){
            self.as_mut().set_local_status(q("La sélection ou la bibliothèque a changé. Recommencez depuis les morceaux visibles."));return false
        }
        let name=name.to_string();let name=name.trim();
        if name.is_empty()||name.len()>512||name.chars().any(char::is_control){
            self.as_mut().set_local_status(q("Nom de liste : 1 à 512 octets, sans caractère de contrôle."));return false
        }
        let items:Vec<String>=match serde_json::from_str::<Vec<String>>(&ids.to_string()){
            Ok(v) if !v.is_empty()&&v.len()<=1000=>v,
            _=>{self.as_mut().set_local_status(q("Sélection vide ou trop grande."));return false}
        };
        if *self.native_editable(){
            let members=match native_track_ids(items){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return false}};
            return self.submit_native(rockdock::itl_constructor::NativeEdit::CreatePlaylist{name:name.to_owned(),members},true)
        }
        match rockdock::catalog::create_local_playlist(&path,name,&items){
            Ok(id)=>{self.as_mut().update_playlist_ui(id,true);self.as_mut().set_local_status(q("Liste créée à partir de la sélection · occurrences dans l’ordre visible · médias intacts."));true}
            Err(e)=>{self.as_mut().set_local_status(q(&e));false}
        }
    }
    pub fn create_local_playlist(mut self: Pin<&mut Self>, name: &QString) {
        if *self.native_editable(){self.submit_native(rockdock::itl_constructor::NativeEdit::CreatePlaylist{name:name.to_string(),members:vec![]},true);return}
        if *self.direct_readonly(){return}
        let Some(path) = self.rust().path.clone() else {
            return;
        };
        match rockdock::catalog::create_local_playlist(&path, &name.to_string(), &[]) {
            Ok(id) => {
                self.as_mut().update_playlist_ui(id, true);
                self.as_mut().set_local_status(q("Liste locale créée."));
            }
            Err(e) => self.as_mut().set_local_status(q(&e)),
        }
    }
    pub fn copy_current_playlist(mut self: Pin<&mut Self>, name: &QString) {
        if *self.native_editable(){
            let (Some(path),Some(id))=(self.rust().path.clone(),self.rust().ordinal)else{return};
            let ctx=match native_context(&path){Ok(v)=>v,Err(e)=>{self.as_mut().set_local_status(q(&e));return}};let name=name.to_string();
            self.start(move|cancel,_|{let (_,members)=native_ordinary(&path,id)?;native_apply(ctx,rockdock::itl_constructor::NativeEdit::CreatePlaylist{name,members},true,&cancel)});return
        }

        if *self.direct_readonly(){self.as_mut().set_local_status(q("Copie de liste indisponible sur une bibliothèque ITL historique en lecture seule."));return}
        let r = self.rust();
        let (Some(path), Some(ordinal)) = (r.path.clone(), r.ordinal) else {
            return;
        };
        match rockdock::catalog::copy_playlist(&path, ordinal, &name.to_string()) {
            Ok(id) => {
                self.as_mut().update_playlist_ui(id, true);
                self.as_mut()
                    .set_local_status(q("Copie locale modifiable créée."))
            }
            Err(e) => self.as_mut().set_local_status(q(&e)),
        }
    }
    fn current_edit(mut self: Pin<&mut Self>, action: rockdock::catalog::PlaylistEdit) {
        if *self.native_editable(){if let Some(id)=self.rust().ordinal{self.submit_native_playlist_action(id,action,true)}return}

        let r = self.rust();
        let (Some(path), Some(id)) = (r.path.clone(), r.ordinal) else {
            return;
        };
        match rockdock::catalog::edit_playlist(&path, id, action) {
            Ok(()) => self.as_mut().update_playlist_ui(id, true),
            Err(e) => self.as_mut().set_local_status(q(&e)),
        }
    }
    pub fn rename_local_playlist(self: Pin<&mut Self>, name: &QString) {
        if *self.direct_readonly()&&!*self.native_editable(){return}
        self.current_edit(rockdock::catalog::PlaylistEdit::Rename(name.to_string()))
    }
    pub fn delete_local_playlist(self: Pin<&mut Self>) {
        if *self.direct_readonly()&&!*self.native_editable(){return}
        self.current_edit(rockdock::catalog::PlaylistEdit::Delete)
    }
    pub fn remove_playlist_members(mut self:Pin<&mut Self>,members:&QString,revision:&QString){
        if *self.direct_readonly()&&!*self.native_editable(){return}
        let parsed=(||{let members:Vec<rockdock::catalog::PlaylistOccurrence>=serde_json::from_str(&members.to_string()).map_err(|e|e.to_string())?;
            let expected_revision=revision.to_string().parse::<usize>().map_err(|_|"Playlist revision missing".to_string())?;
            Ok::<_,String>(rockdock::catalog::PlaylistEdit::RemoveMany{members,expected_revision})})();
        match parsed{Ok(edit)=>self.current_edit(edit),Err(e)=>self.as_mut().set_local_status(q(&e))}
    }
    pub fn move_playlist_members(mut self:Pin<&mut Self>,members:&QString,revision:&QString,direction:i32){
        if *self.direct_readonly()&&!*self.native_editable(){return}
        let parsed=(||{let members:Vec<rockdock::catalog::PlaylistOccurrence>=serde_json::from_str(&members.to_string()).map_err(|e|e.to_string())?;
            let expected_revision=revision.to_string().parse::<usize>().map_err(|_|"Playlist revision missing".to_string())?;
            let direction=i8::try_from(direction).map_err(|_|"Invalid move direction".to_string())?;
            Ok::<_,String>(rockdock::catalog::PlaylistEdit::MoveMany{members,expected_revision,direction})})();
        match parsed{Ok(edit)=>self.current_edit(edit),Err(e)=>self.as_mut().set_local_status(q(&e))}
    }
    pub fn remove_local_member(self: Pin<&mut Self>, position: i32, track_id: &QString) {
        if *self.direct_readonly()&&!*self.native_editable(){return}
        if let Ok(position) = usize::try_from(position) {
            self.current_edit(rockdock::catalog::PlaylistEdit::Remove {
                position,
                expected_track: track_id.to_string(),
            })
        }
    }
    pub fn move_local_member(self: Pin<&mut Self>, position: i32, delta: i32, track_id: &QString) {
        if *self.direct_readonly()&&!*self.native_editable(){return}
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
        if *self.native_editable(){if let Ok(ord)=usize::try_from(ordinal){self.submit_native_playlist_action(ord,rockdock::catalog::PlaylistEdit::Append(track_id.to_string()),true)}return}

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
                self.as_mut().set_local_status(q(
                    "Morceau ajouté localement à la liste, sans recopier le fichier.",
                ))
            }
            Err(e) => self.as_mut().set_local_status(q(&e)),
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
                    .set_local_status(q("Dernière modification annulée."))
            }
            Err(e) => self.as_mut().set_local_status(q(&e)),
        }
    }
    pub fn media_uri(mut self: Pin<&mut Self>, track_id: &QString) -> QString {
        let Some(path) = self.rust().path.clone() else {
            return q("");
        };
        match rockdock::catalog::playable_media_uri(&path, &track_id.to_string()) {
            Ok(uri) => q(&uri),
            Err(e) => {
                self.as_mut().set_local_status(q(&e));
                q("")
            }
        }
    }
    pub fn book_uri(mut self: Pin<&mut Self>, track_id:&QString)->QString{
        let Some(path)=self.rust().path.clone()else{return q("")};
        match rockdock::catalog::readable_book_uri(&path,&track_id.to_string()){
            Ok(uri)=>q(&uri),
            Err(e)=>{self.as_mut().set_local_status(q(&e));q("")}
        }
    }
    pub fn cancel(mut self: Pin<&mut Self>) {
        if *self.import_preview_committed(){self.as_mut().set_local_status(q("Bibliothèque déjà enregistrée; ouverture en cours…"));return}
        if let Some(c) = &self.rust().cancel {
            c.store(true, Ordering::Relaxed)
        }
        self.as_mut().set_local_status(q(
            "Annulation demandée · vérification à la prochaine étape…",
        ));
    }
    pub fn poll(mut self: Pin<&mut Self>) {
        // Coalesce progress notifications: a fast 40k import must not
        // artificially wait for thousands of UI timer ticks after completion.
        self.as_mut().poll_import_preview_art();
        let mut preview_event=None;
        let mut preview_published=false;
        let event = match &self.rust().rx {
            Some(rx) => {
                let mut latest = None;
                loop {
                    match rx.try_recv() {
                        Ok(done @ Event::Completed(_)) => {
                            latest = Some(done);
                            break;
                        }
                        Ok(Event::ImportPreview(index,n))=>preview_event=Some((index,n)),
                        Ok(Event::ImportPublished)=>preview_published=true,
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
        if !matches!(&event,Some(Event::Completed(_))){
            if let Some((index,n))=preview_event{
                self.as_mut().rust_mut().get_mut().preview_index=Some(index);
                self.as_mut().set_import_preview_total(n.min(i32::MAX as usize) as i32);
                self.as_mut().set_import_preview_format(q(&format!("{n} morceaux reconnus · aperçu non enregistré")),crate::localization::status_template("%1 morceaux reconnus · aperçu non enregistré"),&[n.to_string()]);
                self.as_mut().refresh_import_preview();
            }
            if preview_published {
                self.as_mut().set_import_preview_committed(true);
                self.as_mut().set_import_preview_ui(q("Bibliothèque enregistrée · ouverture de l’index final…"));
            }
        }
        match event {
            Some(Event::ImportPreview(_, _)|Event::ImportPublished)=>unreachable!(),
            Some(Event::TriageProgress(a,b))=>self.as_mut().set_format_status(q(&format!("Diagnostic local : {a}/{b} référence(s) · aucun fichier audio lu…")),crate::localization::status_template("Diagnostic local : %1/%2 référence(s) · aucun fichier audio lu…"),&[a.to_string(),b.to_string()]),
            Some(Event::LocationProgress(a,b))=>self.as_mut().set_format_status(q(&format!("Références examinées : {a}/{b} · aucun média lu…")),crate::localization::status_template("Références examinées : %1/%2 · aucun média lu…"),&[a.to_string(),b.to_string()]),
            Some(Event::SearchProgress(a,b))=>self.as_mut().set_format_status(q(&format!("Indexation des métadonnées locales : {a}/{b} · aucun fichier audio lu…")),crate::localization::status_template("Indexation des métadonnées locales : %1/%2 · aucun fichier audio lu…"),&[a.to_string(),b.to_string()]),
            Some(Event::CopyProgress(a, b)) => self.as_mut().set_format_status(q(&format!(
                "Copie vérifiée : {a} / {b} fichiers · les originaux sont conservés…"
            )),crate::localization::status_template("Copie vérifiée : %1 / %2 fichiers · les originaux sont conservés…"),&[a.to_string(),b.to_string()]),
            Some(Event::Progress(a, b)) => self.as_mut().set_format_status(q(&format!(
                "{a} fichiers examinés · {b} morceaux reconnus…"
            )),crate::localization::status_template("%1 fichiers examinés · %2 morceaux reconnus…"),&[a.to_string(),b.to_string()]),
            Some(Event::Completed(result)) => {
                if *self.import_preview_active(){self.as_mut().clear_import_preview();}
                let r = self.as_mut().rust_mut().get_mut();
                r.rx = None;
                r.cancel = None;
                self.as_mut().set_busy(false);
                match result {
                    Ok(Outcome::Open(path, message)) => {
                        self.as_mut().open_catalog(&q(&path.to_string_lossy()));
                        self.as_mut().set_worker_status(message);
                    }
                    Ok(Outcome::QueuedNativeEdited(path,message,pid))=>{
                        let tx=self.as_mut().rust_mut().get_mut().queued_tx.take();
                        if let Some(tx)=tx{
                            let same_library=rockdock::catalog::library_metadata(&path).is_ok_and(|m|m["Wapititune Direct ITL Source"].as_str().is_some_and(|s|PathBuf::from(s)==tx.source)&&m["Library Persistent ID"]==tx.library_pid&&native_capability(&m));
                            let keep_hook=same_library&&self.rust().remote_bridge.as_ref().is_some_and(|b|b.remote_deferred()&&b.active())&&self.rust().remote_bound.as_ref().is_some_and(|b|b.source==tx.source&&b.pid==tx.library_pid);
                            self.as_mut().rust_mut().get_mut().remote_reopen=keep_hook;
                            self.as_mut().open_catalog_impl(&q(&path.to_string_lossy()),true);
                            self.as_mut().rust_mut().get_mut().remote_reopen=false;
                            let verified=same_library&&self.rust().path.as_ref()==Some(&path)&&pid.as_ref().is_some_and(|pid|serde_json::from_str::<Value>(&self.playlists().to_string()).ok().and_then(|v|v.as_array().map(|a|a.iter().any(|p|p["persistent_id"]==*pid&&p["name"]==tx.name))).unwrap_or(false));
                            if keep_hook&&self.rust().remote_bridge.as_ref().is_some_and(|b|b.remote_resume_after_local_approval(&path)){if let Some(bound)=self.as_mut().rust_mut().get_mut().remote_bound.as_mut(){bound.index=path.clone();}}
                            else if keep_hook{self.as_mut().remote_stop();}
                            let saved=rockdock::pending_playlists::finish(&tx.source,&tx.library_pid,&tx.id,verified);
                            self.as_mut().set_local_status(q(if verified&&saved.is_ok(){&message}else{crate::localization::status_template("Vérification nécessaire : la transaction peut avoir créé la liste. Ne pas la soumettre de nouveau.")}));
                        }
                    }
                    Ok(Outcome::RemoteNativeEdited(path,message,pid,request,name,count))=>{
                        let exact=self.rust().remote_tx.as_deref()==Some(&request)&&self.rust().remote_bridge.as_ref().is_some_and(|b|b.active())&&self.rust().remote_bound.as_ref().is_some_and(|bound|{
                            rockdock::catalog::library_metadata(&path).is_ok_and(|m|m["Wapititune Direct ITL Source"].as_str().is_some_and(|s|PathBuf::from(s)==bound.source)&&m["Library Persistent ID"]==bound.pid&&native_capability(&m))
                        });
                        self.as_mut().rust_mut().get_mut().remote_reopen=exact;
                        self.as_mut().open_catalog_impl(&q(&path.to_string_lossy()),true);
                        self.as_mut().rust_mut().get_mut().remote_reopen=false;
                        let verified=exact&&self.rust().path.as_ref()==Some(&path)&&pid.as_ref().is_some_and(|pid|serde_json::from_str::<Value>(&self.playlists().to_string()).ok().and_then(|v|v.as_array().map(|a|a.iter().any(|p|p["persistent_id"]==*pid&&p["name"]==name))).unwrap_or(false));
                        if verified{let pid=pid.unwrap();if self.rust().remote_bridge.as_ref().is_some_and(|b|b.remote_finish(&request,&path,serde_json::json!({"name":name,"track_count":count,"playlist_pid":pid}))){if let Some(bound)=self.as_mut().rust_mut().get_mut().remote_bound.as_mut(){bound.index=path.clone();}}else{self.as_mut().remote_stop()}}
                        else if let Some(b)=self.rust().remote_bridge.as_ref(){b.remote_fail(&request)}
                        self.as_mut().rust_mut().get_mut().remote_tx=None;
                        self.as_mut().set_local_status(q(&message));
                    }
                    Ok(Outcome::NativeEdited(path,message,pid))=>{
                        self.as_mut().open_catalog_impl(&q(&path.to_string_lossy()),true);
                        if let Some(pid)=pid{
                            if let Ok(lists)=serde_json::from_str::<Value>(&self.playlists().to_string()){
                                if let Some(p)=lists.as_array().and_then(|rows|rows.iter().find(|p|p["persistent_id"].as_str()==Some(&pid))){
                                    if let Some(ord)=p["ordinal"].as_str().and_then(|s|s.parse::<i32>().ok()){self.as_mut().select_playlist(ord,&q(p["name"].as_str().unwrap_or("Liste")))}
                                }
                            }
                        }
                        self.as_mut().set_local_status(q(&message));
                    }
                    Ok(Outcome::NativeUndoReview(report))=>{
                        self.as_mut().set_native_undo_review(q(&report.to_string()));
                        self.as_mut().set_local_status(q("Aperçu de l’annulation ITL vérifié · aucune écriture."));
                    }
                    Ok(Outcome::NativeUndoFailed(e))=>{
                        if e.starts_with("Annulation publiée"){self.as_mut().set_native_editable(false);self.as_mut().set_local_editable(false);}
                        self.as_mut().native_undo_error(&e)
                    },
                    Ok(Outcome::NativeUndoApplied(result,mut report,keep))=>{
                        let mut message="Révision ITL précédente restaurée · révision remplacée sauvegardée · fichiers média intacts".to_owned();
                        match result{
                            Ok(path)=>{
                                self.as_mut().open_catalog_impl(&q(&path.to_string_lossy()),true);
                                if let Some(pid)=keep{
                                    if let Ok(lists)=serde_json::from_str::<Value>(&self.playlists().to_string()){
                                        if let Some(p)=lists.as_array().and_then(|rows|rows.iter().find(|p|p["persistent_id"].as_str()==Some(&pid))){
                                            if let Some(ord)=p["ordinal"].as_str().and_then(|s|s.parse::<i32>().ok()){self.as_mut().select_playlist(ord,&q(p["name"].as_str().unwrap_or("Liste")))}
                                        }
                                    }
                                }
                            },
                            Err(e)=>{
                                self.as_mut().set_native_editable(false);self.as_mut().set_local_editable(false);
                                report["index_warning"]=serde_json::json!(e);message+=" · rouvrez la bibliothèque pour reconstruire l’index";
                            }
                        }
                        self.as_mut().set_native_undo_review(q(""));
                        self.as_mut().set_native_undo_result(q(&report.to_string()));
                        self.as_mut().set_local_status(q(&message));
                    }
                    Ok(Outcome::NativeAppended(path,report))=>{
                        if self.rust().path.as_ref()!=Some(&path){self.as_mut().open_catalog_impl(&q(&path.to_string_lossy()),true);}
                        self.as_mut().set_append_report(q(&report.to_string()));
                        self.as_mut().set_format_status(q(&format!("{} ajout(s) ITL {} · {} anciennes références à vérifier · {} avertissements · originaux intacts{}",report["added"],if report["mode"]=="native-copy-organized"{crate::localization::status_template("copiés et vérifiés")}else{crate::localization::status_template("par référence")},report["unverified"],report["warning_count"],if report["no_op"]==true{crate::localization::status_template(" · aucune écriture")}else{crate::localization::status_template(" · révision précédente sauvegardée")})),crate::localization::status_template("%1 ajout(s) ITL %2 · %3 anciennes références à vérifier · %4 avertissements · originaux intacts%5"),&[report["added"].to_string(),crate::localization::status_fragment(if report["mode"]=="native-copy-organized"{crate::localization::status_template("copiés et vérifiés")}else{crate::localization::status_template("par référence")}),report["unverified"].to_string(),report["warning_count"].to_string(),crate::localization::status_fragment(if report["no_op"]==true{crate::localization::status_template(" · aucune écriture")}else{crate::localization::status_template(" · révision précédente sauvegardée")})]);
                    }
                    Ok(Outcome::NativeMediaReview(report))=>{
                        self.as_mut().set_native_media_review(q(&report.to_string()));
                        self.as_mut().set_local_status(q("Examen local terminé · aucune bibliothèque ni copie créée."));
                    }
                    Ok(Outcome::FirstImportNoOp(report,message))=>{
                        self.as_mut().set_append_report(q(&report.to_string()));self.as_mut().set_worker_status(message);
                    }
                    Ok(Outcome::FirstImportCommitted(path,mut message,preference,warning_report))=>{
                        match path{
                            Ok(path)=>self.as_mut().open_catalog_impl(&q(&path.to_string_lossy()),true),
                            Err(e)=>message.append(&format!(" · index indisponible, rouvrez la bibliothèque : {e}"),crate::localization::status_template(" · index indisponible, rouvrez la bibliothèque : %1"),vec![e]),
                        }
                        if let Some((copy,parent,name))=preference{
                            let mut settings=self.rust().settings.clone();
                            settings.copy_files=copy;settings.media_parent=parent;settings.media_name=name;
                            if !self.as_mut().persist_settings(settings){message.append(" · préférences non enregistrées",crate::localization::status_template(" · préférences non enregistrées"),vec![]);}
                        }
                        self.as_mut().set_worker_status(message);
                        if let Some(report)=warning_report{self.as_mut().set_append_report(q(&report.to_string()));}
                    }
                    Ok(Outcome::DirectOpenFailed(report))=>{
                        self.as_mut().set_local_status(q("ITL non ouvert · original intact · export XML possible."));
                        self.as_mut().set_direct_open_failure(q(&report.to_string()));
                    }
                    Ok(Outcome::OpenDirect(path,message))=>{
                        self.as_mut().open_catalog_impl(&q(&path.to_string_lossy()),true);
                        self.as_mut().set_worker_status(message);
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
                        let label=if report["mode"]=="copy-organized"{crate::localization::status_template("copie(s) vérifiée(s)")}else{crate::localization::status_template("ajout(s)")};
                        self.as_mut().set_format_status(q(&format!("{} {label} · {} inchangé(s) · {} modifié(s) détecté(s) · {} anciennes références à vérifier · {} avertissements",
                            report["added"],report["unchanged"],report["changed"],report["unverified"],report["warning_count"])),crate::localization::status_template("%1 %2 · %3 inchangé(s) · %4 modifié(s) détecté(s) · %5 anciennes références à vérifier · %6 avertissements"),&[report["added"].to_string(),crate::localization::status_fragment(label),report["unchanged"].to_string(),report["changed"].to_string(),report["unverified"].to_string(),report["warning_count"].to_string()]);
                    }
                    Ok(Outcome::PlaylistImportReport(report))=>{self.as_mut().set_playlist_import_report(q(&report.to_string()));self.as_mut().set_local_status(q("Prévisualisation XML terminée · aucun fichier audio modifié."));}
                    Ok(Outcome::TriageReport(path,report))=>{
                        let locations=report.summary()["mode"]=="locations";
                        if self.rust().path.as_ref()==Some(&path){let summary=report.summary().to_string();self.as_mut().rust_mut().get_mut().triage_report=Some(Arc::new(report));self.as_mut().set_triage_summary(q(&summary));}
                        self.as_mut().set_local_status(q(if locations{crate::localization::status_template("Diagnostic terminé · présence / taille uniquement, aucun fichier audio lu.")}else{crate::localization::status_template("Diagnostic terminé · indices de doublons, aucune suppression automatique.")}));
                    }
                    Ok(Outcome::RemovalPreview(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().set_removal_preview(q(&report.to_string()));}
                        self.as_mut().set_local_status(q("Aperçu du retrait local prêt · aucun fichier modifié."));
                    }
                    Ok(Outcome::RemovalChanged(path,count,undo))=>{
                        if self.rust().path.as_ref()==Some(&path){
                            self.as_mut().refresh_after_track_removal(&path);
                            self.as_mut().set_removal_result(q(&serde_json::json!({"count":count,"undo":undo}).to_string()));
                        }
                        self.as_mut().set_format_status(q(&format!("{count} morceau(x) {} · fichiers et identités préservés.",if undo{crate::localization::status_template("rétabli(s)")}else{crate::localization::status_template("retiré(s) de la bibliothèque")})),crate::localization::status_template("%1 morceau(x) %2 · fichiers et identités préservés."),&[count.to_string(),crate::localization::status_fragment(if undo{crate::localization::status_template("rétabli(s)")}else{crate::localization::status_template("retiré(s) de la bibliothèque")})]);
                    }
                    Ok(Outcome::MetadataCandidates(path,id,values))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().set_metadata_candidates(q(&serde_json::json!({"track_id":id,"candidates":values}).to_string()));}
                        self.as_mut().set_local_status(q("Éditions MusicBrainz consultées · aucune modification automatique."));
                    }
                    Ok(Outcome::RecordingCandidates(path,seed,values))=>{
                        if self.rust().path.as_ref()==Some(&path)&&self.rust().reviewed_recommendation.as_ref().is_some_and(|(_,report)|report.seed_id==seed){
                            self.as_mut().set_recording_candidates(q(&serde_json::to_string(&values).unwrap_or_default()));
                        }
                        self.as_mut().set_local_status(q("Résultats MusicBrainz consultés · aucun identifiant associé automatiquement."));
                    }
                    Ok(Outcome::RecommendationPlaylistChanged(path,ordinal))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().update_playlist_ui(ordinal,true);}
                        self.as_mut().set_local_status(q("Liste de morceaux similaires prête · fichiers intacts."));
                    }
                    Ok(Outcome::RecommendationReport(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){
                            self.as_mut().set_recommendation_report(q(&serde_json::to_string(&report).unwrap_or_default()));
                            self.as_mut().rust_mut().get_mut().reviewed_recommendation=Some((path,report));
                        }
                        self.as_mut().set_local_status(q("Aperçu des recommandations prêt · aucune lecture lancée."));
                    }
                    Ok(Outcome::LocationsPreview(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().set_location_report(q(&report.to_string()));}
                        self.as_mut().set_local_status(q("Aperçu des emplacements prêt · présence des fichiers uniquement, aucun audio lu."));
                    }
                    Ok(Outcome::LocationsMapped(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){
                            let r=self.as_mut().rust_mut().get_mut();r.thumb_tx=None;r.thumb_queue=None;r.thumb_rx=None;r.thumb_waiting.clear();r.thumb_cache.clear();r.thumb_order.clear();
                            self.as_mut().set_album_thumbs(q("{}"));self.as_mut().set_thumbs_pending(false);
                            self.as_mut().request_playlist_summary();self.as_mut().refresh();self.as_mut().refresh_location_undo();self.as_mut().set_location_result(q(&report.to_string()));
                        }
                        self.as_mut().set_format_status(q(&format!("{} référence(s) associée(s) · {} inchangée(s) · médias et source d’origine intacts.",report["updated"],report["untouched"])),crate::localization::status_template("%1 référence(s) associée(s) · %2 inchangée(s) · médias et source d’origine intacts."),&[report["updated"].to_string(),report["untouched"].to_string()]);
                    }
                    Ok(Outcome::LocationsUndone(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){
                            let r=self.as_mut().rust_mut().get_mut();r.thumb_tx=None;r.thumb_queue=None;r.thumb_rx=None;r.thumb_waiting.clear();r.thumb_cache.clear();r.thumb_order.clear();
                            self.as_mut().set_album_thumbs(q("{}"));self.as_mut().set_thumbs_pending(false);
                            self.as_mut().request_playlist_summary();self.as_mut().refresh();self.as_mut().refresh_location_undo();self.as_mut().set_location_result(q(&report.to_string()));
                        }
                        self.as_mut().set_format_status(q(&format!("{} ancienne(s) référence(s) restaurée(s) · métadonnées et médias conservés.",report["restored"])),crate::localization::status_template("%1 ancienne(s) référence(s) restaurée(s) · métadonnées et médias conservés."),&[report["restored"].to_string()]);
                    }
                    Ok(Outcome::SearchOptimized(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().refresh()}
                        self.as_mut().set_format_status(q(&format!("Index de recherche optimisé · {} métadonnées · aucun fichier audio lu ou modifié.",report["metadata_records"])),crate::localization::status_template("Index de recherche optimisé · %1 métadonnées · aucun fichier audio lu ou modifié."),&[report["metadata_records"].to_string()])
                    }
                    Ok(Outcome::ImportedXmlPlaylist(id))=>{self.as_mut().update_playlist_ui(id,true);self.as_mut().set_local_status(q("Liste XML disponible dans le catalogue local, sans recopier les morceaux."));}
                    Ok(Outcome::ImportedNativePlaylist(id))=>{self.as_mut().update_playlist_ui(id,true);self.as_mut().set_local_status(q("Liste copiée dans la bibliothèque locale. Aucun appareil ni fichier audio modifié."));}
                    Ok(Outcome::IosRouteReport(report))=>{self.as_mut().set_ios_route_report(q(&report.to_string()));self.as_mut().set_local_status(q("Aperçu iPad → bibliothèque → iPod · lecture seule, aucune synchronisation matérielle")); }
                    Ok(Outcome::NativeStaticSmartReview(report))=>{self.as_mut().set_native_static_review(q(&report.to_string()));self.as_mut().set_format_status(q(&format!("Aperçu : {} morceau(x) · liste figée · aucune écriture",report["member_count"])),crate::localization::status_template("Aperçu : %1 morceau(x) · liste figée · aucune écriture"),&[report["member_count"].to_string()]);}
                    Ok(Outcome::IosReviewReport(report))=>{self.as_mut().set_ios_review_report(q(&report.to_string()));self.as_mut().set_local_status(q("Correspondances candidates calculées · vérification indépendante requise"));}
                    Ok(Outcome::IosSnapshotReport(report))=>{self.as_mut().set_ios_snapshot_report(q(&report.to_string()));self.as_mut().set_local_status(q("Copie Music examinée · aucune identité ni synchronisation matérielle validée"));}
                    Ok(Outcome::SelectionReport(report))=>{self.as_mut().set_selection_report(q(&report.to_string()));self.as_mut().set_local_status(q("Aperçu local calculé · aucun appareil cible ni transfert"));}
                    Ok(Outcome::UsbReport(report))=>{
                        self.as_mut().set_usb_report(q(&report.to_string()));
                        self.as_mut().set_local_status(q("Recherche USB terminée · aucun appairage ni session"));
                    }
                    Ok(Outcome::UsbModel(model))=>{
                        self.as_mut().set_usb_model(q(&model.to_string()));
                        self.as_mut().set_local_status(q("Informations modèle/OS en lecture seule · synchronisation bloquée"));
                    }
                    Ok(Outcome::LabReport(report)) => {
                        self.as_mut().set_lab_report(q(&report.to_string()));
                        self.as_mut().set_local_status(q("Laboratoire terminé · aucun appareil physique consulté"));
                    }
                    Ok(Outcome::LocalAudioInspected(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){
                            self.as_mut().set_local_audio_details(q(&report.to_string()));
                            self.as_mut().set_local_status(q("Inspection locale terminée · aucun média ni ITL modifié"));
                        }
                    }
                    Ok(Outcome::FileTextPreview(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().set_file_text_review(q(&report.to_string()));self.as_mut().set_local_status(q("Aperçu des balises vérifié · aucun fichier modifié."));}
                    }
                    Ok(Outcome::FileTextApplied(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().set_file_text_result(q(&report.to_string()));}
                        if report["changed"]==true{let backup=report["backup"].as_str().unwrap_or("");self.as_mut().set_format_status(q(&format!("Balises du fichier original modifiées; audio vérifié, catalogue inchangé. Sauvegarde : {}",backup)),crate::localization::status_template("Balises du fichier original modifiées; audio vérifié, catalogue inchangé. Sauvegarde : %1"),&[backup.to_string()]);}else{self.as_mut().set_local_status(q("Valeurs identiques; aucun fichier modifié."));}
                    }
                    Ok(Outcome::FileTextFailed(path,e))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().file_text_error(&e);}
                    }
                    Ok(Outcome::FileArtworkPreview(path,report,stage))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().rust_mut().get_mut().file_artwork_stage=stage;self.as_mut().set_file_artwork_review(q(&report.to_string()));self.as_mut().set_local_status(q("Aperçu du fichier original prêt; aucun média modifié."));}
                    }
                    Ok(Outcome::FileArtworkApplied(path,report))=>{
                        if self.rust().path.as_ref()==Some(&path){self.as_mut().reset_thumbnails();self.as_mut().set_file_artwork_result(q(&report.to_string()));}
                        if report["changed"]==true{let backup=report["backup"].as_str().unwrap_or("");self.as_mut().set_format_status(q(&format!("Pochette du fichier original modifiée et audio vérifié. Sauvegarde : {}",backup)),crate::localization::status_template("Pochette du fichier original modifiée et audio vérifié. Sauvegarde : %1"),&[backup.to_string()]);}else{self.as_mut().set_local_status(q("Pochette déjà identique; aucun fichier modifié."));}
                    }
                    Ok(Outcome::Done(message)) => self.as_mut().set_worker_status(message),
                    Ok(Outcome::Report(report, allowed, dest)) => {
                        self.as_mut().set_bridge_report(q(&report.to_string()));
                        self.as_mut().set_can_import_bridge(allowed);
                        if let Some(path) = dest {
                            self.as_mut().open_catalog(&q(&path.to_string_lossy()))
                        }
                    }
                    Err(e) => {
                        if let Some(tx)=self.as_mut().rust_mut().get_mut().queued_tx.take(){let _=rockdock::pending_playlists::finish(&tx.source,&tx.library_pid,&tx.id,false);
                            if let (Some(b),Some(path))=(self.rust().remote_bridge.as_ref(),self.rust().path.as_ref()){b.remote_resume_after_local_approval(path);}}
                        if let Some(request)=self.as_mut().rust_mut().get_mut().remote_tx.take(){if let Some(b)=self.rust().remote_bridge.as_ref(){b.remote_fail(&request)}}
                        if e.starts_with("Native media selection refused:"){
                            self.as_mut().set_native_media_review(q(&serde_json::json!({"blocked":true,"error":e}).to_string()));
                            self.as_mut().set_local_status(q("Ajout ITL refusé · sélectionnez manuellement des médias compatibles · originaux intacts."));
                        }else{self.as_mut().set_local_status(q(&e))}
                    }
                }
            }
            None => (),
        }
    }
}
