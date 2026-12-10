// SPDX-FileCopyrightText: 2022  Emmanuele Bassi
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Instant,
};

use adw::subclass::prelude::*;
use glib::{clone, closure_local};
use gtk::{gdk, gio, glib, prelude::*, CompositeTemplate};
use log::debug;

use crate::{
    audio::{AudioPlayer, RepeatMode, ReplayGainMode, Song},
    config::APPLICATION_ID,
    drag_overlay::DragOverlay,
    i18n::{i18n, i18n_k, ni18n_f, ni18n_k},
    playback_control::PlaybackControl,
    playlist_view::PlaylistView,
    queue_row::QueueRow,
    search::FuzzyFilter,
    song_cover::SongCover,
    song_details::SongDetails,
    sort::FuzzySorter,
    utils,
    volume_control::VolumeControl,
    waveform_view::WaveformView,
};

pub enum WindowMode {
    InitialView,
    MainView,
}

mod imp {
    use glib::{ParamSpec, ParamSpecBoolean, ParamSpecEnum, Value};
    use once_cell::sync::Lazy;

    use super::*;

    #[derive(CompositeTemplate)]
    #[template(resource = "/io/bassi/Amberol/window.ui")]
    pub struct Window {
        // Template widgets
        #[template_child]
        pub drag_overlay: TemplateChild<DragOverlay>,
        #[template_child]
        pub toast_overlay: TemplateChild<adw::ToastOverlay>,
        #[template_child]
        pub main_stack: TemplateChild<gtk::Stack>,
        #[template_child]
        pub status_page: TemplateChild<adw::StatusPage>,
        #[template_child]
        pub song_cover: TemplateChild<SongCover>,
        #[template_child]
        pub song_details: TemplateChild<SongDetails>,
        #[template_child]
        pub position_box: TemplateChild<gtk::Box>,
        #[template_child]
        pub time_box: TemplateChild<gtk::CenterBox>,
        #[template_child]
        pub waveform_view: TemplateChild<WaveformView>,
        #[template_child]
        pub elapsed_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub remaining_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub playback_control: TemplateChild<PlaybackControl>,
        #[template_child]
        pub split_view: TemplateChild<adw::OverlaySplitView>,
        #[template_child]
        pub playlist_view: TemplateChild<PlaylistView>,
        #[template_child]
        pub add_folder_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub restore_playlist_button: TemplateChild<gtk::Button>,

        pub provider: gtk::CssProvider,
        pub ui_scale_provider: gtk::CssProvider,
        pub settings: gio::Settings,

        pub playlist_shuffled: Cell<bool>,
        pub playlist_visible: Cell<bool>,
        pub playlist_selection: Cell<bool>,
        pub playlist_search: Cell<bool>,
        pub replaygain_mode: Cell<ReplayGainMode>,

        pub playlist_filtermodel: RefCell<Option<gio::ListModel>>,

        pub notify_playing_id: RefCell<Option<glib::SignalHandlerId>>,
        pub notify_position_id: RefCell<Option<glib::SignalHandlerId>>,
        pub notify_song_id: RefCell<Option<glib::SignalHandlerId>>,
        pub notify_cover_id: RefCell<Option<glib::SignalHandlerId>>,
        pub notify_nsongs_id: RefCell<Option<glib::SignalHandlerId>>,
        pub notify_current_id: RefCell<Option<glib::SignalHandlerId>>,
        pub notify_peaks_id: RefCell<Option<glib::SignalHandlerId>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Window {
        const NAME: &'static str = "AmberolWindow";
        type Type = super::Window;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);

            klass.install_action("win.play", None, move |win, _, _| {
                debug!("Window::win.play()");
                if let Some(p) = win.player() {
                    p.toggle_play();
                }
            });
            klass.install_action("win.seek-backwards", None, move |win, _, _| {
                debug!("Window::win.seek-backwards");
                if let Some(p) = win.player() {
                    p.seek_backwards();
                }
            });
            klass.install_action("win.seek-forward", None, move |win, _, _| {
                debug!("Window::win.seek-forward");
                if let Some(p) = win.player() {
                    p.seek_forward();
                }
            });
            klass.install_action("win.previous", None, move |win, _, _| {
                debug!("Window::win.previous()");
                if let Some(p) = win.player() {
                    p.skip_previous();
                }
            });
            klass.install_action("win.next", None, move |win, _, _| {
                debug!("Window::win.next()");
                if let Some(p) = win.player() {
                    p.skip_next();
                }
            });
            klass.install_action("queue.repeat-mode", None, move |win, _, _| {
                debug!("Window::queue.repeat()");
                if let Some(p) = win.player() {
                    p.toggle_repeat_mode();
                }
            });
            klass.install_action("queue.add-song", None, move |win, _, _| {
                debug!("Window::win.add-song()");
                win.add_song();
            });
            klass.install_action("queue.add-folder", None, move |win, _, _| {
                debug!("Window::win.add-folder()");
                win.add_folder();
            });
            klass.install_action("queue.restore-playlist", None, move |win, _, _| {
                debug!("Window::queue.restore-playlist()");
                win.restore_playlist();
            });
            klass.install_action("win.copy", None, move |win, _, _| {
                debug!("Window::win.copy()");
                win.copy_song();
            });
            klass.install_action("queue.clear", None, move |win, _, _| {
                debug!("Window::queue.clear()");
                win.clear_queue();
            });
            klass.install_action("queue.refresh", None, move |win, _, _| {
                debug!("Window::queue.refresh()");
                win.refresh_music_folders();
            });
            klass.install_action(
                "queue.sort",
                Some(glib::VariantTy::STRING),
                move |win, _, param| {
                    if let Some(mode) = param.and_then(String::from_variant) {
                        use crate::audio::SortOrder;
                        let (order, label) = match mode.as_str() {
                            "title-asc" => (SortOrder::TitleAsc, "Title (A → Z)"),
                            "title-desc" => (SortOrder::TitleDesc, "Title (Z → A)"),
                            "artist-asc" => (SortOrder::ArtistAsc, "Artist (A → Z)"),
                            "album-asc" => (SortOrder::AlbumAsc, "Album (A → Z)"),
                            "duration-asc" => (SortOrder::DurationAsc, "Duration (Shortest First)"),
                            "duration-desc" => (SortOrder::DurationDesc, "Duration (Longest First)"),
                            _ => return,
                        };
                        if win.playlist_shuffled() {
                            win.set_playlist_shuffled(false);
                        }
                        if let Some(player) = win.player() {
                            player.queue().sort_by(order);
                            utils::store_playlist(player.queue());
                            win.add_toast(format!("Sorted by {}", label));
                        }
                    }
                },
            );
            klass.install_property_action("queue.toggle", "playlist-visible");
            klass.install_property_action("queue.shuffle", "playlist-shuffled");
            klass.install_property_action("queue.select", "playlist-selection");
            klass.install_property_action("queue.search", "playlist-search");
            klass.install_property_action("win.replaygain", "replaygain-mode");

