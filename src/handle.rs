//! Opaque handles, rights and object kinds.
//!
//! Every resource in the native ABI is reached through a 64-bit opaque handle
//! packed as `generation << 32 | index`. Handles are scoped to a process
//! handle table; there are no ambient IDs and no global file descriptor
//! namespace. Authority is the intersection of the object type, the handle's
//! rights and the caller's capabilities.

/// Number of low bits carrying the table slot index.
pub const INDEX_BITS: u32 = 32;
/// Mask of the low index bits.
pub const INDEX_MASK: u64 = (1u64 << INDEX_BITS) - 1;

/// Opaque 64-bit handle: 32-bit slot index plus 32-bit generation.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Handle(pub u64);

impl Handle {
    /// Null handle; never valid and reserved for "no handle" arguments.
    pub const NULL: Self = Self(0);

    /// Build a handle from a slot index and generation.
    pub const fn new(index: u32, generation: u32) -> Self {
        Self(((generation as u64) << INDEX_BITS) | index as u64)
    }

    /// Raw 64-bit representation.
    pub const fn raw(self) -> u64 {
        self.0
    }

    /// Decode an opaque handle value.
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// Slot index inside the process handle table.
    pub const fn index(self) -> u32 {
        (self.0 & INDEX_MASK) as u32
    }

    /// Generation that must match the slot generation.
    pub const fn generation(self) -> u32 {
        (self.0 >> INDEX_BITS) as u32
    }

    /// Whether this is the reserved null handle.
    pub const fn is_null(self) -> bool {
        self.0 == 0
    }
}

/// Explicit rights carried by a handle.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rights(pub u64);

impl Rights {
    pub const NONE: Self = Self(0);
    /// Read bytes or metadata.
    pub const READ: Self = Self(1 << 0);
    /// Write or mutate state.
    pub const WRITE: Self = Self(1 << 1);
    /// Execute mapped bytes.
    pub const EXEC: Self = Self(1 << 2);
    /// Map the object into an address space.
    pub const MAP: Self = Self(1 << 3);
    /// Send a signal/notification to the object.
    pub const SIGNAL: Self = Self(1 << 4);
    /// Wait for state transitions or completion.
    pub const WAIT: Self = Self(1 << 5);
    /// Issue typed device/object operations.
    pub const IOCTL: Self = Self(1 << 6);
    /// Administrative control (create/revoke/configure).
    pub const ADMIN: Self = Self(1 << 7);
    /// Transfer or duplicate the handle to another task.
    pub const TRANSFER: Self = Self(1 << 8);
    /// All defined rights.
    pub const ALL: Self = Self(0x1ff);

    pub const fn bits(self) -> u64 {
        self.0
    }

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    /// Attenuate rights to the subset present in `parent`.
    pub const fn attenuate(parent: Self, requested: Self) -> Self {
        Self(parent.0 & requested.0 & Self::ALL.0)
    }

    /// Whether this right set is a subset of `parent`.
    pub const fn is_subset_of(self, parent: Self) -> bool {
        (self.0 & !parent.0) == 0
    }
}

impl core::ops::BitOr for Rights {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl core::ops::BitOrAssign for Rights {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl core::ops::BitAnd for Rights {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}

/// Copy-out description returned by `HANDLE_INFO`.
///
/// `kind` is the `ObjectKind` discriminant of the referenced object and
/// `rights` is the effective rights set carried by the queried handle.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HandleInfo {
    pub handle: Handle,
    pub kind: u16,
    pub reserved: u16,
    pub rights: Rights,
}

impl HandleInfo {
    /// Build a description for `handle`.
    pub const fn new(handle: Handle, kind: ObjectKind, rights: Rights) -> Self {
        Self {
            handle,
            kind: kind as u16,
            reserved: 0,
            rights,
        }
    }
}

/// Kind of object referenced by a handle.
#[repr(u16)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ObjectKind {
    Task = 1,
    Thread = 2,
    VmObject = 3,
    Mapping = 4,
    File = 5,
    Directory = 6,
    Socket = 7,
    Channel = 8,
    EventQueue = 9,
    Timer = 10,
    Device = 11,
    Namespace = 12,
    Mount = 13,
    Endpoint = 14,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handle_packs_index_and_generation() {
        let handle = Handle::new(0x1234_5678, 0x9abc_def0);
        assert_eq!(handle.index(), 0x1234_5678);
        assert_eq!(handle.generation(), 0x9abc_def0);
        assert_eq!(handle.raw(), 0x9abc_def0_1234_5678);
        assert_eq!(Handle::from_raw(handle.raw()), handle);
        assert!(!handle.is_null());
        assert!(Handle::NULL.is_null());
        assert_eq!(Handle::NULL.index(), 0);
        assert_eq!(Handle::NULL.generation(), 0);
    }

    #[test]
    fn rights_only_attenuate() {
        let parent = Rights::READ | Rights::WRITE | Rights::MAP;
        let child = Rights::attenuate(parent, Rights::READ | Rights::EXEC);
        assert_eq!(child, Rights::READ);
        assert!(child.is_subset_of(parent));
        assert!(!Rights::ALL.is_subset_of(parent));
        assert_eq!(Rights::ALL.bits(), 0x1ff);
    }

    #[test]
    fn handle_info_layout() {
        let handle = Handle::new(3, 7);
        let info = HandleInfo::new(handle, ObjectKind::Channel, Rights::READ | Rights::WRITE);
        assert_eq!(core::mem::size_of::<HandleInfo>(), 24);
        assert_eq!(core::mem::offset_of!(HandleInfo, handle), 0);
        assert_eq!(core::mem::offset_of!(HandleInfo, kind), 8);
        assert_eq!(core::mem::offset_of!(HandleInfo, reserved), 10);
        assert_eq!(core::mem::offset_of!(HandleInfo, rights), 16);
        assert_eq!(info.kind, ObjectKind::Channel as u16);
        assert_eq!(info.reserved, 0);
        assert_eq!(info.rights, Rights::READ | Rights::WRITE);
    }

    #[test]
    fn object_kinds_are_unique() {
        let kinds = [
            ObjectKind::Task,
            ObjectKind::Thread,
            ObjectKind::VmObject,
            ObjectKind::Mapping,
            ObjectKind::File,
            ObjectKind::Directory,
            ObjectKind::Socket,
            ObjectKind::Channel,
            ObjectKind::EventQueue,
            ObjectKind::Timer,
            ObjectKind::Device,
            ObjectKind::Namespace,
            ObjectKind::Mount,
            ObjectKind::Endpoint,
        ];
        for (index, kind) in kinds.iter().enumerate() {
            assert_eq!(*kind as usize, index + 1);
        }
    }
}
