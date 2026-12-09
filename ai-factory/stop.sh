#!/usr/bin/env bash
set -euo pipefail
if systemctl --user is-system-running >/dev/null 2>&1; then
  systemctl --user stop jc-os-ai.service
else
  echo "No user systemd manager is running. Stop the foreground agent with Ctrl+C."
fi
