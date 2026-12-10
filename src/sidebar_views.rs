// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    cell::RefCell,
    collections::BTreeMap,
    path::PathBuf,
    rc::Rc,
};

use adw::prelude::*;
use glib::clone;
use gtk::{gio, glib};

use crate::{
    audio::Song,
    user_playlists,
    window::Window,
};

fn clear_listbox(listbox: &gtk::ListBox) {
    while let Some(child) = listbox.first_child() {
        listbox.remove(&child);
    }
}

fn collect_library_songs(window: &Window) -> Vec<(u32, Song)> {
    let mut songs = Vec::new();
    if let Some(player) = window.player() {
        let queue = player.queue();
        for i in 0..queue.n_songs() {
            if let Some(song) = queue.song_at(i) {
                songs.push((i, song));
            }
        }
    }
    songs
}

fn play_song_by_path(window: &Window, path_str: &str) {
    if let Some(player) = window.player() {
        let queue = player.queue();
        for i in 0..queue.n_songs() {
            if let Some(song) = queue.song_at(i) {
                if let Some(p) = song.file().path() {
                    if p.to_string_lossy().eq_ignore_ascii_case(path_str) {
                        player.skip_to(i);
                        player.play();
                        return;
                    }
                }
            }
        }
    }
    // If song isn't currently in queue, open it directly
    let p = PathBuf::from(path_str);
    if p.exists() {
        window.open_files(&[gio::File::for_path(p)]);
    } else {
        window.add_toast("Song file not found on disk".to_string());
    }
}

pub fn setup_sidebar_views(window: &Window) {
    let pv = window.playlist_view();
    let active_playlist = Rc::new(RefCell::new(Option::<String>::None));
    let active_artist = Rc::new(RefCell::new(Option::<String>::None));
    let last_artist_song_count = Rc::new(std::cell::Cell::new(u32::MAX));

    // Tab switching
    pv.tab_all_button().connect_toggled(clone!(@weak window => move |btn| {
        if btn.is_active() {
            window.playlist_view().sidebar_stack().set_visible_child_name("all-songs");
        }
    }));

    pv.tab_playlists_button().connect_toggled(clone!(
        @weak window,
        @strong active_playlist => move |btn| {
            if btn.is_active() {
                window.playlist_view().sidebar_stack().set_visible_child_name("playlists");
                populate_playlists(&window, &active_playlist);
            }
        }
    ));

    pv.tab_artists_button().connect_toggled(clone!(
        @weak window,
        @strong active_artist,
        @strong last_artist_song_count => move |btn| {
            if btn.is_active() {
                window.playlist_view().sidebar_stack().set_visible_child_name("artists");
                let cur_count = window.player().map(|p| p.queue().n_songs()).unwrap_or(0);
                if last_artist_song_count.get() != cur_count {
                    last_artist_song_count.set(cur_count);
                    populate_artists(&window, &active_artist);
                }
            }
        }
    ));

    // Create New Playlist buttons (both empty-state and header "+ New")
    pv.create_playlist_empty_button().connect_clicked(clone!(
        @weak window,
        @strong active_playlist => move |_| {
            show_playlist_dialog(&window, None, active_playlist.clone());
        }
    ));

    pv.new_playlist_button().connect_clicked(clone!(
        @weak window,
        @strong active_playlist => move |_| {
            show_playlist_dialog(&window, None, active_playlist.clone());
        }
    ));

    // Playlist detail back button
    pv.playlist_back_button().connect_clicked(clone!(
        @weak window,
        @strong active_playlist => move |_| {
            active_playlist.replace(None);
            populate_playlists(&window, &active_playlist);
        }
    ));

    // Playlist detail "+ Add Songs" button
    pv.playlist_add_songs_button().connect_clicked(clone!(
        @weak window,
        @strong active_playlist => move |_| {
            let existing = active_playlist.borrow().clone();
            if let Some(name) = existing {
                show_playlist_dialog(&window, Some(name), active_playlist.clone());
            }
        }
    ));

    // Playlist detail "Play All" button
    pv.playlist_play_all_button().connect_clicked(clone!(
        @weak window,
        @strong active_playlist => move |_| {
            if let Some(name) = active_playlist.borrow().clone() {
                play_entire_playlist(&window, &name);
            }
        }
    ));

    // Artist detail back button — switch back without rebuilding list so scroll position is preserved!
    pv.artist_back_button().connect_clicked(clone!(
        @weak window,
        @strong active_artist => move |_| {
            active_artist.replace(None);
            window
                .playlist_view()
                .artists_stack()
                .set_visible_child_name("artists-list");
        }
    ));

    // Artist detail "Play All" button
    pv.artist_play_all_button().connect_clicked(clone!(
        @weak window,
        @strong active_artist => move |_| {
            if let Some(artist) = active_artist.borrow().clone() {
                play_artist_songs(&window, &artist);
            }
        }
    ));
}

