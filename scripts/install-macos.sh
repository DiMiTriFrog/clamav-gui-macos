#!/bin/bash
# Build the macOS fork from the checked-out source. Never replace an existing app.
set -euo pipefail
cd "$(dirname "$0")/.."
fail() { printf '%s\n' "$*" >&2; exit 1; }
mode=${1:---install}
case "$mode" in
  --install|--build-only) ;;
  *) fail "Usage: bash scripts/install-macos.sh [--build-only]" ;;
esac
[[ $(uname -s) == Darwin && $(uname -m) == arm64 ]] || fail "Use a native Apple Silicon terminal."
[[ $EUID != 0 ]] || fail "Run as your normal user, without sudo."
name="ClamAV GUI.app"
dest="/Applications/$name"
if [[ $mode == --install ]]; then
  [[ ! -e "$dest" && ! -L "$dest" ]] || fail "An app already exists at $dest. See the README before upgrading."
  [[ -w /Applications ]] || fail "Your account cannot write to /Applications."
fi
for tool in node npm cargo rustc; do
  command -v "$tool" >/dev/null || fail "Missing $tool. See the README for prerequisites."
done
for tool in clamscan freshclam; do
  [[ -x /opt/homebrew/bin/$tool ]] || fail "Install ClamAV with Homebrew first."
done
cfg=/opt/homebrew/etc/clamav
if [[ $mode == --install ]]; then
  if [[ ! -e "$cfg/freshclam.conf" && ! -L "$cfg/freshclam.conf" ]]; then
    [[ -r "$cfg/freshclam.conf.sample" && -r "$cfg/certs/clamav.crt" ]] || fail "Check the Homebrew ClamAV installation."
    (set -C; sed -e '/^Example$/d' -e "s|^#CVDCertsDirectory .*|CVDCertsDirectory $cfg/certs|" "$cfg/freshclam.conf.sample" > "$cfg/freshclam.conf")
  fi
  /opt/homebrew/bin/freshclam --stdout
fi
npm ci --ignore-scripts --no-audit --no-fund
export CARGO_TARGET_DIR="$PWD/src-tauri/target"
export CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
./node_modules/.bin/tauri build --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}' -- --locked
src="$CARGO_TARGET_DIR/release/bundle/macos/$name"
[[ -x "$src/Contents/MacOS/clamav-gui" ]] || fail "Missing app executable."
if [[ $mode == --install ]]; then
  stage=$(mktemp -d /Applications/.clamav-build.XXXXXXXX)
else
  # Synced source directories can recreate Finder metadata during signing.
  stage=$(mktemp -d "${TMPDIR:-/tmp}/clamav-build.XXXXXXXX")
fi
/usr/bin/ditto --noextattr "$src" "$stage/$name"
src="$stage/$name"
plist="$src/Contents/Info.plist"
plutil -replace CFBundleVersion -string 1.0.7.2 "$plist"
plutil -replace LSEnvironment -json '{"PATH":"/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/opt/clamav/bin","CVD_CERTS_DIR":"/opt/homebrew/etc/clamav/certs"}' "$plist"
plutil -lint "$plist"
/usr/bin/xattr -rd com.apple.FinderInfo "$src"
codesign --force --sign - --timestamp=none "$src"
codesign --verify --deep --strict --verbose=2 "$src"
if [[ $mode == --install ]]; then
  mv -n "$src" "$dest"
  rmdir "$stage"
  src="$dest"
  codesign --verify --deep --strict "$src"
fi
printf 'Built and locally signed: %s\n' "$src"
