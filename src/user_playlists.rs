// SPDX-License-Identifier: GPL-3.0-or-later

use std::{fs, path::PathBuf};

use gtk::glib;
use log::{debug, warn};
use serde_json::{json, Value};

#[derive(Clone, Debug)]
pub struct UserPlaylist {
    pub name: String,
    pub tracks: Vec<String>,
}

fn playlists_file_path() -> PathBuf {
    let mut dir = glib::user_data_dir();
    dir.push("amberol");
    let _ = fs::create_dir_all(&dir);
    dir.push("playlists.json");
    dir
}

pub fn load_playlists() -> Vec<UserPlaylist> {
    let path = playlists_file_path();
    let Ok(content) = fs::read_to_string(&path) else {
        return Vec::new();
    };

    let Ok(val) = serde_json::from_str::<Value>(&content) else {
        warn!("Unable to parse playlists.json");
        return Vec::new();
    };

    let Some(arr) = val.as_array() else {
        return Vec::new();
    };

    let mut result = Vec::new();
    for item in arr {
        if let Some(name) = item.get("name").and_then(|v| v.as_str()) {
            let tracks = item
                .get("tracks")
                .and_then(|v| v.as_array())
                .map(|t| {
                    t.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            result.push(UserPlaylist {
                name: name.to_string(),
                tracks,
            });
        }
    }
    result
}

pub fn save_playlists(playlists: &[UserPlaylist]) {
    let path = playlists_file_path();
    let arr: Vec<Value> = playlists
        .iter()
        .map(|p| {
            json!({
                "name": p.name,
                "tracks": p.tracks,
            })
        })
        .collect();

    match serde_json::to_string_pretty(&arr) {
        Ok(s) => {
            if let Err(e) = fs::write(&path, s) {
                warn!("Unable to write playlists.json: {e}");
            } else {
                debug!("Saved {} user playlists to {:?}", playlists.len(), path);
            }
        }
        Err(e) => warn!("Unable to serialize playlists: {e}"),
    }
}

pub fn create_playlist(name: &str, tracks: Vec<String>) -> Vec<UserPlaylist> {
    let trimmed = name.trim();
    let mut all = load_playlists();
    if trimmed.is_empty() {
        return all;
    }

    if let Some(existing) = all.iter_mut().find(|p| p.name.eq_ignore_ascii_case(trimmed)) {
        for t in tracks {
            if !existing.tracks.contains(&t) {
                existing.tracks.push(t);
            }
        }
    } else {
        all.push(UserPlaylist {
            name: trimmed.to_string(),
            tracks,
        });
    }
    save_playlists(&all);
    all
}

pub fn add_tracks_to_playlist(name: &str, tracks: Vec<String>) -> Vec<UserPlaylist> {
    let mut all = load_playlists();
    if let Some(pl) = all.iter_mut().find(|p| p.name == name) {
        for t in tracks {
            if !pl.tracks.contains(&t) {
                pl.tracks.push(t);
            }
        }
        save_playlists(&all);
    }
    all
}

pub fn remove_track_from_playlist(name: &str, track_path: &str) -> Vec<UserPlaylist> {
    let mut all = load_playlists();
    if let Some(pl) = all.iter_mut().find(|p| p.name == name) {
        pl.tracks.retain(|t| t != track_path);
        save_playlists(&all);
    }
    all
}

pub fn delete_playlist(name: &str) -> Vec<UserPlaylist> {
    let mut all = load_playlists();
    all.retain(|p| p.name != name);
    save_playlists(&all);
    all
}
