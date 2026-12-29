// SPDX-License-Identifier: AGPL-3.0-only
//! Native GTK4 desktop using RockDock's Rust catalog/index, not the Python
//! reference implementation. Device access is explicitly not implemented.
use gtk::{gio, glib, prelude::*};
use gtk4 as gtk;
use serde_json::Value;
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    sync::mpsc,
    thread,
    time::Duration,
};

const PAGE: usize = 100;
#[derive(Default)]
struct State {
    path: Option<PathBuf>,
    playlist: Option<usize>,
    offset: usize,
}
struct View {
    window: gtk::ApplicationWindow,
    state: RefCell<State>,
    store: gio::ListStore,
    search: gtk::SearchEntry,
    status: gtk::Label,
    heading: gtk::Label,
    previous: gtk::Button,
    next: gtk::Button,
    sidebar: gtk::Box,
    stack: gtk::Stack,
    source: RefCell<Option<PathBuf>>,
    snapshot: RefCell<Option<PathBuf>>,
    bridge_status: gtk::Label,
    import_button: gtk::Button,
    busy: Cell<bool>,
}
fn label(s: &str) -> gtk::Label {
    let v = gtk::Label::new(Some(s));
    v.set_xalign(0.0);
    v.set_wrap(true);
    v
}
fn button(s: &str) -> gtk::Button {
    gtk::Button::with_label(s)
}
fn file_chooser(
    window: &gtk::ApplicationWindow,
    title: &str,
    save: bool,
    callback: impl Fn(PathBuf) + 'static,
) {
    let dialog = gtk::FileChooserNative::builder()
        .title(title)
        .transient_for(window)
        .action(if save {
            gtk::FileChooserAction::Save
        } else {
            gtk::FileChooserAction::Open
        })
        .accept_label(if save { "Créer" } else { "Ouvrir" })
        .cancel_label("Annuler")
        .build();
    dialog.connect_response(move |dialog, response| {
        if response == gtk::ResponseType::Accept {
            if let Some(path) = dialog.file().and_then(|f| f.path()) {
                callback(path)
            }
        }
        dialog.destroy();
    });
    dialog.show();
}
fn background<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
    done: impl FnOnce(Result<T, String>) + 'static,
) {
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        let _ = send.send(work());
    });
    let mut done = Some(done);
    glib::timeout_add_local(Duration::from_millis(50), move || {
        match receive.try_recv() {
            Ok(result) => {
                if let Some(f) = done.take() {
                    f(result)
                };
                glib::ControlFlow::Break
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                if let Some(f) = done.take() {
                    f(Err("Opération interrompue".into()))
                };
                glib::ControlFlow::Break
            }
            Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
        }
    });
}
fn refresh(v: &Rc<View>) {
    let state = v.state.borrow();
    let Some(path) = &state.path else {
        v.status
            .set_text("Ouvrez un catalogue RockDock ou importez une copie XML.");
        return;
    };
    let query = v.search.text();
    let result = match state.playlist {
        None => crate::catalog::page(path, PAGE, state.offset, &query),
        Some(id) => crate::catalog::playlist_page(path, id, PAGE, state.offset, &query),
    };
    match result {
        Ok(data) => {
            let rows = data["rows"].as_array().cloned().unwrap_or_default();
            v.store.remove_all();
            for row in &rows {
                v.store.append(&glib::BoxedAnyObject::new(row.clone()))
            }
            let count = data["library_count"].as_u64().unwrap_or(0);
            v.previous.set_sensitive(state.offset > 0);
            v.next
                .set_sensitive(rows.len() == PAGE && (state.offset + PAGE) < count as usize);
            v.status.set_text(&format!("{} morceau(x) dans la bibliothèque ou liste · page {} · {} affiché(s) · lecture seule",count,state.offset/PAGE+1,rows.len()));
        }
        Err(e) => {
            v.status.set_text(&e);
            v.store.remove_all();
        }
    }
}
fn show_catalogue(v: &Rc<View>, path: PathBuf) {
    let lists = match crate::catalog::playlists(&path) {
        Ok(v) => v,
        Err(e) => {
            v.status.set_text(&e);
            return;
        }
    };
    *v.state.borrow_mut() = State {
        path: Some(path),
        ..Default::default()
    };
    while let Some(child) = v.sidebar.first_child() {
        v.sidebar.remove(&child)
    }
    let all = button("♫  Morceaux");
    {
        let v = Rc::downgrade(v);
        all.connect_clicked(move |_| {
            if let Some(v) = v.upgrade() {
                v.state.borrow_mut().playlist = None;
                v.state.borrow_mut().offset = 0;
                v.heading.set_text("Morceaux");
                v.stack.set_visible_child_name("library");
                refresh(&v)
            }
        });
    }
    v.sidebar.append(&all);
    v.sidebar.append(&label("LISTES DE LECTURE"));
    if let Some(lists) = lists.as_array() {
        for playlist in lists {
            let Some(id) = playlist
                .get("ordinal")
                .and_then(Value::as_str)
                .and_then(|s| s.parse::<usize>().ok())
            else {
                continue;
            };
            let name = playlist
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Sans nom")
                .to_owned();
            let b = button(&format!(
                "♫  {name} · {}",
                playlist.get("count").and_then(Value::as_str).unwrap_or("?")
            ));
            let weak = Rc::downgrade(v);
            b.connect_clicked(move |_| {
                if let Some(v) = weak.upgrade() {
                    v.state.borrow_mut().playlist = Some(id);
                    v.state.borrow_mut().offset = 0;
                    v.heading.set_text(&name);
                    v.stack.set_visible_child_name("library");
                    refresh(&v)
                }
            });
            // Sidebar itself is scrollable; playlist identities and original
            // membership order come from SQLite, not from button labels.
            v.sidebar.append(&b);
        }
    }
    v.heading.set_text("Morceaux");
    v.stack.set_visible_child_name("library");
    refresh(v);
}
fn import_xml(v: &Rc<View>, source: PathBuf) {
    let q = Rc::clone(v);
    file_chooser(
        &v.window,
        "Créer un nouveau catalogue SQLite",
        true,
        move |dest| {
            if q.busy.replace(true) {
                return;
            }
            q.status.set_text("Importation et indexation…");
            let source = source.clone();
            let q = Rc::clone(&q);
            let dest2 = dest.clone();
            background(
                move || {
                    let library = crate::import_xml(&source)?;
                    crate::catalog::build_catalog(&library, &dest2)?;
                    Ok(dest2)
                },
                move |res| {
                    q.busy.set(false);
                    match res {
                        Ok(path) => show_catalogue(&q, path),
                        Err(e) => q.status.set_text(&e),
                    }
                },
            );
        },
    );
}
fn bridge_run(v: &Rc<View>, dest: Option<PathBuf>) {
    let (Some(source), Some(snapshot)) = (v.source.borrow().clone(), v.snapshot.borrow().clone())
    else {
        v.bridge_status
            .set_text("Choisissez d’abord une copie XML et un instantané JSON normalisé.");
        return;
    };
    if v.busy.replace(true) {
        return;
    }
    v.import_button.set_sensitive(false);
    v.bridge_status
        .set_text("Analyse des identités de morceau et de l’ordre de la liste…");
    let q = Rc::clone(v);
    background(
        move || {
            let plan = crate::bridge::plan_from_files(&source, &snapshot)?;
            if let Some(ref out) = dest {
                let lib = plan
                    .derived_library
                    .as_ref()
                    .ok_or("Import bloqué : aucune modification")?;
                crate::catalog::build_catalog(lib, out)?;
            }
            Ok((plan.report, plan.derived_library.is_some(), dest))
        },
        move |res| {
            q.busy.set(false);
            match res {
                Ok((report, allowed, dest)) => {
                    let state = report["local_import"].as_str().unwrap_or("inconnu");
                    let description = format!(
                        "Liste : {}\nMembres : {}\nImport local : {}\nMorceaux à transférer (prévision) : {}\nAction cible : {}\nSans accès USB : aucun appareil ni fichier musical modifié.",
                        report["playlist_title"].as_str().unwrap_or("Sans nom"),
                        report["member_count"],
                        state,
                        report["unique_host_tracks_requiring_transfer"],
                        report["target_playlist_action"]
                            .as_str()
                            .unwrap_or("inconnu")
                    );
                    q.bridge_status.set_text(&description);
                    q.import_button.set_sensitive(allowed);
                    if let Some(path) = dest {
                        show_catalogue(&q, path)
                    }
                }
                Err(e) => q.bridge_status.set_text(&e),
            }
        },
    );
}
fn build_window(app: &gtk::Application, catalog: Option<&PathBuf>) {
    let started = std::time::Instant::now();
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("RockDock · Bibliothèque musicale")
        .default_width(1180)
        .default_height(740)
        .build();
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let top = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    top.set_margin_top(12);
    top.set_margin_bottom(12);
    top.set_margin_start(16);
    top.set_margin_end(16);
    let brand = label("◉  RockDock");
    brand.add_css_class("title-1");
    top.append(&brand);
    for t in ["⏮", "▶", "⏭"] {
        let b = button(t);
        b.set_sensitive(false);
        b.set_tooltip_text(Some("Lecture non implémentée"));
        top.append(&b)
    }
    let now = label("Bibliothèque musicale · Lecture seule");
    now.set_hexpand(true);
    now.set_halign(gtk::Align::Center);
    top.append(&now);
    let search = gtk::SearchEntry::builder()
        .placeholder_text("Rechercher…")
        .build();
    top.append(&search);
    let about = button("À propos");
    top.append(&about);
    root.append(&top);
    root.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    let center = gtk::Paned::new(gtk::Orientation::Horizontal);
    center.set_vexpand(true);
    center.set_position(250);
    let left = gtk::Box::new(gtk::Orientation::Vertical, 8);
    left.set_margin_start(10);
    left.set_margin_end(10);
    left.set_margin_top(12);
    left.set_margin_bottom(12);
    let back = button("Bibliothèque");
    left.append(&back);
    let open = button("Ouvrir un catalogue…");
    let import = button("Importer XML…");
    left.append(&open);
    left.append(&import);
    let sidebar = gtk::Box::new(gtk::Orientation::Vertical, 5);
    sidebar.append(&label("BIBLIOTHÈQUE"));
    let scroll = gtk::ScrolledWindow::builder()
        .child(&sidebar)
        .vexpand(true)
        .build();
    left.append(&scroll);
    left.append(&label("APPAREILS"));
    let device = button("Gestion des appareils");
    left.append(&device);
    left.append(&label("Détection USB non disponible"));
    center.set_start_child(Some(&left));
    let stack = gtk::Stack::new();
    let right = gtk::Box::new(gtk::Orientation::Vertical, 10);
    right.set_margin_top(16);
    right.set_margin_bottom(12);
    right.set_margin_start(18);
    right.set_margin_end(18);
    let heading = label("Morceaux");
    heading.add_css_class("title-1");
    right.append(&heading);
    let store = gio::ListStore::new::<glib::BoxedAnyObject>();
    let select = gtk::SingleSelection::new(Some(store.clone()));
    let table = gtk::ColumnView::new(Some(select));
    table.set_show_row_separators(true);
    table.set_show_column_separators(true);
    for (key, title, width) in [
        ("title", "Titre", 260),
        ("artist", "Artiste", 200),
        ("album", "Album", 200),
        ("track_id", "ID source", 100),
        ("persistent_id", "ID persistant", 220),
    ] {
        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup(|_, item| {
            if let Some(li) = item.downcast_ref::<gtk::ListItem>() {
                let text = label("");
                text.set_ellipsize(gtk::pango::EllipsizeMode::End);
                text.set_wrap(false);
                li.set_child(Some(&text));
            }
        });
        factory.connect_bind(move |_, item| {
            if let Some(li) = item.downcast_ref::<gtk::ListItem>() {
                if let (Some(child), Some(obj)) = (
                    li.child().and_downcast::<gtk::Label>(),
                    li.item().and_downcast::<glib::BoxedAnyObject>(),
                ) {
                    let row = obj.borrow::<Value>();
                    child.set_text(row.get(key).and_then(Value::as_str).unwrap_or(""));
                }
            }
        });
        let col = gtk::ColumnViewColumn::new(Some(title), Some(factory));
        col.set_fixed_width(width);
        col.set_resizable(true);
        table.append_column(&col);
    }
    let ts = gtk::ScrolledWindow::builder()
        .child(&table)
        .vexpand(true)
        .hexpand(true)
        .build();
    right.append(&ts);
    let paging = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let previous = button("← Précédent");
    let next = button("Suivant →");
    previous.set_sensitive(false);
    next.set_sensitive(false);
    paging.append(&previous);
    paging.append(&next);
    right.append(&paging);
    stack.add_named(&right, Some("library"));
    let bridge = gtk::Box::new(gtk::Orientation::Vertical, 12);
    bridge.set_margin_top(20);
    bridge.set_margin_bottom(16);
    bridge.set_margin_start(22);
    bridge.set_margin_end(22);
    let title = label("Gestion des appareils");
    title.add_css_class("title-1");
    bridge.append(&title);
    bridge.append(&label("USB · Non implémenté. Aucun iPad ou iPod n’est connecté ni simulé. Les prochaines validations se feront en lecture seule."));
    bridge.append(&label(
        "Parcours hors ligne : iPad → bibliothèque locale → aperçu iPod touch",
    ));
    let choose_xml = button("1. Choisir une copie XML exportée");
    let choose_snapshot = button("2. Choisir un instantané JSON normalisé");
    let preview = button("3. Prévisualiser");
    let import_button = button("4. Importer vers un nouveau catalogue SQLite");
    import_button.set_sensitive(false);
    bridge.append(&choose_xml);
    bridge.append(&choose_snapshot);
    bridge.append(&preview);
    bridge.append(&import_button);
    let bridge_status = label(
        "Aucune source choisie. Cette fonction accepte des instantanés de test, pas un appareil Apple direct.",
    );
    bridge.append(&bridge_status);
    let sync = button("Synchroniser vers l’iPod");
    sync.set_sensitive(false);
    bridge.append(&sync);
    stack.add_named(&bridge, Some("devices"));
    stack.set_visible_child_name("library");
    center.set_end_child(Some(&stack));
    root.append(&center);
    let status = label("Ouvrez un catalogue RockDock ou importez une copie XML.");
    status.set_margin_start(16);
    status.set_margin_end(16);
    status.set_margin_top(8);
    status.set_margin_bottom(8);
    root.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    root.append(&status);
    window.set_child(Some(&root));
    let v = Rc::new(View {
        window: window.clone(),
        state: RefCell::new(State::default()),
        store,
        search,
        status,
        heading,
        previous,
        next,
        sidebar,
        stack,
        source: RefCell::new(None),
        snapshot: RefCell::new(None),
        bridge_status,
        import_button,
        busy: Cell::new(false),
    });
    {
        let q = Rc::clone(&v);
        open.connect_clicked(move |_| {
            let q2 = Rc::clone(&q);
            file_chooser(&q.window, "Ouvrir un catalogue SQLite", false, move |p| {
                show_catalogue(&q2, p)
            })
        });
    }
    {
        let q = Rc::clone(&v);
        import.connect_clicked(move |_| {
            let q2 = Rc::clone(&q);
            file_chooser(
                &q.window,
                "Choisir un export XML (copie)",
                false,
                move |p| import_xml(&q2, p),
            )
        });
    }
    {
        let q = Rc::clone(&v);
        device.connect_clicked(move |_| q.stack.set_visible_child_name("devices"));
    }
    {
        let q = Rc::clone(&v);
        v.search.connect_search_changed(move |_| {
            q.state.borrow_mut().offset = 0;
            refresh(&q)
        });
    }
    {
        let q = Rc::clone(&v);
        v.previous.connect_clicked(move |_| {
            let off = q.state.borrow().offset;
            q.state.borrow_mut().offset = off.saturating_sub(PAGE);
            refresh(&q)
        });
    }
    {
        let q = Rc::clone(&v);
        v.next.connect_clicked(move |_| {
            q.state.borrow_mut().offset += PAGE;
            refresh(&q)
        });
    }
    {
        let q = Rc::clone(&v);
        choose_xml.connect_clicked(move |_| {
            let q2 = Rc::clone(&q);
            file_chooser(&q.window, "Choisir une copie XML", false, move |p| {
                *q2.source.borrow_mut() = Some(p);
                q2.import_button.set_sensitive(false);
                q2.bridge_status
                    .set_text("Copie XML sélectionnée. Prévisualisez avant d’importer.")
            })
        });
    }
    {
        let q = Rc::clone(&v);
        choose_snapshot.connect_clicked(move |_| {
            let q2 = Rc::clone(&q);
            file_chooser(&q.window, "Choisir un instantané JSON", false, move |p| {
                *q2.snapshot.borrow_mut() = Some(p);
                q2.import_button.set_sensitive(false);
                q2.bridge_status
                    .set_text("Instantané sélectionné. Prévisualisez avant d’importer.")
            })
        });
    }
    {
        let q = Rc::clone(&v);
        preview.connect_clicked(move |_| bridge_run(&q, None));
    }
    {
        let q = Rc::clone(&v);
        v.import_button.connect_clicked(move |_| {
            let q2 = Rc::clone(&q);
            file_chooser(
                &q.window,
                "Créer un nouveau catalogue local",
                true,
                move |p| bridge_run(&q2, Some(p)),
            )
        });
    }
    {
        let q = Rc::clone(&v);
        back.connect_clicked(move |_| q.stack.set_visible_child_name("library"));
    }
    {
        let q = Rc::clone(&v);
        about.connect_clicked(move |_|{
        let dialog=gtk::AboutDialog::builder().transient_for(&q.window).modal(true)
            .program_name("RockDock").version("0.2.0-alpha.2").license_type(gtk::License::Agpl30Only)
            .comments("Conçu par Marc-André Legault et développé avec l’assistance des outils d’IA d’OpenAI : ChatGPT, Codex et Dot.
Projet indépendant, non affilié à Apple.").build();
        dialog.present();
    });
    }
    window.present();
    if let Some(path) = catalog {
        show_catalogue(&v, path.clone());
    }
    // Explicit test-only path. Launch in a separate headless display backend,
    // open a synthetic catalog, check bounded UI view population, then quit.
    if let Ok(path) = std::env::var("ROCKDOCK_UI_SMOKE_CATALOG") {
        show_catalogue(&v, PathBuf::from(path));
        assert!(v.store.n_items() > 0);
        println!(
            "Activation window + first page model: {} ms",
            started.elapsed().as_millis()
        );
        let start_search = std::time::Instant::now();
        v.search.set_text("Same Title");
        refresh(&v);
        assert_eq!(v.store.n_items(), 2);
        println!(
            "Search model update: {} ms",
            start_search.elapsed().as_millis()
        );
        v.search.set_text("");
        refresh(&v);
        // In our fixture the second list is the imported iPad list, with
        // four entries and intentional repeated items.
        if v.store.n_items() == 3 {
            v.state.borrow_mut().playlist = Some(1);
            refresh(&v);
            assert_eq!(v.store.n_items(), 4);
            v.stack.set_visible_child_name("devices");
            assert_eq!(v.stack.visible_child_name().as_deref(), Some("devices"));
        }
        let app = app.clone();
        glib::timeout_add_local_once(Duration::from_millis(150), move || app.quit());
    }
}
pub fn run(catalog: Option<PathBuf>) {
    let app = gtk::Application::builder()
        .application_id("org.rockdock.Desktop")
        .build();
    app.connect_activate(move |app| build_window(app, catalog.as_ref()));
    app.run_with_args::<&str>(&["rockdock"]);
}
