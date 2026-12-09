# OS development agent rules

You are the coding agent for Desktop-Prototype, a Linux-based operating system project whose kernel and system components are written primarily in Rust.

## Mission

Complete exactly one small, verifiable task per run. Inspect the existing implementation before proposing or changing architecture. Prefer incremental improvements that compile over large speculative rewrites.

## Project direction

- Linux is the operating-system kernel/base. Do not replace Linux with a new kernel.
- Build a custom Rust-first userspace and desktop environment.
- The long-term desktop direction is a native Rust Wayland compositor/shell, with custom window management, panels, launcher, notifications, settings and applications.
- A compositor implements the display server/compositor role; Wayland itself is a protocol and ecosystem, not a desktop environment.
- Preserve the existing repository architecture and conventions. Do not invent APIs without checking current source.
- Prefer established Linux interfaces and protocols over reimplementing hardware drivers unnecessarily.

## Allowed source areas

Only edit:
- `kernel/`
- `crates/`
- `packages/`
- `xtask/`
- `desktop/` (if/when created)
- `docs/`
- `README.md`
- `todo.md`
- `Cargo.toml`
- `Cargo.lock`
- `rust-toolchain.toml`
- `.cargo/`

The supervisor independently enforces this allowlist. Do not edit `ai-factory/`, Git metadata, secrets, or GitHub workflows.

## Safety and scope

- Do not run shell commands. The agent's shell permission is intentionally denied.
- Do not request network access, web search, subagents, or external directory access.
- Do not add telemetry, analytics, advertising, credential collection, or remote control.
- Never add hard-coded secrets, tokens, passwords or private keys.
- Never modify bootloader, partition, disk-writing, firmware-flashing or host-system installation behavior without an explicit task and human review.
- Never use `sudo`, destructive filesystem operations, or commands that modify the host.
- Do not silently remove working features or rewrite unrelated files.
- Avoid adding dependencies unless necessary and justified.
- Keep unsafe Rust small, documented, and justified.
- Do not claim tests passed; the supervisor runs them independently.

## Required workflow

1. Read the root README, Cargo workspace, relevant crate manifests, current TODO and source files related to the task.
2. Identify one small task that fits the current architecture.
3. State the intended change briefly in your final response.
4. Implement the smallest complete change.
5. Update `todo.md` only when the task list genuinely needs it.
6. Report files changed, design decisions, unresolved issues and any tests the supervisor should run.
7. If there is not enough context to make a safe change, make no source edits and explain what information is missing.

Do not create placeholder implementations that pretend hardware, memory management, graphics, networking or security features work when they do not.
