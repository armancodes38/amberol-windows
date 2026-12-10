// SPDX-FileCopyrightText: 2022  Emmanuele Bassi
// SPDX-License-Identifier: GPL-3.0-or-later

use adw::subclass::prelude::*;
use gtk::{gio, glib, prelude::*, CompositeTemplate};

mod imp {
    use super::*;

    #[derive(Debug, Default, CompositeTemplate)]
    #[template(resource = "/io/bassi/Amberol/playlist-view.ui")]
    pub struct PlaylistView {
        #[template_child]
        pub back_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub queue_view: TemplateChild<gtk::ListView>,
        #[template_child]
        pub queue_length_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub queue_actionbar: TemplateChild<gtk::ActionBar>,
        #[template_child]
        pub queue_select_all_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub queue_remove_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub queue_selected_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub playlist_progress: TemplateChild<gtk::ProgressBar>,
        #[template_child]
        pub playlist_searchbar: TemplateChild<gtk::SearchBar>,
        #[template_child]
        pub playlist_searchentry: TemplateChild<gtk::SearchEntry>,

        // Navigation tabs & stack
        #[template_child]
        pub tab_all_button: TemplateChild<gtk::ToggleButton>,
        #[template_child]
        pub tab_playlists_button: TemplateChild<gtk::ToggleButton>,
        #[template_child]
        pub tab_artists_button: TemplateChild<gtk::ToggleButton>,
        #[template_child]
        pub sidebar_stack: TemplateChild<gtk::Stack>,

        // Playlists sub-views
        #[template_child]
        pub playlists_stack: TemplateChild<gtk::Stack>,
        #[template_child]
        pub create_playlist_empty_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub new_playlist_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub playlists_listbox: TemplateChild<gtk::ListBox>,
        #[template_child]
        pub playlist_back_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub playlist_detail_title: TemplateChild<gtk::Label>,
        #[template_child]
        pub playlist_add_songs_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub playlist_play_all_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub playlist_songs_listbox: TemplateChild<gtk::ListBox>,

        // Artists sub-views
        #[template_child]
        pub artists_stack: TemplateChild<gtk::Stack>,
        #[template_child]
        pub artists_scrolled: TemplateChild<gtk::ScrolledWindow>,
        #[template_child]
        pub artists_listbox: TemplateChild<gtk::ListBox>,
        #[template_child]
        pub artists_alpha_bar: TemplateChild<gtk::Box>,
        #[template_child]
        pub artist_back_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub artist_detail_title: TemplateChild<gtk::Label>,
        #[template_child]
        pub artist_play_all_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub artist_songs_listbox: TemplateChild<gtk::ListBox>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PlaylistView {
        const NAME: &'static str = "AmberolPlaylistView";
        type Type = super::PlaylistView;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            Self::bind_template(klass);

            klass.set_layout_manager_type::<gtk::BinLayout>();
            klass.set_css_name("playlistview");
            klass.set_accessible_role(gtk::AccessibleRole::Group);
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for PlaylistView {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }

        fn constructed(&self) {
            self.parent_constructed();

            self.obj().setup_searchbar();
        }
    }

