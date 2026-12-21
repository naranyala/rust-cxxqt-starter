#!/usr/bin/env bash
set -euo pipefail

case "${OSTYPE:-}" in
  msys*|cygwin*|win32*) ;;
  *) echo "This app targets Windows MSVC. Run this script from Git Bash on Windows." >&2; exit 1 ;;
esac

cd -- "$(dirname -- "$0")"
MSYS2_ARG_CONV_EXCL='*' exec cmd.exe /d /c run.bat "$@"
