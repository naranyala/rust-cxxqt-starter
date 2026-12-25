#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "$0")"

is_windows_shell() {
  case "${OSTYPE:-}" in
    msys*|cygwin*|win32*) return 0 ;;
  esac
  case "$(uname -s 2>/dev/null || echo unknown)" in
    MINGW*|MSYS*|CYGWIN*) return 0 ;;
  esac
  return 1
}

if is_windows_shell; then
  MSYS2_ARG_CONV_EXCL='*' exec cmd.exe /d /c requirements-install.bat
fi

# Linux/macOS: Qt install is distro/kit-specific; verify tools and fetch Rust deps.
if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust and Cargo are required. Install the Rust toolchain first." >&2
  exit 1
fi

if [ -z "${QMAKE:-}" ] && [ -n "${QT_KIT:-}" ]; then
  if [ -x "$QT_KIT/bin/qmake" ]; then
    QMAKE="$QT_KIT/bin/qmake"
  elif [ -x "$QT_KIT/bin/qmake6" ]; then
    QMAKE="$QT_KIT/bin/qmake6"
  fi
fi

if [ -z "${QMAKE:-}" ]; then
  QMAKE="$(command -v qmake6 2>/dev/null || command -v qmake-qt6 2>/dev/null || command -v qmake 2>/dev/null || true)"
fi

export CARGO_NET_OFFLINE=false
cargo fetch --locked

echo
if [ -n "${QMAKE:-}" ]; then
  echo "Dependencies are ready. Qt qmake detected at: $QMAKE"
  echo "Run: bash run.sh"
else
  echo "Rust dependencies are ready. build.rs will auto-detect qmake from QMAKE, ./.qt, target/qt, or PATH."
  echo "If no Qt kit is present, install a Qt 6.8.x development kit with"
  echo "Core/Gui/Qml/Quick/QuickControls2/Layouts, then run: bash run.sh"
fi