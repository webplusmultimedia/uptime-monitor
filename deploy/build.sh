#!/usr/bin/env bash
# Builds the Debian 12 binary and the frontend into target/deploy/uptime-monitor.tar.gz.
set -euo pipefail
cd "$(dirname "$0")/.."
source deploy/config.sh

# Compiled inside Debian 12 so the binary runs with the VPS's system libraries.
podman run --rm \
    -v "$PWD":/app:Z \
    -v uptime-monitor-cargo:/usr/local/cargo/registry \
    -w /app \
    -e CARGO_TARGET_DIR=/app/target/debian12 \
    -e CARGO_BUILD_BUILD_DIR=/app/target/debian12/build \
    docker.io/library/rust:1-bookworm \
    cargo build --release --locked

# Vite writes these into the JavaScript: the browser joins Reverb through nginx on port 443.
VITE_REVERB_APP_KEY="$REVERB_APP_KEY" \
VITE_REVERB_HOST="$DOMAIN" \
VITE_REVERB_PORT=443 \
VITE_REVERB_SCHEME=https \
    npm run build

release=target/deploy/uptime-monitor
rm -rf target/deploy
mkdir -p "$release/resources"
cp target/debian12/release/devopcode-rust "$release/uptime-monitor"
cp -r public "$release/public"
rm -f "$release/public/hot"
cp -r resources/views "$release/resources/views"
tar -czf target/deploy/uptime-monitor.tar.gz -C target/deploy uptime-monitor

echo "Paquet prêt : target/deploy/uptime-monitor.tar.gz"