fn populate_playlists(window: &Window, active_playlist: &Rc<RefCell<Option<String>>>) {
    let pv = window.playlist_view();
    let playlists = user_playlists::load_playlists();

    if playlists.is_empty() {
        pv.playlists_stack().set_visible_child_name("playlists-empty");
        return;
    }

    let listbox = pv.playlists_listbox();
    clear_listbox(&listbox);

    for pl in playlists {
        let row_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(8)
            .build();
        row_box.add_css_class("sidebar-list-row");

        let text_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(2)
            .hexpand(true)
            .valign(gtk::Align::Center)
            .build();

        let title = gtk::Label::builder()
            .label(&pl.name)
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        title.add_css_class("heading");

        let count_str = if pl.tracks.len() == 1 {
            "1 song".to_string()
        } else {
            format!("{} songs", pl.tracks.len())
        };
        let subtitle = gtk::Label::builder()
            .label(&count_str)
            .xalign(0.0)
            .build();
        subtitle.add_css_class("caption");
        subtitle.add_css_class("dim-label");

        text_box.append(&title);
        text_box.append(&subtitle);

        let play_btn = gtk::Button::builder()
            .icon_name("media-playback-start-symbolic")
            .valign(gtk::Align::Center)
            .tooltip_text("Play Playlist")
            .build();
        play_btn.add_css_class("flat");
        play_btn.add_css_class("circular");

        let del_btn = gtk::Button::builder()
            .icon_name("user-trash-symbolic")
            .valign(gtk::Align::Center)
            .tooltip_text("Delete Playlist")
            .build();
        del_btn.add_css_class("flat");
        del_btn.add_css_class("circular");

        let pl_name_play = pl.name.clone();
        play_btn.connect_clicked(clone!(@weak window => move |_| {
            play_entire_playlist(&window, &pl_name_play);
        }));

        let pl_name_del = pl.name.clone();
        del_btn.connect_clicked(clone!(
            @weak window,
            @strong active_playlist => move |_| {
                user_playlists::delete_playlist(&pl_name_del);
                window.add_toast(format!("Deleted playlist \"{}\"", pl_name_del));
                populate_playlists(&window, &active_playlist);
            }
        ));

        row_box.append(&text_box);
        row_box.append(&play_btn);
        row_box.append(&del_btn);

        let row = gtk::ListBoxRow::builder()
            .child(&row_box)
            .activatable(true)
            .build();

        let gesture = gtk::GestureClick::new();
        let pl_name_open = pl.name.clone();
        gesture.connect_released(clone!(
            @weak window,
            @strong active_playlist => move |_, _, _, _| {
                active_playlist.replace(Some(pl_name_open.clone()));
                open_playlist_detail(&window, &pl_name_open, &active_playlist);
            }
        ));
        text_box.add_controller(gesture);

        listbox.append(&row);
    }

    pv.playlists_stack().set_visible_child_name("playlists-list");
}

