#!/usr/bin/env bash
# Re-imports the native macOS backend sources and the interop IDL from an
# upstream Avalonia checkout and applies the spark-ui renames.
#
#   scripts/sync-native.sh /path/to/Avalonia      # sync sources + IDL
#   scripts/sync-native.sh --filter < in > out    # only apply the renames to a stream
#
# Copied:
#   <upstream>/native/Avalonia.Native/inc/*.h      -> native/SparkUI.Native/inc/
#       (except the generated avalonia-native.h: the header is produced at
#        build time by microcom-codegen from the IDL)
#   <upstream>/native/Avalonia.Native/src/OSX/*.{h,mm} -> native/SparkUI.Native/src/OSX/
#   <upstream>/src/Avalonia.Native/avn.idl         -> src/SparkUI.Native/spk.idl
#
# Renames (case-sensitive, applied in this order to file contents and file names):
#   Avalonia.Native -> SparkUI.Native
#   Avalonia -> Spark      avalonia -> spark      AVALONIA -> SPARK
#   Avn      -> Spk        avn      -> spk        AVN      -> SPK
# Special cases handled before the general rules:
#   AvNS<Class> (ObjC category names, e.g. on NSScreen) -> SpkNS<Class>
#   links to the upstream issue trackers -> "upstream issues <n>" /
#   "upstream tracker issue <id>" (a renamed URL would point nowhere)
# In addition the per-file upstream copyright/licence comment lines are removed
# from the sources; they are reproduced in native/SparkUI.Native/NOTICE.md.
#
# Local modifications, if any, live in native/SparkUI.Native/patches/*.patch and
# are applied (in name order) after the rename.
#
# This script and the NOTICE files are the only places where the upstream name
# may appear.
set -euo pipefail

rename_filter() {
    sed -E \
        -e '/Copyright .*Avalonia/d' \
        -e '/Licensed under the MIT license\. See licence\.md/d' \
        -e 's#https?://github\.com/AvaloniaUI/Avalonia/(issues|pull)/([0-9]+)#upstream \1 \2#g' \
        -e 's#https?://yt\.avaloniaui\.net/issue/([A-Za-z0-9-]+)#upstream tracker issue \1#g' \
        -e 's/AvNS/SpkNS/g' \
        -e 's/Avalonia\.Native/SparkUI.Native/g' \
        -e 's/Avalonia/Spark/g' -e 's/avalonia/spark/g' -e 's/AVALONIA/SPARK/g' \
        -e 's/Avn/Spk/g' -e 's/avn/spk/g' -e 's/AVN/SPK/g'
}

rename_name() {
    printf '%s' "$1" | sed -E \
        -e 's/Avalonia\.Native/SparkUI.Native/g' \
        -e 's/Avalonia/Spark/g' -e 's/avalonia/spark/g' -e 's/AVALONIA/SPARK/g' \
        -e 's/Avn/Spk/g' -e 's/avn/spk/g' -e 's/AVN/SPK/g'
}

if [[ "${1:-}" == "--filter" ]]; then
    rename_filter
    exit 0
fi

if [[ $# -ne 1 || ! -d "$1/native/Avalonia.Native/src/OSX" ]]; then
    echo "usage: $0 <path to upstream Avalonia checkout> | --filter" >&2
    exit 2
fi

UPSTREAM=$(cd "$1" && pwd)
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
SRC_NATIVE="$UPSTREAM/native/Avalonia.Native"
DST_NATIVE="$ROOT/native/SparkUI.Native"
DST_IDL="$ROOT/src/SparkUI.Native/spk.idl"

if [[ -f "$DST_NATIVE/UPSTREAM_REVISION" && "$(<"$DST_NATIVE/UPSTREAM_REVISION")" == "pre-rewrite revision" ]]; then
    echo "error: UPSTREAM_REVISION: recorded before the history rewrite; not reproducible from this repository" >&2
    exit 2
fi

copy_renamed() { # <source file> <destination dir>
    local dst="$2/$(rename_name "$(basename "$1")")"
    LC_ALL=C rename_filter < "$1" > "$dst"
}

rm -rf "$DST_NATIVE/inc" "$DST_NATIVE/src/OSX"
mkdir -p "$DST_NATIVE/inc" "$DST_NATIVE/src/OSX"

for f in "$SRC_NATIVE"/inc/*.h; do
    [[ "$(basename "$f")" == "avalonia-native.h" ]] && continue
    copy_renamed "$f" "$DST_NATIVE/inc"
done
for f in "$SRC_NATIVE"/src/OSX/*.h "$SRC_NATIVE"/src/OSX/*.mm; do
    copy_renamed "$f" "$DST_NATIVE/src/OSX"
done
LC_ALL=C rename_filter < "$UPSTREAM/src/Avalonia.Native/avn.idl" > "$DST_IDL"

if compgen -G "$DST_NATIVE/patches/*.patch" > /dev/null; then
    for p in "$DST_NATIVE"/patches/*.patch; do
        echo "applying $(basename "$p")"
        patch -s -p1 -d "$ROOT" < "$p"
    done
fi

REV=$(git -C "$UPSTREAM" rev-parse HEAD 2>/dev/null || echo unknown)
echo "$REV" > "$DST_NATIVE/UPSTREAM_REVISION"

# Nothing but the NOTICE may still carry the upstream name.
if grep -rniE 'avalon|avn' "$DST_NATIVE/inc" "$DST_NATIVE/src" "$DST_IDL"; then
    echo "error: upstream names left after rename (see above)" >&2
    exit 1
fi
if find "$DST_NATIVE/inc" "$DST_NATIVE/src" | grep -iE 'avalon|avn'; then
    echo "error: upstream names left in file names (see above)" >&2
    exit 1
fi
echo "synced $(find "$DST_NATIVE/inc" "$DST_NATIVE/src" -type f | wc -l | tr -d ' ') files from $UPSTREAM @ $REV"
