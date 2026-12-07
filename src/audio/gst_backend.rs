// SPDX-FileCopyrightText: 2022  Emmanuele Bassi
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};

use async_channel::Sender;
use glib::clone;
use gst::prelude::*;
use gtk::glib;
use log::{debug, error, warn};

use crate::audio::{PlaybackAction, ReplayGainMode, SeekDirection};

#[derive(Debug)]
pub struct GstBackend {
    sender: Sender<PlaybackAction>,
    gst_player: gst_player::Player,
    replaygain: Option<GstReplayGain>,
    desired_linear_volume: Arc<AtomicU64>,
}

#[derive(Debug)]
pub struct GstReplayGain {
    rg_filter_bin: gst::Element,
    rg_volume: gst::Element,
}

impl GstReplayGain {
    pub fn new() -> Result<GstReplayGain, Box<dyn std::error::Error>> {
        let rg_volume = gst::ElementFactory::make_with_name("rgvolume", Some("rg volume"))?;
        let rg_limiter = gst::ElementFactory::make_with_name("rglimiter", Some("rg limiter"))?;

        let filter_bin = gst::Bin::builder().name("filter bin").build();
        filter_bin.add(&rg_volume)?;
        filter_bin.add(&rg_limiter)?;
        rg_volume.link(&rg_limiter)?;

        let pad_src = rg_limiter.static_pad("src").unwrap();
        pad_src.set_active(true).unwrap();
        let ghost_src = gst::GhostPad::with_target(&pad_src)?;
        filter_bin.add_pad(&ghost_src)?;

        let pad_sink = rg_volume.static_pad("sink").unwrap();
        pad_sink.set_active(true).unwrap();
        let ghost_sink = gst::GhostPad::with_target(&pad_sink)?;
        filter_bin.add_pad(&ghost_sink)?;

        Ok(Self {
            rg_filter_bin: filter_bin.upcast(),
            rg_volume,
        })
    }

    pub fn set_mode(&self, playbin: gst::Element, replaygain: ReplayGainMode) {
        let identity = gst::ElementFactory::make_with_name("identity", None).unwrap();

        let (filter, album_mode) = match replaygain {
            ReplayGainMode::Album => (self.rg_filter_bin.as_ref(), true),
            ReplayGainMode::Track => (self.rg_filter_bin.as_ref(), false),
            ReplayGainMode::Off => (&identity, true),
        };

        self.rg_volume.set_property("album-mode", album_mode);
        playbin.set_property("audio-filter", filter);
    }
}

impl GstBackend {
    pub fn new(sender: Sender<PlaybackAction>) -> Self {
        let dispatcher = gst_player::PlayerGMainContextSignalDispatcher::new(None);
        let gst_player = gst_player::Player::new(
            None::<gst_player::PlayerVideoRenderer>,
            Some(dispatcher.upcast::<gst_player::PlayerSignalDispatcher>()),
        );
        gst_player.set_video_track_enabled(false);

        let mut config = gst_player.config();
        config.set_position_update_interval(250);
        gst_player.set_config(config).unwrap();

        // Force software volume on Windows so WASAPI/DirectSound sinks never
        // override the in-app volume slider with the system volume on track changes.
        #[cfg(target_os = "windows")]
        {
            const GST_PLAY_FLAG_SOFT_VOLUME: u32 = 1 << 4;
            let pipeline = gst_player.pipeline();
            let flags = pipeline.property_value("flags");
            if let Ok(raw) = flags.get::<u32>() {
                pipeline.set_property_from_value(
                    "flags",
                    &(raw | GST_PLAY_FLAG_SOFT_VOLUME).to_value(),
                );
            } else {
                // GstPlayFlags is a GFlags type; set via nick string if u32 cast isn't direct
                let _ = pipeline.set_property_from_str("flags", "audio+soft-volume");
            }
        }

        let res = Self {
            sender,
            gst_player,
            replaygain: GstReplayGain::new().ok(),
            desired_linear_volume: Arc::new(AtomicU64::new(1.0_f64.to_bits())),
        };

        res.setup_signals();

        res
    }