fn open_playlist_detail(
    window: &Window,
    playlist_name: &str,
    active_playlist: &Rc<RefCell<Option<String>>>,
) {
    let pv = window.playlist_view();
    pv.playlist_detail_title().set_label(playlist_name);

    let listbox = pv.playlist_songs_listbox();
    clear_listbox(&listbox);

    let playlists = user_playlists::load_playlists();
    let Some(pl) = playlists.into_iter().find(|p| p.name == playlist_name) else {
        populate_playlists(window, active_playlist);
        return;
    };

    if pl.tracks.is_empty() {
        let empty = gtk::Label::builder()
            .label("No songs in this playlist yet.\nClick + above to add songs.")
            .justify(gtk::Justification::Center)
            .margin_top(32)
            .build();
        empty.add_css_class("caption");
        empty.add_css_class("dim-label");
        listbox.append(&empty);
    } else {
        let library = collect_library_songs(window);
        for track_path in &pl.tracks {
            let matched = library.iter().find(|(_, s)| {
                s.file()
                    .path()
                    .map(|p| p.to_string_lossy().eq_ignore_ascii_case(track_path))
                    .unwrap_or(false)
            });

            let (title_text, artist_text) = if let Some((_, song)) = matched {
                (song.title(), song.artist())
            } else {
                let fname = PathBuf::from(track_path)
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| track_path.clone());
                (fname, "Local file".to_string())
            };

            let row_box = gtk::Box::builder()
                .orientation(gtk::Orientation::Horizontal)
                .spacing(8)
                .build();
            row_box.add_css_class("sidebar-list-row");

            let text_box = gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .spacing(2)
                .hexpand(true)
                .build();

            let title = gtk::Label::builder()
                .label(&title_text)
                .xalign(0.0)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();
            title.add_css_class("song-title");

            let artist = gtk::Label::builder()
                .label(&artist_text)
                .xalign(0.0)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();
            artist.add_css_class("caption");
            artist.add_css_class("dim-label");

            text_box.append(&title);
            text_box.append(&artist);

            let click = gtk::GestureClick::new();
            let path_play = track_path.clone();
            click.connect_released(clone!(@weak window => move |_, _, _, _| {
                play_song_by_path(&window, &path_play);
            }));
            text_box.add_controller(click);

            let rm_btn = gtk::Button::builder()
                .icon_name("window-close-symbolic")
                .valign(gtk::Align::Center)
                .tooltip_text("Remove from Playlist")
                .build();
            rm_btn.add_css_class("flat");
            rm_btn.add_css_class("circular");

            let pl_name_rm = playlist_name.to_string();
            let path_rm = track_path.clone();
            rm_btn.connect_clicked(clone!(
                @weak window,
                @strong active_playlist => move |_| {
                    user_playlists::remove_track_from_playlist(&pl_name_rm, &path_rm);
                    open_playlist_detail(&window, &pl_name_rm, &active_playlist);
                }
            ));

            row_box.append(&text_box);
            row_box.append(&rm_btn);

            let row = gtk::ListBoxRow::builder()
                .child(&row_box)
                .activatable(true)
                .build();
            listbox.append(&row);
        }
    }

    pv.playlists_stack().set_visible_child_name("playlist-detail");
}

fn play_entire_playlist(window: &Window, playlist_name: &str) {
    let playlists = user_playlists::load_playlists();
    let Some(pl) = playlists.into_iter().find(|p| p.name == playlist_name) else {
        return;
    };

    let files: Vec<gio::File> = pl
        .tracks
        .iter()
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .map(gio::File::for_path)
        .collect();

    if files.is_empty() {
        window.add_toast(format!("Playlist \"{}\" has no playable songs", playlist_name));
        return;
    }

    if let Some(first) = pl.tracks.first() {
        play_song_by_path(window, first);
        window.add_toast(format!("Playing playlist \"{}\"", playlist_name));
    }
}

