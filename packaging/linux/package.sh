#!/usr/bin/env bash
# Buduje paczki na Linuksa do katalogu dist/:
#   glosmod-<wersja>-linux-x86_64.tar.gz  – binarka + ikony + skrót + instalator do ~/.local
#   Glosmod-<wersja>-x86_64.AppImage      – jeden plik, działa na większości dystrybucji
#
# Użycie: packaging/linux/package.sh [--no-build] [--no-appimage]
# AppImage wymaga appimagetool (w PATH albo w zmiennej APPIMAGETOOL).
set -euo pipefail

cd "$(dirname "$0")/../.."
ROOT=$PWD
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
ARCH=x86_64
DIST=$ROOT/dist
BUILD=1
APPIMAGE=1
for a in "$@"; do
    case $a in
        --no-build) BUILD=0 ;;
        --no-appimage) APPIMAGE=0 ;;
        *) echo "nieznana opcja: $a" >&2; exit 2 ;;
    esac
done

[ $BUILD = 1 ] && cargo build --release --locked
BIN=$ROOT/target/release/glosmod
[ -x "$BIN" ] || { echo "brak $BIN – uruchom bez --no-build" >&2; exit 1; }

mkdir -p "$DIST"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# ---------------------------------------------------------------- tar.gz
NAME=glosmod-$VERSION-linux-$ARCH
PKG=$TMP/$NAME
mkdir -p "$PKG/icons"
install -m755 "$BIN" "$PKG/glosmod"
install -m644 packaging/linux/glosmod.desktop README.md "$PKG/"
for s in 48 128 256; do install -m644 "assets/icons/glosmod-$s.png" "$PKG/icons/"; done
install -m644 assets/logo.svg "$PKG/icons/glosmod.svg"
cat > "$PKG/install.sh" <<'EOF'
#!/usr/bin/env sh
# Instaluje Glosmoda dla bieżącego użytkownika (bez sudo) do ~/.local.
# Odinstalowanie: ./install.sh --uninstall
set -e
cd "$(dirname "$0")"
P=${PREFIX:-$HOME/.local}
if [ "$1" = "--uninstall" ]; then
    rm -f "$P/bin/glosmod" "$P/share/applications/glosmod.desktop" \
          "$P/share/icons/hicolor/scalable/apps/glosmod.svg"
    for s in 48 128 256; do rm -f "$P/share/icons/hicolor/${s}x${s}/apps/glosmod.png"; done
    echo "Odinstalowano Glosmoda z $P"
    exit 0
fi
install -Dm755 glosmod "$P/bin/glosmod"
install -Dm644 glosmod.desktop "$P/share/applications/glosmod.desktop"
install -Dm644 icons/glosmod.svg "$P/share/icons/hicolor/scalable/apps/glosmod.svg"
for s in 48 128 256; do
    install -Dm644 "icons/glosmod-$s.png" "$P/share/icons/hicolor/${s}x${s}/apps/glosmod.png"
done
command -v update-desktop-database >/dev/null && update-desktop-database "$P/share/applications" 2>/dev/null || true
echo "Zainstalowano Glosmoda w $P (uruchom z menu albo poleceniem: glosmod)"
case ":$PATH:" in *":$P/bin:"*) ;; *) echo "Uwaga: $P/bin nie jest w PATH." ;; esac
EOF
chmod 755 "$PKG/install.sh"
tar -C "$TMP" -czf "$DIST/$NAME.tar.gz" "$NAME"
echo "✔ $DIST/$NAME.tar.gz"

# ---------------------------------------------------------------- AppImage
if [ $APPIMAGE = 1 ]; then
    TOOL=${APPIMAGETOOL:-$(command -v appimagetool || true)}
    if [ -z "$TOOL" ]; then
        echo "⚠ pomijam AppImage: brak appimagetool (ustaw APPIMAGETOOL=ścieżka)" >&2
    else
        APPDIR=$TMP/Glosmod.AppDir
        install -Dm755 "$BIN" "$APPDIR/usr/bin/glosmod"
        install -Dm644 packaging/linux/glosmod.desktop "$APPDIR/usr/share/applications/glosmod.desktop"
        install -Dm644 assets/icons/glosmod-256.png "$APPDIR/usr/share/icons/hicolor/256x256/apps/glosmod.png"
        cp packaging/linux/glosmod.desktop "$APPDIR/glosmod.desktop"
        cp assets/icons/glosmod-256.png "$APPDIR/glosmod.png"
        ln -s glosmod.png "$APPDIR/.DirIcon"
        cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/sh
HERE=$(dirname "$(readlink -f "$0")")
exec "$HERE/usr/bin/glosmod" "$@"
EOF
        chmod 755 "$APPDIR/AppRun"
        OUT=$DIST/Glosmod-$VERSION-$ARCH.AppImage
        ARCH=$ARCH "$TOOL" --no-appstream "$APPDIR" "$OUT" >/dev/null
        echo "✔ $OUT"
    fi
fi
