# JC OS Factory

A local, continuously running AI development worker for Desktop-Prototype.

It uses Ollama on Windows for local inference, OpenCode in WSL2 as the coding agent, Python + SQLite for persistent supervision, Cargo for validation, and Git for automatic updates to `ai/auto-dev`.

The factory never writes to `main`. It commits and pushes only after every configured Cargo check passes.

## Hardware profile

Designed around a Ryzen 7 5800, Radeon RX 7700 XT 12GB and 64GB RAM. The default model is `qwen3-coder:30b` (about 19GB on disk). It needs CPU/RAM offload because the full model does not fit in 12GB VRAM. If inference is too slow, change the model in both `config.json` and `opencode.json` to a smaller local coding model.

## 1. Windows: install and expose Ollama to WSL

Install Ollama for Windows from https://ollama.com/download/windows.

Open **PowerShell as Administrator** in the repository and run:

```powershell
.\ai-factory\setup-windows.ps1
```

Close and reopen Ollama after running the script, then download the model:

```powershell
ollama pull qwen3-coder:30b
ollama list
```

The setup script binds Ollama to the Windows host interface and adds a Private-profile firewall rule for the local subnet so WSL2 can reach it. Do not expose port 11434 to public networks or the internet.

## 2. WSL2: install the factory

Open Ubuntu in WSL2, clone this repository if you have not already, and enter its root:

```bash
git clone https://github.com/JcDesigns-the-developer/Desktop-Prototype.git
cd Desktop-Prototype
git fetch origin ai/auto-dev
git switch -c ai/auto-dev --track origin/ai/auto-dev
```

Install:

```bash
bash ai-factory/install-wsl.sh
```

The installer installs Rust, the `x86_64-unknown-none` target, build tools, QEMU, OpenCode and the Python supervisor. It creates a private `config.json` and configures a systemd user service when WSL systemd is available.

Authenticate GitHub from WSL when prompted:

```bash
gh auth login
gh auth setup-git
```

The Git credential must have permission to push to `JcDesigns-the-developer/Desktop-Prototype`.

## 3. Start and inspect

```bash
bash ai-factory/status.sh
bash ai-factory/start.sh
```

The installer enables the service automatically when systemd is available. Logs are in `ai-factory/state/agent.log`.

Watch logs:

```bash
journalctl --user -u jc-os-ai.service -f
```

Stop:

```bash
bash ai-factory/stop.sh
```

Run one development cycle in the foreground:

```bash
python3 ai-factory/agent.py --once
```

## 4. How a cycle works

1. Fetch the remote repository and switch to `ai/auto-dev`.
2. Confirm the worktree is clean.
3. Ask the local Qwen model to complete one small, high-priority OS task.
4. OpenCode may read and edit project source, but its shell, web, subagent and external-directory permissions are denied.
5. The supervisor checks the changed-file allowlist.
6. The supervisor runs `git diff --check`, the freestanding kernel check, xtask check and host library tests.
7. Only if every check succeeds, the supervisor commits and pushes to `ai/auto-dev`.

The AI cannot edit `ai-factory/`, Git metadata, secrets or workflow files. It cannot push or merge. The Python supervisor owns Git operations.

## 5. Important notes

- Keep WSL running for continuous work. WSL cannot run while Windows is shut down or asleep.
- The PC must remain awake and Ollama must remain running.
- Keep the repository clean while the service is working. It deliberately pauses when it finds unrelated local changes.
- The first cycle may take a while while the model loads and the Rust workspace compiles.
- The factory pushes to a branch; review and merge that branch into `main` yourself.
- Local inference is offline after the model is downloaded, but Git fetch/push still needs internet.
- This is an autonomous development scaffold, not a guarantee that every AI-generated change is correct. Review commits and CI results.
