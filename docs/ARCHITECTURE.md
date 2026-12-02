# System architecture

Desktop-Prototype is a Rust-first operating-system project built on the Diafragma-ROS boot/kernel foundation. The goal is a maintainable general-purpose system, not a monolithic demo kernel. Subsystems are being separated into libraries so their contracts can be tested on a host before hardware integration.

## Workspace layout

| Path | Responsibility | Current scope |
|---|---|---|
| `kernel/` | Freestanding x86_64 kernel and early desktop prototype | Limine boot, framebuffer, serial, GDT/IDT, paging probe, physical frame bitmap, PS/2 keyboard, RAM filesystem, prototype desktop |
| `crates/kernel-abi/` | Kernel/userspace ABI types | Versioned scalar types, syscall numbers/frame, status codes, time structure |
| `crates/device-model/` | Device identity and registry | Device classes, descriptors, fixed-capacity registry |
| `crates/vfs-core/` | Filesystem contracts | Canonical absolute paths, filesystem and block-device traits |
| `crates/task-core/` | Task state and queue primitives | Validated task transitions, fixed-capacity FIFO run queue |
| `crates/security-core/` | Authorization primitives | Rights bitsets, generation-tagged capability handles, revocation |
| `crates/net-core/` | Network wire-format primitives | Ethernet, IPv4, UDP parsing and Internet checksum |
| `packages/package-manager/` | Package formats | Debian and Arch metadata inspection; not yet an installer or dependency solver |
| `xtask/` | Developer build tooling | Kernel build and ISO workflow |

## Layering rules

1. **Boot and architecture:** architecture-specific code owns CPU setup, interrupt entry, context switching, paging, timers, and low-level I/O.
2. **Kernel core:** memory management, scheduling, synchronization, handles, process lifecycle, and syscall validation.
3. **Device model:** bus discovery produces device descriptors; drivers bind to matching IDs and expose typed interfaces.
4. **Storage and VFS:** block devices sit below partition parsers and filesystem implementations. VFS paths and handles sit above concrete filesystems.
5. **Networking:** NIC drivers feed link-layer frames into protocol parsing. Protocol code must validate lengths before accessing payloads.
6. **Security:** every user-controlled pointer, handle, path, packet, archive, and package script is untrusted. Authorization is checked at the operation boundary.
7. **User space:** init/service management, shell, desktop shell, and applications run outside the kernel when process isolation is available.

## Engineering requirements

- Keep hardware access out of portable subsystem crates.
- Prefer `no_std`, allocation-free contracts for code shared with the kernel.
- Keep host-testable parsing, policy, and state machines in independent crates.
- Avoid global mutable state in new code; use explicit ownership and synchronization once kernel primitives exist.
- Treat every archive and network packet as hostile input. Enforce size limits, checked arithmetic, path normalization, and no-follow extraction.
- Never execute Debian maintainer scripts or AUR PKGBUILDs as privileged installation steps. Build recipes require an isolated, resource-limited build environment.
- Package-format support and executable compatibility are separate projects. Linux binaries require an ELF loader, dynamic linker/runtime strategy, process model, syscall ABI, signals, and filesystem/device semantics.
- Do not mark a subsystem complete until it has tests, error handling, integration, and boot/runtime validation on supported hardware or an emulator.

## Current limitations

The new library crates are foundations, not claims of complete subsystem support. The VFS traits do not yet mount a disk filesystem. The task queue does not perform CPU context switches. The capability table is not yet wired into syscalls or process isolation. The network crate parses selected packet formats but does not implement routing, TCP, DHCP, DNS, sockets, or a NIC driver. The device registry does not enumerate PCI/USB buses. The package manager inspects metadata but does not install packages, resolve dependencies, verify repository signatures, or run builds.

## Compatibility target

The project aims for a modular, reproducible, documented system with a package ecosystem. It will not claim full Linux compatibility until the userspace ABI and runtime behavior are implemented and tested against real applications. A compatibility matrix should identify supported architecture, ABI, package format, and tested applications rather than advertising blanket compatibility.
