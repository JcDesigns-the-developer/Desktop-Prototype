//! Package format inspection for Desktop-Prototype.
//!
//! Metadata inspection only: no maintainer scripts, PKGBUILDs, payload extraction,
//! or package installation occurs in this crate.
//! Package metadata gets inspected gently; no surprise installs or privileged scripts, pinky promise. :3
#![forbid(unsafe_code)]

use std::fs;
use std::io::{self, Cursor, Read};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageFormat { Debian, ArchLinux }

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PackageMetadata {
    pub format: Option<PackageFormat>,
    pub name: Option<String>,
    pub version: Option<String>,
    pub architecture: Option<String>,
    pub description: Option<String>,
    pub maintainer: Option<String>,
    pub url: Option<String>,
    pub dependencies: Vec<String>,
    pub provides: Vec<String>,
    pub conflicts: Vec<String>,
    pub replaces: Vec<String>,
}

#[derive(Debug)]
pub enum PackageError {
    Io(io::Error),
    UnsupportedFormat,
    InvalidArchive(&'static str),
    MissingMetadata(&'static str),
    InvalidMetadata(String),
}

impl std::fmt::Display for PackageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "I/O error: {error}"),
            Self::UnsupportedFormat => write!(f, "unsupported package format"),
            Self::InvalidArchive(message) => write!(f, "invalid package archive: {message}"),
            Self::MissingMetadata(field) => write!(f, "package is missing required metadata: {field}"),
            Self::InvalidMetadata(message) => write!(f, "invalid package metadata: {message}"),
        }
    }
}
impl std::error::Error for PackageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self { Self::Io(error) => Some(error), _ => None }
    }
}
impl From<io::Error> for PackageError {
    fn from(value: io::Error) -> Self { Self::Io(value) }
}

/// Inspect a Debian .deb or Arch .pkg.tar.zst file without installing it.
pub fn inspect_package(path: impl AsRef<Path>) -> Result<PackageMetadata, PackageError> {
    let path = path.as_ref();
    let bytes = fs::read(path)?;
    inspect_bytes(path.file_name().and_then(|n| n.to_str()).unwrap_or(""), &bytes)
}

/// Inspect package bytes. The filename is used only as a format hint.
pub fn inspect_bytes(filename: &str, bytes: &[u8]) -> Result<PackageMetadata, PackageError> {
    if bytes.starts_with(b"!<arch>\n") { inspect_debian(bytes) }
    else if filename.ends_with(".pkg.tar.zst") || filename.ends_with(".pkg.tar") { inspect_arch(bytes) }
    else { Err(PackageError::UnsupportedFormat) }
}

fn inspect_debian(bytes: &[u8]) -> Result<PackageMetadata, PackageError> {
    let members = parse_ar(bytes)?;
    let control = members.iter().find(|(name, _)| name.starts_with("control.tar"))
        .ok_or(PackageError::MissingMetadata("control.tar archive"))?;
    let control_text = read_tar_member(&control.1, "control")?;
    let mut metadata = parse_debian_control(&control_text)?;
    metadata.format = Some(PackageFormat::Debian);
    require_identity(&metadata)?;
    Ok(metadata)
}

fn inspect_arch(bytes: &[u8]) -> Result<PackageMetadata, PackageError> {
    let decoder: Box<dyn Read + '_> = if bytes.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) {
        Box::new(zstd::stream::read::Decoder::new(Cursor::new(bytes))?)
    } else { Box::new(Cursor::new(bytes)) };
    let mut archive = tar::Archive::new(decoder);
    let mut pkginfo = String::new();
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.to_string_lossy().into_owned();
        if path == ".PKGINFO" || path.ends_with("/.PKGINFO") {
            entry.read_to_string(&mut pkginfo)?;
            break;
        }
    }
    if pkginfo.is_empty() { return Err(PackageError::MissingMetadata(".PKGINFO")); }
    let mut metadata = parse_arch_pkginfo(&pkginfo)?;
    metadata.format = Some(PackageFormat::ArchLinux);
    require_identity(&metadata)?;
    Ok(metadata)
}

