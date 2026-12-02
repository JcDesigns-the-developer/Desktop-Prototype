#![no_std]
#![forbid(unsafe_code)]
//! VFS contracts and canonical path parsing. Concrete filesystems (RAMFS,
//! FAT, ext2/4, ISO9660, etc.) provide inode and mount implementations.
//! Paths are cleaned up before they wander through the filesystem. No sneaky `..` escapes, nya~

pub const MAX_PATH_BYTES: usize = 1024;
pub const MAX_COMPONENTS: usize = 64;
pub const MAX_COMPONENT_BYTES: usize = 255;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathError {
    Empty,
    TooLong,
    NotAbsolute,
    ComponentTooLong,
    TooManyComponents,
    InvalidByte,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CanonicalPath<'a> {
    source: &'a str,
    starts: [u16; MAX_COMPONENTS],
    lengths: [u8; MAX_COMPONENTS],
    count: usize,
}

impl<'a> CanonicalPath<'a> {
    pub fn parse(path: &'a str) -> Result<Self, PathError> {
        if path.is_empty() { return Err(PathError::Empty); }
        if path.len() > MAX_PATH_BYTES { return Err(PathError::TooLong); }
        if !path.starts_with('/') { return Err(PathError::NotAbsolute); }
        if !path.is_ascii() { return Err(PathError::InvalidByte); }

        let mut result = Self {
            source: path,
            starts: [0; MAX_COMPONENTS],
            lengths: [0; MAX_COMPONENTS],
            count: 0,
        };
        let mut cursor = 0;
        for component in path.split('/') {
            if component.is_empty() || component == "." { continue; }
            if component == ".." {
                if result.count > 0 { result.count -= 1; }
                continue;
            }
            if component.len() > MAX_COMPONENT_BYTES { return Err(PathError::ComponentTooLong); }
            if result.count == MAX_COMPONENTS { return Err(PathError::TooManyComponents); }
            let start = path[cursor..].find(component).map(|v| cursor + v).ok_or(PathError::InvalidByte)?;
            result.starts[result.count] = start as u16;
            result.lengths[result.count] = component.len() as u8;
            result.count += 1;
            cursor = start + component.len();
        }
        Ok(result)
    }

    pub fn component_count(&self) -> usize { self.count }

    pub fn component(&self, index: usize) -> Option<&'a str> {
        if index >= self.count { return None; }
        let start = self.starts[index] as usize;
        let end = start + self.lengths[index] as usize;
        Some(&self.source[start..end])
    }

    pub fn is_root(&self) -> bool { self.count == 0 }

    pub fn parent_component_count(&self) -> usize {
        self.count.saturating_sub(1)
    }
}

pub trait FileSystem {
    type Error;
    type Node;

    fn root(&self) -> Result<Self::Node, Self::Error>;
    fn lookup(&self, directory: &Self::Node, name: &str) -> Result<Self::Node, Self::Error>;
}

pub trait BlockDevice {
    type Error;

    fn block_size(&self) -> u32;
    fn block_count(&self) -> u64;
    fn read_blocks(&mut self, lba: u64, blocks: &mut [u8]) -> Result<(), Self::Error>;
    fn write_blocks(&mut self, lba: u64, blocks: &[u8]) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_parser_normalizes_dot_segments() {
        let path = CanonicalPath::parse("/usr/./bin/../lib").unwrap();
        assert_eq!(path.component_count(), 2);
        assert_eq!(path.component(0), Some("usr"));
        assert_eq!(path.component(1), Some("lib"));
    }

    #[test]
    fn path_parser_clamps_parent_at_root() {
        let path = CanonicalPath::parse("/../../etc").unwrap();
        assert_eq!(path.component_count(), 1);
        assert_eq!(path.component(0), Some("etc"));
    }

    #[test]
    fn path_parser_rejects_relative_paths() {
        assert_eq!(CanonicalPath::parse("usr/bin").unwrap_err(), PathError::NotAbsolute);
    }
}
