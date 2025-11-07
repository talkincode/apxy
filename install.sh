#!/usr/bin/env bash
set -e

# apxy installer script

REPO="talkincode/apxy"
INSTALL_DIR="/usr/local/bin"
BINARY_NAME="apxy"

# Detect OS and architecture
detect_platform() {
    local os="$(uname -s)"
    local arch="$(uname -m)"
    
    case "$os" in
        Linux*)
            case "$arch" in
                x86_64) echo "x86_64-unknown-linux-musl" ;;
                aarch64|arm64) echo "aarch64-unknown-linux-musl" ;;
                *) echo "Unsupported architecture: $arch" >&2; exit 1 ;;
            esac
        ;;
        Darwin*)
            case "$arch" in
                x86_64) echo "x86_64-apple-darwin" ;;
                arm64) echo "aarch64-apple-darwin" ;;
                *) echo "Unsupported architecture: $arch" >&2; exit 1 ;;
            esac
        ;;
        *)
            echo "Unsupported OS: $os" >&2
            exit 1
        ;;
    esac
}

main() {
    local platform="$(detect_platform)"
    local download_url="https://github.com/${REPO}/releases/latest/download/apxy-${platform}"
    
    echo "📦 Downloading apxy for ${platform}..."
    
    local tmp_file="$(mktemp)"
    
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$download_url" -o "$tmp_file"
        elif command -v wget >/dev/null 2>&1; then
        wget -q "$download_url" -O "$tmp_file"
    else
        echo "Error: curl or wget is required" >&2
        exit 1
    fi
    
    chmod +x "$tmp_file"
    
    echo "🔧 Installing to ${INSTALL_DIR}/${BINARY_NAME}..."
    
    if [ -w "$INSTALL_DIR" ]; then
        mv "$tmp_file" "${INSTALL_DIR}/${BINARY_NAME}"
    else
        sudo mv "$tmp_file" "${INSTALL_DIR}/${BINARY_NAME}"
    fi
    
    echo "✅ apxy installed successfully!"
    echo ""
    echo "Usage: apxy --target http://localhost:3000 --auth-token mysecret"
    echo "For more info: apxy --help"
}

main "$@"
