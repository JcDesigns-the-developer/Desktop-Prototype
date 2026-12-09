#!/usr/bin/env bash
set -euo pipefail
FACTORY_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if systemctl --user is-system-running >/dev/null 2>&1; then
  systemctl --user start jc-os-ai.service
  systemctl --user status jc-os-ai.service --no-pager
else
  exec python3 "$FACTORY_DIR/agent.py" --config "$FACTORY_DIR/config.json"
fi
