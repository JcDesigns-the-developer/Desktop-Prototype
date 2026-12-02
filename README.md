# Desktop-Prototype

A Rust-first operating system and desktop environment built on the **Diafragma-ROS** kernel foundation.

**Status:** early development. This repository contains the imported kernel project foundation and its initial desktop environment. The full feature set is documented as the project's target, not as already implemented.

## Core direction

- Rust implementation for the OS, kernel subsystems, desktop, drivers, services, package tooling, and native utilities.
- Diafragma-ROS kernel foundation, integrated with the upstream developer's permission.
- Full desktop environment with window management, composition, panels, launcher, settings, file management, notifications, and input support.
- Broad hardware, networking, security, storage, multimedia, gaming, and developer capabilities.
- Linux package support for Debian .deb, Arch packages, AUR recipes, and additional package formats through separate adapters.
- Linux executable compatibility as a distinct long-term subsystem.

## Feature specification

The complete requested feature inventory and behavior descriptions are maintained in [docs/FEATURE_SPECIFICATION.md](docs/FEATURE_SPECIFICATION.md). It covers core OS services, desktop environment, hardware and drivers, networking, security, application support, storage, gaming and multimedia, and developer features.

## Linux application support

Package installation and application execution are separate capabilities:

- **Debian .deb:** archive parsing, control metadata, repository indexes, dependency resolution, and safe install/upgrade/removal.
- **Arch packages:** package archive and metadata support, repository handling, dependencies, and conflicts.
- **AUR:** PKGBUILD recipe retrieval and review, dependency handling, source fetching, and restricted sandboxed builds. AUR entries are recipes, not binary packages.
- **Other formats:** an adapter architecture can later support formats such as RPM, APK, and Flatpak.
- **Linux executables:** running Linux ELF applications requires an ELF loader, dynamic linker, Linux syscall ABI, process/thread behavior, runtime libraries, and compatible filesystem/device interfaces.

The project does not yet claim general Debian, Arch, AUR, or Linux binary compatibility. Untrusted package scripts and AUR build recipes must never receive unrestricted system privileges.

## Upstream foundation and attribution

The kernel and desktop source in this repository are based on [u8650912672-ui/Diafragma-ROS](https://github.com/u8650912672-ui/Diafragma-ROS), reused and adapted with the upstream developer's permission. Original authorship and upstream project attribution are retained. The upstream repository currently has no explicit license file; this import is based on the maintainer's direct authorization, not an assumption that public visibility grants reuse rights.

The original Lua prototype is intentionally excluded. The operating-system implementation is Rust.

## Build direction

The project targets x86_64-unknown-none and uses the Limine boot protocol. See .cargo/config.toml, rust-toolchain.toml, and the xtask helper for the current upstream build workflow. Build and boot validation remains a separate required milestone.

## Before implementing

Read the existing code before making changes. Check the relevant modules and documentation, see what is already implemented, then choose the feature or subsystem you want to work on. Build on the existing Rust architecture instead of duplicating working code, and test your changes where possible.

## Roadmap

See [docs/ROADMAP.md](docs/ROADMAP.md).
## Architecture

The project is being split into independently testable Rust subsystems. See [the architecture document](docs/ARCHITECTURE.md) for workspace responsibilities, layering rules, engineering requirements, and current limitations.
