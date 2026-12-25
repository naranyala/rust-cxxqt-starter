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

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust and Cargo are required. Install the Rust toolchain first." >&2
  exit 1
fi

export CARGO_NET_OFFLINE=false

if [[ "$(uname -s)" == "Linux" ]]; then
  qt_root="$PWD/target/qt"
  qt_kit="$qt_root/6.8.3/gcc_64"
  python="$PWD/target/qt-tools/venv/bin/python"

  if [[ -x "$qt_kit/bin/qmake" ]]; then
    echo "Qt kit is already installed at $qt_kit"
  elif [[ -z "${QMAKE:-}" && -z "${QT_KIT:-}" ]]; then
    if [[ ! -x "$python" ]]; then
      python3 -m venv "$PWD/target/qt-tools/venv"
    fi
    "$python" -m pip install "aqtinstall==3.3.0"
    "$python" -m aqt install-qt linux desktop 6.8.3 linux_gcc_64 \
      --archives qtbase icu qtdeclarative -O "$qt_root"
  fi
fi

cargo fetch --locked

qmake=""
if [[ -n "${QMAKE:-}" ]]; then
  qmake="$QMAKE"
elif [[ -n "${QT_KIT:-}" && -x "$QT_KIT/bin/qmake" ]]; then
  qmake="$QT_KIT/bin/qmake"
elif [[ -x "$PWD/target/qt/6.8.3/gcc_64/bin/qmake" ]]; then
  qmake="$PWD/target/qt/6.8.3/gcc_64/bin/qmake"
else
  qmake="$(command -v qmake6 2>/dev/null || command -v qmake-qt6 2>/dev/null || command -v qmake 2>/dev/null || true)"
fi

echo
if [[ -n "$qmake" ]]; then
  echo "Dependencies are ready. Qt qmake detected at: $qmake"
  echo "Run: ./run.sh"
else
<<<<<<< HEAD
  echo "Rust dependencies are ready. build.rs will auto-detect qmake from QMAKE, ./.qt, target/qt, or PATH."
  echo "If no Qt kit is present, install a Qt 6.8.x development kit with"
  echo "Core/Gui/Qml/Quick/QuickControls2/Layouts, then run: bash run.sh"
fi
=======
  echo "Rust dependencies are ready, but Qt 6 qmake was not found."
  echo "Install a Qt 6.8.x kit with Core/Gui/Qml/Quick/QuickControls2/Layouts, then run:"
  echo "  export QMAKE=/path/to/Qt/6.8.3/<kit>/bin/qmake"
  echo "  ./run.sh"
fi
>>>>>>> 5e61709f1d31a24e31217e26b1d1fec9da9778b4
