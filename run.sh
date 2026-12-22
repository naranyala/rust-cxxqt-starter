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
  # Git Bash / MSYS / Cygwin on Windows: prefer the Windows launcher for
  # MSVC/PATH quirks, but allow direct cargo launch when qmake is already set.
  if [ -n "${QMAKE:-}" ] && command -v cargo >/dev/null 2>&1; then
    export QT_VERSION_MAJOR="${QT_VERSION_MAJOR:-6}"
    exec cargo run --locked --bin monograph_rust_qt -- "$@"
  fi
  MSYS2_ARG_CONV_EXCL='*' exec cmd.exe /d /c run.bat "$@"
fi

# Linux/macOS (or other Unix shells)
if ! command -v cargo >/dev/null 2>&1; then
  echo "Cargo was not found. Install the Rust toolchain first." >&2
  exit 1
fi

if [ -z "${QMAKE:-}" ]; then
  if [ -n "${QT_KIT:-}" ]; then
    if [ -x "$QT_KIT/bin/qmake" ]; then
      QMAKE="$QT_KIT/bin/qmake"
    elif [ -x "$QT_KIT/bin/qmake6" ]; then
      QMAKE="$QT_KIT/bin/qmake6"
    elif [ -x "$QT_KIT/bin/qmake.exe" ]; then
      QMAKE="$QT_KIT/bin/qmake.exe"
    fi
  fi
fi

if [ -z "${QMAKE:-}" ]; then
  QMAKE="$(command -v qmake6 2>/dev/null || command -v qmake-qt6 2>/dev/null || command -v qmake 2>/dev/null || true)"
fi

if [ -z "${QMAKE:-}" ]; then
  echo "Qt 6 qmake was not found." >&2
  echo "Set QMAKE or QT_KIT to a Qt 6.8.x kit with QML/Quick modules, then rerun." >&2
  echo "Example: export QMAKE=/path/to/Qt/6.8.3/gcc_64/bin/qmake" >&2
  exit 1
fi

export QMAKE
QT_BIN="$(dirname "$QMAKE")"
export QT_VERSION_MAJOR="${QT_VERSION_MAJOR:-6}"
export PATH="$QT_BIN:$PATH"

# Help native Qt libs be found when running outside a fully configured shell.
if [ -d "$QT_BIN/../lib" ]; then
  export LD_LIBRARY_PATH="$QT_BIN/../lib:${LD_LIBRARY_PATH:-}"
  if [ "$(uname -s 2>/dev/null || echo unknown)" = "Darwin" ]; then
    export DYLD_LIBRARY_PATH="$QT_BIN/../lib:${DYLD_LIBRARY_PATH:-}"
  fi
fi

exec cargo run --locked --bin monograph_rust_qt -- "$@"