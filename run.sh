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
  ps_script="$SCRIPTS_DIR/run-windows.ps1"
  if [[ ! -f "$ps_script" ]]; then
    echo "Missing Windows runner script: $ps_script" >&2
    exit 1
  fi
  if [[ $# -gt 0 && "$1" == -* ]]; then
    exec powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$(cygpath -w "$ps_script")" "$@"
  fi
  exec powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$(cygpath -w "$ps_script")" -CargoArgs "$*"
fi

if [[ ! -f "$SCRIPTS_DIR/run-unix.sh" ]]; then
  echo "Missing Unix runner script: $SCRIPTS_DIR/run-unix.sh" >&2
  exit 1
fi
exec bash "$SCRIPTS_DIR/run-unix.sh" "$@"
