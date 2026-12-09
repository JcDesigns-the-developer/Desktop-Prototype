# Desktop-Prototype development roadmap

This is a planining guide, not permission to implement every subsystem at once. The agent must inspect the current code and select one small task per cycle.

## Phase 0 — Understand and stabilize the existing base

- [ ] Map the workspace, boot path, kernel entry, memory setup and existing subsystem boundaries.
- [ ] Document the current architecture and verified build/test commands.
- [ ] Audit unsafe Rust and document invariants around critical kernel structures.
- [ ] Add focused host tests for existing no_std libraries where practical.
- [ ] Keep the kernel build and xtask tooling reproducible.

## Phase 1 — Linux system foundation

The intended product is Linux-based. Use the Linux kernel and its driver ecosystem rather than writing a replacement kernel.

- [ ] Define the target distribution/base and supported hardware profile.
- [ ] Define the init/service strategy and system configuration model.
- [ ] Establish a Rust-first system service architecture.
- [ ] Define system IPC and service discovery interfaces.
- [ ] Define package, update, recovery and installation strategy.

## Phase 2 — Rust desktop platform

- [ ] Evaluate Smithay and other maintained Rust Wayland ecosystem components.
- [ ] Write a compositor architecture document before implementation.
- [ ] Define output, seat, input, surface, workspace and window lifecycle models.
- [ ] Build a minimal compositor that can start a test client.
- [ ] Add keyboard, pointer, touch and multi-monitor support incrementally.
- [ ] Add rendering, frame scheduling, damage tracking and hardware acceleration.
- [ ] Add session, lock-screen and accessibility integration.

## Phase 3 — Desktop shell

- [ ] Panel/taskbar and clock.
- [ ] Application launcher and search.
- [ ] Window overview and workspace controls.
- [ ] Notifications and quick settings.
- [ ] Settings application.
- [ ] Wallpaper and appearance controls.
- [ ] Clipboard and screenshot utilities.

## Phase 4 — Native applications

- [ ] Terminal.
- [ ] File manager.
- [ ] System monitor and process manager.
- [ ] Text editor.
- [ ] Network manager UI.
- [ ] Audio and display settings.
- [ ] Software center and package updater.

## Phase 5 — Distribution quality

- [ ] Bootable installer image.
- [ ] First-boot setup.
- [ ] Signed update and rollback strategy.
- [ ] Hardware compatibility matrix.
- [ ] Automated VM smoke tests.
- [ ] Documentation, release process and recovery tools.

## Current priority

Start with Phase 0. Do not begin a broad compositor or desktop rewrite until the existing repository has been mapped and its current build checks are understood.
