#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_DIR="${ROOT_DIR}/Track.app"
DIST_DIR="${ROOT_DIR}/dist"
TARGET="${MACOS_TARGET:-aarch64-apple-darwin}"
PACKAGE=false
VERSION=""

for arg in "$@"; do
  case "${arg}" in
    --package)
      PACKAGE=true
      ;;
    --*)
      echo "Unknown option: ${arg}" >&2
      echo "Usage: $0 [--package] [version]" >&2
      exit 1
      ;;
    *)
      VERSION="${arg}"
      ;;
  esac
done

if [[ -z "${VERSION}" ]]; then
  VERSION="$(awk -F'"' '/^version = / { print $2; exit }' "${ROOT_DIR}/Cargo.toml")"
fi

if [[ -z "${VERSION}" ]]; then
  echo "Failed to determine version from Cargo.toml" >&2
  exit 1
fi

if [[ ! -f "${ROOT_DIR}/assets/AppIcon.icns" ]]; then
  echo "Missing ${ROOT_DIR}/assets/AppIcon.icns" >&2
  exit 1
fi

export PATH="${HOME}/.cargo/bin:${PATH}"
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-12.0}"

CARGO_HOME_DIR="${CARGO_HOME:-${HOME}/.cargo}"
REMAP_FLAGS="--remap-path-prefix=${CARGO_HOME_DIR}=/cargo --remap-path-prefix=${HOME}=~ --remap-path-prefix=${ROOT_DIR}=."
export RUSTFLAGS="${RUSTFLAGS:+${RUSTFLAGS} }${REMAP_FLAGS}"

echo "Building Track (trk) v${VERSION} for ${TARGET} (macOS ${MACOSX_DEPLOYMENT_TARGET}+)..."
cd "${ROOT_DIR}"
cargo build --locked --release --target "${TARGET}"

BIN_PATH="${ROOT_DIR}/target/${TARGET}/release/trk"

echo "Scanning release binary for leaked host home paths..."
if strings "${BIN_PATH}" | grep -E "(/Users/|/home/)" >/dev/null; then
  echo "ERROR: Release binary contains host user path strings:" >&2
  strings "${BIN_PATH}" | grep -E "(/Users/|/home/)" | head -n 20 >&2
  exit 1
fi

echo "Assembling ${APP_DIR}..."
rm -rf "${APP_DIR}"
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources"

cp "${BIN_PATH}" "${APP_DIR}/Contents/MacOS/trk"
chmod +x "${APP_DIR}/Contents/MacOS/trk"
cp "${ROOT_DIR}/assets/AppIcon.icns" "${APP_DIR}/Contents/Resources/AppIcon.icns"

cat > "${APP_DIR}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleDisplayName</key>
  <string>Track</string>
  <key>CFBundleExecutable</key>
  <string>trk</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundleIdentifier</key>
  <string>io.github.onezee23.track</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>Track</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key>
  <string>${MACOSX_DEPLOYMENT_TARGET}</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSAppTransportSecurity</key>
  <dict>
    <key>NSAllowsLocalNetworking</key>
    <true/>
  </dict>
</dict>
</plist>
EOF

SIGN_IDENTITY="${MACOS_SIGNING_IDENTITY:--}"
if [[ "${SIGN_IDENTITY}" == "-" ]]; then
  echo "Signing ${APP_DIR} ad-hoc (unsigned release build)..."
  codesign --force --deep --sign - "${APP_DIR}"
else
  echo "Signing ${APP_DIR} with Developer ID (${SIGN_IDENTITY})..."
  codesign --force --deep --options runtime --timestamp --sign "${SIGN_IDENTITY}" "${APP_DIR}"
fi
codesign --verify --deep --strict --verbose=2 "${APP_DIR}"

echo "Built ${APP_DIR} ($(du -sh "${APP_DIR}/Contents/MacOS/trk" | awk '{print $1}'))"

if [[ "${PACKAGE}" == "true" ]]; then
  mkdir -p "${DIST_DIR}"
  ARCH_LABEL="arm64"
  if [[ "${TARGET}" == x86_64-* ]]; then
    ARCH_LABEL="x86_64"
  fi

  ZIP_NAME="Track-${VERSION}-macos-${ARCH_LABEL}.zip"
  DMG_NAME="Track-${VERSION}-macos-${ARCH_LABEL}.dmg"
  ZIP_PATH="${DIST_DIR}/${ZIP_NAME}"
  DMG_PATH="${DIST_DIR}/${DMG_NAME}"

  rm -f "${ZIP_PATH}" "${DMG_PATH}" "${DIST_DIR}/SHA256SUMS.txt"

  echo "Creating ${ZIP_PATH}..."
  ditto -c -k --sequesterRsrc --keepParent "${APP_DIR}" "${ZIP_PATH}"

  echo "Creating ${DMG_PATH}..."
  STAGE_DIR="$(mktemp -d)"
  trap 'rm -rf "${STAGE_DIR}"' EXIT
  cp -R "${APP_DIR}" "${STAGE_DIR}/Track.app"
  ln -s /Applications "${STAGE_DIR}/Applications"
  hdiutil create -volname "Track ${VERSION}" -srcfolder "${STAGE_DIR}" -ov -format UDZO "${DMG_PATH}" >/dev/null

  if [[ -n "${NOTARYTOOL_PROFILE:-}" && "${SIGN_IDENTITY}" != "-" ]]; then
    echo "Submitting ${DMG_PATH} for Apple notarization..."
    xcrun notarytool submit "${DMG_PATH}" --keychain-profile "${NOTARYTOOL_PROFILE}" --wait
    xcrun stapler staple "${DMG_PATH}"
    xcrun stapler staple "${APP_DIR}"
    rm -f "${ZIP_PATH}"
    ditto -c -k --sequesterRsrc --keepParent "${APP_DIR}" "${ZIP_PATH}"
  fi

  (
    cd "${DIST_DIR}"
    shasum -a 256 "${ZIP_NAME}" "${DMG_NAME}" > SHA256SUMS.txt
  )

  echo "Packaged release artifacts in ${DIST_DIR}:"
  cat "${DIST_DIR}/SHA256SUMS.txt"
fi
