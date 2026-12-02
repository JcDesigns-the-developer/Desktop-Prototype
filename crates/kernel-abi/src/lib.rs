#![no_std]
#![forbid(unsafe_code)]
//! Stable boundary types shared by kernel services and userspace.
//! Keep this crate allocation-free and independent of hardware implementation.

pub const ABI_MAJOR: u16 = 1;
pub const ABI_MINOR: u16 = 0;
pub const ABI_PATCH: u16 = 0;
pub const ABI_VERSION: (u16, u16, u16) = (ABI_MAJOR, ABI_MINOR, ABI_PATCH);

pub type ProcessId = u64;
pub type ThreadId = u64;
pub type Handle = u64;
pub type UserAddress = u64;
pub type KernelStatus = i64;

pub const STATUS_OK: KernelStatus = 0;
pub const STATUS_INVALID_ARGUMENT: KernelStatus = -1;
pub const STATUS_NOT_FOUND: KernelStatus = -2;
pub const STATUS_PERMISSION_DENIED: KernelStatus = -3;
pub const STATUS_OUT_OF_MEMORY: KernelStatus = -4;
pub const STATUS_NOT_SUPPORTED: KernelStatus = -5;
pub const STATUS_WOULD_BLOCK: KernelStatus = -6;
pub const STATUS_IO_ERROR: KernelStatus = -7;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum SyscallNumber {
    Exit = 0,
    Write = 1,
    Read = 2,
    Open = 3,
    Close = 4,
    Seek = 5,
    Spawn = 6,
    Yield = 7,
    Sleep = 8,
    GetTime = 9,
    GetProcessId = 10,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct SyscallFrame {
    pub number: u64,
    pub args: [u64; 6],
}

impl SyscallFrame {
    pub const fn new(number: SyscallNumber, args: [u64; 6]) -> Self {
        Self { number: number as u64, args }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Timespec {
    pub seconds: i64,
    pub nanoseconds: u32,
}

impl Timespec {
    pub const fn is_valid(self) -> bool {
        self.nanoseconds < 1_000_000_000
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syscall_frame_has_stable_arguments() {
        let frame = SyscallFrame::new(SyscallNumber::Write, [1, 2, 3, 4, 5, 6]);
        assert_eq!(frame.number, 1);
        assert_eq!(frame.args[5], 6);
    }

    #[test]
    fn timespec_rejects_invalid_nanoseconds() {
        assert!(Timespec { seconds: 1, nanoseconds: 999_999_999 }.is_valid());
        assert!(!Timespec { seconds: 1, nanoseconds: 1_000_000_000 }.is_valid());
    }
}
