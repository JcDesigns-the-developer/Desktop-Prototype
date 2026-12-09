#!/usr/bin/env bash
set -euo pipefail
FACTORY_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if systemctl --user is-system-running >/dev/null 2>&1; then
  systemctl --user status jc-os-ai.service --no-pager || true
else
  echo "systemd user service is unavailable."
fi
if [[ -f "$FACTORY_DIR/state/agent.log" ]]; then
  echo ""
  echo "Recent factory log:"
  tail -n 30 "$FACTORY_DIR/state/agent.log"
fi
