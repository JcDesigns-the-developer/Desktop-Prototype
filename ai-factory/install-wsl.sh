#!/usr/bin/env bash
set -euo pipefail

FACTORY_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$FACTORY_DIR/.." && pwd)"
cd "$REPO_ROOT"

echo "[JC OS Factory] Installing WSL2 development environment..."

sudo apt-get update
sudo apt-get install -y build-essential curl git python3 python3-venv python3-pip pkg-config libssl-dev qemu-system-x86 nasm xorriso mtools jq

if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
fi

# shellcheck disable=SC1091
source "$HOME/.cargo/env"
rustup toolchain install stable
rustup default stable
rustup component add rustfmt
rustup target add x86_64-unknown-none

if ! command -v opencode >/dev/null 2>&1; then
  curl -fsSL https://opencode.ai/install | bash
fi
export PATH="$HOME/.opencode/bin:$HOME/.local/bin:$PATH"

if ! command -v opencode >/dev/null 2>&1; then
  echo "[error]: OpenCode was not found after installation. Add its install directory to PATH and rerun."
  exit 1
fi

if ! command -v gh >/dev/null 2>&1; then
  echo "[setup]: GitHub CLI is missing; attempting to install it from Ubuntu packages."
  sudo apt-get install -y gh || true
fi

if [[ ! -f "$FACTORY_DIR/config.json" ]]; then
  cp "$FACTORY_DIR/config.example.json" "$FACTORY_DIR/config.json"
  echo "[config]: created ai-factory/config.json"
fi

mkdir -p "$FACTORY_DIR/state"

if command -v gh >/dev/null 2>&1; then
  if ! gh auth status >/dev/null 2>&1; then
    echo "[github]: sign in to GitHub from this WSL distribution."
    gh auth login
  fi
  gh auth setup-git
  GH_LOGIN="$(gh api user --jq .login)"
  GH_ID="$(gh api user --jq .id)"
  if [[ -n "$GH_LOGIN" && -n "$GH_ID" ]]; then
    [[ -n "$(git config user.name || true)" ]] || git config user.name "$GH_LOGIN"
    [[ -n "$(git config user.email || true)" ]] || git config user.email "${GH_ID}+${GH_LOGIN}@users.noreply.github.com"
  fi
else
  echo "[warning]: install GitHub CLI or configure a Git credential helper before automatic pushes."
fi

WINDOWS_HOST="$(awk '/^nameserver[[:space:]]+/ { print $2; exit }' /etc/resolv.conf 2>/dev/null || true)"
if [[ -z "$WINDOWS_HOST" ]]; then WINDOWS_HOST="127.0.0.1"; fi
OLLAMA_OPENAI_BASE_URL="${OLLAMA_OPENAI_BASE_URL:-http://${WINDOWS_HOST}:11434/v1}"

cat > "$FACTORY_DIR/state/environment" <<EOF
OLLAMA_OPENAI_BASE_URL=$OLLAMA_OPENAI_OPENAI_BASE_URL
OPENCODE_CONFIG=$FACTORY_DIR/opencode.json
EOF

echo "[ollama]: using $OLLAMA_OPENAI_BASE_URL"
if ! curl --connect-timeout 3 --max-time 5 -fsS ${OLLAMA_OPENAI_BASE_URL%/v1}/api/tags >/dev/null 2>&1; then
  echo "[warning]: WSL request to Ollama failed."
  echo "Run ai-factory/setup-windows.ps1 in Windows PowerShell, restart Ollama, then rerun this installer."
fi

if ! systemctl --user is-system-running >/dev/null 2>&1; then
  echo ""
  echo "[systemd]: WSL user systemd is not available."
  echo "In /etc/wsl.conf, add:"
  echo "  [boot]"
  echo "  systemd=true"
  echo "Then run 'wsl --shutdown' in Windows PowerShell, reopen Ubuntu, and rerun this installer."
  echo ""
  echo "You can still test one cycle with: python3 ai-factory/agent.py --once"
  exit 0
fi

SERVICE_DIR="$HOME/.config/systemd/user"
mkdir -p "$SERVICE_DIR"
cat > "$SERVICE_DIR/jc-os-ai.service" <<EOF
[Unit]
Description=JC OS Factory autonomous development worker
After=default.target

[Service]
Type=simple
WorkingDirectory=$REPO_ROOT
Environment=PATH=$HOME/.cargo/bin:$HOME/.opencode/bin:$HOME/.local/bin:/usr/local/bin:/usr/bin:/bin
Environment=OLLAMA_OPENAI_BASE_URL=$OLLAMA_OPENAI_BASE_URL
Environment=OPENCODE_CONFIG=$FACTORY_DIR/opencode.json
ExecStart=/usr/bin/python3 $FACTORY_DIR/agent.py --config $FACTORY_DIR/config.json
Restart=always
RestartSec=20

[Install]
WantedBy=default.target
EOF

systemctl --user daemon-reload
systemctl --user enable --now jc-os-ai.service
if command -v loginctl >/dev/null 2>&1; then
  sudo loginctl enable-linger "$USER" >/dev/null 2>&1 || true
fi

echo ""
echo "[success]: JC OS Factory service installed and started."
echo "Status:  systemctl --user status jc-os-ai.service"
echo "Logs:    journalctl --user -u jc-os-ai.service -f"
echo "Stop:    systemctl --user stop jc-os-ai.service"