            klass.install_action(
                "win.skip-to",
                Some(glib::VariantTy::UINT32),
                move |win, _, param| {
                    if let Some(pos) = param.and_then(u32::from_variant) {
                        if let Some(player) = win.player() {
                            player.skip_to(pos);
                            player.play();
                        }
                    }
                },
            );
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }

        fn new() -> Self {
            Self {
                song_details: TemplateChild::default(),
                song_cover: TemplateChild::default(),
                split_view: TemplateChild::default(),
                toast_overlay: TemplateChild::default(),
                drag_overlay: TemplateChild::default(),
                playback_control: TemplateChild::default(),
                position_box: TemplateChild::default(),
                time_box: TemplateChild::default(),
                waveform_view: TemplateChild::default(),
                elapsed_label: TemplateChild::default(),
                remaining_label: TemplateChild::default(),
                main_stack: TemplateChild::default(),
                status_page: TemplateChild::default(),
                add_folder_button: TemplateChild::default(),
                restore_playlist_button: TemplateChild::default(),
                playlist_view: TemplateChild::default(),
                playlist_shuffled: Cell::new(false),
                playlist_visible: Cell::new(true),
                playlist_selection: Cell::new(false),
                playlist_search: Cell::new(false),
                playlist_filtermodel: RefCell::default(),
                replaygain_mode: Cell::new(ReplayGainMode::default()),
                provider: gtk::CssProvider::new(),
                ui_scale_provider: gtk::CssProvider::new(),
                settings: utils::settings_manager(),
                notify_playing_id: RefCell::new(None),
                notify_position_id: RefCell::new(None),
                notify_song_id: RefCell::new(None),
                notify_cover_id: RefCell::new(None),
                notify_nsongs_id: RefCell::new(None),
                notify_current_id: RefCell::new(None),
                notify_peaks_id: RefCell::new(None),
            }
        }
    }

    impl ObjectImpl for Window {
        fn constructed(&self) {
            self.parent_constructed();

            if APPLICATION_ID.ends_with("Devel") {
                self.obj().add_css_class("devel");
            }
        }

        fn properties() -> &'static [ParamSpec] {
            static PROPERTIES: Lazy<Vec<ParamSpec>> = Lazy::new(|| {
                vec![
                    ParamSpecBoolean::builder("playlist-shuffled").build(),
                    ParamSpecBoolean::builder("playlist-visible").build(),
                    ParamSpecBoolean::builder("playlist-selection").build(),
                    ParamSpecBoolean::builder("playlist-search").build(),
                    ParamSpecEnum::builder::<ReplayGainMode>("replaygain-mode").build(),
                ]
            });
            PROPERTIES.as_ref()
        }

        fn set_property(&self, _id: usize, value: &Value, pspec: &ParamSpec) {
            let obj = self.obj();
            match pspec.name() {
                "playlist-shuffled" => obj.set_playlist_shuffled(value.get::<bool>().unwrap()),
                "playlist-visible" => obj.set_playlist_visible(value.get::<bool>().unwrap()),
                "playlist-selection" => obj.set_playlist_selection(value.get::<bool>().unwrap()),
                "playlist-search" => obj.set_playlist_search(value.get::<bool>().unwrap()),
                "replaygain-mode" => obj.set_replaygain(value.get::<ReplayGainMode>().unwrap()),
                _ => unimplemented!(),
            }
        }

        fn property(&self, _id: usize, pspec: &ParamSpec) -> Value {
            let obj = self.obj();
            match pspec.name() {
                "playlist-shuffled" => obj.playlist_shuffled().to_value(),
                "playlist-visible" => obj.playlist_visible().to_value(),
                "playlist-selection" => obj.playlist_selection().to_value(),
                "playlist-search" => obj.playlist_search().to_value(),
                "replaygain-mode" => obj.replaygain().to_value(),
                _ => unimplemented!(),
            }
        }
    }

    impl WidgetImpl for Window {}
    impl WindowImpl for Window {}
    impl ApplicationWindowImpl for Window {}
    impl AdwApplicationWindowImpl for Window {}
}

