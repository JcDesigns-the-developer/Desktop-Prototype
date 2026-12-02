# Desktop-Prototype

A Rust-first operating system and desktop environment built around the **Diafragma-ROS** kernel project.

> Status: early development. This repository is the integration and development home for the Desktop-Prototype OS. Features in the roadmap are goals, not claims of current support.

## Core direction

- Rust implementation throughout the OS and its native tooling.
- Diafragma-ROS as the intended kernel foundation.
- A graphical desktop environment with windows, panels, settings, file management, and terminal tools.
- A layered driver, storage, networking, security, and application architecture.
- An extensible package system, with separate adapters planned for native packages, Debian `.deb`, and Arch packages.
- A Linux compatibility environment as a long-term project, not a claim that Linux applications already run.

## Linux application compatibility

Package installation and application execution are separate capabilities:

- **Debian packages:** support requires parsing the `.deb` archive, dependency metadata, repository indexes, and safe installation/removal.
- **Arch packages:** support requires handling Arch package archives and metadata.
- **AUR:** AUR entries are build recipes (PKGBUILDs), not ready-to-install binaries. Building them safely requires dependency resolution and a constrained build environment.
- **Linux binaries:** executing Linux ELF programs requires a Linux-compatible loader, syscall ABI, process model, runtime libraries, and filesystem behavior. This will be developed in stages.

No universal Linux application compatibility is claimed.

## Source foundation

The intended kernel foundation is [u8650912672-ui/Diafragma-ROS](https://github.com/u8650912672-ui/Diafragma-ROS). Its current public repository does not contain an explicit license file. Until the copyright holder confirms reuse terms or adds a suitable license, this repository will not copy or redistribute its source files. The integration will preserve attribution and license requirements.

## Development status

See [docs/ROADMAP.md](docs/ROADMAP.md) for the staged implementation plan.

## Language policy

OS implementation and native tools are written in Rust. External application formats and compatibility targets may of course contain non-Rust programs; that does not change the language used to implement this OS.
