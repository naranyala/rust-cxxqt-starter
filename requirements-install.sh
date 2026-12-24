#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "$0")"

case "${OSTYPE:-}" in
  msys*|cygwin*|win32*)
    MSYS2_ARG_CONV_EXCL='*' exec cmd.exe /d /c requirements-install.bat
    ;;
esac

qt_root="$PWD/target/qt"
qt_kit="$qt_root/6.8.3/gcc_64"
python="$PWD/target/qt-tools/venv/bin/python"

if [[ -x "$qt_kit/bin/qmake" ]]; then
  echo "Qt kit is already installed at $qt_kit"
else
  if [[ ! -x "$python" ]]; then
    python3 -m venv "$PWD/target/qt-tools/venv"
  fi
  "$python" -m pip install "aqtinstall==3.3.0"
  "$python" -m aqt install-qt linux desktop 6.8.3 linux_gcc_64 \
    --archives qtbase icu qtdeclarative -O "$qt_root"
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "Cargo was not found. Install the Rust toolchain first." >&2
  exit 1
fi

cargo fetch --locked
echo "Dependencies are ready. Run ./run.sh."
