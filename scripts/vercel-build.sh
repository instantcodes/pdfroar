#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
mkdir -p "$HOME/.local/bin"

if ! command -v rustup >/dev/null 2>&1; then
  echo "Installing rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
  export PATH="$HOME/.cargo/bin:$PATH"
fi

rustup target add wasm32-unknown-unknown

if ! command -v trunk >/dev/null 2>&1; then
  echo "Downloading prebuilt trunk..."
  curl -fsSL "https://github.com/trunk-rs/trunk/releases/download/v0.21.14/trunk-x86_64-unknown-linux-gnu.tar.gz" | tar -xz -C "$HOME/.local/bin"
  chmod +x "$HOME/.local/bin/trunk"
fi

if ! command -v wasm-bindgen >/dev/null 2>&1; then
  echo "Downloading prebuilt wasm-bindgen 0.2.129..."
  curl -fsSL "https://github.com/rustwasm/wasm-bindgen/releases/download/0.2.129/wasm-bindgen-0.2.129-x86_64-unknown-linux-musl.tar.gz" | tar -xz -C /tmp
  cp /tmp/wasm-bindgen-0.2.129-x86_64-unknown-linux-musl/wasm-bindgen "$HOME/.local/bin/wasm-bindgen"
  chmod +x "$HOME/.local/bin/wasm-bindgen"
fi

echo "Building FIND PDF web bundle..."
(cd apps/pdfcraft-web && trunk build --release)

cp -f apps/pdfcraft-web/favicon.png dist/web/favicon.png
ls -lh dist/web
