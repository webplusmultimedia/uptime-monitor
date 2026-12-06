#!/usr/bin/env bash
# One-time VPS setup: creates the app folder and installs the services.
set -euo pipefail
cd "$(dirname "$0")/.."
source deploy/config.sh

ssh "$SSH_HOST" "mkdir -p '$APP_DIR/storage/app' && chown -R '$APP_USER:' '$APP_DIR'"

for unit in deploy/server/*; do
    sed -e "s#__APP_USER__#$APP_USER#g" -e "s#__APP_DIR__#$APP_DIR#g" "$unit" \
        | ssh "$SSH_HOST" "cat > /etc/systemd/system/$(basename "$unit")"
done

ssh "$SSH_HOST" "systemctl daemon-reload && systemctl enable uptime-monitor-web uptime-monitor-queue uptime-monitor-reverb uptime-monitor-schedule.timer"

echo "Services installés. Envoie maintenant le .env, puis lance deploy/deploy.sh."
