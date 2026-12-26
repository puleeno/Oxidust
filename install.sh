#!/usr/bin/env bash
set -euo pipefail

APP_NAME="Oxidust"
APP_VERSION="0.1.0"
INSTALL_DIR="/Applications"
BUILD_DIR="target/release"
BUNDLE_DIR="${APP_NAME}.app"

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

info()  { echo -e "${GREEN}[INFO]${NC} $1"; }
warn()  { echo -e "${YELLOW}[WARN]${NC} $1"; }
error() { echo -e "${RED}[ERROR]${NC} $1"; exit 1; }

check_rust() {
  if ! command -v rustup &>/dev/null; then
    warn "Rust is not installed. Installing via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
    info "Rust installed: $(rustc --version)"
  else
    info "Rust found: $(rustc --version)"
  fi

  if ! command -v cargo &>/dev/null; then
    error "cargo not found. Please restart your terminal and run this script again."
  fi
}

build_release() {
  info "Building ${APP_NAME} in release mode..."
  cargo build --release
  if [[ ! -f "${BUILD_DIR}/oxidust" ]]; then
    error "Build failed. Binary not found at ${BUILD_DIR}/oxidust"
  fi
  info "Build successful."
}

create_bundle() {
  info "Creating macOS application bundle..."

  rm -rf "${BUNDLE_DIR}"
  mkdir -p "${BUNDLE_DIR}/Contents/MacOS"
  mkdir -p "${BUNDLE_DIR}/Contents/Resources"

  cp "${BUILD_DIR}/oxidust" "${BUNDLE_DIR}/Contents/MacOS/${APP_NAME}"

  cat > "${BUNDLE_DIR}/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>${APP_NAME}</string>
  <key>CFBundleDisplayName</key>
  <string>${APP_NAME}</string>
  <key>CFBundleIdentifier</key>
  <string>com.oxidust.app</string>
  <key>CFBundleVersion</key>
  <string>${APP_VERSION}</string>
  <key>CFBundleShortVersionString</key>
  <string>${APP_VERSION}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleExecutable</key>
  <string>${APP_NAME}</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key>
  <true/>
</dict>
</plist>
PLIST

  info "Bundle created: ${BUNDLE_DIR}"
}

install_app() {
  if [[ -d "${INSTALL_DIR}/${BUNDLE_DIR}" ]]; then
    warn "Existing installation found. Removing..."
    rm -rf "${INSTALL_DIR}/${BUNDLE_DIR}"
  fi

  info "Installing to ${INSTALL_DIR}..."
  mv "${BUNDLE_DIR}" "${INSTALL_DIR}/"
  info "Installed to ${INSTALL_DIR}/${BUNDLE_DIR}"
}

print_usage() {
  echo "Usage: ./install.sh [option]"
  echo ""
  echo "Options:"
  echo "  --install     Build and install to /Applications (default)"
  echo "  --build       Build only, do not install"
  echo "  --uninstall   Remove from /Applications"
  echo "  --help        Show this help message"
}

uninstall() {
  if [[ -d "${INSTALL_DIR}/${BUNDLE_DIR}" ]]; then
    info "Removing ${INSTALL_DIR}/${BUNDLE_DIR}..."
    rm -rf "${INSTALL_DIR}/${BUNDLE_DIR}"
    info "Uninstalled."
  else
    warn "No installation found at ${INSTALL_DIR}/${BUNDLE_DIR}"
  fi
}

main() {
  local action="${1:---install}"

  case "${action}" in
    --help|-h)
      print_usage
      exit 0
      ;;
    --uninstall)
      uninstall
      exit 0
      ;;
    --build)
      check_rust
      build_release
      info "Done. Run: cargo run"
      ;;
    --install|"")
      check_rust
      build_release
      create_bundle
      install_app
      echo ""
      info "Launch ${APP_NAME} from Applications or run:"
      info "  open ${INSTALL_DIR}/${BUNDLE_DIR}"
      ;;
    *)
      error "Unknown option: ${action}. Use --help for usage."
      ;;
  esac
}

main "$@"
