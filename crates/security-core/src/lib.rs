#![no_std]
#![forbid(unsafe_code)]
//! Capability-based authorization primitives. These types do not replace
//! address-space isolation, syscall validation, or a kernel security policy.
//! Tiny permission tokens, big responsibility. Always check the object AND the requested rights, nya~

pub const MAX_CAPABILITIES: usize = 128;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rights(u32);

impl Rights {
    pub const NONE: Self = Self(0);
    pub const READ: Self = Self(1 << 0);
    pub const WRITE: Self = Self(1 << 1);
    pub const EXECUTE: Self = Self(1 << 2);
    pub const ENUMERATE: Self = Self(1 << 3);
    pub const ADMIN: Self = Self(1 << 4);
    pub const DEVICE_CONTROL: Self = Self(1 << 5);

    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn contains(self, requested: Self) -> bool {
        (self.0 & requested.0) == requested.0
    }
    pub const fn union(self, other: Self) -> Self { Self(self.0 | other.0) }
    pub const fn intersection(self, other: Self) -> Self { Self(self.0 & other.0) }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CapabilityHandle(u64);

impl CapabilityHandle {
    pub const fn raw(self) -> u64 { self.0 }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Capability {
    pub object: u64,
    pub rights: Rights,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CapabilityError {
    Full,
    InvalidHandle,
    PermissionDenied,
}

#[derive(Clone, Copy)]
struct Slot {
    generation: u32,
    occupied: bool,
    capability: Capability,
}

impl Slot {
    const EMPTY: Self = Self {
        generation: 1,
        occupied: false,
        capability: Capability { object: 0, rights: Rights::NONE },
    };
}

pub struct CapabilityTable {
    slots: [Slot; MAX_CAPABILITIES],
}

impl CapabilityTable {
    pub const fn new() -> Self { Self { slots: [Slot::EMPTY; MAX_CAPABILITIES] } }

    pub fn insert(&mut self, capability: Capability) -> Result<CapabilityHandle, CapabilityError> {
        for (index, slot) in self.slots.iter_mut().enumerate() {
            if !slot.occupied {
                slot.occupied = true;
                slot.capability = capability;
                let raw = ((slot.generation as u64) << 32) | index as u64;
                return Ok(CapabilityHandle(raw));
            }
        }
        Err(CapabilityError::Full)
    }

    pub fn get(&self, handle: CapabilityHandle) -> Result<Capability, CapabilityError> {
        let (index, generation) = decode(handle);
        let slot = self.slots.get(index).ok_or(CapabilityError::InvalidHandle)?;
        if !slot.occupied || slot.generation != generation {
            return Err(CapabilityError::InvalidHandle);
        }
        Ok(slot.capability)
    }

    pub fn authorize(
        &self,
        handle: CapabilityHandle,
        object: u64,
        requested: Rights,
    ) -> Result<(), CapabilityError> {
        let capability = self.get(handle)?;
        if capability.object != object || !capability.rights.contains(requested) {
            return Err(CapabilityError::PermissionDenied);
        }
        Ok(())
    }

    pub fn revoke(&mut self, handle: CapabilityHandle) -> Result<(), CapabilityError> {
        let (index, generation) = decode(handle);
        let slot = self.slots.get_mut(index).ok_or(CapabilityError::InvalidHandle)?;
        if !slot.occupied || slot.generation != generation {
            return Err(CapabilityError::InvalidHandle);
        }
        slot.occupied = false;
        slot.capability = Slot::EMPTY.capability;
        slot.generation = slot.generation.wrapping_add(1).max(1);
        Ok(())
    }
}

impl Default for CapabilityTable {
    fn default() -> Self { Self::new() }
}

fn decode(handle: CapabilityHandle) -> (usize, u32) {
    (handle.0 as u32 as usize, (handle.0 >> 32) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rights_require_every_requested_bit() {
        let granted = Rights::READ.union(Rights::WRITE);
        assert!(granted.contains(Rights::READ));
        assert!(!granted.contains(Rights::EXECUTE));
        assert!(granted.contains(Rights::READ.union(Rights::WRITE)));
    }

    #[test]
    fn capability_checks_object_and_rights() {
        let mut table = CapabilityTable::new();
        let handle = table.insert(Capability { object: 42, rights: Rights::READ }).unwrap();
        assert_eq!(table.authorize(handle, 42, Rights::READ), Ok(()));
        assert_eq!(table.authorize(handle, 42, Rights::WRITE), Err(CapabilityError::PermissionDenied));
        assert_eq!(table.authorize(handle, 99, Rights::READ), Err(CapabilityError::PermissionDenied));
    }

    #[test]
    fn revocation_invalidates_stale_handles() {
        let mut table = CapabilityTable::new();
        let old = table.insert(Capability { object: 1, rights: Rights::READ }).unwrap();
        table.revoke(old).unwrap();
        assert_eq!(table.get(old), Err(CapabilityError::InvalidHandle));
        let new = table.insert(Capability { object: 2, rights: Rights::WRITE }).unwrap();
        assert_ne!(old, new);
    }
}
