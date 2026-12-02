#![no_std]
#![forbid(unsafe_code)]
//! Device model contracts. Bus discovery and hardware drivers implement these
//! interfaces; this crate deliberately performs no port I/O or MMIO itself.
//! Devices get neat little identity cards here; discovery and drivers do the heavy lifting, hehe. ♡

pub const MAX_DEVICES: usize = 128;
pub const MAX_NAME: usize = 48;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum DeviceClass {
    System = 0,
    Storage = 1,
    Network = 2,
    Display = 3,
    Input = 4,
    Audio = 5,
    Usb = 6,
    Serial = 7,
    Sensor = 8,
    Other = 255,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeviceId {
    pub bus: u16,
    pub vendor: u16,
    pub product: u16,
    pub function: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeviceDescriptor {
    pub id: DeviceId,
    pub class: DeviceClass,
    pub name: [u8; MAX_NAME],
    pub name_len: u8,
    pub enabled: bool,
}

impl DeviceDescriptor {
    pub const EMPTY: Self = Self {
        id: DeviceId { bus: 0, vendor: 0, product: 0, function: 0 },
        class: DeviceClass::Other,
        name: [0; MAX_NAME],
        name_len: 0,
        enabled: false,
    };

    pub fn new(id: DeviceId, class: DeviceClass, name: &str) -> Option<Self> {
        if name.is_empty() || name.len() > MAX_NAME || !name.is_ascii() {
            return None;
        }
        let mut descriptor = Self { id, class, name: [0; MAX_NAME], name_len: name.len() as u8, enabled: true };
        descriptor.name[..name.len()].copy_from_slice(name.as_bytes());
        Some(descriptor)
    }

    pub fn name(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len as usize]).unwrap_or("")
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegistryError {
    Full,
    Duplicate,
    InvalidDescriptor,
}

pub struct DeviceRegistry {
    entries: [DeviceDescriptor; MAX_DEVICES],
    len: usize,
}

impl DeviceRegistry {
    pub const fn new() -> Self {
        Self { entries: [DeviceDescriptor::EMPTY; MAX_DEVICES], len: 0 }
    }

    pub fn register(&mut self, descriptor: DeviceDescriptor) -> Result<usize, RegistryError> {
        if descriptor.name_len == 0 || descriptor.name_len as usize > MAX_NAME {
            return Err(RegistryError::InvalidDescriptor);
        }
        if self.entries[..self.len].iter().any(|entry| entry.id == descriptor.id) {
            return Err(RegistryError::Duplicate);
        }
        if self.len == MAX_DEVICES {
            return Err(RegistryError::Full);
        }
        let index = self.len;
        self.entries[index] = descriptor;
        self.len += 1;
        Ok(index)
    }

    pub fn get(&self, index: usize) -> Option<&DeviceDescriptor> {
        self.entries.get(index).filter(|_| index < self.len)
    }

    pub fn find(&self, id: DeviceId) -> Option<&DeviceDescriptor> {
        self.entries[..self.len].iter().find(|entry| entry.id == id)
    }

    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
}

impl Default for DeviceRegistry {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn descriptor(product: u16) -> DeviceDescriptor {
        DeviceDescriptor::new(
            DeviceId { bus: 0, vendor: 0x1234, product, function: 0 },
            DeviceClass::Storage,
            "test-device",
        ).unwrap()
    }

    #[test]
    fn registry_registers_and_finds_devices() {
        let mut registry = DeviceRegistry::new();
        let item = descriptor(1);
        assert_eq!(registry.register(item), Ok(0));
        assert_eq!(registry.find(item.id).unwrap().name(), "test-device");
    }

    #[test]
    fn registry_rejects_duplicate_ids() {
        let mut registry = DeviceRegistry::new();
        let item = descriptor(1);
        registry.register(item).unwrap();
        assert_eq!(registry.register(item), Err(RegistryError::Duplicate));
    }

    #[test]
    fn descriptor_rejects_non_ascii_and_long_names() {
        assert!(DeviceDescriptor::new(descriptor(1).id, DeviceClass::Other, "é").is_none());
        assert!(DeviceDescriptor::new(descriptor(1).id, DeviceClass::Other, &"x".repeat(49)).is_none());
    }
}