    fn setup_signals(&self) {
        self.gst_player.connect_warning(move |_, warn| {
            warn!("GStreamer warning: {}", warn);
        });

        self.gst_player
            .connect_end_of_stream(clone!(@strong self.sender as sender => move |_| {
                if let Err(e) = sender.send_blocking(PlaybackAction::PlayNext) {
                    error!("Failed to send PlayNext: {e}");
                }
            }));

        self.gst_player.connect_position_updated(
            clone!(@strong self.sender as sender => move |_, clock| {
                if let Some(clock) = clock {
                    let pos = clock.seconds();
                    if let Err(e) = sender.send_blocking(PlaybackAction::UpdatePosition(pos)) {
                        error!("Failed to send UpdatePosition({pos}): {e}");
                    }
                }
            }),
        );

        let desired_vol = self.desired_linear_volume.clone();
        self.gst_player.connect_volume_changed(
            clone!(@strong self.sender as sender => move |player| {
                #[cfg(target_os = "windows")]
                {
                    let target = f64::from_bits(desired_vol.load(Ordering::Relaxed));
                    if (player.volume() - target).abs() > 0.001 {
                        debug!(
                            "Ignoring spurious Windows sink volume {} and re-applying {}",
                            player.volume(),
                            target
                        );
                        player.set_volume(target);
                        return;
                    }
                }
                let _ = &desired_vol;
                let volume = gst_audio::StreamVolume::convert_volume(
                    gst_audio::StreamVolumeFormat::Linear,
                    gst_audio::StreamVolumeFormat::Cubic,
                    player.volume(),
                );
                if let Err(e) = sender.send_blocking(PlaybackAction::VolumeChanged(volume)) {
                    error!("Failed to send VolumeChanged({volume}): {e}");
                }
            }),
        );

        let desired_vol_uri = self.desired_linear_volume.clone();
        self.gst_player.connect_uri_loaded(move |player, _| {
            let target = f64::from_bits(desired_vol_uri.load(Ordering::Relaxed));
            if (player.volume() - target).abs() > 0.001 {
                player.set_volume(target);
            }
        });

        let desired_vol_state = self.desired_linear_volume.clone();
        self.gst_player.connect_state_changed(move |player, state| {
            if matches!(
                state,
                gst_player::PlayerState::Playing | gst_player::PlayerState::Buffering
            ) {
                let target = f64::from_bits(desired_vol_state.load(Ordering::Relaxed));
                if (player.volume() - target).abs() > 0.001 {
                    player.set_volume(target);
                }
            }
        });
    }

    pub fn set_song_uri(&self, uri: Option<&str>) {
        // FIXME: https://gitlab.freedesktop.org/gstreamer/gstreamer/-/issues/1124
        if uri.is_some() {
            self.gst_player.set_uri(uri);
            let target = f64::from_bits(self.desired_linear_volume.load(Ordering::Relaxed));
            self.gst_player.set_volume(target);
        }
    }

    pub fn seek(&self, position: u64, duration: u64, offset: u64, direction: SeekDirection) {
        let offset = gst::ClockTime::from_seconds(offset);
        let position = gst::ClockTime::from_seconds(position);
        let duration = gst::ClockTime::from_seconds(duration);

        let destination = match direction {
            SeekDirection::Backwards if position >= offset => position.checked_sub(offset),
            SeekDirection::Backwards if position < offset => Some(gst::ClockTime::from_seconds(0)),
            SeekDirection::Forward if !duration.is_zero() && position + offset <= duration => {
                position.checked_add(offset)
            }
            SeekDirection::Forward if !duration.is_zero() && position + offset > duration => {
                Some(duration)
            }
            _ => None,
        };

        if let Some(destination) = destination {
            self.gst_player.seek(destination);
        }
    }

    pub fn seek_position(&self, position: u64) {
        self.gst_player.seek(gst::ClockTime::from_seconds(position));
    }

    pub fn seek_start(&self) {
        self.gst_player.seek(gst::ClockTime::from_seconds(0));
    }

    pub fn play(&self) {
        let target = f64::from_bits(self.desired_linear_volume.load(Ordering::Relaxed));
        self.gst_player.set_volume(target);
        self.gst_player.play();
    }

    pub fn pause(&self) {
        self.gst_player.pause();
    }

    pub fn stop(&self) {
        self.gst_player.stop();
    }

    pub fn set_volume(&self, volume: f64) {
        let linear_volume = gst_audio::StreamVolume::convert_volume(
            gst_audio::StreamVolumeFormat::Cubic,
            gst_audio::StreamVolumeFormat::Linear,
            volume,
        );
        debug!("Setting volume to: {}", &linear_volume);
        self.desired_linear_volume
            .store(linear_volume.to_bits(), Ordering::Relaxed);
        self.gst_player.set_volume(linear_volume);
    }

    pub fn set_replaygain(&self, replaygain: ReplayGainMode) {
        if let Some(ref r) = self.replaygain {
            r.set_mode(self.gst_player.pipeline(), replaygain);
        }
    }

    pub fn replaygain_available(&self) -> bool {
        self.replaygain.is_some()
    }
}
