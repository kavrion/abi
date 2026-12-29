//! Neutral memory protection and mapping flags for KNA-1.
//!
//! W^X is enforced by requiring explicit execute mapping of an executable
//! alias rather than mixing write and execute in the same protection value.

use crate::{KvError, KvResult, Rights};

/// Page granularity enforced by the KNA-1 VM syscalls.
pub const VM_PAGE_SIZE: u64 = 4096;
/// Maximum VmObject size accepted by `VM_CREATE` (256 MiB).
pub const MAX_VM_OBJECT_SIZE: u64 = 256 * 1024 * 1024;
/// Maximum simultaneous tracked mappings in one hub.
pub const MAX_VM_MAPPINGS: usize = 16;

/// Memory protection bits.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct VmProtection(pub u32);

impl VmProtection {
    pub const NONE: Self = Self(0);
    pub const READ: Self = Self(1 << 0);
    pub const WRITE: Self = Self(1 << 1);
    pub const EXEC: Self = Self(1 << 2);
    /// All defined protection bits.
    pub const ALL: Self = Self(0x7);

    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Reject write+execute combinations (W^X).
    pub const fn validate(self) -> Result<Self, KvError> {
        if self.0 & !Self::ALL.0 != 0 {
            return Err(KvError::InvalidArgument);
        }
        if self.0 & Self::WRITE.0 != 0 && self.0 & Self::EXEC.0 != 0 {
            return Err(KvError::InvalidArgument);
        }
        Ok(self)
    }

    /// Whether every bit of `other` is present in this protection.
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    /// Whether this protection is a subset of `parent`.
    pub const fn is_subset_of(self, parent: Self) -> bool {
        (self.0 & !parent.0) == 0
    }

    /// Protection allowed by a handle's READ/WRITE/EXEC rights.
    pub const fn from_rights(rights: Rights) -> Self {
        Self((rights.bits() as u32) & Self::ALL.0)
    }
}

impl core::ops::BitOr for VmProtection {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// Mapping flags for `VM_MAP` / `VM_CREATE`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct VmMapFlags(pub u32);

impl VmMapFlags {
    pub const NONE: Self = Self(0);
    /// Map at a fixed address.
    pub const FIXED: Self = Self(1 << 0);
    /// Share the mapping with another handle/task.
    pub const SHARED: Self = Self(1 << 1);
    /// Reserve address space without backing pages yet.
    pub const RESERVE: Self = Self(1 << 2);
    /// Add a guard page after the region.
    pub const GUARD: Self = Self(1 << 3);
    /// Lazily allocate anonymous pages.
    pub const LAZY: Self = Self(1 << 4);
    /// All defined bits.
    pub const ALL: Self = Self(0x1f);
    /// Creation flags supported by KNA-1.0 (`VM_CREATE`).
    pub const CREATE_ALLOWED: Self = Self(Self::LAZY.0);
    /// Mapping flags supported by KNA-1.0 (`VM_MAP`).
    pub const MAP_ALLOWED: Self = Self(Self::FIXED.0 | Self::LAZY.0);

    pub const fn bits(self) -> u32 {
        self.0
    }

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub const fn validate(self) -> Result<Self, KvError> {
        if self.0 & !Self::ALL.0 != 0 {
            return Err(KvError::InvalidArgument);
        }
        Ok(self)
    }
}

/// Validated `VM_MAP` request produced by the handle state machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VmMapRequest {
    /// Requested address; zero unless `FIXED` is set.
    pub address: u64,
    /// Page-aligned mapping length.
    pub length: u64,
    /// W^X-validated protection requested for the mapping.
    pub protection: VmProtection,
    /// Validated mapping flags.
    pub flags: VmMapFlags,
    /// Protection mask the backing VmObject handle may ever grant.
    pub allowed: VmProtection,
}

impl VmMapRequest {
    /// Whether the request requires placement at `address`.
    pub const fn fixed(self) -> bool {
        self.flags.0 & VmMapFlags::FIXED.0 != 0
    }
}

/// Validate a page-aligned VM range with no overflow.
pub const fn validate_vm_range(address: u64, length: u64) -> KvResult<u64> {
    if address == 0 || !address.is_multiple_of(VM_PAGE_SIZE) {
        return Err(KvError::InvalidArgument);
    }
    if length == 0 || !length.is_multiple_of(VM_PAGE_SIZE) {
        return Err(KvError::InvalidArgument);
    }
    match address.checked_add(length) {
        Some(end) => Ok(end),
        None => Err(KvError::InvalidArgument),
    }
}

#[derive(Clone, Copy)]
struct VmMapping {
    active: bool,
    owner: u64,
    start: u64,
    end: u64,
    prot: u32,
    allowed: u32,
}

const EMPTY_MAPPING: VmMapping = VmMapping {
    active: false,
    owner: 0,
    start: 0,
    end: 0,
    prot: 0,
    allowed: 0,
};