fn parse_ar(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, PackageError> {
    if !bytes.starts_with(b"!<arch>\n") { return Err(PackageError::InvalidArchive("missing ar magic")); }
    let mut offset = 8usize;
    let mut members = Vec::new();
    let mut long_names: Option<Vec<u8>> = None;
    while offset < bytes.len() {
        if bytes.len() - offset < 60 { return Err(PackageError::InvalidArchive("truncated ar header")); }
        let header = &bytes[offset..offset + 60];
        if header[58..60] != [96, 10] { return Err(PackageError::InvalidArchive("invalid ar header trailer")); }
        let raw_name = std::str::from_utf8(&header[..16])
            .map_err(|_| PackageError::InvalidArchive("non-UTF-8 ar member name"))?.trim();
        let size_text = std::str::from_utf8(&header[48..58])
            .map_err(|_| PackageError::InvalidArchive("invalid ar member size"))?.trim();
        let size = size_text.parse::<usize>()
            .map_err(|_| PackageError::InvalidArchive("invalid ar member size"))?;
        let data_start = offset + 60;
        let data_end = data_start.checked_add(size)
            .ok_or(PackageError::InvalidArchive("ar member size overflow"))?;
        if data_end > bytes.len() { return Err(PackageError::InvalidArchive("truncated ar member")); }
        let mut name = raw_name.trim_end_matches('/');
        let mut data = &bytes[data_start..data_end];
        if raw_name == "//" { long_names = Some(data.to_vec()); }
        else if let Some(index_text) = raw_name.strip_prefix('/') {
            if !index_text.is_empty() {
                let index = index_text.parse::<usize>()
                    .map_err(|_| PackageError::InvalidArchive("invalid GNU long-name reference"))?;
                let table = long_names.as_ref().ok_or(PackageError::InvalidArchive("missing GNU long-name table"))?;
                if index >= table.len() { return Err(PackageError::InvalidArchive("GNU long-name offset out of range")); }
                let tail = &table[index..];
                let end = tail.windows(2).position(|w| w == b"/\n").unwrap_or(tail.len());
                name = std::str::from_utf8(&tail[..end])
                    .map_err(|_| PackageError::InvalidArchive("non-UTF-8 GNU long name"))?;
            }
        } else if let Some(length) = raw_name.strip_prefix("#1/") {
            let name_len = length.parse::<usize>()
                .map_err(|_| PackageError::InvalidArchive("invalid BSD extended name"))?;
            if name_len > data.len() { return Err(PackageError::InvalidArchive("truncated BSD extended name")); }
            name = std::str::from_utf8(&data[..name_len])
                .map_err(|_| PackageError::InvalidArchive("non-UTF-8 BSD extended name"))?;
            data = &data[name_len..];
        }
        if raw_name != "/" && raw_name != "//" { members.push((name.to_string(), data.to_vec())); }
        offset = data_end + (size % 2);
    }
    Ok(members)
}

fn read_tar_member(archive_bytes: &[u8], wanted: &str) -> Result<String, PackageError> {
    let reader: Box<dyn Read + '_> = if archive_bytes.starts_with(&[0x1f, 0x8b]) {
        Box::new(flate2::read::GzDecoder::new(Cursor::new(archive_bytes)))
    } else if archive_bytes.starts_with(&[0xfd, b'7', b'z', b'X', b'Z', 0x00]) {
        Box::new(xz2::read::XzDecoder::new(Cursor::new(archive_bytes)))
    } else if archive_bytes.starts_with(&[0x28, 0xb5, 0x2f, 0xfd]) {
        Box::new(zstd::stream::read::Decoder::new(Cursor::new(archive_bytes))?)
    } else { Box::new(Cursor::new(archive_bytes)) };
    let mut archive = tar::Archive::new(reader);
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.to_string_lossy().into_owned();
        if path == wanted || path.ends_with(&format!("/{wanted}")) {
            let mut contents = String::new();
            entry.read_to_string(&mut contents)?;
            return Ok(contents);
        }
    }
    Err(PackageError::MissingMetadata("control file"))
}

