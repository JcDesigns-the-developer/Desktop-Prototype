# JC OS Factory

A continuously running, local-model development worker for Desktop-Prototype. It proposes one small change at a time and only pushes candidates that pass independent quality gates.

## Safety model

- The worker uses a dedicated branch (`ai/auto-dev`), never `main`.
- The model receives a minimal environment; unrelated process tokens and cloud credentials are not passed to OpenCode.
- OpenCode is configured to deny shell, web, subagents, external-directory access and edits to the factory itself.
- The supervisor independently enforces a strict source allowlist, blocks deletions/renames, symlinks and binary files, and limits each candidate to 15 files / 1,200 changed lines / 1 MB per file.
- Every candidate runs formatting, freestanding kernel compilation, xtask compilation and library tests before it can be committed.
- One focused repair may be attempted. If validation still fails, the patch is saved under `ai-factory/state/rejected/` and the worktree is restored to its clean baseline.
- The worker never pushes failed candidates. Review successful commits and CI results before merging.

**Important:** This is defense in depth, not a security sandbox or a guarantee of correctness. Cargo build scripts and procedural macros execute code during compilation. Run the factory as a dedicated, unprivileged Linux account in a disposable VM/container with no secrets, no production mounts and no sudo access. Do not run it as root or on a machine holding valuable credentials.

## Hardware profile

The original tuning target is Ryzen 7 5800, Radeon RX 7700 XT 12GB and 64GB RAM. The default Qwen3 Coder 30B model needs CPU/RAM offload; actual speed depends on the Ollama backend and quantization.

## Ubuntu server / WSL setup

The supervisor itself is Linux-compatible and can run on native Ubuntu Server or WSL2. The existing `install-wsl.sh` is specifically for WSL2 with Ollama running on Windows; do not use that installer on native Ubuntu. On native Ubuntu, install Rust, Cargo, QEMU/build tools, OpenCode, Python and Ollama separately, then set `ollama_base_url` to `http://127.0.0.1:11434/v1` (or the private address of a separate Ollama host).

Clone the worker branch:

```bash
git clone -b ai/auto-dev https://github.com/JcDesigns-the-developer/Desktop-Prototype.git
cd Desktop-Prototype
```

Create a local config from the example and edit it for the actual model/server:

```bash
cp ai-factory/config.example.json ai-factory/config.json
```

Run one foreground cycle before enabling any always-on service:

```bash
python3 ai-factory/agent.py --once
python3 ai-factory/agent.py --status
```

Only after the one-cycle run succeeds should you configure a persistent systemd service. Keep the checkout clean and dedicated to the worker.

## Review workflow

1. Inspect the worker log and rejected patch directory.
2. Review every pushed commit on `ai/auto-dev`.
3. Wait for GitHub Actions quality gates to pass.
4. Merge to `main` manually only after reviewing the diff and test results.

Local inference works without internet after model download; Git fetch/push and initial dependency downloads still need network access.
