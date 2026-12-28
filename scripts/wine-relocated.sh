#!/usr/bin/env bash
# Cargo's runner for x86_64-pc-windows-gnu test binaries: Wine, with the
# .exe moved off its preferred base first, as Windows' ASLR moves it.
#
# Wine loads an .exe where it asks to be, so a wrong base relocation would
# pass there unseen — the one that kept 1.7.0 from starting on any Windows
# did (scripts/pe-relocs.py). WINE names the launcher (default wine64).
#
#   CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=$PWD/scripts/wine-relocated.sh
set -euo pipefail
exe="$1"
shift
here="$(dirname "${BASH_SOURCE[0]}")"
python3 "$here/pe-relocs.py" check "$exe" >/dev/null
moved="${exe%.exe}-moved.exe"
python3 "$here/pe-relocs.py" rebase "$exe" "$moved"
exec "${WINE:-wine64}" "$moved" "$@"
