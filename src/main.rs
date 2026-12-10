// SPDX-FileCopyrightText: 2022  Emmanuele Bassi
// SPDX-License-Identifier: GPL-3.0-or-later

#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod application;
mod audio;
mod config;
mod cover_picture;
mod drag_overlay;
mod i18n;
mod playback_control;
mod playlist_view;
mod queue_row;
mod search;
mod sidebar_views;
mod song_cover;
mod song_details;
mod sort;
mod user_playlists;
mod utils;
mod volume_control;
mod waveform_view;
mod window;

use std::env;

use config::{APPLICATION_ID, GETTEXT_PACKAGE, LOCALEDIR, PKGDATADIR, PROFILE};
use gettextrs::{bind_textdomain_codeset, bindtextdomain, setlocale, textdomain, LocaleCategory};
use gtk::{gio, glib, prelude::*};
use log::{debug, error, LevelFilter};

use self::application::Application;

#[cfg(target_os = "windows")]
fn configure_windows_env() {
    if let Ok(exe_path) = env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let root = if exe_dir.join("share").exists() {
                exe_dir.to_path_buf()
            } else if let Some(parent) = exe_dir.parent() {
                if parent.join("share").exists() {
                    parent.to_path_buf()
                } else {
                    exe_dir.to_path_buf()
                }
            } else {
                exe_dir.to_path_buf()
            };

            let schemas = root.join("share").join("glib-2.0").join("schemas");
            if schemas.exists() && env::var_os("GSETTINGS_SCHEMA_DIR").is_none() {
                env::set_var("GSETTINGS_SCHEMA_DIR", &schemas);
            }

            let share = root.join("share");
            if share.exists() && env::var_os("XDG_DATA_DIRS").is_none() {
                env::set_var("XDG_DATA_DIRS", &share);
            }

            let gst_plugins = root.join("lib").join("gstreamer-1.0");
            if gst_plugins.exists() {
                if env::var_os("GST_PLUGIN_PATH").is_none() {
                    env::set_var("GST_PLUGIN_PATH", &gst_plugins);
                }
                if env::var_os("GST_PLUGIN_SYSTEM_PATH_1_0").is_none() {
                    env::set_var("GST_PLUGIN_SYSTEM_PATH_1_0", &gst_plugins);
                }
            }

            let pixbuf_dir = root.join("lib").join("gdk-pixbuf-2.0").join("2.10.0");
            let loaders_cache = pixbuf_dir.join("loaders.cache");
            if loaders_cache.exists() && env::var_os("GDK_PIXBUF_MODULE_FILE").is_none() {
                env::set_var("GDK_PIXBUF_MODULE_FILE", &loaders_cache);
            }
            let loaders_dir = pixbuf_dir.join("loaders");
            if loaders_dir.exists() && env::var_os("GDK_PIXBUF_MODULEDIR").is_none() {
                env::set_var("GDK_PIXBUF_MODULEDIR", &loaders_dir);
            }

            let fonts = root.join("etc").join("fonts");
            if fonts.exists() && env::var_os("FONTCONFIG_PATH").is_none() {
                env::set_var("FONTCONFIG_PATH", &fonts);
            }

            if env::args_os().len() <= 1 {
                let _ = env::set_current_dir(&root);
            }
        }
    }
}

fn main() -> glib::ExitCode {
    #[cfg(target_os = "windows")]
    configure_windows_env();

    let mut builder = pretty_env_logger::formatted_builder();
    if APPLICATION_ID.ends_with("Devel") {
        builder.filter(Some("amberol"), LevelFilter::Debug);
    } else {
        builder.filter(Some("amberol"), LevelFilter::Info);
    }
    builder.init();

    // Set up gettext translations
    debug!("Setting up locale data");
    setlocale(LocaleCategory::LcAll, "");

    let locale_dir = if std::path::Path::new(LOCALEDIR).exists() {
        std::path::PathBuf::from(LOCALEDIR)
    } else if let Ok(mut exe_dir) = env::current_exe() {
        exe_dir.pop();
        let sibling = exe_dir.join("share").join("locale");
        if sibling.exists() {
            sibling
        } else {
            exe_dir.join("..").join("share").join("locale")
        }
    } else {
        std::path::PathBuf::from(LOCALEDIR)
    };

    let _ = bindtextdomain(GETTEXT_PACKAGE, locale_dir);
    let _ = bind_textdomain_codeset(GETTEXT_PACKAGE, "UTF-8");
    let _ = textdomain(GETTEXT_PACKAGE);

    #[cfg(not(target_os = "windows"))]
    {
        debug!("Setting up pulseaudio environment");
        let app_id = APPLICATION_ID.trim_end_matches(".Devel");
        env::set_var("PULSE_PROP_application.icon_name", app_id);
        env::set_var("PULSE_PROP_application.metadata().name", "Amberol");
        env::set_var("PULSE_PROP_media.role", "music");
    }

    debug!("Loading resources");
    let resources = {
        let mut candidates: Vec<std::path::PathBuf> = Vec::new();
        if let Ok(mut exe_dir) = env::current_exe() {
            exe_dir.pop();
            candidates.push(exe_dir.join("amberol.gresource"));
            candidates.push(exe_dir.join("share").join("amberol").join("amberol.gresource"));
            candidates.push(exe_dir.join("..").join("share").join("amberol").join("amberol.gresource"));
        }
        candidates.push(std::path::PathBuf::from(PKGDATADIR).join("amberol.gresource"));

        let mut loaded = None;
        for candidate in &candidates {
            if candidate.exists() {
                match gio::Resource::load(candidate) {
                    Ok(res) => {
                        debug!("Loaded resources from {:?}", candidate);
                        loaded = Some(res);
                        break;
                    }
                    Err(err) => {
                        error!("Failed to load resources from {:?}: {}", candidate, err);
                    }
                }
            }
        }
        loaded.expect("Unable to find amberol.gresource")
    };
    gio::resources_register(&resources);

    debug!("Setting up application (profile: {})", &PROFILE);
    glib::set_application_name("Amberol");
    glib::set_program_name(Some("amberol"));

    gst::init().expect("Failed to initialize gstreamer");

    let ctx = glib::MainContext::default();
    let _guard = ctx.acquire().unwrap();

    Application::new().run()
}
