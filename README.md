<div align="center">

<img src="./data/icons/hicolor/scalable/apps/io.bassi.Amberol.svg" width="128" height="128" alt="Amberol Icon" />

# Amberol for Windows

**A small, minimalist, and beautifully adaptive music player — brought from GNOME to Windows.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64)-0078D6?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/armancodes38/amberol-windows/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Rust-GTK4%20%2B%20Libadwaita-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-GPL--3.0--or--later-blue?style=for-the-badge)](./LICENSES/GPL-3.0-or-later.txt)
[![Latest Release](https://img.shields.io/github/v/release/armancodes38/amberol-windows?style=for-the-badge&color=2ea44f&label=Download)](https://github.com/armancodes38/amberol-windows/releases/latest)

<br/>

[**Download Windows Installer**](#-download--install-windows) · [**Screenshots**](#-screenshots) · [**What's New for Windows**](#-whats-new-in-the-windows-port) · [**Build from Source**](#-building-from-source-on-windows) · [**Credits**](#-credits--attribution)

</div>

---

## ✨ About

**Amberol** is a minimalist local music player originally created for GNOME by **Emmanuele Bassi**. It doesn't clutter your screen with music library databases, lyric scrapers, or bloated menus — *it plays your music, looks stunning doing it, and stays out of your way.*

This repository is an **unofficial Windows port & enhancement** created by [**Arman (@armancodes38)**](https://github.com/armancodes38) with AI assistance, bringing the native **Rust + GTK4 + Libadwaita + GStreamer** Amberol experience to Windows 10 & Windows 11 users with a single-click installer.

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

## 🚀 What's New in the Windows Port

| Feature | Description |
| :--- | :--- |
| 🎨 **Adaptive Cover Art Colors** | Automatically extracts your track's album art palette and blends a smooth gradient background. |
| 🌊 **Interactive Waveform Scrubber** | Generates a live audio waveform via GStreamer so you can scrub through tracks visually. |
| 🔍 **Live UI Size Setting** | Built-in **UI Size** menu (`Compact 100%`, `Comfortable 120%`, `Large 140%` default, `Extra Large 160%`) — resizes text, cover art, waveform, and controls live without restarting. |
| 📦 **Native Windows Installer** | Clean `Amberol-Setup.exe` (~60 MB) with Start Menu & Desktop shortcuts, embedded Amberol app icon, and a proper Windows uninstaller — no MSYS2 or terminal required. |
| ⚡ **Zero-Console Direct `.exe`** | Launches directly as a native Windows GUI executable with self-configuring runtime paths. |
| 🎵 **Broad Format Support** | Plays MP3, FLAC, OGG/Vorbis, Opus, M4A/AAC, WAV, and more via bundled GStreamer plugins + ReplayGain support. |

---

## 📥 Download & Install (Windows)

1. Go to the [**Latest Release**](https://github.com/armancodes38/amberol-windows/releases/latest).
2. Download **`Amberol-Setup.exe`** (or **`Amberol-Windows-Setup.zip`** and extract it).
3. Double-click **`Amberol-Setup.exe`** to install Amberol (works per-user without admin rights, or system-wide).
4. Launch **Amberol** from your Start Menu or Desktop, then drag & drop your music folder or songs!

---

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + P` | Play / Pause |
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
# Then compile installer/amberol.iss with Inno Setup 6 (ISCC.exe)
```

---

## 🤝 Credits & Attribution

* **Original Project & Creator:** [GNOME Amberol](https://gitlab.gnome.org/World/amberol) by **Emmanuele Bassi** (also mirrored at [adamjatim/amberol](https://github.com/adamjatim/amberol)).
* **Windows Port, UI Scaling & Packaging:** [**Arman (@armancodes38)**](https://github.com/armancodes38), built with AI assistance (**Google Antigravity**).

---

## 📄 License

Copyright © 2022 **Emmanuele Bassi**  
Windows Port & Enhancements © 2026 **Arman**

Amberol is free software released under the terms of the **GNU General Public License v3.0 or later** ([GPL-3.0-or-later](./LICENSES/GPL-3.0-or-later.txt)).