/// Bounded mapping table kept per hub; tracked ranges are exact.
#[derive(Clone, Copy)]
pub(crate) struct VmMappingTable {
    entries: [VmMapping; MAX_VM_MAPPINGS],
}

impl VmMappingTable {
    pub(crate) const fn new() -> Self {
        Self {
            entries: [EMPTY_MAPPING; MAX_VM_MAPPINGS],
        }
    }

    pub(crate) fn can_insert(&self) -> bool {
        self.entries.iter().any(|entry| !entry.active)
    }

    pub(crate) fn overlaps(&self, owner: u64, start: u64, end: u64) -> bool {
        self.entries.iter().any(|entry| {
            entry.active && entry.owner == owner && entry.start < end && start < entry.end
        })
    }

    pub(crate) fn insert(
        &mut self,
        owner: u64,
        request: VmMapRequest,
        address: u64,
    ) -> KvResult<()> {
        let end = validate_vm_range(address, request.length)?;
        let slot = self
            .entries
            .iter_mut()
            .find(|entry| !entry.active)
            .ok_or(KvError::NoMemory)?;
        *slot = VmMapping {
            active: true,
            owner,
            start: address,
            end,
            prot: request.protection.bits(),
            allowed: request.allowed.bits(),
        };
        Ok(())
    }

    fn find_index(&self, owner: u64, address: u64, length: u64) -> KvResult<usize> {
        let end = validate_vm_range(address, length)?;
        self.entries
            .iter()
            .position(|entry| {
                entry.active && entry.owner == owner && entry.start == address && entry.end == end
            })
            .ok_or(KvError::NotFound)
    }

    pub(crate) fn validate(&self, owner: u64, address: u64, length: u64) -> KvResult<()> {
        let _ = self.find_index(owner, address, length)?;
        Ok(())
    }

    pub(crate) fn validate_protect(
        &self,
        owner: u64,
        address: u64,
        length: u64,
        protection: VmProtection,
    ) -> KvResult<()> {
        let index = self.find_index(owner, address, length)?;
        let allowed = VmProtection(self.entries[index].allowed);
        if !protection.is_subset_of(allowed) {
            return Err(KvError::PermissionDenied);
        }
        Ok(())
    }

    pub(crate) fn remove(&mut self, owner: u64, address: u64, length: u64) -> KvResult<()> {
        let index = self.find_index(owner, address, length)?;
        self.entries[index] = EMPTY_MAPPING;
        Ok(())
    }

    pub(crate) fn protect(
        &mut self,
        owner: u64,
        address: u64,
        length: u64,
        protection: VmProtection,
    ) -> KvResult<()> {
        let index = self.find_index(owner, address, length)?;
        let entry = &mut self.entries[index];
        let allowed = VmProtection(entry.allowed);
        if !protection.is_subset_of(allowed) {
            return Err(KvError::PermissionDenied);
        }
        entry.prot = protection.bits();
        Ok(())
    }

