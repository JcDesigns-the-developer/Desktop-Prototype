#!/usr/bin/env python3
"""Persistent local AI supervisor. Candidate changes are independently gated before Git."""

from __future__ import annotations

import argparse
import fcntl
import json
import logging
import os
import re
import shlex
import shutil
import sqlite3
import subprocess
import sys
import time
import urllib.request
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

FACTORY_DIR = Path(__file__).resolve().parent
REPO_ROOT = FACTORY_DIR.parent
STATE_DIR = FACTORY_DIR / "state"
LOG_PATH = STATE_DIR / "agent.log"
DB_PATH = STATE_DIR / "history.sqlite3"
REJECTED_DIR = STATE_DIR / "rejected"
EXAMPLE_CONFIG = FACTORY_DIR / "config.example.json"

ALLOWED_EXACT = {"README.md", "todo.md", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml"}
ALLOWED_PREFIXES = ("kernel/", "crates/", "packages/", "xtask/", "desktop/", "docs/")
MAX_CHANGED_FILES = 15
MAX_CHANGED_LINES = 1200
MAX_FILE_BYTES = 1_000_000
DENIED_BASENAMES = {"build.rs", ".env", ".env.local", ".env.production"}
TESTS_DEFAULT = [
    ["cargo", "fmt", "--all", "--", "--check"],
    ["cargo", "check", "-p", "Diafragma_OS", "--target", "x86_64-unknown-none"],
    ["cargo", "check", "-p", "xtask"],
    ["cargo", "test", "-p", "kernel-abi", "-p", "device-model", "-p", "vfs-core",
     "-p", "task-core", "-p", "security-core", "-p", "net-core", "-p", "package-manager"]
]


def utc_now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def setup_logging() -> None:
    STATE_DIR.mkdir(parents=True, exist_ok=True)
    logging.basicConfig(
        level=logging.INFO,
        format="%(asctime)s [%(levelname)s] %(message)s",
        handlers=[logging.FileHandler(LOG_PATH, encoding="utf-8"), logging.StreamHandler(sys.stdout)]
    )


def load_config(path: Path) -> dict[str, Any]:
    source = path if path.exists() else EXAMPLE_CONFIG
    with source.open("r", encoding="utf-8") as handle:
        config = json.load(handle)
    defaults = {
        "repository": "JcDesigns-the-developer/Desktop-Prototype",
        "base_branch": "main",
        "work_branch": "ai/auto-dev",
        "model": "ollama/qwen3-coder:30b",
        "ollama_model": "qwen3-coder:30b",
        "interval_seconds": 300,
        "agent_timeout_seconds": 2700,
        "repair_attempts": 1,
        "auto_push": True,
        "tests": TESTS_DEFAULT,
    }
    for key, value in defaults.items():
        config.setdefault(key, value)
    config["repair_attempts"] = min(2, max(0, int(config["repair_attempts"])))
    config["interval_seconds"] = max(60, int(config["interval_seconds"]))
    config["agent_timeout_seconds"] = max(120, int(config["agent_timeout_seconds"]))
    if not isinstance(config["tests"], list) or not config["tests"]:
        raise ValueError("config.tests must be a non-empty list of Cargo command arrays")
    for command in config["tests"]:
        if not isinstance(command, list) or not command or command[0] != "cargo":
            raise ValueError("Every configured validation command must be a Cargo command array")
    return config


def run_process(
    args: list[str], *, timeout: int = 600, check: bool = True,
    env: dict[str, str] | None = None
) -> subprocess.CompletedProcess[str]:
    logging.info("$ %s", shlex.join(args))
    try:
        result = subprocess.run(
            args, cwd=REPO_ROOT, env=env, text=True,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            timeout=timeout, check=False
        )
    except subprocess.TimeoutExpired as exc:
        output = exc.stdout or ""
        if isinstance(output, bytes):
            output = output.decode("utf-8", errors="replace")
        raise RuntimeError(f"Command timed out after {timeout}s: {shlex.join(args)}\n{output[-8000:]}") from exc
    if result.stdout:
        logging.info("%s", result.stdout.rstrip())
    if check and result.returncode:
        raise RuntimeError(
            f"Command failed ({result.returncode}): {shlex.join(args)}\n{result.stdout[-12000:]}"
        )
    return result


def git(*args: str, check: bool = True, timeout: int = 600) -> str:
    return run_process(["git", *args], check=check, timeout=timeout).stdout.strip()


def ensure_clean() -> None:
    status = git("status", "--porcelain", "--untracked-files=all")
    if status:
        raise RuntimeError(
            "Worktree is not clean. The factory will not touch existing local changes:\n" + status
        )


def ensure_branch(config: dict[str, Any]) -> None:
    expected = config["repository"].lower()
    remote = git("remote", "get-url", "origin").lower().removesuffix(".git").rstrip("/")
    if expected not in remote:
        raise RuntimeError(f"origin is {remote!r}, expected repository {expected!r}")
    ensure_clean()
    branch, base = config["work_branch"], config["base_branch"]
    git("fetch", "--prune", "origin", timeout=600)
    local = subprocess.run(
        ["git", "show-ref", "--verify", "--quiet", f"refs/heads/{branch}"], cwd=REPO_ROOT
    ).returncode == 0
    remote_exists = subprocess.run(
        ["git", "show-ref", "--verify", "--quiet", f"refs/remotes/origin/{branch}"], cwd=REPO_ROOT
    ).returncode == 0
    if local:
        git("switch", branch)
        if remote_exists:
            git("pull", "--ff-only", "origin", branch, timeout=600)
    elif remote_exists:
        git("switch", "--track", "-c", branch, f"origin/{branch}")
    else:
        git("switch", "-c", branch, f"origin/{base}")
    ensure_clean()


def detect_ollama_base(config: dict[str, Any]) -> str:
    explicit = os.environ.get("OLLAMA_OPENAI_BASE_URL") or config.get("ollama_base_url")
    if explicit:
        return str(explicit).rstrip("/")
    try:
        is_wsl = "microsoft" in Path("/proc/version").read_text(encoding="utf-8", errors="ignore").lower() or bool(os.environ.get("WSL_DISTRO_NAME"))
        if is_wsl:
            for line in Path("/etc/resolv.conf").read_text(encoding="utf-8").splitlines():
                parts = line.split()
                if len(parts) >= 2 and parts[0] == "nameserver":
                    return f"http://{parts[1]}:11434/v1"
    except OSError:
        pass
    return "http://127.0.0.1:11434/v1"


def check_ollama(base_url: str, model: str) -> None:
    root = re.sub(r"/v1/?$", "", base_url)
    try:
        request = urllib.request.Request(f"{root}/api/tags", method="GET")
        with urllib.request.urlopen(request, timeout=8) as response:
            data = json.loads(response.read().decode("utf-8"))
    except Exception as exc:
        raise RuntimeError(
            f"Cannot reach Ollama at {root}. Start Ollama or set ollama_base_url / OLLAMA_OPENAI_BASE_URL."
        ) from exc
    names = {item.get("name", "") for item in data.get("models", [])}
    if model not in names and not any(name.startswith(model.split(":")[0] + ":") for name in names):
        raise RuntimeError(f"Model {model!r} is missing from Ollama at {root}. Pull it before starting the factory.")


def changed_paths() -> list[str]:
    tracked = git("diff", "--name-only", "-z", "HEAD").split("\0")
    untracked = git("ls-files", "--others", "--exclude-standard", "-z").split("\0")
    return sorted({p.replace("\\", "/") for p in tracked + untracked if p})


def path_is_allowed(path: str) -> bool:
    normalized = Path(path)
    if normalized.is_absolute() or ".." in normalized.parts:
        return False
    if normalized.name in DENIED_BASENAMES or path.startswith(".github/") or path.startswith("ai-factory/"):
        return False
    return path in ALLOWED_EXACT or any(path.startswith(prefix) for prefix in ALLOWED_PREFIXES)


def validate_candidate(paths: list[str]) -> None:
    denied = [path for path in paths if not path_is_allowed(path)]
    if denied:
        raise RuntimeError("Blocked files outside the safe source allowlist: " + ", ".join(denied))
    if len(paths) > MAX_CHANGED_FILES:
        raise RuntimeError(f"Change is too broad: {len(paths)} files (limit {MAX_CHANGED_FILES}).")
    total_lines = 0
    for relative in paths:
        candidate = REPO_ROOT / relative
        if candidate.is_symlink():
            raise RuntimeError(f"Symlinks are not accepted in AI changes: {relative}")
        if not candidate.exists():
            raise RuntimeError(f"Deleting files is not allowed: {relative}")
        if not candidate.is_file():
            raise RuntimeError(f"Only regular files may be changed: {relative}")
        if candidate.stat().st_size > MAX_FILE_BYTES:
            raise RuntimeError(f"File is too large for an autonomous change: {relative}")
    diff = run_process(["git", "diff", "--numstat", "HEAD", "--", *paths], check=True).stdout
    for line in diff.splitlines():
        parts = line.split("\t", 2)
        if len(parts) == 3 and parts[0].isdigit() and parts[1].isdigit():
            total_lines += int(parts[0]) + int(parts[1])
        elif len(parts) == 3:
            raise RuntimeError(f"Binary file changes are not accepted: {parts[2]}")
    if total_lines > MAX_CHANGED_LINES:
        raise RuntimeError(f"Change is too large: {total_lines} changed lines (limit {MAX_CHANGED_LINES}).")
    statuses = run_process(["git", "diff", "--name-status", "HEAD", "--", *paths], check=True).stdout
    deleted = [line for line in statuses.splitlines() if line.startswith(("D\t", "R", "C"))]
    if deleted:
        raise RuntimeError("File deletion/rename is blocked in autonomous mode: " + "; ".join(deleted))


def make_prompt() -> str:
    return """You are a careful senior systems engineer working on this Linux-based, Rust-first OS repository.

Read ai-factory/AGENT_RULES.md, ai-factory/ROADMAP.md, README.md, Cargo.toml, todo.md, and the relevant source before editing.

Do exactly ONE small, independently verifiable task. Inspect callers, types, tests and surrounding conventions first. Prefer a tiny bug fix with a regression test over new features. If the code is ambiguous, incomplete, or the task cannot be validated, make no edits.

Non-negotiable engineering rules:
- Linux remains the kernel/base; the project is a custom Rust-first userspace and desktop.
- Make the smallest possible diff. No broad refactors, speculative abstractions, placeholders, TODO-only implementations or unrelated formatting.
- Preserve existing public APIs unless the task requires a documented change.
- Add or update focused tests for behavior changes. Handle error paths and edge cases.
- Do not suppress warnings, weaken tests, remove assertions, relax compiler settings or alter validation configuration to make a check pass.
- Do not add dependencies unless absolutely necessary; explain the need and audit the dependency.
- Do not edit build.rs, CI/workflows, ai-factory/, .git/, secrets, lockfile by hand, or host configuration.
- Never claim something compiles or works unless you have evidence in the repository. The independent supervisor is the source of truth.
- No shell, web, subagents, external paths, network, sudo, destructive operations or host installation changes.
- Do not add fake hardware support or pretend unfinished OS subsystems work.
- Finish with a factual summary, changed files, reasoning and known limitations.
"""


def make_repair_prompt(output: str) -> str:
    return f"""Independent validation failed. Diagnose the first relevant failure and fix only a defect introduced by your current change.

Read the relevant source and tests again. Do not weaken, skip or rewrite tests, change compiler settings, add dependencies, or expand the task. If the failure is environmental or unrelated, make no further edits and explain that.

Validation output:
{output[-10000:]}

Report the exact fix and any remaining uncertainty. The supervisor reruns every gate.
"""


def run_opencode(prompt: str, config: dict[str, Any], base_url: str) -> str:
    # Do not pass unrelated process secrets (tokens, cloud credentials, etc.) into the model process.
    keep = {"PATH", "HOME", "USER", "LOGNAME", "LANG", "LC_ALL", "TERM", "TMPDIR",
            "XDG_CONFIG_HOME", "XDG_DATA_HOME", "NO_COLOR"}
    env = {key: value for key, value in os.environ.items() if key in keep}
    env["OPENCODE_CONFIG"] = str(FACTORY_DIR / "opencode.json")
    env["OLLAMA_OPENAI_BASE_URL"] = base_url
    env["NO_COLOR"] = "1"
    command = [os.environ.get("OPENCODE_BIN", "opencode"), "run", "--model", config["model"], prompt]
    result = run_process(command, timeout=int(config["agent_timeout_seconds"]), check=False, env=env)
    if result.returncode:
        raise RuntimeError(f"OpenCode exited with {result.returncode}:\n{result.stdout[-12000:]}")
    return result.stdout


def run_tests(config: dict[str, Any]) -> tuple[bool, str]:
    logs = []
    passed = True
    for raw_command in config["tests"]:
        command = [str(part) for part in raw_command]
        result = run_process(command, timeout=2400, check=False)
        logs.append(f"$ {shlex.join(command)}\n{result.stdout}")
        if result.returncode:
            passed = False
    return passed, "\n".join(logs)


def preserve_and_rollback(paths: list[str], baseline: str, reason: str) -> str:
    """Save a reviewable patch, then restore the clean baseline candidate paths."""
    REJECTED_DIR.mkdir(parents=True, exist_ok=True)
    safe_paths = [p for p in paths if p and not p.startswith(".git/")]
    tracked_paths = run_process(["git", "ls-files", "-z", "--", *safe_paths], check=True).stdout.split("\0")
    tracked_paths = [path for path in tracked_paths if path]
    if safe_paths:
        run_process(["git", "add", "-N", "--", *safe_paths], check=False)
    patch = run_process(["git", "diff", "--binary", baseline, "--", *safe_paths], check=False).stdout
    stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    patch_path = REJECTED_DIR / f"{stamp}.patch"
    patch_path.write_text(f"# Rejected candidate: {reason}\n\n{patch}", encoding="utf-8")
    if tracked_paths:
        restored = run_process(
            ["git", "restore", "--source", baseline, "--staged", "--worktree", "--", *tracked_paths],
            check=False
        )
        if restored.returncode:
            raise RuntimeError("Could not safely restore tracked candidate files; manual inspection is required.")
    untracked_paths = [path for path in safe_paths if path not in tracked_paths]
    for relative in untracked_paths:
        target = REPO_ROOT / relative
        if target.is_file() or target.is_symlink():
            target.unlink(missing_ok=True)
            parent = target.parent
            while parent != REPO_ROOT:
                try:
                    parent.rmdir()
                except OSError:
                    break
                parent = parent.parent
    logging.warning("Rejected patch saved at %s; candidate changes rolled back to %s", patch_path, baseline)
    return str(patch_path)


def init_database() -> None:
    STATE_DIR.mkdir(parents=True, exist_ok=True)
    with sqlite3.connect(DB_PATH) as db:
        db.execute("""CREATE TABLE IF NOT EXISTS cycles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            started_at TEXT NOT NULL, finished_at TEXT,
            status TEXT NOT NULL, summary TEXT, commit_sha TEXT, details TEXT
        )""")
        db.commit()


def record_cycle(started: str, status: str, summary: str = "", sha: str = "", details: str = "") -> None:
    with sqlite3.connect(DB_PATH) as db:
        db.execute(
            "INSERT INTO cycles(started_at, finished_at, status, summary, commit_sha, details) VALUES (?, ?, ?, ?, ?, ?)",
            (started, utc_now(), status, summary[:1000], sha, details[-12000:])
        )
        db.commit()


def show_status() -> None:
    if not DB_PATH.exists():
        print("No cycles have run yet.")
        return
    with sqlite3.connect(DB_PATH) as db:
        rows = db.execute("SELECT started_at, status, summary, commit_sha FROM cycles ORDER BY id DESC LIMIT 10").fetchall()
    for row in rows:
        print(" | ".join(str(value or "") for value in row))


def commit_and_push(config: dict[str, Any], paths: list[str], summary: str) -> str:
    git("diff", "--check")
    git("add", "--", *paths)
    staged = git("diff", "--cached", "--name-only").splitlines()
    validate_candidate(staged)
    if not staged:
        return ""
    git("diff", "--cached", "--check")
    clean_summary = re.sub(r"[^a-zA-Z0-9 -]", "", summary).strip() or "autonomous OS development"
    git("commit", "-m", f"ai: {clean_summary[:65]}", timeout=600)
    sha = git("rev-parse", "HEAD")
    if config.get("auto_push", True):
        git("push", "-u", "origin", config["work_branch"], timeout=900)
    return sha


def one_cycle(config: dict[str, Any]) -> bool:
    started = utc_now()
    baseline = ""
    paths: list[str] = []
    try:
        ensure_branch(config)
        baseline = git("rev-parse", "HEAD")
        base_url = detect_ollama_base(config)
        check_ollama(base_url, config["ollama_model"])
        logging.info("Starting one bounded task on %s at %s", config["work_branch"], baseline[:12])
        agent_output = run_opencode(make_prompt(), config, base_url)
        paths = changed_paths()
        if not paths:
            record_cycle(started, "no_changes", agent_output[-1000:], details=agent_output)
            return True
        validate_candidate(paths)
        passed, test_output = run_tests(config)
        repairs = int(config.get("repair_attempts", 1))
        while not passed and repairs > 0:
            logging.warning("Validation failed; requesting a narrowly scoped repair.")
            run_opencode(make_repair_prompt(test_output), config, base_url)
            paths = changed_paths()
            validate_candidate(paths)
            passed, test_output = run_tests(config)
            repairs -= 1
        if not passed:
            patch = preserve_and_rollback(paths, baseline, "validation failed")
            record_cycle(started, "rejected_validation", details=f"{test_output}\nPatch: {patch}")
            return False
        paths = changed_paths()
        validate_candidate(paths)
        if not paths:
            record_cycle(started, "no_changes_after_validation", details=test_output)
            return True
        sha = commit_and_push(config, paths, agent_output[-1000:])
        logging.info("All quality gates passed. Commit: %s", sha)
        record_cycle(started, "pushed" if config.get("auto_push", True) else "committed",
                     agent_output[-1000:], sha, test_output)
        return True
    except Exception as exc:
        logging.exception("Cycle stopped safely: %s", exc)
        if baseline:
            try:
                current_head = git("rev-parse", "HEAD")
                if current_head != baseline:
                    logging.error("HEAD moved after validation. Keeping the local commit intact for manual push/review.")
                else:
                    paths = changed_paths() or paths
                    if paths:
                        patch = preserve_and_rollback(paths, baseline, str(exc))
                        logging.warning("Unsafe candidate discarded; patch retained at %s", patch)
            except Exception:
                logging.exception("Automatic rollback failed. Stop the service and inspect the worktree.")
        record_cycle(started, "blocked", details=str(exc))
        return False


def main() -> int:
    parser = argparse.ArgumentParser(description="JC OS Factory guarded autonomous developer")
    parser.add_argument("--config", type=Path, default=FACTORY_DIR / "config.json")
    parser.add_argument("--once", action="store_true", help="run one cycle and exit")
    parser.add_argument("--status", action="store_true", help="show recent cycle history")
    args = parser.parse_args()
    setup_logging()
    init_database()
    if args.status:
        show_status()
        return 0
    config = load_config(args.config)
    lock_path = STATE_DIR / "agent.lock"
    with lock_path.open("w", encoding="utf-8") as lock_file:
        try:
            fcntl.flock(lock_file.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            logging.error("Another JC OS Factory process is already running.")
            return 2
        while True:
            success = one_cycle(config)
            if args.once:
                return 0 if success else 1
            delay = int(config["interval_seconds"])
            if not success:
                logging.error("Cycle blocked. No candidate was pushed; next attempt in %s seconds.", delay)
            else:
                logging.info("Next cycle in %s seconds.", delay)
            time.sleep(delay)


if __name__ == "__main__":
    raise SystemExit(main())
