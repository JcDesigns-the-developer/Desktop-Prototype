# Package manager subsystem

This crate is the first user-space package subsystem for Desktop-Prototype.

## Current capability

- Reads Debian .deb ar containers and locates the control archive.
- Reads gzip, xz, zstd, or uncompressed tar metadata archives.
- Parses Debian package identity, architecture, description, maintainer, homepage,
  dependencies, provides, conflicts, and replacements.
- Reads Arch .pkg.tar.zst and uncompressed .pkg.tar archives.
- Parses Arch .PKGINFO identity, architecture, description, packager, URL,
  dependencies, provides, conflicts, and replacements.
- Rejects malformed or incomplete package metadata with explicit errors.

## Deliberate security boundary

Inspection is not installation. This crate does not extract package payloads into
system directories, execute Debian maintainer scripts, execute PKGBUILDs, or run
commands with elevated privileges. Those features belong in a separate privileged
service with package signatures, dependency planning, filesystem transactions,
rollback, and restricted build/install sandboxes.

## Not implemented yet

- Repository index and signature verification.
- Dependency version solving and conflict planning.
- Package database and transactional install/remove/upgrade.
- AUR RPC lookup, PKGBUILD review, and isolated source builds.
- RPM, APK, Flatpak, or Linux executable compatibility.

Run tests with:

```sh
cargo test -p package-manager
```