fn parse_debian_control(input: &str) -> Result<PackageMetadata, PackageError> {
    let mut metadata = PackageMetadata::default();
    let mut current_key = String::new();
    for line in input.lines() {
        if line.is_empty() { break; }
        if line.starts_with(' ') || line.starts_with('\t') {
            if current_key == "description" {
                let continuation = line.trim_start();
                let part = if continuation == "." { "" } else { continuation };
                if let Some(description) = metadata.description.as_mut() {
                    description.push('\n');
                    description.push_str(part);
                }
            }
            continue;
        }
        let (key, value) = line.split_once(':')
            .ok_or_else(|| PackageError::InvalidMetadata(format!("malformed control line: {line}")))?;
        current_key = key.trim().to_ascii_lowercase();
        let value = value.trim().to_string();
        match current_key.as_str() {
            "package" => metadata.name = Some(value),
            "version" => metadata.version = Some(value),
            "architecture" => metadata.architecture = Some(value),
            "description" => metadata.description = Some(value),
            "maintainer" => metadata.maintainer = Some(value),
            "homepage" => metadata.url = Some(value),
            "depends" => metadata.dependencies = split_dependencies(&value),
            "provides" => metadata.provides = split_dependencies(&value),
            "conflicts" => metadata.conflicts = split_dependencies(&value),
            "replaces" => metadata.replaces = split_dependencies(&value),
            _ => {}
        }
    }
    Ok(metadata)
}

fn parse_arch_pkginfo(input: &str) -> Result<PackageMetadata, PackageError> {
    let mut metadata = PackageMetadata::default();
    for line in input.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') { continue; }
        let (key, value) = line.split_once('=')
            .ok_or_else(|| PackageError::InvalidMetadata(format!("malformed .PKGINFO line: {line}")))?;
        let value = value.trim().to_string();
        match key.trim() {
            "pkgname" => metadata.name = Some(value),
            "pkgver" => metadata.version = Some(value),
            "arch" => metadata.architecture = Some(value),
            "pkgdesc" => metadata.description = Some(value),
            "packager" => metadata.maintainer = Some(value),
            "url" => metadata.url = Some(value),
            "depend" => metadata.dependencies.push(value),
            "provides" => metadata.provides.push(value),
            "conflict" => metadata.conflicts.push(value),
            "replaces" => metadata.replaces.push(value),
            _ => {}
        }
    }
    Ok(metadata)
}

fn split_dependencies(value: &str) -> Vec<String> {
    value.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect()
}
fn require_identity(metadata: &PackageMetadata) -> Result<(), PackageError> {
    if metadata.name.as_deref().unwrap_or("").is_empty() { return Err(PackageError::MissingMetadata("package name")); }
    if metadata.version.as_deref().unwrap_or("").is_empty() { return Err(PackageError::MissingMetadata("package version")); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_debian_control_fields() {
        let control = "Package: demo\nVersion: 1.2-3\nArchitecture: amd64\nMaintainer: Dev <dev@example.test>\nDepends: libc6 (>= 2.3), libssl3\nDescription: Demo package\n long description\n .\n more text\n";
        let metadata = parse_debian_control(control).unwrap();
        assert_eq!(metadata.name.as_deref(), Some("demo"));
        assert_eq!(metadata.version.as_deref(), Some("1.2-3"));
        assert_eq!(metadata.architecture.as_deref(), Some("amd64"));
        assert_eq!(metadata.dependencies, vec!["libc6 (>= 2.3)", "libssl3"]);
        assert_eq!(metadata.description.as_deref(), Some("Demo package\nlong description\n\nmore text"));
    }
    #[test]
    fn parses_arch_pkginfo_fields() {
        let pkginfo = "pkgname = demo\npkgver = 2.0-1\narch = x86_64\npkgdesc = Example\ndepend = glibc\ndepend = openssl\n";
        let metadata = parse_arch_pkginfo(pkginfo).unwrap();
        assert_eq!(metadata.name.as_deref(), Some("demo"));
        assert_eq!(metadata.version.as_deref(), Some("2.0-1"));
        assert_eq!(metadata.dependencies, vec!["glibc", "openssl"]);
    }
    #[test]
    fn rejects_unknown_input() {
        assert!(matches!(inspect_bytes("demo.bin", b"not a package"), Err(PackageError::UnsupportedFormat)));
    }
    #[test]
    fn rejects_truncated_ar_archive() {
        assert!(matches!(parse_ar(b"!<arch>\nshort"), Err(PackageError::InvalidArchive(_))));
    }
}