    pub(crate) fn release_owner(&mut self, owner: u64) {
        for entry in &mut self.entries {
            if entry.active && entry.owner == owner {
                *entry = EMPTY_MAPPING;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Handle;
    use crate::ipc_hub::IpcHub;

    #[test]
    fn wx_is_rejected() {
        assert_eq!(
            (VmProtection::READ | VmProtection::WRITE | VmProtection::EXEC).validate(),
            Err(KvError::InvalidArgument)
        );
        assert_eq!(
            (VmProtection::READ | VmProtection::EXEC).validate(),
            Ok(VmProtection::READ | VmProtection::EXEC)
        );
        assert_eq!(VmProtection(0x80).validate(), Err(KvError::InvalidArgument));
        assert!(VmProtection::READ.contains(VmProtection::READ));
        assert!(VmProtection::READ.is_subset_of(VmProtection::READ | VmProtection::WRITE));
        assert!(!VmProtection::WRITE.is_subset_of(VmProtection::READ));
    }

    #[test]
    fn map_flags_are_closed() {
        assert_eq!(VmMapFlags::ALL.validate(), Ok(VmMapFlags::ALL));
        assert_eq!(VmMapFlags(0x100).validate(), Err(KvError::InvalidArgument));
        assert!(VmMapFlags::MAP_ALLOWED.contains(VmMapFlags::FIXED));
        assert!(!VmMapFlags::CREATE_ALLOWED.contains(VmMapFlags::FIXED));
        assert_eq!(VmMapFlags::NONE.bits(), 0);
        assert_eq!(VM_PAGE_SIZE, 4096);
        assert_eq!(MAX_VM_OBJECT_SIZE, 256 * 1024 * 1024);
    }

    #[test]
    fn vm_object_mapping_state_machine() {
        let mut hub = IpcHub::new();
        const OWNER: u64 = 3;
        assert_eq!(
            hub.create_vm(OWNER, 0, VmMapFlags::NONE),
            Err(KvError::InvalidArgument)
        );
        assert_eq!(
            hub.create_vm(OWNER, 100, VmMapFlags::NONE),
            Err(KvError::InvalidArgument)
        );
        assert_eq!(
            hub.create_vm(OWNER, VM_PAGE_SIZE, VmMapFlags::SHARED),
            Err(KvError::NotSupported)
        );
        assert_eq!(
            hub.create_vm(OWNER, VM_PAGE_SIZE, VmMapFlags(0x100)),
            Err(KvError::InvalidArgument)
        );
        let object = hub
            .create_vm(OWNER, 2 * VM_PAGE_SIZE, VmMapFlags::LAZY)
            .unwrap();
        assert_eq!(hub.info(OWNER, object).unwrap().kind, 3);
        assert_eq!(
            hub.plan_vm_map(
                OWNER,
                object,
                0,
                VM_PAGE_SIZE,
                VmProtection::READ | VmProtection::WRITE | VmProtection::EXEC,
                VmMapFlags::NONE,
            ),
            Err(KvError::InvalidArgument)
        );
        assert_eq!(
            hub.plan_vm_map(
                OWNER,
                object,
                0,
                VM_PAGE_SIZE,
                VmProtection::READ,
                VmMapFlags::SHARED,
            ),
            Err(KvError::NotSupported)
        );
        assert_eq!(
            hub.plan_vm_map(
                OWNER,
                object,
                0,
                3 * VM_PAGE_SIZE,
                VmProtection::READ,
                VmMapFlags::NONE
            ),
            Err(KvError::InvalidArgument)
        );
        assert_eq!(
            hub.plan_vm_map(
                OWNER,
                Handle::NULL,
                0,
                VM_PAGE_SIZE,
                VmProtection::READ,
                VmMapFlags::NONE
            ),
            Err(KvError::BadHandle)
        );
        let readable = hub.dup(OWNER, object, Rights::READ | Rights::MAP).unwrap();
        assert_eq!(
            hub.plan_vm_map(
                OWNER,
                readable,
                0,
                VM_PAGE_SIZE,
                VmProtection::WRITE,
                VmMapFlags::NONE
            ),
            Err(KvError::PermissionDenied)
        );
        let request = hub
            .plan_vm_map(
                OWNER,
                readable,
                0,
                VM_PAGE_SIZE,
                VmProtection::READ,
                VmMapFlags::NONE,
            )
            .unwrap();
        // Simulate a successful service mapping and commit it.
        let address = 0x1000_0000_0000;
        let mapping_handle = hub
            .commit_vm_mapping(OWNER, request, address, true)
            .unwrap()
            .expect("mapping handle");
        assert_eq!(hub.info(OWNER, mapping_handle).unwrap().kind, 4);
        assert_eq!(hub.validate_vm_unmap(OWNER, address, VM_PAGE_SIZE), Ok(()));
        assert_eq!(
            hub.validate_vm_unmap(OWNER + 1, address, VM_PAGE_SIZE),
            Err(KvError::NotFound)
        );
        assert_eq!(
            hub.validate_vm_protect(OWNER, address, VM_PAGE_SIZE, VmProtection::WRITE),
            Err(KvError::PermissionDenied)
        );
        assert_eq!(
            hub.validate_vm_protect(
                OWNER,
                address,
                VM_PAGE_SIZE,
                VmProtection::READ | VmProtection::EXEC
            ),
            Err(KvError::PermissionDenied)
        );
        hub.validate_vm_protect(OWNER, address, VM_PAGE_SIZE, VmProtection::READ)
            .unwrap();
        hub.finish_vm_protect(OWNER, address, VM_PAGE_SIZE, VmProtection::READ)
            .unwrap();
        hub.finish_vm_unmap(OWNER, address, VM_PAGE_SIZE).unwrap();
        assert_eq!(
            hub.validate_vm_unmap(OWNER, address, VM_PAGE_SIZE),
            Err(KvError::NotFound)
        );
        // A full-rights object may be remapped with WRITE later.
        let request = hub
            .plan_vm_map(
                OWNER,
                object,
                0,
                VM_PAGE_SIZE,
                VmProtection::READ,
                VmMapFlags::NONE,
            )
            .unwrap();
        let second = 0x1000_0000_2000;
        hub.commit_vm_mapping(OWNER, request, second, false)
            .unwrap();
        assert_eq!(
            hub.plan_vm_map(
                OWNER,
                object,
                second,
                VM_PAGE_SIZE,
                VmProtection::READ,
                VmMapFlags::FIXED
            ),
            Err(KvError::AlreadyExists)
        );
        hub.validate_vm_protect(OWNER, second, VM_PAGE_SIZE, VmProtection::WRITE)
            .unwrap();
        hub.finish_vm_protect(OWNER, second, VM_PAGE_SIZE, VmProtection::WRITE)
            .unwrap();
        hub.release_owner(OWNER);
        assert_eq!(
            hub.validate_vm_unmap(OWNER, second, VM_PAGE_SIZE),
            Err(KvError::NotFound)
        );
        hub.close(OWNER, mapping_handle).ok();
        hub.close(OWNER, readable).ok();
        hub.close(OWNER, object).ok();
    }
}