    impl WidgetImpl for PlaylistView {}
}

glib::wrapper! {
    pub struct PlaylistView(ObjectSubclass<imp::PlaylistView>)
        @extends gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl Default for PlaylistView {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl PlaylistView {
    pub fn new() -> Self {
        Self::default()
    }

    fn setup_searchbar(&self) {
        let entry = self.imp().playlist_searchentry.get();
        self.imp().playlist_searchbar.connect_entry(&entry);
    }

    pub fn back_button(&self) -> gtk::Button {
        self.imp().back_button.get()
    }

    pub fn queue_actionbar(&self) -> gtk::ActionBar {
        self.imp().queue_actionbar.get()
    }

    pub fn queue_remove_button(&self) -> gtk::Button {
        self.imp().queue_remove_button.get()
    }

    pub fn queue_select_all_button(&self) -> gtk::Button {
        self.imp().queue_select_all_button.get()
    }

    pub fn queue_selected_label(&self) -> gtk::Label {
        self.imp().queue_selected_label.get()
    }

    pub fn queue_view(&self) -> gtk::ListView {
        self.imp().queue_view.get()
    }

    pub fn queue_length_label(&self) -> gtk::Label {
        self.imp().queue_length_label.get()
    }

    pub fn playlist_searchbar(&self) -> gtk::SearchBar {
        self.imp().playlist_searchbar.get()
    }

    pub fn playlist_searchentry(&self) -> gtk::SearchEntry {
        self.imp().playlist_searchentry.get()
    }

    pub fn tab_all_button(&self) -> gtk::ToggleButton {
        self.imp().tab_all_button.get()
    }

    pub fn tab_playlists_button(&self) -> gtk::ToggleButton {
        self.imp().tab_playlists_button.get()
    }

    pub fn tab_artists_button(&self) -> gtk::ToggleButton {
        self.imp().tab_artists_button.get()
    }

    pub fn sidebar_stack(&self) -> gtk::Stack {
        self.imp().sidebar_stack.get()
    }

    pub fn playlists_stack(&self) -> gtk::Stack {
        self.imp().playlists_stack.get()
    }

    pub fn create_playlist_empty_button(&self) -> gtk::Button {
        self.imp().create_playlist_empty_button.get()
    }

    pub fn new_playlist_button(&self) -> gtk::Button {
        self.imp().new_playlist_button.get()
    }

    pub fn playlists_listbox(&self) -> gtk::ListBox {
        self.imp().playlists_listbox.get()
    }

    pub fn playlist_back_button(&self) -> gtk::Button {
        self.imp().playlist_back_button.get()
    }

    pub fn playlist_detail_title(&self) -> gtk::Label {
        self.imp().playlist_detail_title.get()
    }

    pub fn playlist_add_songs_button(&self) -> gtk::Button {
        self.imp().playlist_add_songs_button.get()
    }

    pub fn playlist_play_all_button(&self) -> gtk::Button {
        self.imp().playlist_play_all_button.get()
    }

    pub fn playlist_songs_listbox(&self) -> gtk::ListBox {
        self.imp().playlist_songs_listbox.get()
    }

    pub fn artists_stack(&self) -> gtk::Stack {
        self.imp().artists_stack.get()
    }

    pub fn artists_scrolled(&self) -> gtk::ScrolledWindow {
        self.imp().artists_scrolled.get()
    }

    pub fn artists_listbox(&self) -> gtk::ListBox {
        self.imp().artists_listbox.get()
    }

    pub fn artists_alpha_bar(&self) -> gtk::Box {
        self.imp().artists_alpha_bar.get()
    }

    pub fn artist_back_button(&self) -> gtk::Button {
        self.imp().artist_back_button.get()
    }

    pub fn artist_detail_title(&self) -> gtk::Label {
        self.imp().artist_detail_title.get()
    }

    pub fn artist_play_all_button(&self) -> gtk::Button {
        self.imp().artist_play_all_button.get()
    }

    pub fn artist_songs_listbox(&self) -> gtk::ListBox {
        self.imp().artist_songs_listbox.get()
    }

    pub fn begin_loading(&self) {
        self.imp().playlist_progress.set_fraction(0.0);
        self.imp().playlist_progress.set_visible(true);
    }

    pub fn end_loading(&self) {
        self.imp().playlist_progress.set_visible(false);
    }

    pub fn update_loading(&self, cur: u32, max: u32) {
        let step = cur as f64 / max as f64;
        self.imp().playlist_progress.set_fraction(step);
    }

    pub fn set_search(&self, search: bool) {
        self.imp().playlist_searchbar.set_search_mode(search);
    }
}
