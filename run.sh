#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "$0")" && pwd)"
SCRIPTS_DIR="$ROOT_DIR/scripts"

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
<<<<<<< HEAD
  ps_script="$SCRIPTS_DIR/run-windows.ps1"
  if [[ ! -f "$ps_script" ]]; then
    echo "Missing Windows runner script: $ps_script" >&2
    exit 1
=======
  # Git Bash / MSYS / Cygwin on Windows: prefer the Windows launcher for
  # MSVC/PATH quirks, but allow direct cargo launch when qmake is already set.
  if [[ -n "${QMAKE:-}" ]] && command -v cargo >/dev/null 2>&1; then
    export QT_VERSION_MAJOR="${QT_VERSION_MAJOR:-6}"
    exec cargo run --locked --bin rust_cxxqt_starter -- "$@"
>>>>>>> 5e61709f1d31a24e31217e26b1d1fec9da9778b4
  fi
  if [[ $# -gt 0 && "$1" == -* ]]; then
    exec powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$(cygpath -w "$ps_script")" "$@"
  fi
  exec powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$(cygpath -w "$ps_script")" -CargoArgs "$*"
fi

<<<<<<< HEAD
if [[ ! -f "$SCRIPTS_DIR/run-unix.sh" ]]; then
  echo "Missing Unix runner script: $SCRIPTS_DIR/run-unix.sh" >&2
  exit 1
fi
exec bash "$SCRIPTS_DIR/run-unix.sh" "$@"
=======
if ! command -v cargo >/dev/null 2>&1; then
  echo "Cargo was not found. Install the Rust toolchain first." >&2
  exit 1
fi

qmake_candidates=()
if [[ -n "${QMAKE:-}" ]]; then
  qmake_candidates+=("$QMAKE")
fi
if [[ -n "${QT_KIT:-}" ]]; then
  qmake_candidates+=(
    "$QT_KIT/bin/qmake"
    "$QT_KIT/bin/qmake6"
    "$QT_KIT/bin/qmake.exe"
  )
fi
qmake_candidates+=(
  "$PWD/target/qt/6.8.3/gcc_64/bin/qmake"
  /usr/bin/qmake6
  /usr/bin/qmake-qt6
  /usr/bin/qmake
  /usr/local/bin/qmake6
  /usr/local/bin/qmake
)

qmake=""
for candidate in "${qmake_candidates[@]}"; do
  if [[ -x "$candidate" ]]; then
    qmake="$candidate"
    break
  fi
done
if [[ -z "$qmake" ]]; then
  qmake="$(command -v qmake6 2>/dev/null || command -v qmake-qt6 2>/dev/null || command -v qmake 2>/dev/null || true)"
fi

if [[ -z "$qmake" ]]; then
  echo "Qt 6 qmake was not found. Set QMAKE or QT_KIT, or run requirements-install.sh." >&2
  exit 1
fi

qt_bins="$("$qmake" -query QT_INSTALL_BINS)"
qt_libs="$("$qmake" -query QT_INSTALL_LIBS)"
qt_plugins="$("$qmake" -query QT_INSTALL_PLUGINS)"
qt_qml="$("$qmake" -query QT_INSTALL_QML)"

export QMAKE="$qmake"
export QT_VERSION_MAJOR="${QT_VERSION_MAJOR:-6}"
export PATH="$qt_bins:$PATH"
export LD_LIBRARY_PATH="$qt_libs${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
if [[ "$(uname -s)" == "Darwin" ]]; then
  export DYLD_LIBRARY_PATH="$qt_libs${DYLD_LIBRARY_PATH:+:$DYLD_LIBRARY_PATH}"
fi
export QT_PLUGIN_PATH="$qt_plugins${QT_PLUGIN_PATH:+:$QT_PLUGIN_PATH}"
export QML_IMPORT_PATH="$qt_qml${QML_IMPORT_PATH:+:$QML_IMPORT_PATH}"

has_qpa_platform() {
  local name="$1"
  local dir="$qt_plugins/platforms"
  case "$name" in
    wayland)
      compgen -G "$dir/libqwayland*.so" > /dev/null \
        || compgen -G "$dir/libqwayland*.dylib" > /dev/null
      ;;
    *)
      [[ -e "$dir/libq${name}.so" ]] \
        || [[ -e "$dir/libq${name}.dylib" ]] \
        || compgen -G "$dir/q${name}*.dll" > /dev/null
      ;;
  esac
}

