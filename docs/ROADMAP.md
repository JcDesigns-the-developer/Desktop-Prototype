# Implementation Roadmap

This roadmap turns the full requirements in FEATURE_SPECIFICATION.md into staged engineering work. Checkboxes represent verified implementation progress, not design intent.

## Stage 0 — Repository and kernel foundation
- [x] Create the Rust workspace.
- [x] Establish the kernel crate boundary.
- [x] Confirm direct reuse permission with the Diafragma-ROS maintainer.
- [x] Import the Rust kernel, framebuffer, memory, interrupt, input, RAMFS, syscall, and desktop source foundation.
- [x] Record the complete requested OS feature inventory in docs/FEATURE_SPECIFICATION.md.
- [ ] Reproduce and validate the upstream build and boot process before making behavioral changes.
- [ ] Record supported emulator and hardware targets.

## Stage 1 — Kernel fundamentals
- [ ] Boot protocol and early initialization.
- [ ] Physical and virtual memory management.
- [ ] Kernel heap and allocation policy.
- [ ] Interrupt and exception handling.
- [x] Add host-testable task-state and fixed-capacity run-queue primitives (not yet wired to CPU context switching).
- [ ] Timer and scheduler integration in the kernel.
- [ ] Process and thread lifecycle.
- [x] Define versioned, allocation-free kernel/userspace ABI types.
- [ ] System-call boundary and user/kernel isolation.
- [ ] Kernel object and synchronization model.
- [ ] Panic, error reporting, logging, shutdown, and recovery paths.

## Stage 2 — Hardware and storage
- [x] Add an allocation-free device descriptor and registry foundation (PCI/USB discovery and driver binding remain unimplemented).
- [ ] Hardware abstraction and driver model.
- [ ] PCI/PCIe enumeration and driver loading.
- [ ] Keyboard and mouse input pipeline.
- [ ] USB host and device support.
- [ ] Display, GPU, audio, camera, printer, scanner, and sensor support.
- [ ] Ethernet, Wi-Fi, and Bluetooth drivers.
- [ ] Battery and thermal monitoring.
- [ ] Block-device abstraction and storage-controller drivers.
- [x] Add VFS path canonicalization and filesystem/block-device contracts (mounting and persistent filesystems remain unimplemented).
- [ ] Persistent filesystem, partitions, volume management, and mount layer.
- [ ] Permissions, ownership, SSD maintenance, and storage diagnostics.

## Stage 3 — Desktop environment
- [ ] Input event pipeline for keyboard, mouse, touch, and gestures.
- [ ] Compositor and window manager.
- [ ] Window movement, resizing, focus, stacking, transparency, and animation.
- [ ] Desktop shell, panel/taskbar, launcher, and notification service.
- [ ] Settings, file manager, terminal, clipboard, and system monitor.
- [ ] Multi-monitor configuration, display scaling, and accessibility.

## Stage 4 — Native application platform
- [ ] Executable loader and native application ABI.
- [ ] Runtime libraries and service manager.
- [ ] Application lifecycle, background-task policy, and component communication.
- [ ] Native package format and signed repositories.
- [ ] Install, update, remove, rollback, and dependency resolution.
- [ ] Software catalog/store and application reputation checks.

## Stage 5 — Linux package formats
- [x] Initial Debian .deb archive reader and control metadata parser (inspection only).
- [x] Initial Arch package archive and .PKGINFO metadata reader (inspection only).
- [ ] Shared package-adapter interface and package database.
- [ ] Debian repository indexes, dependency handling, and package scripts policy.
- [ ] Arch package archive and metadata reader.
- [ ] Arch repository database and dependency handling.
- [ ] AUR metadata and PKGBUILD recipe retrieval/review.
- [ ] Sandboxed AUR/source builds with explicit permissions.
- [ ] Signature/integrity verification, conflict detection, and transactional installation.
- [ ] Evaluate RPM, APK, and Flatpak adapters.

Package-format support does not by itself make Linux executables runnable. Package scripts and AUR build recipes are untrusted code and must be sandboxed.

## Stage 6 — Linux application compatibility
- [ ] ELF loading and dynamic linking.
- [ ] Linux syscall compatibility layer.
- [ ] Linux process, thread, signal, and futex behavior.
- [ ] Linux-compatible filesystem and device interfaces.
- [ ] Runtime library strategy.
- [ ] Compatibility test suite using real applications.

## Stage 7 — Networking and security
- [x] Add host-testable Ethernet, IPv4, UDP parsing and checksum primitives (not a complete network stack).
- [ ] Network stack, IP configuration, DNS, and routing.
- [ ] Firewall, network discovery, and diagnostics.
- [ ] File sharing, VPN, remote desktop, internet sharing, and hotspot support.
- [x] Add generation-tagged capability and rights primitives (not yet enforced by kernel objects or syscalls).
- [ ] User accounts, authentication, groups, and permission policy.
- [ ] Secure boot and hardware-backed security where supported.
- [ ] Drive encryption, credential protection, exploit mitigations, and security auditing.
- [ ] Antivirus/reputation and real-time protection architecture.

## Stage 8 — Multimedia, gaming, and developer platform
- [ ] Audio playback and recording.
- [ ] Video decode/encode and screen capture.
- [ ] GPU acceleration, graphics APIs, and shader pipeline.
- [ ] Game mode, overlay, and game recording.
- [ ] Virtualization and container isolation.
- [ ] Developer SDK, scripting interfaces, diagnostics, and debugging tools.
- [ ] Web hosting and remote administration tools.
- [ ] Cloud sync, backup, and file version history.

## Engineering rules
- Keep kernel code no_std where required by the target.
- Keep unsafe code small, documented, and isolated behind safe interfaces.
- Keep the kernel, user-space services, desktop, and compatibility layers separated.
- Do not claim a feature works until it has an implementation and a reproducible test.
- Treat package parsing, package installation, executable loading, and ABI compatibility as separate milestones.
- Run third-party build scripts and package lifecycle scripts with least privilege in a restricted environment.
- Preserve upstream attribution and comply with the upstream maintainer's reuse terms.
