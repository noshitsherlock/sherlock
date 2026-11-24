#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if [ "$(uname -s)" != Darwin ]; then echo 'macOS bundle script requires macOS' >&2; exit 1; fi
cargo build --release --locked
bundle='dist/NoShitSherlock.app'
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
swift scripts/make-icon.swift dist/NoShitSherlock.iconset
iconutil -c icns dist/NoShitSherlock.iconset -o "$bundle/Contents/Resources/NoShitSherlock.icns"
# Use a fresh inode: overwriting a previously launched Mach-O can leave macOS
# validating cached code-signature pages from the earlier executable.
staged_binary=$(mktemp "$bundle/Contents/MacOS/.sherlock.XXXXXX")
trap 'rm -f "$staged_binary"' EXIT HUP INT TERM
cp target/release/sherlock "$staged_binary"
chmod 755 "$staged_binary"
mv -f "$staged_binary" "$bundle/Contents/MacOS/sherlock"
cat > "$bundle/Contents/MacOS/launch" <<'LAUNCH'
#!/bin/sh
exec "$(dirname "$0")/sherlock" gui
LAUNCH
chmod +x "$bundle/Contents/MacOS/launch"
cat > "$bundle/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>NoShitSherlock</string>
<key>CFBundleDisplayName</key><string>NoShitSherlock</string>
<key>CFBundleIdentifier</key><string>local.noshitsherlock</string>
<key>CFBundleExecutable</key><string>launch</string>
<key>CFBundleIconFile</key><string>NoShitSherlock.icns</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.2.2</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
printf 'Built %s\nCLI: target/release/sherlock\n' "$bundle"
