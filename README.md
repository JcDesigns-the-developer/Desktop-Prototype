# Desktop-Prototype

A Rust-first operating system and desktop environment built on the **Diafragma-ROS** kernel foundation.

**Status:** early development. This repository now contains the imported kernel project foundation and its initial desktop environment. Items in the roadmap are future work unless explicitly implemented.

## Core direction

- Rust implementation for the OS, kernel subsystems, desktop, and native tooling.
- Diafragma-ROS kernel foundation, integrated with the upstream developer's permission.
- Graphical desktop environment with windows, panels, settings, file management, and terminal tools.
- Layered driver, storage, networking, security, and application architecture.
- Extensible package support, with distinct adapters planned for Debian `.deb`, Arch packages, AUR recipes, and native packages.
- Linux binary compatibility as a separate long-term subsystem.

## Linux application support

Package installation and application execution are different capabilities:

- **Debian `.deb`:** archive parsing, control metadata, dependency resolution, repository indexes, and safe installation/removal are required.
- **Arch packages:** package archives and metadata need their own adapter.
- **AUR:** AUR entries are PKGBUILD build recipes, not binary packages. Building them safely requires dependency resolution and a constrained build environment.
- **Linux executables:** running Linux ELF applications requires an ELF loader, Linux syscall ABI, process/thread semantics, runtime libraries, and compatible filesystem behavior.

These are roadmap goals; this project does not yet claim general Debian, Arch, AUR, or Linux binary compatibility.

## Upstream foundation and attribution

The kernel and desktop source in this repository are based on [u8650912672-ui/Diafragma-ROS](https://github.com/u8650912672-ui/Diafragma-ROS), reused and adapted with the upstream developer's permission. Original authorship and upstream project attribution are retained. The upstream repository currently has no explicit license file; this import is based on the maintainer's direct authorization, not an assumption that public visibility grants reuse rights.

The original Lua prototype directory is intentionally not imported. The OS implementation in this repository is Rust.

## Build direction

The project targets `x86_64-unknown-none` and uses the Limine boot protocol. See `.cargo/config.toml`, `rust-toolchain.toml`, and the `xtask` helper for the current upstream build workflow. Build requirements and commands will be documented as the integration is validated.

## Roadmap

See [docs/ROADMAP.md](docs/ROADMAP.md).