fn show_playlist_dialog(
    window: &Window,
    existing_name: Option<String>,
    active_playlist: Rc<RefCell<Option<String>>>,
) {
    let is_adding = existing_name.is_some();
    let dialog_title = if let Some(ref name) = existing_name {
        format!("Add Songs to \"{}\"", name)
    } else {
        "Create New Playlist".to_string()
    };

    let dialog = adw::Window::builder()
        .title(&dialog_title)
        .transient_for(window)
        .modal(true)
        .default_width(480)
        .default_height(560)
        .build();

    let toolbar_view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    toolbar_view.add_top_bar(&header);

    let root_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .margin_top(12)
        .margin_bottom(18)
        .margin_start(18)
        .margin_end(18)
        .build();

    let name_entry = adw::EntryRow::builder()
        .title("Playlist Name")
        .build();
    if let Some(ref name) = existing_name {
        name_entry.set_text(name);
        name_entry.set_sensitive(false);
    }

    let name_group = adw::PreferencesGroup::new();
    name_group.add(&name_entry);
    root_box.append(&name_group);

    let filter_entry = gtk::SearchEntry::builder()
        .placeholder_text("Filter songs to add…")
        .build();
    root_box.append(&filter_entry);

    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .vexpand(true)
        .build();

    let songs_box = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .build();
    songs_box.add_css_class("boxed-list");

    let library = collect_library_songs(window);
    let checks: Rc<RefCell<Vec<(gtk::ListBoxRow, gtk::CheckButton, String, String)>>> =
        Rc::new(RefCell::new(Vec::new()));

    for (_, song) in library {
        let Some(path) = song.file().path() else {
            continue;
        };
        let path_str = path.to_string_lossy().to_string();
        let search_text = format!("{} {}", song.title(), song.artist()).to_lowercase();

        let row_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(10)
            .margin_top(6)
            .margin_bottom(6)
            .margin_start(10)
            .margin_end(10)
            .build();

        let check = gtk::CheckButton::new();
        let text_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(2)
            .hexpand(true)
            .build();

        let t = gtk::Label::builder()
            .label(&song.title())
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        let a = gtk::Label::builder()
            .label(&song.artist())
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        a.add_css_class("caption");
        a.add_css_class("dim-label");

        text_box.append(&t);
        text_box.append(&a);
        row_box.append(&check);
        row_box.append(&text_box);

        let row = gtk::ListBoxRow::builder().child(&row_box).build();
        songs_box.append(&row);
        checks.borrow_mut().push((row, check, path_str, search_text));
    }

    scroll.set_child(Some(&songs_box));
    root_box.append(&scroll);

    // Live filter
    filter_entry.connect_search_changed(clone!(@strong checks => move |entry| {
        let q = entry.text().trim().to_lowercase();
        for (row, _, _, search_text) in checks.borrow().iter() {
            row.set_visible(q.is_empty() || search_text.contains(&q));
        }
    }));

    let btn_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(10)
        .halign(gtk::Align::End)
        .build();

    let cancel_btn = gtk::Button::builder().label("Cancel").build();
    cancel_btn.add_css_class("pill");

    let save_btn = gtk::Button::builder()
        .label(if is_adding { "Add Selected" } else { "Create Playlist" })
        .build();
    save_btn.add_css_class("suggested-action");
    save_btn.add_css_class("pill");

    btn_box.append(&cancel_btn);
    btn_box.append(&save_btn);
    root_box.append(&btn_box);

    toolbar_view.set_content(Some(&root_box));
    dialog.set_content(Some(&toolbar_view));

    cancel_btn.connect_clicked(clone!(@weak dialog => move |_| {
        dialog.close();
    }));

    save_btn.connect_clicked(clone!(
        @weak dialog,
        @weak window,
        @weak name_entry,
        @strong checks,
        @strong active_playlist => move |_| {
            let name = name_entry.text().trim().to_string();
            if name.is_empty() {
                window.add_toast("Please enter a playlist name".to_string());
                return;
            }
            let selected_paths: Vec<String> = checks
                .borrow()
                .iter()
                .filter(|(_, chk, _, _)| chk.is_active())
                .map(|(_, _, p, _)| p.clone())
                .collect();

            if is_adding {
                user_playlists::add_tracks_to_playlist(&name, selected_paths.clone());
                window.add_toast(format!(
                    "Added {} song(s) to \"{}\"",
                    selected_paths.len(),
                    name
                ));
                open_playlist_detail(&window, &name, &active_playlist);
            } else {
                user_playlists::create_playlist(&name, selected_paths);
                window.add_toast(format!("Created playlist \"{}\"", name));
                active_playlist.replace(Some(name.clone()));
                open_playlist_detail(&window, &name, &active_playlist);
            }
            dialog.close();
        }
    ));

    dialog.present();
    if !is_adding {
        name_entry.grab_focus();
    } else {
        filter_entry.grab_focus();
    }
}

fn split_artists(raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return vec!["Unknown Artist".to_string()];
    }
    let parts: Vec<String> = trimmed
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        vec![trimmed.to_string()]
    } else {
        parts
    }
}

fn clear_box(bx: &gtk::Box) {
    while let Some(child) = bx.first_child() {
        bx.remove(&child);
    }
}

fn artist_initial(name: &str) -> char {
    match name.trim().chars().next() {
        Some(c) if c.is_ascii_alphabetic() => c.to_ascii_uppercase(),
        _ => '#',
    }
}

