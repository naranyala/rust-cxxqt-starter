#!/usr/bin/env bash
set -u

cd -- "$(dirname -- "$0")/.."

echo "== Rust/CXX-Qt environment check (Unix) =="
echo "cargo: $(command -v cargo || echo 'NOT FOUND')"
echo "rustc: $(command -v rustc || echo 'NOT FOUND')"
echo "rust host: $(rustc -vV 2>/dev/null | sed -n 's/^host: //p')"
echo "qmake (PATH): $(command -v qmake || command -v qmake6 || echo 'NOT FOUND')"
echo "QMAKE env: ${QMAKE:-(not set)}"
echo "QT_KIT env: ${QT_KIT:-(not set)}"

for root in .qt target/qt /usr/lib/qt6 /opt/homebrew/opt/qt@6; do
  if [[ -d "$root" ]]; then
    echo "Qt kits under $root:"
    find "$root" -type f \( -name qmake -o -name qmake6 \) 2>/dev/null | head -10
  fi
done

if [[ -f .cargo/config.toml ]]; then
  echo ".cargo/config.toml: present"
else
  echo ".cargo/config.toml: (not present)"
fi

echo
echo "Next step (Qt GUI):"
echo "  bash scripts/run-unix.sh"