# Pick an available Qt platform plugin when the preferred one for this session
# is missing from the selected Qt kit (for example, Wayland sessions using a
# Qt build that only ships xcb/offscreen). Respect QT_QPA_PLATFORM if set.
if [[ -z "${QT_QPA_PLATFORM:-}" && -d "$qt_plugins/platforms" ]]; then
  preferred=()
  case "$(uname -s)" in
    Linux)
      if [[ "${XDG_SESSION_TYPE:-}" == "wayland" || -n "${WAYLAND_DISPLAY:-}" ]]; then
        preferred=(wayland xcb)
      elif [[ -n "${DISPLAY:-}" ]]; then
        preferred=(xcb wayland)
      fi
      ;;
    Darwin)
      preferred=(cocoa)
      ;;
  esac

  if [[ ${#preferred[@]} -gt 0 ]]; then
    chosen=""
    for platform in "${preferred[@]}"; do
      if has_qpa_platform "$platform"; then
        chosen="$platform"
        break
      fi
    done
    if [[ -n "$chosen" && "$chosen" != "${preferred[0]}" ]]; then
      echo "Qt platform '${preferred[0]}' is unavailable in $qt_plugins/platforms; using '$chosen'." >&2
      export QT_QPA_PLATFORM="$chosen"
    elif [[ -z "$chosen" ]]; then
      echo "Warning: no supported Qt platform plugin found in $qt_plugins/platforms (tried: ${preferred[*]})." >&2
    fi
  fi
fi

# Rebuild only when sources are newer than the binary. cxx-qt emits
# rerun-if-changed for the manifest directory, which on some network/FUSE mounts
# makes Cargo consider every invocation dirty even when nothing changed.
app_bin="./target/debug/rust_cxxqt_starter"
needs_build=0
if [[ ! -x "$app_bin" ]]; then
  needs_build=1
else
  while IFS= read -r -d '' source_file; do
    if [[ "$source_file" -nt "$app_bin" ]]; then
      needs_build=1
      break
    fi
  done < <(find src qml build.rs Cargo.toml Cargo.lock "$qmake" -type f -print0)
fi
if [[ "$needs_build" -eq 1 ]]; then
  cargo build --locked --bin rust_cxxqt_starter
fi

# On some Linux systems a manually installed libxkbcommon in /usr/local shadows
# the system library that libxkbcommon-x11 was built against, crashing Qt's xcb
# platform during startup. Preload the matching library when a mismatch is found.
if [[ "${QT_QPA_PLATFORM:-}" == "xcb" ]] && command -v ldconfig >/dev/null 2>&1; then
  xkb_x11="$(ldconfig -p 2>/dev/null | awk '/libxkbcommon-x11\.so\.0 / {print $NF}' || true)"
  if [[ -n "$xkb_x11" && -f "$xkb_x11" ]]; then
    xkb_compat="$(dirname -- "$xkb_x11")/libxkbcommon.so.0"
    if [[ -e "$xkb_compat" ]]; then
      xkb_resolved="$(ldd "$xkb_x11" 2>/dev/null | awk '/libxkbcommon\.so\.0/ {print $3}' || true)"
      if [[ -n "$xkb_resolved" && "$xkb_resolved" != "$xkb_compat" ]]; then
        export LD_PRELOAD="$xkb_compat${LD_PRELOAD:+:$LD_PRELOAD}"
        echo "Preloading matching $xkb_compat (instead of $xkb_resolved) for xcb." >&2
      fi
    fi
  fi
fi

exec "$app_bin" "$@"
>>>>>>> 5e61709f1d31a24e31217e26b1d1fec9da9778b4