fn populate_artists(window: &Window, active_artist: &Rc<RefCell<Option<String>>>) {
    let pv = window.playlist_view();
    let listbox = pv.artists_listbox();
    let alpha_bar = pv.artists_alpha_bar();
    let scrolled = pv.artists_scrolled();
    clear_listbox(&listbox);
    clear_box(&alpha_bar);

    let library = collect_library_songs(window);
    let mut artist_map: BTreeMap<String, Vec<(u32, Song)>> = BTreeMap::new();

    for (idx, song) in library {
        for artist in split_artists(&song.artist()) {
            artist_map.entry(artist).or_default().push((idx, song.clone()));
        }
    }

    if artist_map.is_empty() {
        let empty = gtk::Label::builder()
            .label("No artists found.\nAdd a music folder first.")
            .justify(gtk::Justification::Center)
            .margin_top(36)
            .build();
        empty.add_css_class("caption");
        empty.add_css_class("dim-label");
        listbox.append(&empty);
    } else {
        // Track the first ListBoxRow for each initial letter ('#', 'A'..'Z')
        let mut letter_rows: BTreeMap<char, gtk::ListBoxRow> = BTreeMap::new();

        // Sort case-insensitively so 'a' and 'A' group cleanly together
        let mut sorted_artists: Vec<(String, Vec<(u32, Song)>)> = artist_map.into_iter().collect();
        sorted_artists.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));

        for (artist_name, songs) in sorted_artists {
            let row_box = gtk::Box::builder()
                .orientation(gtk::Orientation::Horizontal)
                .spacing(10)
                .build();
            row_box.add_css_class("sidebar-list-row");

            let icon = gtk::Image::builder()
                .icon_name("avatar-default-symbolic")
                .pixel_size(24)
                .build();
            icon.add_css_class("dim-label");

            let text_box = gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .spacing(2)
                .hexpand(true)
                .build();

            let name_lbl = gtk::Label::builder()
                .label(&artist_name)
                .xalign(0.0)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();
            name_lbl.add_css_class("heading");

            let count_lbl = gtk::Label::builder()
                .label(&if songs.len() == 1 {
                    "1 song".to_string()
                } else {
                    format!("{} songs", songs.len())
                })
                .xalign(0.0)
                .build();
            count_lbl.add_css_class("caption");
            count_lbl.add_css_class("dim-label");

            text_box.append(&name_lbl);
            text_box.append(&count_lbl);

            let chevron = gtk::Image::builder()
                .icon_name("go-next-symbolic")
                .build();
            chevron.add_css_class("dim-label");

            row_box.append(&icon);
            row_box.append(&text_box);
            row_box.append(&chevron);

            let row = gtk::ListBoxRow::builder()
                .child(&row_box)
                .activatable(true)
                .build();

            let letter = artist_initial(&artist_name);
            letter_rows.entry(letter).or_insert_with(|| row.clone());

            let click = gtk::GestureClick::new();
            let artist_open = artist_name.clone();
            click.connect_released(clone!(
                @weak window,
                @strong active_artist => move |_, _, _, _| {
                    active_artist.replace(Some(artist_open.clone()));
                    open_artist_detail(&window, &artist_open);
                }
            ));
            row.add_controller(click);

            listbox.append(&row);
        }

        // Build the Contacts-style A-Z quick-jump sidebar
        for (letter, target_row) in letter_rows {
            let btn = gtk::Button::builder()
                .label(&letter.to_string())
                .tooltip_text(&format!("Jump to {}", letter))
                .build();
            btn.add_css_class("flat");
            btn.add_css_class("alpha-index-btn");

            btn.connect_clicked(clone!(
                @weak listbox,
                @weak scrolled,
                @weak target_row => move |_| {
                    if let Some(bounds) = target_row.compute_bounds(&listbox) {
                        scrolled.vadjustment().set_value(bounds.y() as f64);
                    }
                }
            ));

            alpha_bar.append(&btn);
        }
    }

    pv.artists_stack().set_visible_child_name("artists-list");
}

fn open_artist_detail(window: &Window, artist_name: &str) {
    let pv = window.playlist_view();
    pv.artist_detail_title().set_label(artist_name);

    let listbox = pv.artist_songs_listbox();
    clear_listbox(&listbox);

    let library = collect_library_songs(window);
    for (idx, song) in library {
        let artists = split_artists(&song.artist());
        if !artists.iter().any(|a| a.eq_ignore_ascii_case(artist_name)) {
            continue;
        }

        let row_box = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(2)
            .build();
        row_box.add_css_class("sidebar-list-row");

        let title = gtk::Label::builder()
            .label(&song.title())
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        title.add_css_class("song-title");

        let album = gtk::Label::builder()
            .label(&song.album())
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        album.add_css_class("caption");
        album.add_css_class("dim-label");

        row_box.append(&title);
        row_box.append(&album);

        let row = gtk::ListBoxRow::builder()
            .child(&row_box)
            .activatable(true)
            .build();

        let click = gtk::GestureClick::new();
        click.connect_released(clone!(@weak window => move |_, _, _, _| {
            if let Some(player) = window.player() {
                player.skip_to(idx);
                player.play();
            }
        }));
        row.add_controller(click);

        listbox.append(&row);
    }

    pv.artists_stack().set_visible_child_name("artist-detail");
}

fn play_artist_songs(window: &Window, artist_name: &str) {
    let library = collect_library_songs(window);
    for (idx, song) in library {
        let artists = split_artists(&song.artist());
        if artists.iter().any(|a| a.eq_ignore_ascii_case(artist_name)) {
            if let Some(player) = window.player() {
                player.skip_to(idx);
                player.play();
                window.add_toast(format!("Playing {}", artist_name));
            }
            return;
        }
    }
}
