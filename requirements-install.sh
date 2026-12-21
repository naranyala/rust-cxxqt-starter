#!/usr/bin/env bash
set -euo pipefail

# The native bridge currently targets Windows MSVC. Run the shared installer
# from Git Bash on Windows to avoid maintaining two Qt installation paths.
case "${OSTYPE:-}" in
  msys*|cygwin*|win32*) ;;
  *) echo "This project currently requires Windows MSVC. Run this script from Git Bash on Windows." >&2; exit 1 ;;
esac
cd -- "$(dirname -- "$0")"
MSYS2_ARG_CONV_EXCL='*' exec cmd.exe /d /c requirements-install.bat