glib::wrapper! {
    pub struct Window(ObjectSubclass<imp::Window>)
        @extends gtk::Widget, gtk::Window, gtk::ApplicationWindow, adw::ApplicationWindow,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl Window {
    pub fn new<P: IsA<gtk::Application>>(application: &P) -> Self {
        let win = glib::Object::builder::<Window>()
            .property("application", application)
            .build();

        win.setup_waveform();
        win.setup_actions();
        win.setup_keyboard_shortcuts();
        win.setup_playlist();
        crate::sidebar_views::setup_sidebar_views(&win);
        win.setup_drop_target();
        win.setup_provider();
        let initial_scale = win.imp().settings.int("ui-scale").clamp(100, 160) as u32;
        win.apply_ui_scale(initial_scale);
        win.bind_state();
        win.bind_queue();
        win.connect_signals();
        win.restore_window_state();
        win.set_initial_state();

        win
    }

    pub fn playlist_view(&self) -> PlaylistView {
        self.imp().playlist_view.get()
    }

    pub fn player(&self) -> Option<Rc<AudioPlayer>> {
        if let Some(app) = self.application() {
            let player = app
                .downcast::<crate::application::Application>()
                .unwrap()
                .player();
            return Some(player);
        }

        None
    }

    fn setup_actions(&self) {
        let enable_recoloring = self.imp().settings.boolean("enable-recoloring");
        self.add_action_entries([gio::ActionEntry::builder("enable-recoloring")
            .state(enable_recoloring.to_variant())
            .activate(|this: &Window, action, _| {
                let state = action.state().unwrap();
                let action_state: bool = state.get().unwrap();
                let enable_recoloring = !action_state;
                action.set_state(&enable_recoloring.to_variant());

                this.imp()
                    .settings
                    .set_boolean("enable-recoloring", enable_recoloring)
                    .expect("Unable to store setting");
            })
            .build()]);

        let ui_scale = self.imp().settings.int("ui-scale").clamp(100, 160);
        self.add_action_entries([gio::ActionEntry::builder("ui-scale")
            .parameter_type(Some(glib::VariantTy::STRING))
            .state(ui_scale.to_string().to_variant())
            .activate(|this: &Window, action, param| {
                if let Some(val_str) = param.and_then(|v| v.get::<String>()) {
                    if let Ok(percent) = val_str.parse::<u32>() {
                        let clamped = percent.clamp(100, 160);
                        action.set_state(&clamped.to_string().to_variant());
                        let _ = this.imp().settings.set_int("ui-scale", clamped as i32);
                        this.apply_ui_scale(clamped);
                    }
                }
            })
            .build()]);
    }

    fn setup_keyboard_shortcuts(&self) {
        let controller = gtk::EventControllerKey::new();
        controller.set_propagation_phase(gtk::PropagationPhase::Capture);
        controller.connect_key_pressed(clone!(@weak self as win => @default-return glib::Propagation::Proceed, move |_, key, _, modifier| {
            let no_mods = !modifier.intersects(
                gdk::ModifierType::CONTROL_MASK
                    | gdk::ModifierType::ALT_MASK
                    | gdk::ModifierType::SUPER_MASK,
            );
            if key == gdk::Key::space && no_mods {
                // Allow normal space typing when the user is typing in a text/search box
                if let Some(focus) = gtk::prelude::GtkWindowExt::focus(&win) {
                    if focus.is::<gtk::Text>()
                        || focus.is::<gtk::Editable>()
                        || focus.is::<gtk::Entry>()
                        || focus.is::<gtk::SearchEntry>()
                    {
                        return glib::Propagation::Proceed;
                    }
                }
                if let Some(player) = win.player() {
                    player.toggle_play();
                }
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        }));
        self.add_controller(controller);
    }

    fn setup_waveform(&self) {
        if let Some(player) = self.player() {
            let peaks = player.waveform_generator().peaks();
            self.imp().waveform_view.set_peaks(peaks);

            let notify_peaks_id = player.waveform_generator().connect_notify_local(
                Some("has-peaks"),
                clone!(@weak self as win => move |gen, _| {
                    let peaks = gen.peaks();
                    win.imp().waveform_view.set_peaks(peaks);
                }),
            );
            self.imp().notify_peaks_id.replace(Some(notify_peaks_id));
        }
    }

    fn unbind_waveform(&self) {
        if let Some(player) = self.player() {
            if let Some(id) = self.imp().notify_peaks_id.take() {
                player.waveform_generator().disconnect(id);
            }
        }
    }

    fn restore_window_state(&self) {
        let settings = utils::settings_manager();
        let scale = settings.int("ui-scale").clamp(100, 160) as f64 / 100.0;
        let min_w = (760.0 * scale).round() as i32;
        let min_h = (540.0 * scale).round() as i32;
        let width = settings.int("window-width").max(min_w);
        let height = settings.int("window-height").max(min_h);
        self.set_default_size(width, height);
    }

    fn reset_queue(&self) {
        self.set_playlist_visible(false);
        self.set_playlist_shuffled(false);
        self.set_playlist_selection(false);
        self.update_style(None);
    }

    fn clear_queue(&self) {
        if let Some(p) = self.player() {
            p.clear_queue();
        }
        let _ = utils::settings_manager().set_strv("music-folders", &[] as &[&str]);
    }

    fn playlist_visible(&self) -> bool {
        self.imp().playlist_visible.get()
    }

    fn set_playlist_visible(&self, visible: bool) {
        if visible != self.imp().playlist_visible.replace(visible) {
            self.imp().split_view.set_show_sidebar(visible);
            self.notify("playlist-visible");
        }
    }

    fn playlist_shuffled(&self) -> bool {
        self.imp().playlist_shuffled.get()
    }

    fn set_playlist_shuffled(&self, shuffled: bool) {
        let imp = self.imp();

        if shuffled != imp.playlist_shuffled.replace(shuffled) {
            if let Some(player) = self.player() {
                let queue = player.queue();
                let state = player.state();
                let reset_song = queue.is_first_song() && !state.playing();

                queue.set_shuffled(shuffled);

                if reset_song {
                    player.skip_to(0);
                }
            }

            self.notify("playlist-shuffled");
        }
    }

    fn playlist_selection(&self) -> bool {
        self.imp().playlist_selection.get()
    }

    fn set_playlist_selection(&self, selection: bool) {
        let imp = self.imp();

        if selection != imp.playlist_selection.replace(selection) {
            if !selection {
                if let Some(player) = self.player() {
                    let queue = player.queue();
                    queue.unselect_all_songs();
                }
            }

            self.imp()
                .playlist_view
                .queue_actionbar()
                .set_revealed(selection);

            self.notify("playlist-selection");
        }
    }

    fn playlist_search(&self) -> bool {
        self.imp().playlist_search.get()
    }

    fn set_playlist_search(&self, search: bool) {
        let imp = self.imp();

        if search != imp.playlist_search.replace(search) {
            imp.playlist_view.set_search(search);
            self.notify("playlist-search");
        }
    }

    fn add_song(&self) {
        let ctx = glib::MainContext::default();
        ctx.spawn_local(clone!(@weak self as win => async move {
            let filters = gio::ListStore::new::<gtk::FileFilter>();
            let filter = gtk::FileFilter::new();
            gtk::FileFilter::set_name(&filter, Some(&i18n("Audio files")));
            filter.add_mime_type("audio/*");
            filters.append(&filter);

            let dialog = gtk::FileDialog::builder()
                .accept_label(i18n("_Add Song"))
                .filters(&filters)
                .modal(true)
                .title(i18n("Open File"))
                .build();

            if let Ok(files) = dialog.open_multiple_future(Some(&win)).await {
                if files.n_items() == 0 {
                    win.add_toast(i18n("Unable to access files"));
                } else {
                    win.add_files_to_queue(&files);
                }
            }
        }));
    }

    fn add_folder(&self) {
        let ctx = glib::MainContext::default();
        ctx.spawn_local(clone!(@weak self as win => async move {
            let dialog = gtk::FileDialog::builder()
                .accept_label(i18n("_Add Folder"))
                .modal(true)
                .title(i18n("Open Folder"))
                .build();

            if let Ok(files) = dialog.select_multiple_folders_future(Some(&win)).await {
                if files.n_items() == 0 {
                    win.add_toast(i18n("Unable to access files"));
                } else {
                    win.record_music_folders(&files);
                    win.add_files_to_queue(&files);
                }
            }
        }));
    }

    fn record_music_folders(&self, files: &gio::ListModel) {
        let settings = utils::settings_manager();
        let queue_empty = self.player().map(|p| p.queue().is_empty()).unwrap_or(true);
        let mut tracked: Vec<String> = if queue_empty {
            Vec::new()
        } else {
            settings
                .strv("music-folders")
                .iter()
                .map(|s| s.to_string())
                .collect()
        };
        for i in 0..files.n_items() {
            if let Some(obj) = files.item(i) {
                if let Ok(file) = obj.downcast::<gio::File>() {
                    if let Some(path) = file.path() {
                        let p = path.to_string_lossy().to_string();
                        if !tracked.iter().any(|x| x.eq_ignore_ascii_case(&p)) {
                            tracked.push(p);
                        }
                    }
                }
            }
        }
        let refs: Vec<&str> = tracked.iter().map(|s| s.as_str()).collect();
        let _ = settings.set_strv("music-folders", refs);
    }

    fn refresh_music_folders(&self) {
        use std::collections::HashSet;
        use std::path::PathBuf;

        let Some(player) = self.player() else {
            return;
        };
        let queue = player.queue();

        let mut existing_paths: HashSet<String> = HashSet::new();
        let mut folders: Vec<PathBuf> = Vec::new();

        // Always derive active folders from the songs currently in the queue
        // so old folders from previous sessions are never accidentally re-imported.
        for i in 0..queue.n_songs() {
            if let Some(song) = queue.song_at(i) {
                if let Some(p) = song.file().path() {
                    existing_paths.insert(p.to_string_lossy().to_lowercase());
                    if let Some(parent) = p.parent() {
                        let parent_buf = parent.to_path_buf();
                        if parent_buf.is_dir() && !folders.iter().any(|f| f == &parent_buf) {
                            folders.push(parent_buf);
                        }
                    }
                }
            }
        }

        // Fall back to saved music-folders only if the queue is currently empty
        if folders.is_empty() {
            folders = utils::settings_manager()
                .strv("music-folders")
                .iter()
                .map(|s| PathBuf::from(s.as_str()))
                .filter(|p| p.is_dir())
                .collect();
        }

        if folders.is_empty() {
            self.add_toast("No music folder loaded yet".to_string());
            return;
        }

        let mut new_files: Vec<gio::File> = Vec::new();
        for folder in &folders {
            let gfolder = gio::File::for_path(folder);
            for file in utils::load_files_from_folder(&gfolder, false) {
                if let Some(p) = file.path() {
                    let key = p.to_string_lossy().to_lowercase();
                    if !existing_paths.contains(&key) {
                        existing_paths.insert(key);
                        new_files.push(file);
                    }
                }
            }
        }

        if new_files.is_empty() {
            self.add_toast("Playlist is already up to date".to_string());
        } else {
            let count = new_files.len();
            self.queue_songs(new_files);
            self.add_toast(if count == 1 {
                "Added 1 new song".to_string()
            } else {
                format!("Added {} new songs", count)
            });
        }
    }

    fn restore_playlist(&self) {
        if let Some(songs) = utils::load_cached_songs() {
            self.queue_songs(songs);
        }
    }

    fn queue_songs(&self, queue: Vec<gio::File>) {
        if queue.is_empty() {
            self.add_toast(i18n("No available song found"));
            return;
        }

        self.switch_mode(WindowMode::MainView);

        // Disable actions on the queue; loading is "atomic"
        self.action_set_enabled("queue.add-song", false);
        self.action_set_enabled("queue.add-folder", false);
        self.action_set_enabled("queue.clear", false);

        self.imp().playlist_view.begin_loading();

        // Begin the trace
        let now = Instant::now();

        // Turn the list of files into songs one at a time into the main loop
        let n_files = queue.len() as u32;

        let mut files = queue.into_iter();
        let mut songs = Vec::new();
        let mut cur_file: u32 = 0;
        let mut duplicates: u32 = 0;

        glib::idle_add_local(
            clone!(@weak self as win => @default-return glib::ControlFlow::Break, move || {
                files.next()
                    .map(|f| {
                        win.imp().playlist_view.update_loading(cur_file, n_files);
                        if let Ok(s) = Song::from_uri(f.uri().as_str()) {
                            if let Some(player) = win.player() {
                                let queue = player.queue();
                                if queue.contains(&s) {
                                    duplicates += 1;
                                } else {
                                    songs.push(s);
                                    cur_file += 1;
                                }
                            }
                        }
                    })
                    .map(|_| glib::ControlFlow::Continue)
                    .unwrap_or_else(|| {
                        debug!("Total loading time for {} files: {} ms", n_files, now.elapsed().as_millis());

                        // Re-enable the actions
                        win.action_set_enabled("queue.add-song", true);
                        win.action_set_enabled("queue.add-folder", true);
                        win.action_set_enabled("queue.clear", true);

                        if songs.is_empty() {
                            if duplicates == 0 {
                                win.add_toast(i18n("No songs found"));
                            }
                        } else if let Some(player) = win.player() {
                            let queue = player.queue();
                            let was_empty = queue.is_empty();

                            win.imp().playlist_view.end_loading();

                            // Bulk add to avoid hammering the UI with list model updates
                            queue.add_songs(&songs);

                            // Store the current state of the playlist
                            utils::store_playlist(queue);

                            debug!("Queue was empty: {}, new size: {}", was_empty, queue.n_songs());
                            if was_empty {
                                player.skip_to(0);
                            }

                            // Allow jumping to the song we just added
                            if songs.len() == 1 {
                                // If we added a single song, and the queue was empty, we
                                // dispense with the pleasantries and we start playing
                                // immediately; otherwise, we let the user choose whether
                                // to jump to the newly added song
                                if was_empty {
                                    player.play();
                                } else {
                                    win.add_skip_to_toast(
                                        i18n("Added a new song"),
                                        i18n("Play"),
                                        queue.n_songs() - 1,
                                    );
                                }
                            } else {
                                let msg = ni18n_f(
                                    // Translators: the `{}` must be left unmodified;
                                    // it will be expanded to the number of songs added
                                    // to the playlist
                                    "Added one song",
                                    "Added {} songs",
                                    songs.len() as u32,
                                    &[&songs.len().to_string()],
                                );

                                win.add_toast(msg);
                            }
                        }

                        glib::ControlFlow::Break
                    })
            }),
        );
    }

    fn add_files_to_queue(&self, model: &gio::ListModel) {
        let mut queue: Vec<gio::File> = vec![];

        for pos in 0..model.n_items() {
            let file = model.item(pos).unwrap().downcast::<gio::File>().unwrap();

            if let Ok(info) = file.query_info(
                "standard::name,standard::display-name,standard::type,standard::content-type",
                gio::FileQueryInfoFlags::NOFOLLOW_SYMLINKS,
                gio::Cancellable::NONE,
            ) {
                match info.file_type() {
                    gio::FileType::Regular => {
                        if let Some(content_type) = info.content_type() {
                            if gio::content_type_is_mime_type(&content_type, "audio/*") {
                                debug!("Adding file '{}' to the queue", file.uri());
                                queue.push(file);
                            }
                        }
                    }
                    gio::FileType::Directory => {
                        debug!("Adding folder '{}' to the queue", file.uri());
                        let files = utils::load_files_from_folder(&file, true);
                        queue.extend(files);
                    }
                    _ => (),
                }
            }
        }

        self.queue_songs(queue);
    }

    // Bind the PlayerState to the UI
    fn bind_state(&self) {
        let imp = self.imp();
        if let Some(player) = self.player() {
            let state = player.state();

            // Use the PlayerState:playing property to control the play/pause button
            self.update_play_button();
            let notify_playing_id = state.connect_notify_local(
                Some("playing"),
                clone!(@weak self as win => move |_, _| {
                    win.set_playlist_selection(false);
                    win.update_play_button();
                }),
            );
            imp.notify_playing_id.replace(Some(notify_playing_id));

            // Update the position labels
            self.update_position_labels();
            let notify_position_id = state.connect_notify_local(
                Some("position"),
                clone!(@weak self as win => move |_, _| {
                    win.update_position_labels();
                }),
            );
            imp.notify_position_id.replace(Some(notify_position_id));

            // Update the UI
            self.update_song();
            let notify_song_id = state.connect_notify_local(
                Some("song"),
                clone!(@weak self as win => move |_, _| {
                    win.update_song();
                }),
            );
            imp.notify_song_id.replace(Some(notify_song_id));

            // Update the cover, if any is available
            self.update_cover();
            let notify_cover_id = state.connect_notify_local(
                Some("cover"),
                clone!(@weak self as win => move |_, _| {
                    win.update_cover();
                }),
            );
            imp.notify_cover_id.replace(Some(notify_cover_id));

            // Bind the song properties to the UI
            state
                .bind_property("title", &imp.song_details.get().title_label(), "label")
                .flags(glib::BindingFlags::DEFAULT | glib::BindingFlags::SYNC_CREATE)
                .build();
            state
                .bind_property("artist", &imp.song_details.get().artist_label(), "label")
                .flags(glib::BindingFlags::DEFAULT | glib::BindingFlags::SYNC_CREATE)
                .build();
            state
                .bind_property("album", &imp.song_details.get().album_label(), "label")
                .flags(glib::BindingFlags::DEFAULT | glib::BindingFlags::SYNC_CREATE)
                .build();
            state
                .bind_property(
                    "volume",
                    &imp.playback_control.get().volume_control(),
                    "volume",
                )
                .flags(glib::BindingFlags::DEFAULT | glib::BindingFlags::SYNC_CREATE)
                .build();
        }
    }

    fn unbind_state(&self) {
        if let Some(player) = self.player() {
            let state = player.state();

            if let Some(id) = self.imp().notify_playing_id.take() {
                state.disconnect(id);
            }
            if let Some(id) = self.imp().notify_position_id.take() {
                state.disconnect(id);
            }
            if let Some(id) = self.imp().notify_song_id.take() {
                state.disconnect(id);
            }
            if let Some(id) = self.imp().notify_cover_id.take() {
                state.disconnect(id);
            }
        }
    }

    // Bind the Queue to the UI
    fn bind_queue(&self) {
        if let Some(player) = self.player() {
            let queue = player.queue();

            let notify_nsongs_id = queue.connect_notify_local(
                Some("n-songs"),
                clone!(@weak self as win => move |queue, _| {
                    debug!("queue.n_songs() = {}", queue.n_songs());
                    if queue.is_empty() {
                        win.set_initial_state();
                        win.reset_queue();
                    } else {
                        win.action_set_enabled("queue.toggle", true);
                        win.action_set_enabled("queue.shuffle", queue.n_songs() > 1);

                        win.action_set_enabled("win.play", true);
                        win.action_set_enabled("win.previous", true);
                        win.action_set_enabled("win.next", queue.n_songs() > 1);
                    }

                    if queue.n_songs() == 1 {
                        if let Some(p) = win.player() {
                            p.skip_next();
                        }
                    }

                    win.update_playlist_time();
                }),
            );
            self.imp().notify_nsongs_id.replace(Some(notify_nsongs_id));

            queue.connect_notify_local(
                Some("repeat-mode"),
                clone!(@weak self as win => move |queue, _| {
                    win.imp().playback_control.set_repeat_mode(queue.repeat_mode());
                }),
            );

            let notify_current_id = queue.connect_notify_local(
                Some("current"),
                clone!(@weak self as win => move |queue, _| {
                    if queue.is_last_song() {
                        match queue.repeat_mode() {
                            RepeatMode::Consecutive => {
                                win.action_set_enabled("win.next", false);
                            },
                            _ => {
                                win.action_set_enabled("win.next", true);
                            }
                        }
                    } else {
                        win.action_set_enabled("win.next", true);
                    }
                }),
            );
            self.imp()
                .notify_current_id
                .replace(Some(notify_current_id));
        }
    }

    fn unbind_queue(&self) {
        if let Some(player) = self.player() {
            let queue = player.queue();
            if let Some(id) = self.imp().notify_nsongs_id.take() {
                queue.disconnect(id);
            }
            if let Some(id) = self.imp().notify_current_id.take() {
                queue.disconnect(id);
            }
        }
    }

    fn connect_signals(&self) {
        self.imp().split_view.connect_notify_local(
            Some("collapsed"),
            clone!(@weak self as win => move |split_view, _| {
                win.set_playlist_visible(split_view.shows_sidebar());
                win.imp().playlist_view.back_button().set_visible(split_view.is_collapsed());
            }),
        );

        self.imp().split_view.connect_notify_local(
            Some("show-sidebar"),
            clone!(@weak self as win => move |split_view, _| {
                win.set_playlist_visible(split_view.shows_sidebar());
            }),
        );

        self.imp().waveform_view.connect_closure(
            "position-changed",
            false,
            closure_local!(@watch self as win => move |_wv: WaveformView, position: f64| {
                debug!("New position: {}", position);
                if let Some(player) = win.player() {
                    let state = player.state();
                    if state.current_song().is_some() {
                        player.seek_position_rel(position);
                        player.play();
                    }
                }
            }),
        );

        self.imp()
            .playback_control
            .volume_control()
            .connect_closure(
                "volume-changed",
                false,
                closure_local!(@watch self as win => move |_vc: VolumeControl, volume: f64| {
                    debug!("Volume changed: {}", volume);
                    if let Some(p) = win.player() {
                        p.set_volume(volume);
                    }
                }),
            );

        self.imp()
            .playlist_view
            .queue_select_all_button()
            .connect_clicked(clone!(@weak self as win => move |_| {
                if win.playlist_search() {
                    if let Some(ref model) = *win.imp().playlist_filtermodel.borrow() {
                        for idx in 0..model.n_items() {
                            let item = model.item(idx).unwrap();
                            let song = item.downcast_ref::<Song>().unwrap();
                            song.set_selected(true);
                        }
                    }
                } else if let Some(player) = win.player() {
                    let queue = player.queue();
                    for idx in 0..queue.n_songs() {
                        let song = queue.song_at(idx).unwrap();
                        song.set_selected(true);
                    }
                }
            }));

        self.imp()
            .playlist_view
            .queue_remove_button()
            .connect_clicked(clone!(@weak self as win => move |_| {
                if let Some(player) = win.player() {
                    let queue = player.queue();
                    let mut remove_songs: Vec<Song> = Vec::new();
                    // Collect all songs to be removed first, since we can't
                    // remove objects from the model while we're iterating it
                    for idx in 0..queue.n_songs() {
                        let song = queue.song_at(idx).unwrap();
                        if song.selected() {
                            remove_songs.push(song);
                        }
                    }

                    for song in remove_songs {
                        win.remove_song(&song);
                    }

                    // Store the current state of the playlist
                    utils::store_playlist(queue);
                }
            }));

        self.imp()
            .playlist_view
            .playlist_searchbar()
            .connect_notify_local(
                Some("search-mode-enabled"),
                clone!(@weak self as win => move |searchbar, _| {
                    win.set_playlist_search(searchbar.is_search_mode());
                }),
            );

        self.imp().settings.connect_changed(
            Some("enable-recoloring"),
            clone!(@weak self as this => move |settings, _| {
                debug!("GSettings:enable-recoloring: {}", settings.boolean("enable-recoloring"));
                if let Some(player) = this.player() {
                    let state = player.state();
                    this.update_style(state.current_song().as_ref());
                }
            }),
        );
        let _dummy = self.imp().settings.boolean("enable-recoloring");

        self.connect_close_request(move |window| {
            debug!("Saving window state");
            let width = window.default_size().0;
            let height = window.default_size().1;

            let settings = utils::settings_manager();
            settings
                .set_int("window-width", width)
                .expect("Unable to store window-width");
            settings
                .set_int("window-height", height)
                .expect("Unable to stop window-height");

            window.unbind_queue();
            window.unbind_state();
            window.unbind_waveform();

            glib::Propagation::Proceed
        });

        self.imp()
            .playlist_view
            .playlist_searchbar()
            .set_key_capture_widget(Some(self.upcast_ref::<gtk::Widget>()));

        let centered_once = Rc::new(Cell::new(false));
        self.connect_map(clone!(@weak self as win, @strong centered_once => move |_| {
            if !centered_once.replace(true) {
                win.center_window_on_screen();
                glib::idle_add_local_once(clone!(@weak win => move || {
                    win.center_window_on_screen();
                }));
                glib::timeout_add_local_once(
                    std::time::Duration::from_millis(60),
                    clone!(@weak win => move || {
                        win.center_window_on_screen();
                    }),
                );
            }
        }));
    }

    #[cfg(target_os = "windows")]
    fn center_window_on_screen(&self) {
        use std::ffi::c_void;

        if self.is_maximized() {
            return;
        }

        #[repr(C)]
        #[derive(Default, Copy, Clone)]
        struct Rect {
            left: i32,
            top: i32,
            right: i32,
            bottom: i32,
        }

        #[repr(C)]
        struct MonitorInfo {
            cb_size: u32,
            rc_monitor: Rect,
            rc_work: Rect,
            dw_flags: u32,
        }

        extern "C" {
            fn gdk_win32_surface_get_handle(surface: *mut c_void) -> *mut c_void;
        }

        #[link(name = "user32")]
        extern "system" {
            fn IsZoomed(hwnd: *mut c_void) -> i32;
            fn GetWindowRect(hwnd: *mut c_void, rect: *mut Rect) -> i32;
            fn MonitorFromWindow(hwnd: *mut c_void, dw_flags: u32) -> *mut c_void;
            fn GetMonitorInfoW(hmonitor: *mut c_void, lpmi: *mut MonitorInfo) -> i32;
            fn SetWindowPos(
                hwnd: *mut c_void,
                hwnd_insert_after: *mut c_void,
                x: i32,
                y: i32,
                cx: i32,
                cy: i32,
                u_flags: u32,
            ) -> i32;
        }

        if let Some(surface) = self.native().and_then(|n| n.surface()) {
            unsafe {
                let hwnd = gdk_win32_surface_get_handle(surface.as_ptr() as *mut c_void);
                if hwnd.is_null() || IsZoomed(hwnd) != 0 {
                    return;
                }

                let mut rect = Rect::default();
                if GetWindowRect(hwnd, &mut rect) == 0 {
                    return;
                }

                const MONITOR_DEFAULTTOPRIMARY: u32 = 0x0000_0001;
                let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY);
                if hmon.is_null() {
                    return;
                }

                let mut mi = MonitorInfo {
                    cb_size: std::mem::size_of::<MonitorInfo>() as u32,
                    rc_monitor: Rect::default(),
                    rc_work: Rect::default(),
                    dw_flags: 0,
                };
                if GetMonitorInfoW(hmon, &mut mi) == 0 {
                    return;
                }

                let win_w = rect.right - rect.left;
                let win_h = rect.bottom - rect.top;
                let work_w = mi.rc_work.right - mi.rc_work.left;
                let work_h = mi.rc_work.bottom - mi.rc_work.top;

                if win_w <= 0 || win_h <= 0 || work_w <= 0 || work_h <= 0 {
                    return;
                }

                let x = mi.rc_work.left + (work_w - win_w) / 2;
                let y = mi.rc_work.top + (work_h - win_h) / 2;

                const SWP_NOSIZE: u32 = 0x0001;
                const SWP_NOZORDER: u32 = 0x0004;
                const SWP_NOACTIVATE: u32 = 0x0010;
                SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn center_window_on_screen(&self) {}

    // The initial state of the playback actions
    fn set_initial_state(&self) {
        if let Some(player) = self.player() {
            let queue = player.queue();
            self.action_set_enabled("win.play", !queue.is_empty());
            self.action_set_enabled("win.previous", !queue.is_empty());
            self.action_set_enabled("win.next", !queue.is_last_song());

            self.action_set_enabled("queue.toggle", !queue.is_empty());
            self.action_set_enabled("queue.shuffle", queue.n_songs() > 1);
            self.action_set_enabled("win.replaygain", player.replaygain_available());

            let replaygain = self.imp().settings.enum_("replay-gain").into();
            self.set_replaygain(replaygain);

            // Manually set player state, because set_replaygain
            // only updates player state when the value changes.
            player.set_replaygain(replaygain);

            self.imp()
                .playback_control
                .set_repeat_mode(queue.repeat_mode());
            self.set_playlist_shuffled(queue.is_shuffled());

            // Manually update the icon on the initial empty state
            // to avoid generating the UI definition file at build
            // time
            self.imp().status_page.set_icon_name(Some(APPLICATION_ID));

            if utils::has_cached_playlist() {
                self.imp().restore_playlist_button.set_visible(true);
                self.imp()
                    .restore_playlist_button
                    .add_css_class("suggested-action");
                self.imp()
                    .add_folder_button
                    .remove_css_class("suggested-action");
            } else {
                self.imp().restore_playlist_button.set_visible(false);
                self.imp()
                    .restore_playlist_button
                    .remove_css_class("suggested-action");
                self.imp()
                    .add_folder_button
                    .add_css_class("suggested-action");
            }

            let state = player.state();
            if state.playing() || !queue.is_empty() {
                self.switch_mode(WindowMode::MainView);
            } else {
                self.switch_mode(WindowMode::InitialView);
            }
        }
    }

    fn setup_playlist(&self) {
        let imp = self.imp();

        let factory = gtk::SignalListItemFactory::new();
        factory.connect_setup(clone!(@weak self as win => move |_, item| {
            let row = QueueRow::default();
            let list_item = item.downcast_ref::<gtk::ListItem>().unwrap();
            list_item.set_child(Some(&row));

            row.connect_notify_local(
                Some("selected"),
                clone!(@weak win => move |_, _| {
                    win.update_selected_count();
                }),
            );

            win
                .bind_property("playlist-selection", &row, "selection-mode")
                .flags(glib::BindingFlags::DEFAULT | glib::BindingFlags::SYNC_CREATE)
                .build();

            list_item
                .bind_property("item", &row, "song")
                .flags(glib::BindingFlags::DEFAULT | glib::BindingFlags::SYNC_CREATE)
                .build();

            list_item
                .property_expression("item")
                .chain_property::<Song>("artist")
                .bind(&row, "song-artist", gtk::Widget::NONE);
            list_item
                .property_expression("item")
                .chain_property::<Song>("title")
                .bind(&row, "song-title", gtk::Widget::NONE);
            list_item
                .property_expression("item")
                .chain_property::<Song>("cover")
                .bind(&row, "song-cover", gtk::Widget::NONE);
            list_item
                .property_expression("item")
                .chain_property::<Song>("playing")
                .bind(&row, "playing", gtk::Widget::NONE);
            list_item
                .property_expression("item")
                .chain_property::<Song>("selected")
                .bind(&row, "selected", gtk::Widget::NONE);
        }));
        imp.playlist_view
            .queue_view()
            .set_factory(Some(&factory.upcast::<gtk::ListItemFactory>()));

        if let Some(player) = self.player() {
            let queue = player.queue();

            let filter = FuzzyFilter::new();
            let filter_model =
                gtk::FilterListModel::new(Some(queue.model().clone()), Some(filter.clone()));
            let sorter = FuzzySorter::new();
            let sorter_model = gtk::SortListModel::new(Some(filter_model), Some(sorter.clone()));
            let selection = gtk::NoSelection::new(Some(sorter_model.clone()));
            imp.playlist_view
                .queue_view()
                .set_model(Some(selection.upcast_ref::<gtk::SelectionModel>()));
            imp.playlist_view.queue_view().connect_activate(
                clone!(@weak self as win, @weak selection => move |_, pos| {
                    let song = selection
                        .upcast::<gio::ListModel>()
                        .item(pos)
                        .unwrap()
                        .downcast::<Song>()
                        .unwrap();

                    if let Some(player) = win.player() {
                        let queue = player.queue();

                        let mut real_pos = None;
                        for i in 0..queue.model().n_items() {
                            if let Some(item) = queue.model().item(i) {
                                let s = item.downcast::<Song>().unwrap();
                                if s.equals(&song) {
                                    real_pos = Some(i);
                                    break;
                                }
                            }
                        }

                        if let Some(real_pos) = real_pos {
                            if win.playlist_selection() {
                                queue.select_song_at(real_pos);
                            } else if queue.current_song_index() != Some(real_pos) {
                                player.skip_to(real_pos);
                                player.play();
                            } else if !player.state().playing() {
                                player.play();
                            }
                        }
                    }
                }),
            );

            imp.playlist_filtermodel
                .replace(Some(sorter_model.upcast::<gio::ListModel>()));

            imp.playlist_view
                .playlist_searchentry()
                .bind_property("text", &filter, "search")
                .flags(glib::BindingFlags::SYNC_CREATE)
                .build();
            imp.playlist_view
                .playlist_searchentry()
                .bind_property("text", &sorter, "search")
                .flags(glib::BindingFlags::SYNC_CREATE)
                .build();
            imp.playlist_view
                .playlist_searchentry()
                .connect_search_changed(clone!(@weak self as win => move |_| {
                    if let Some(adjustment) = win.imp().playlist_view.queue_view().vadjustment() {
                        adjustment.set_value(0.0);
                    }
                }));
        }
    }

    fn setup_drop_target(&self) {
        let drop_target = gtk::DropTarget::builder()
            .name("file-drop-target")
            .actions(gdk::DragAction::COPY)
            .formats(&gdk::ContentFormats::for_type(gdk::FileList::static_type()))
            .build();

        drop_target.connect_drop(
            clone!(@weak self as win => @default-return false, move |_, value, _, _| {
                if let Ok(file_list) = value.get::<gdk::FileList>() {
                    if file_list.files().is_empty() {
                        win.add_toast(i18n("Unable to access dropped files"));
                        return false;
                    }

                    let model = gio::ListStore::new::<gio::File>();
                    for f in file_list.files() {
                        model.append(&f);
                    }
                    win.add_files_to_queue(model.upcast_ref::<gio::ListModel>());
                    return true;
                }

                false
            }),
        );

        self.imp().drag_overlay.set_drop_target(&drop_target);
    }

    fn update_play_button(&self) {
        if let Some(player) = self.player() {
            let state = player.state();
            let play_button = self.imp().playback_control.play_button();
            if state.playing() {
                play_button.set_icon_name("media-playback-pause-symbolic");
            } else {
                play_button.set_icon_name("media-playback-start-symbolic");
            }
        }
    }

    fn update_position_labels(&self) {
        if let Some(player) = self.player() {
            let state = player.state();
            if state.current_song().is_some() {
                let elapsed = state.position();
                let duration = state.duration();
                let remaining = duration.checked_sub(elapsed).unwrap_or_default();
                self.set_song_time(Some(elapsed), Some(remaining));

                let position = state.position() as f64 / state.duration() as f64;
                self.set_song_position(position);
            } else {
                self.set_song_time(None, None);
                self.set_song_position(0.0);
            }
        }
    }

    fn update_song(&self) {
        if let Some(player) = self.player() {
            let state = player.state();
            self.scroll_playlist_to_song();
            self.update_playlist_time();
            self.update_title(state.current_song().as_ref());
            self.update_style(state.current_song().as_ref());
        }
    }

    fn update_cover(&self) {
        if let Some(player) = self.player() {
            let state = player.state();
            let song_cover = self.imp().song_cover.get();
            if let Some(cover) = state.cover() {
                song_cover.album_image().set_cover(Some(&cover));
                song_cover.show_cover_image(true);
            } else {
                song_cover.album_image().set_cover(None);
                song_cover.show_cover_image(false);
            }
        }
    }

    fn update_playlist_time(&self) {
        if let Some(player) = self.player() {
            let queue = player.queue();
            let n_songs = queue.n_songs();
            if let Some(current) = queue.current_song_index() {
                let mut remaining_time = 0;
                for pos in 0..n_songs {
                    let song = queue.song_at(pos).unwrap();
                    if pos >= current {
                        remaining_time += song.duration();
                    }
                }

                let remaining_min = ((remaining_time - (remaining_time % 60)) / 60) as u32;
                let remaining_hrs = (remaining_min - (remaining_min % 60)) / 60;

                let remaining_str = if remaining_hrs > 0 {
                    // Translators: the `{}` must be left unmodified, and
                    // it will be replaced by the number of minutes remaining
                    // in the string "N hours M minutes remaining"
                    let minutes = ni18n_f(
                        "{} minute",
                        "{} minutes",
                        remaining_min % 60,
                        &[&(remaining_min % 60).to_string()],
                    );

                    // Translators: `{hours}` and `{minutes}` must be left
                    // unmodified, and they will be replaced by number of
                    // hours and by the translated number of minutes
                    // remaining, respectively
                    ni18n_k(
                        "{hours} hour {minutes} remaining",
                        "{hours} hours {minutes} remaining",
                        remaining_hrs,
                        &[("hours", &remaining_hrs.to_string()), ("minutes", &minutes)],
                    )
                } else {
                    ni18n_f(
                        // Translators: the '{}' must be left unmodified, and
                        // it will be replaced by the number of minutes remaining
                        // in the playlist
                        "{} minute remaining",
                        "{} minutes remaining",
                        remaining_min,
                        &[&remaining_min.to_string()],
                    )
                };

                self.imp()
                    .playlist_view
                    .queue_length_label()
                    .set_label(&remaining_str);
                self.imp()
                    .playlist_view
                    .queue_length_label()
                    .set_visible(true);
            } else {
                self.imp()
                    .playlist_view
                    .queue_length_label()
                    .set_visible(false);
            }
        }
    }

    fn scroll_playlist_to_song(&self) {
        let queue_view = self.imp().playlist_view.queue_view();
        if let Some(player) = self.player() {
            if let Some(current_idx) = player.queue().current_song_index() {
                debug!("Scrolling playlist to {}", current_idx);
                queue_view
                    .upcast_ref::<gtk::Widget>()
                    .activate_action("list.scroll-to-item", Some(&current_idx.to_variant()))
                    .expect("Failed to activate action");
            }
        }
    }

    fn setup_provider(&self) {
        let imp = self.imp();
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(&display, &imp.provider, 400);
            gtk::style_context_add_provider_for_display(&display, &imp.ui_scale_provider, 410);
        }
    }

    fn apply_ui_scale(&self, percent: u32) {
        let clamped = percent.clamp(100, 160);
        utils::set_ui_scale_percent(clamped);
        let scale = clamped as f64 / 100.0;

        if let Some(settings) = gtk::Settings::default() {
            settings.set_gtk_xft_dpi((96.0 * 1024.0 * scale).round() as i32);
        }

        let large_btn = (48.0 * scale).round() as i32;
        let circ_btn = (34.0 * scale).round() as i32;
        let title_pt = (15.0 * scale).round() as i32;
        let vol_h = (12.0 * scale).round() as i32;

        let css = format!(
            "button.large {{ min-width: {large_btn}px; min-height: {large_btn}px; }}
             button.circular {{ min-width: {circ_btn}px; min-height: {circ_btn}px; }}
             songdetails label.song-title {{ font-size: {title_pt}pt; }}
             volume > scale trough highlight {{ min-height: {vol_h}px; min-width: {vol_h}px; }}"
        );
        self.imp().ui_scale_provider.load_from_data(&css);

        let bar_w = (256.0 * scale).round() as i32;
        let imp = self.imp();
        imp.position_box.set_width_request(bar_w);
        imp.time_box.set_width_request(bar_w);
        imp.playback_control.set_ui_scale(scale);
        imp.split_view.set_max_sidebar_width((310.0 * scale).round());
        let min_w = (760.0 * scale).round() as i32;
        let min_h = (540.0 * scale).round() as i32;
        let (cur_w, cur_h) = self.default_size();
        if cur_w < min_w || cur_h < min_h {
            self.set_default_size(cur_w.max(min_w), cur_h.max(min_h));
        }
        imp.song_cover.album_image().queue_resize();
        imp.song_cover.queue_resize();
        imp.waveform_view.queue_resize();
        imp.playlist_view.queue_resize();
        self.queue_resize();
    }

    fn update_style(&self, song: Option<&Song>) {
        let imp = self.imp();

        if !imp.settings.boolean("enable-recoloring") {
            imp.provider.load_from_data("");
            imp.main_stack.remove_css_class("main-window");
            return;
        }

        if let Some(song) = song {
            if let Some(bg_colors) = song.cover_palette() {
                let mut css = String::new();

                let n_colors = bg_colors.len();
                for (i, color) in bg_colors.iter().enumerate().take(n_colors) {
                    let s = format!("@define-color background_color_{} {};", i, color);
                    css.push_str(&s);
                }

                for i in n_colors - 1..5 {
                    css.push_str(&format!(
                        "@define-color background_color_{} @window_bg_color;",
                        i
                    ));
                }

                imp.provider.load_from_data(&css);
                if !imp.main_stack.has_css_class("main-window") {
                    imp.main_stack.add_css_class("main-window");
                }

                self.action_set_enabled("win.enable-recoloring", true);

                return;
            }
        }

        imp.provider.load_from_data("");
        imp.main_stack.remove_css_class("main-window");
        self.action_set_enabled("win.enable-recoloring", false);
    }

    fn update_title(&self, song: Option<&Song>) {
        if let Some(song) = song {
            self.set_title(Some(&format!("{} - {}", song.artist(), song.title())));
        } else {
            self.set_title(Some("Amberol"));
        }
    }

    fn update_selected_count(&self) {
        if let Some(player) = self.player() {
            let queue = player.queue();
            let n_selected = queue.n_selected_songs();

            let selected_str = if n_selected == 0 {
                i18n("No song selected")
            } else {
                ni18n_f(
                    // Translators: The '{}' must be left unmodified, and
                    // it is expanded to the number of songs selected
                    "{} song selected",
                    "{} songs selected",
                    n_selected,
                    &[&n_selected.to_string()],
                )
            };

            self.imp()
                .playlist_view
                .queue_selected_label()
                .set_label(&selected_str);
        }
    }

    pub fn open_files(&self, files: &[gio::File]) {
        if files.is_empty() {
            self.add_toast(i18n("Unable to access files"));
            return;
        }

        let model = gio::ListStore::new::<gio::File>();
        for f in files {
            model.append(f);
        }
        self.add_files_to_queue(model.upcast_ref::<gio::ListModel>());
    }

    pub fn remove_song(&self, song: &Song) {
        if let Some(p) = self.player() {
            p.remove_song(song);
        }
        self.update_selected_count();
        self.update_playlist_time();
    }

    pub fn add_toast(&self, msg: String) {
        let toast = adw::Toast::new(&msg);
        self.imp().toast_overlay.add_toast(toast);
    }

    pub fn add_skip_to_toast(&self, msg: String, button: String, pos: u32) {
        let toast = adw::Toast::new(&msg);
        toast.set_button_label(Some(&button));
        toast.set_action_name(Some("win.skip-to"));
        toast.set_action_target_value(Some(&pos.to_variant()));
        self.imp().toast_overlay.add_toast(toast);
    }

    fn copy_song(&self) {
        if let Some(player) = self.player() {
            let state = player.state();
            if let Some(song) = state.current_song() {
                let s = i18n_k(
                    // Translators: `{title}` and `{artist}` must be left
                    // untranslated; they will expand to the title and
                    // artist of the currently playing song, respectively
                    "Currently playing “{title}” by “{artist}”",
                    &[("title", &song.title()), ("artist", &song.artist())],
                );
                self.clipboard().set_text(&s);
            }
        }
    }

    pub fn switch_mode(&self, mode: WindowMode) {
        let stack = self.imp().main_stack.get();
        match mode {
            WindowMode::InitialView => {
                stack.set_visible_child_name("initial-view");
                self.set_default_widget(Some(&self.imp().add_folder_button.get()));
            }
            WindowMode::MainView => {
                stack.set_visible_child_name("main-view");
                self.set_default_widget(Some(&self.imp().playback_control.play_button()));
            }
        };
    }

    pub fn set_replaygain(&self, replaygain: ReplayGainMode) {
        let imp = self.imp();

        if replaygain != imp.replaygain_mode.replace(replaygain) {
            if let Some(p) = self.player() {
                p.set_replaygain(replaygain);
            }
            self.imp()
                .settings
                .set_enum("replay-gain", replaygain.into())
                .expect("Unable to store setting");

            self.notify("replaygain-mode");
        }
    }

    pub fn replaygain(&self) -> ReplayGainMode {
        self.imp().replaygain_mode.get()
    }

    pub fn set_song_time(&self, elapsed: Option<u64>, remaining: Option<u64>) {
        if let Some(elapsed) = elapsed {
            self.imp()
                .elapsed_label
                .set_text(&utils::format_time(elapsed as i64));
        } else {
            self.imp().elapsed_label.set_text("0:00");
        }

        if let Some(remaining) = remaining {
            self.imp()
                .remaining_label
                .set_text(&utils::format_remaining_time(remaining as i64));
        } else {
            self.imp().remaining_label.set_text("0:00");
        }
    }

    pub fn set_song_position(&self, position: f64) {
        self.imp().waveform_view.set_position(position);
    }
}
