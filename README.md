<div align="center">

<img src="./data/icons/hicolor/scalable/apps/io.bassi.Amberol.svg" width="128" height="128" alt="Amberol Icon" />

# Amberol for Windows

**A small, minimalist, and beautifully adaptive music player — brought natively from GNOME to Windows.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64)-0078D6?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/armancodes38/amberol-windows/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Rust-GTK4%20%2B%20Libadwaita-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-GPL--3.0--or--later-blue?style=for-the-badge)](./LICENSES/GPL-3.0-or-later.txt)
[![Latest Release](https://img.shields.io/github/v/release/armancodes38/amberol-windows?style=for-the-badge&color=2ea44f&label=Download)](https://github.com/armancodes38/amberol-windows/releases/latest)

<br/>

[**Download Installer**](#-download--install-windows) · [**Screenshots**](#-screenshots) · [**Features**](#-windows-edition-highlights) · [**Companion Music Downloader**](#-companion-music-downloader-tool) · [**Build from Source**](#-building-from-source-on-windows) · [**Credits**](#-credits--attribution)

</div>

---

## ✨ Overview

**Amberol** is a minimalist local music player originally created for GNOME by **Emmanuele Bassi**. Designed to stay out of your way, it focuses purely on playing your local music library with rich adaptive visuals and zero clutter.

**Amberol for Windows** adapts and maintains the native **Rust + GTK4 + Libadwaita + GStreamer** application for Windows 10 and Windows 11, complete with Windows desktop refinements, live UI scaling, playlist sorting, independent persistent software volume, and a single-click installer — maintained by [**Arman (@armancodes38)**](https://github.com/armancodes38).

---

## 📸 Screenshots

<div align="center">

### Adaptive Album-Art Theming & Live UI Size Presets (Windows 11)
<img src="./data/screenshots/windows/amberol-windows-ui-scale.jpg" alt="Amberol on Windows with UI Size presets" width="85%" />

<br/><br/>

<table>
  <tr>
    <td align="center" width="50%">
      <img src="./data/screenshots/windows/amberol-windows-desktop.jpg" alt="Amberol Windowed on Windows" width="100%" />
      <br/><sub><b>Compact / Windowed Mode</b></sub>
    </td>
    <td align="center" width="50%">
      <img src="./data/screenshots/windows/amberol-windows-maximized.jpg" alt="Amberol Maximized on Windows" width="100%" />
      <br/><sub><b>Full-Screen / Maximized Mode</b></sub>
    </td>
  </tr>
</table>

</div>

---

## 🚀 Windows Edition Highlights

| Feature | Description |
| :--- | :--- |
| 🎨 **Adaptive Cover Art Gradient** | Extracts your current track's album art color palette and blends a smooth, dynamic gradient across the window. |
| 🌊 **Interactive Waveform Scrubber** | Generates a live audio waveform via GStreamer for smooth visual seeking. |
| 🔍 **Live UI Size Presets** | Built-in **UI Size** menu (`Compact 100%`, `Comfortable 120%`, `Large 140%` default, `Extra Large 160%`) — scales text, cover art, waveform, and controls live without restarting. |
| 🔊 **Independent Persistent Volume & Animated HUD** | Uses GStreamer software volume so track changes never reset to Windows system volume, persists your volume across restarts, and reveals a minimal animated percentage indicator while adjusting. |
| 🗂️ **Sidebar Tabs: All Songs, Playlists & Artists** | Switch cleanly between your full queue, persistent **Custom Playlists** (create, add/remove tracks, play anytime), and an **Artists** browser with a Contacts-style **A–Z quick-jump bar** and preserved scroll position. |
| 🔄 **Live Folder Refresh** | Click the **Refresh** button in the sidebar header to instantly scan your active music folder and add newly downloaded songs without interrupting playback. |
| 🖼️ **Auto Center-Cropped Square Cover Art** | Automatically center-crops widescreen (16:9) thumbnails into crisp `1:1` square album art across both existing and newly added tracks. |
| 🪟 **Balanced Windowed Mode & Centered Startup** | Opens dead-center on your screen with a well-proportioned windowed layout that fits both sidebar and playback controls, plus highlighted active Repeat states. |
| 🔽 **Sidebar Playlist Sorting** | Sort your queue directly from the playlist header by **Title (A–Z / Z–A)**, **Artist**, **Album**, or **Duration (Shortest / Longest)** while keeping the active song playing seamlessly. |
| ⌨️ **Instant Spacebar Play / Pause** | Press `Space` anywhere in the app (outside the search box) to play or pause immediately. |
| 📦 **Native Windows Setup Installer** | Clean `Amberol-Setup.exe` (~60 MB) with Start Menu & Desktop shortcuts, embedded multi-resolution app icon, and a standard Windows uninstaller. |
| 🎵 **Broad Audio Format Support** | Plays Opus, FLAC, MP3, M4A/AAC, OGG/Vorbis, WAV, and more via bundled GStreamer plugins with ReplayGain support. |

---

## 📥 Download & Install (Windows)

1. Go to the [**Latest Release**](https://github.com/armancodes38/amberol-windows/releases/latest).
2. Download **`Amberol-Setup.exe`** (or **`Amberol-Windows-Setup.zip`** and extract it).
3. Run **`Amberol-Setup.exe`** to install Amberol (supports per-user install without admin rights, or system-wide).
4. Launch **Amberol** from your Start Menu or Desktop and drag & drop your music folder or audio files!

---

## 🎧 Companion Music Downloader Tool

Included in the [Releases](https://github.com/armancodes38/amberol-windows/releases/latest) (and under [`tools/music-downloader/`](./tools/music-downloader)) is **`Amberol-Music-Downloader.zip`** — an optional, lightweight companion utility for saving permitted audio tracks or playlists from YouTube Music / YouTube formatted cleanly for Amberol:

* **Ready for Any Windows 10/11 PC:** On first launch, automatically checks for `yt-dlp`, `FFmpeg`, and `Node.js` and offers a 1-click automatic install via Windows `winget` if any are missing.
* **Amberol-Ready Metadata & Cover Art:** Saves high-efficiency `.opus` audio with embedded `1:1` square album art and clean `Artist / Album / Title` tags so tracks display adaptive gradients right away.
* **Single Songs & Full Playlists:** Defaults to your Windows `Music` folder (or any custom folder via `[F]`), detects playlists automatically, and supports optional browser/`cookies.txt` sign-in (`[C]`) and 1-click `yt-dlp` updates (`[U]`).

---

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Space` or `Ctrl + P` | Play / Pause |
| `Ctrl + N` / `Ctrl + B` | Next / Previous track |
| `Ctrl + Right` / `Ctrl + Left` | Seek forward / backward 10s |
| `Ctrl + S` / `Ctrl + A` | Add song / Add folder |
| `Ctrl + F` | Search playlist |
| `Ctrl + R` | Toggle shuffle |
| `F9` | Toggle playlist sidebar |
| `Ctrl + L` | Clear queue |
| `Ctrl + Q` | Quit |

---

## 🛠️ Building from Source on Windows

Amberol for Windows builds natively using **MSYS2 (UCRT64)**:

```bash
# 1. Install dependencies in MSYS2 UCRT64
pacman -Sy --needed \
  mingw-w64-ucrt-x86_64-gcc \
  mingw-w64-ucrt-x86_64-pkgconf \
  mingw-w64-ucrt-x86_64-rust \
  mingw-w64-ucrt-x86_64-meson \
  mingw-w64-ucrt-x86_64-ninja \
  mingw-w64-ucrt-x86_64-gtk4 \
  mingw-w64-ucrt-x86_64-libadwaita \
  mingw-w64-ucrt-x86_64-gstreamer \
  mingw-w64-ucrt-x86_64-gst-plugins-base \
  mingw-w64-ucrt-x86_64-gst-plugins-good \
  mingw-w64-ucrt-x86_64-gst-plugins-bad \
  mingw-w64-ucrt-x86_64-gst-plugins-ugly \
  mingw-w64-ucrt-x86_64-gst-libav \
  mingw-w64-ucrt-x86_64-gettext \
  mingw-w64-ucrt-x86_64-adwaita-icon-theme \
  mingw-w64-ucrt-x86_64-librsvg

# 2. Configure, compile, and install locally
meson setup _build --prefix="$(pwd)/_install"
meson compile -C _build
meson install -C _build

# 3. Create standalone Windows bundle & Inno Setup installer
bash bundle.sh
# Compile installer/amberol.iss with Inno Setup 6 (ISCC.exe)
```

---

## 🤝 Credits & Attribution

* **Original Author & Upstream Project:** [GNOME Amberol](https://gitlab.gnome.org/World/amberol) by **Emmanuele Bassi** (mirrored at [adamjatim/amberol](https://github.com/adamjatim/amberol)).
* **Windows Adaptation, UI Refinements & Packaging:** Maintained by [**Arman (@armancodes38)**](https://github.com/armancodes38).

---

## 📄 License

Copyright © 2022 **Emmanuele Bassi**  
Windows Port & Enhancements © 2026 **Arman**

Amberol is free software released under the terms of the **GNU General Public License v3.0 or later** ([GPL-3.0-or-later](./LICENSES/GPL-3.0-or-later.txt)).
