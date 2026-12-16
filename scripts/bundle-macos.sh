#!/bin/sh
# Builds a universal (Apple Silicon and Intel) target/release/Gosunote.app, and
# target/release/Gosunote-macos.zip to attach to a GitHub release.
# Needs both targets: rustup target add aarch64-apple-darwin x86_64-apple-darwin
set -eu
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml)
app=target/release/Gosunote.app
zip=target/release/Gosunote-macos.zip

export MACOSX_DEPLOYMENT_TARGET=11.0
# Keep this machine's home directory out of the published binary.
export RUSTFLAGS="--remap-path-prefix=$HOME=~"
cargo build --release --locked --target aarch64-apple-darwin --target x86_64-apple-darwin

rm -rf "$app" "$zip"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
lipo -create -output "$app/Contents/MacOS/gosunote" \
	target/aarch64-apple-darwin/release/gosunote \
	target/x86_64-apple-darwin/release/gosunote
cp assets/icons/icon.icns "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleIdentifier</key>
	<string>com.gosunote.app</string>
	<key>CFBundleName</key>
	<string>Gosunote</string>
	<key>CFBundleExecutable</key>
	<string>gosunote</string>
	<key>CFBundleIconFile</key>
	<string>icon</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>$version</string>
	<key>CFBundleVersion</key>
	<string>$version</string>
	<key>LSMinimumSystemVersion</key>
	<string>$MACOSX_DEPLOYMENT_TARGET</string>
	<key>NSHighResolutionCapable</key>
	<true/>
</dict>
</plist>
EOF

# Ad-hoc: downloaded copies still need the user to get past a Gatekeeper warning.
codesign --force --sign - "$app"
ditto -c -k --keepParent "$app" "$zip"
echo "Built $app and $zip"
