#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "$0")/.."

if ! command -v cargo >/dev/null 2>&1; then
  echo "Cargo was not found. Install the Rust toolchain first." >&2
  exit 1
fi

qmake="${QMAKE:-}"
if [[ -z "$qmake" && -n "${QT_KIT:-}" ]]; then
  for candidate in "$QT_KIT"/bin/qmake "$QT_KIT"/bin/qmake6 "$QT_KIT"/bin/qmake-qt6; do
    if [[ -x "$candidate" ]]; then qmake="$candidate"; break; fi
  done
fi

if [[ -z "$qmake" ]]; then
  for root in .qt target/qt; do
    while IFS= read -r candidate; do
      if [[ -x "$candidate" ]]; then qmake="$candidate"; break 2; fi
    done < <(find "$root" -type f \( -name qmake -o -name qmake6 -o -name qmake-qt6 \) 2>/dev/null | sort | head -20)
  done
fi

if [[ -z "$qmake" ]]; then
  qmake="$(command -v qmake6 2>/dev/null || command -v qmake-qt6 2>/dev/null || command -v qmake 2>/dev/null || true)"
fi

if [[ -z "$qmake" ]]; then
  echo "Qt 6 qmake was not found." >&2
  echo "Set QMAKE or QT_KIT, place a Qt kit under ./.qt, or install Qt 6 development packages." >&2
  echo "Example: export QMAKE=/usr/lib/qt6/bin/qmake" >&2
  exit 1
fi

export QMAKE="$qmake"
qt_bin="$(dirname "$qmake")"
qt_root="$(dirname "$qt_bin")"
export PATH="$qt_bin:$PATH"
export QT_VERSION_MAJOR="${QT_VERSION_MAJOR:-6}"
export QT_PLUGIN_PATH="${QT_PLUGIN_PATH:-$qt_root/plugins}"
export QML_IMPORT_PATH="${QML_IMPORT_PATH:-$qt_root/qml}"
export QML2_IMPORT_PATH="${QML2_IMPORT_PATH:-$qt_root/qml}"

if [[ -d "$qt_root/lib" ]]; then
  export LD_LIBRARY_PATH="$qt_root/lib:${LD_LIBRARY_PATH:-}"
  if [[ "$(uname -s)" == "Darwin" ]]; then
    export DYLD_LIBRARY_PATH="$qt_root/lib:${DYLD_LIBRARY_PATH:-}"
  fi
fi

if [[ $# -eq 0 ]]; then
  set -- run --locked --bin rust_cxxqt_starter
fi

echo "==> Using QMAKE: $QMAKE"
echo "==> Running: cargo $*"
exec cargo "$@"
