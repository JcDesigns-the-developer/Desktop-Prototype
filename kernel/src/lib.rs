#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

//! Desktop-Prototype kernel crate.
//!
//! Hardware-specific boot, interrupt, memory, and device code will be integrated
//! here after the Diafragma-ROS source reuse terms are confirmed.

pub mod abi {
    //! Stable kernel/userspace interface definitions.
    //!
    //! Keep this module independent from hardware drivers so user programs and
    //! kernel subsystems can share the same ABI contracts.

    /// Kernel ABI version exposed to userspace.
    pub const VERSION: (u16, u16, u16) = (0, 1, 0);
}
