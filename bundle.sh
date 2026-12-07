#!/usr/bin/env bash
set -e

DEST="/c/Users/Arman/Downloads/Amberol-Windows"
INSTALL="/c/Users/Arman/.gemini/antigravity/scratch/amberol-windows/_install"
UCRT="/ucrt64"

rm -rf "$DEST"
mkdir -p "$DEST/bin" "$DEST/lib/gstreamer-1.0" "$DEST/lib/gdk-pixbuf-2.0/2.10.0/loaders" "$DEST/share/glib-2.0/schemas" "$DEST/share/icons" "$DEST/etc"

# 1. Copy Amberol binary and its installed share files
cp "$INSTALL/bin/amberol.exe" "$DEST/bin/"
cp -r "$INSTALL/share/amberol" "$DEST/share/"
cp -r "$INSTALL/share/locale" "$DEST/share/"
cp -r "$INSTALL/share/icons/hicolor" "$DEST/share/icons/"
cp "$INSTALL/share/glib-2.0/schemas/"*.xml "$DEST/share/glib-2.0/schemas/"

# 2. Copy GLib/GTK helpers, schemas, icons, and fontconfig
for helper in gspawn-win64-helper.exe gspawn-win64-helper-console.exe gdbus.exe; do
  [ -f "$UCRT/bin/$helper" ] && cp "$UCRT/bin/$helper" "$DEST/bin/"
done
cp "$UCRT/share/glib-2.0/schemas/org.gtk."* "$DEST/share/glib-2.0/schemas/" 2>/dev/null || true
cp "$UCRT/share/glib-2.0/schemas/org.gnome.desktop."* "$DEST/share/glib-2.0/schemas/" 2>/dev/null || true
glib-compile-schemas "$DEST/share/glib-2.0/schemas"
cp -r "$UCRT/share/icons/Adwaita" "$DEST/share/icons/"
cp -r "$UCRT/etc/fonts" "$DEST/etc/"

# 3. Copy GDK-Pixbuf loaders (png, jpeg, svg, bmp, gif, ico, tiff)
for loader in "$UCRT/lib/gdk-pixbuf-2.0/2.10.0/loaders/"*.dll; do
  base=$(basename "$loader")
  case "$base" in
    *png*|*jpeg*|*svg*|*bmp*|*gif*|*ico*|*tiff*|*webp*)
      cp "$loader" "$DEST/lib/gdk-pixbuf-2.0/2.10.0/loaders/"
      ;;
  esac
done

# Regenerate loaders.cache with relative paths
(
  cd "$DEST"
  GDK_PIXBUF_MODULEDIR="$DEST/lib/gdk-pixbuf-2.0/2.10.0/loaders" \
    gdk-pixbuf-query-loaders "$DEST/lib/gdk-pixbuf-2.0/2.10.0/loaders/"*.dll \
    | sed "s|C:/Users/Arman/Downloads/Amberol-Windows/||g; s|C:\\\\Users\\\\Arman\\\\Downloads\\\\Amberol-Windows\\\\||g" \
    > "$DEST/lib/gdk-pixbuf-2.0/2.10.0/loaders.cache"
)

# 4. Copy audio-relevant GStreamer plugins (playback, sinks, decoders, parsers, waveform, replaygain)
GST_PLUGINS=(
  libgstcoreelements.dll libgstplayback.dll libgsttypefindfunctions.dll libgstautodetect.dll
  libgstaudioconvert.dll libgstaudioresample.dll libgstvolume.dll libgstreplaygain.dll
  libgstaudioparsers.dll libgstid3demux.dll libgstid3tag.dll libgstisomp4.dll
  libgstogg.dll libgstvorbis.dll libgstopus.dll libgstflac.dll libgstwavparse.dll
  libgstmpg123.dll libgstfaad.dll libgstgio.dll libgstapp.dll libgstadder.dll
  libgstwasapi.dll libgstwasapi2.dll libgstdirectsound.dll libgstlevel.dll
  libgstspectrum.dll libgstequalizer.dll libgstxingmux.dll libgstapetag.dll
  libgsticydemux.dll libgstaiff.dll libgstasfdemux.dll libgstmatroska.dll
  libgstlibav.dll
)
for p in "${GST_PLUGINS[@]}"; do
  [ -f "$UCRT/lib/gstreamer-1.0/$p" ] && cp "$UCRT/lib/gstreamer-1.0/$p" "$DEST/lib/gstreamer-1.0/"
done

# 5. Recursively collect all UCRT64 DLL dependencies
collect_deps() {
  ldd "$@" 2>/dev/null | awk '/\/ucrt64\/bin\// { print $3 }' | sort -u
}

DEPS=$(collect_deps "$DEST/bin/"*.exe "$DEST/lib/gdk-pixbuf-2.0/2.10.0/loaders/"*.dll "$DEST/lib/gstreamer-1.0/"*.dll)
for d in $DEPS; do
  [ -f "$d" ] && cp -n "$d" "$DEST/bin/"
done

for pass in 1 2 3 4; do
  MORE=$(collect_deps "$DEST/bin/"*.dll)
  ADDED=0
  for d in $MORE; do
    base=$(basename "$d")
    if [ -f "$d" ] && [ ! -f "$DEST/bin/$base" ]; then
      cp "$d" "$DEST/bin/"
      ADDED=$((ADDED+1))
    fi
  done
  echo "Pass $pass added $ADDED DLLs"
  [ "$ADDED" -eq 0 ] && break
done

echo "DLL count in bin/: $(ls "$DEST/bin/"*.dll | wc -l)"
echo "Pixbuf loaders copied: $(ls "$DEST/lib/gdk-pixbuf-2.0/2.10.0/loaders/"*.dll | wc -l)"
echo "GStreamer plugins copied: $(ls "$DEST/lib/gstreamer-1.0/"*.dll | wc -l)"
du -sh "$DEST"
