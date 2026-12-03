#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
mkdir -p "$HOME/.local/bin"

if ! command -v rustup >/dev/null 2>&1; then
  echo "Installing rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
  export PATH="$HOME/.cargo/bin:$PATH"
fi

rustup toolchain install stable --profile minimal
rustup default stable
rustup target add wasm32-unknown-unknown --toolchain stable
rustc --version

if ! command -v wasm-bindgen >/dev/null 2>&1; then
  echo "Downloading statically linked wasm-bindgen 0.2.129 (musl)..."
  curl -fsSL "https://github.com/rustwasm/wasm-bindgen/releases/download/0.2.129/wasm-bindgen-0.2.129-x86_64-unknown-linux-musl.tar.gz" | tar -xz -C /tmp
  cp /tmp/wasm-bindgen-0.2.129-x86_64-unknown-linux-musl/wasm-bindgen "$HOME/.local/bin/wasm-bindgen"
  chmod +x "$HOME/.local/bin/wasm-bindgen"
fi

wasm-bindgen --version

echo "Compiling FIND PDF WebAssembly bundle..."
cargo build --release -p pdfcraft-web --target wasm32-unknown-unknown

rm -rf dist/web
mkdir -p dist/web

echo "Generating JS/WASM bindings..."
wasm-bindgen --target web --out-dir dist/web --out-name find-pdf-web target/wasm32-unknown-unknown/release/pdfcraft-web.wasm

cp -f apps/pdfcraft-web/favicon.png dist/web/favicon.png

cat > dist/web/index.html <<'EOF'
<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>FIND PDF</title>
    <link rel="icon" type="image/png" href="./favicon.png" />
    <script type="module">
      import init, * as bindings from './find-pdf-web.js';
      const wasm = await init({ module_or_path: './find-pdf-web_bg.wasm' });
      window.wasmBindings = bindings;
      dispatchEvent(new CustomEvent("TrunkApplicationStarted", { detail: { wasm } }));
    </script>
    <style>
      html, body { margin: 0; height: 100%; overflow: hidden; background: #f1f1f3; }
      canvas { width: 100%; height: 100%; display: block; outline: none; }
      @media (prefers-color-scheme: dark) { html, body { background: #19191c; } }
    </style>
  </head>
  <body>
    <canvas id="findpdf"></canvas>
  </body>
</html>
EOF

ls -lh dist/web
