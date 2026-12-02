# Implementation Roadmap

This roadmap separates the desired end state from features that actually exist. Each stage should land with build checks, tests where possible, and updated documentation.

## Stage 0 — Repository and kernel foundation
- [x] Create the Rust workspace.
- [x] Establish the kernel crate boundary.
- [x] Confirm direct reuse permission with the Diafragma-ROS maintainer.
- [x] Import the Rust kernel, framebuffer, memory, interrupt, input, RAMFS, syscall, and desktop source foundation.
- [ ] Reproduce and validate the upstream build and boot process before making behavioral changes.
- [ ] Record supported emulator and hardware targets.

## Stage 1 — Kernel fundamentals
- [ ] Boot protocol and early initialization.
- [ ] Physical and virtual memory management.
- [ ] Kernel heap and allocation policy.
- [ ] Interrupt and exception handling.
- [ ] Timer and scheduler foundations.
- [ ] Process and thread lifecycle.
- [ ] System-call boundary and user/kernel isolation.

## Stage 2 — Hardware and storage
- [ ] PCI/PCIe enumeration and driver model.
- [ ] Keyboard, mouse, USB, display, audio, and network drivers.
- [ ] Block-device abstraction.
- [ ] Persistent filesystem and mount layer.
- [ ] Permissions, ownership, and filesystem safety.

## Stage 3 — Desktop
- [ ] Input event pipeline.
- [ ] Compositor and window manager.
- [ ] Window movement, resizing, focus, and stacking.
- [ ] Desktop shell, panel, launcher, and notifications.
- [ ] Settings, file manager, terminal, and system monitor.
- [ ] Accessibility and display scaling.

## Stage 4 — Native application platform
- [ ] Executable loader and native application ABI.
- [ ] Runtime libraries and service management.
- [ ] Native package format and signed repositories.
- [ ] Install, update, remove, rollback, and dependency resolution.

## Stage 5 — Linux package formats
- [ ] Debian `.deb` archive reader and metadata parser.
- [ ] Debian repository index and dependency handling.
- [ ] Arch package archive and metadata reader.
- [ ] AUR recipe metadata and source retrieval.
- [ ] Sandboxed recipe builds with explicit permissions.
- [ ] Package conflict detection and transactional installation.

Package-format support does not by itself make Linux executables runnable.

## Stage 6 — Linux application compatibility
- [ ] ELF loading and dynamic linking.
- [ ] Linux syscall compatibility layer.
- [ ] Linux process, thread, signal, and futex behavior.
- [ ] Linux-compatible filesystem and device interfaces.
- [ ] Runtime library strategy.
- [ ] Compatibility test suite.

## Stage 7 — Platform services
- [ ] Networking stack and configuration.
- [ ] Security policy, capabilities, and isolation.
- [ ] Power management and sleep states.
- [ ] Audio/video and multimedia.
- [ ] GPU acceleration and graphics APIs.
- [ ] Developer SDK, diagnostics, and debugging tools.

## Engineering rules
- Keep kernel code no-std where required by the target.
- Keep unsafe code small, documented, and isolated behind safe interfaces.
- Do not claim a feature works until it has an implementation and a reproducible test.
- Treat package installation and execution compatibility as separate milestones.
- Preserve upstream attribution and comply with the upstream license.
