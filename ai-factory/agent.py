#!/usr/bin/env python3
"""Persistent local AI supervisor. OpenCode edits; this process tests and pushes."""

from __future__ import annotations

import argparse
import fcntl
import json
import logging
import os
import re
import shlex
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
EXAMPLE_CONFIG = FACTORY_DIR / "config.example.json"

ALLOWED_EXACT = {
    "README.md", "todo.md", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml"
}
ALLOWED_PREFIXES = (
    ".cargo/", "kernel/", "crates/", "packages/", "xtask/", "desktop/", "docs/"
)
TESTS_DEFAULT = [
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
    config.setdefault("repository", "JcDesigns-the-developer/Desktop-Prototype")
    config.setdefault("base_branch", "main")
    config.setdefault("work_branch", "ai/auto-dev")
    config.setdefault("model", "ollama/qwen3-coder:30b")
    config.setdefault("ollama_model", "qwen3-coder:30b")
    config.setdefault("interval_seconds", 300)
    config.setdefault("agent_timeout_seconds", 2700)
    config.setdefault("repair_attempts", 1)
    config.setdefault("auto_push", True)
    config.setdefault("tests", TESTS_DEFAULT)
    return config


def run_process(
    args: list[str], *, timeout: int = 600, check: bool = True,
    env: dict[str, str] | None = None
) -> subprocess.CompletedProcess[str]:
    logging.info("$ %s", shlex.join(args))
    result = subprocess.run(
        args, cwd=REPO_ROOT, env=env, text=True,
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        timeout=timeout, check=False
    )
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
        if "microsoft" in Path("/proc/version").read_text(encoding="utf-8", errors="ignore").lower() or os.environ.get("WSL_DISTRO_NAME"):
            for line in Path("/etc/resolv.conf").read_text(encoding="utf-8").splitlines():
                parts = line.split()
                if len(parts) >= 2 and parts[0] == "nameserver":
                    return f"http://{parts[1]}:11434/v1"
    except OSError:
        pass
    return "http://127.0.0.1:11434/v1"


def check_ollama(base_url: str, model: str) -> None:
    root = re.sub(r"/v1/?$", "", base_url)
    request = urllib.request.Request(f"{root}/api/tags", method="GET")
    try:
        with urllib.request.urlopen(request, timeout=8) as response:
            data = json.loads(response.read().decode("utf-8"))
    except Exception as exc:
        raise RuntimeError(
            f"Cannot reach Ollama at {root}. Start Ollama on Windows and run setup-windows.ps1."
        ) from exc
    names = {item.get("name", "") for item in data.get("models", [])}
    if model not in names and not any(name.startswith(model.split(":")[0] + ":") for name in names):
        raise RuntimeError(f"Model {model!r} is missing. Run `ollama pull {model}` on Windows.")


def changed_paths() -> list[str]:
    raw = git("status", "--porcelain", "-z", "--untracked-files=all")
    paths = []
    for entry in raw.split("\0"):
        if not entry:
            continue
        path = entry[3:]
        if " -> " in path:
            path = path.split(" -> ", 1)[1]
        paths.append(path.replace("\\", "/"))
    return sorted(set(paths))


def path_is_allowed(path: str) -> bool:
    return path in ALLOWED_EXACT or any(path.startswith(prefix) for prefix in ALLOWED_PREFIXES)


def validate_paths(paths: list[str]) -> None:
    denied = [path for path in paths if not path_is_allowed(path)]
    if denied:
        raise RuntimeError("Refusing to stage paths outside the allowlist: " + ", ".join(denied))


def make_prompt() -> str:
    return """You are the autonomous developer for this Linux-based, Rust-first OS repository.

Read ai-factory/AGENT_RULES.md, ai-factory/ROADMAP.md, README.md, Cargo.toml and todo.md first.

Complete exactly ONE small, high-value task from Phase 0. Inspect actual source before making a decision. Prefer a focused code improvement or useful architecture documentation grounded in files you have read.

Hard constraints:
- Linux is the OS kernel/base; do not replace it with a new kernel.
- The long-term direction is a custom Rust-first userspace and Wayland compositor/desktop.
- Only edit the allowed source/documentation paths in AGENT_RULES.md.
- Never edit ai-factory/, .git/, secrets, or GitHub workflows.
- Do not use shell, web, subagents, external paths, network access or ask questions. Those tools are disabled.
- Do not create broad rewrites, speculative stubs, or unverified claims.
- If no safe task is possible, make no edits and explain why.

Finish with a concise summary of the task, changed files, design decisions and known limitations. The supervisor runs tests and handles Git.
"""


def make_repair_prompt(output: str) -> str:
    return f"""The last implementation failed independent validation.

Read ai-factory/AGENT_RULES.md and inspect your changes. Fix only errors introduced by those changes. Do not broaden the task. Do not edit ai-factory/, workflows, secrets or Git metadata. Do not use shell, web, subagents, external paths or ask questions.

Validation output:
{output[-10000:]}

If the failure appears unrelated to your changes, do not make speculative fixes; explain that instead.
"""


def run_opencode(prompt: str, config: dict[str, Any], base_url: str) -> str:
    env = os.environ.copy()
    env["OPENCODE_CONFIG"] = str(FACTORY_DIR / "opencode.json")
    env["OLLAMA_OPENAI_BASE_URL"] = base_url
    env.setdefault("NO_COLOR", "1")
    command = [
        os.environ.get("OPENCODE_BIN", "opencode"),
        "run", "--model", config["model"], prompt
    ]
    result = run_process(command, timeout=int(config["agent_timeout_seconds"]), check=False, env=env)
    if result.returncode:
        raise RuntimeError(f"OpenCode exited with {result.returncode}:\n{result.stdout[-12000:]}")
    return result.stdout


def run_tests(config: dict[str, Any]) -> tuple[bool, str]:
    logs = []
    for command in config["tests"]:
        command = [str(part) for part in command]
        result = run_process(command, timeout=1800, check=False)
        logs.append(f"$ {shlex.join(command)}\n{result.stdout}")
        if result.returncode:
            return False, "\n".join(logs)
    return True, "\n".join(logs)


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
        rows = db.execute(
            "SELECT started_at, status, summary, commit_sha FROM cycles ORDER BY id DESC LIMIT 10"
        ).fetchall()
    for row in rows:
        print(" | ".join(str(value or "") for value in row))


def commit_and_push(config: dict[str, Any], paths: list[str], summary: str) -> str:
    git("diff", "--check")
    git("add", "--", *paths)
    staged = git("diff", "--cached", "--name-only").splitlines()
    validate_paths(staged)
    if not staged:
        return ""
    clean_summary = re.sub(r"[^a-zA-Z0-9 -]", "", summary).strip() or "autonomous OS development"
    git("commit", "-m", f"ai: {clean_summary[:65]}", timeout=600)
    sha = git("rev-parse", "HEAD")
    if config.get("auto_push", True):
        git("push", "-u", "origin", config["work_branch"], timeout=900)
    return sha


def one_cycle(config: dict[str, Any]) -> bool:
    started = utc_now()
    try:
        ensure_branch(config)
        base_url = detect_ollama_base(config)
        check_ollama(base_url, config["ollama_model"])
        logging.info("Starting one task on branch %s", config["work_branch"])

        agent_output = run_opencode(make_prompt(), config, base_url)
        paths = changed_paths()
        if not paths:
            logging.info("No source changes produced; no commit or push.")
            record_cycle(started, "no_changes", agent_output[-1000:], details=agent_output)
            return True

        validate_paths(paths)
        passed, test_output = run_tests(config)
        repairs = int(config.get("repair_attempts", 1))
        while not passed and repairs > 0:
            logging.warning("Validation failed; requesting one focused repair.")
            run_opencode(make_repair_prompt(test_output), config, base_url)
            paths = changed_paths()
            validate_paths(paths)
            passed, test_output = run_tests(config)
            repairs -= 1

        if not passed:
            logging.error("Validation failed. No commit/push. Worktree left untouched for inspection.")
            record_cycle(started, "validation_failed", details=test_output)
            return False

        paths = changed_paths()
        validate_paths(paths)
        if not paths:
            record_cycle(started, "no_changes_after_validation", details=test_output)
            return True

        sha = commit_and_push(config, paths, agent_output.splitlines()[-1] if agent_output else "")
        logging.info("Cycle succeeded. Commit: %s", sha)
        record_cycle(started, "pushed" if config.get("auto_push", True) else "committed", agent_output[-1000:], sha, test_output)
        return True
    except Exception as exc:
        logging.exception("Cycle stopped safely: %s", exc)
        record_cycle(started, "blocked", details=str(exc))
        return False


def main() -> int:
    parser = argparse.ArgumentParser(description="JC OS Factory local autonomous developer")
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
            if not success:
                delay = max(300, int(config.get("interval_seconds", 300)))
                logging.error(
                    "Cycle blocked or failed. No unsafe changes will be pushed. "
                    "Resolve the issue (and clean the worktree if needed); checking again in %s seconds.",
                    delay,
                )
                time.sleep(delay)
                continue
            delay = max(60, int(config.get("interval_seconds", 300)))
            logging.info("Next cycle in %s seconds.", delay)
            time.sleep(delay)


if __name__ == "__main__":
    raise SystemExit(main())
