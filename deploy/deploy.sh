#!/usr/bin/env bash
# Builds, uploads and restarts the application on the VPS.
set -euo pipefail
cd "$(dirname "$0")/.."
source deploy/config.sh

deploy/build.sh
scp target/deploy/uptime-monitor.tar.gz "$SSH_HOST:/tmp/uptime-monitor.tar.gz"

ssh "$SSH_HOST" APP_USER="$APP_USER" APP_DIR="$APP_DIR" bash -s <<'REMOTE'
set -euo pipefail
cd "$APP_DIR"
rm -rf .release && mkdir .release
tar -xzf /tmp/uptime-monitor.tar.gz -C .release --strip-components=1
rm /tmp/uptime-monitor.tar.gz
rm -rf public resources
mv .release/public .release/resources .
# A rename, not a copy: the running binary keeps working until its restart.
mv -f .release/uptime-monitor uptime-monitor
rmdir .release
chown -R "$APP_USER:" "$APP_DIR"
runuser -u "$APP_USER" -- ./uptime-monitor migrate --force
systemctl restart uptime-monitor-web uptime-monitor-queue uptime-monitor-reverb
systemctl start uptime-monitor-schedule.timer
REMOTE

echo "Nouvelle version en ligne."
