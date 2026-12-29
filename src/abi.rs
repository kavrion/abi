//! ABI personality identifiers and capability masks.
//!
//! Multiple ABI personalities can coexist in one running system. Each task
//! carries an [`AbiId`] that selects which syscall dispatcher handles its
//! entries; personalities translate their contract into the neutral core and
//! never share global state with each other.

/// Identifier of an ABI personality.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct AbiId(pub u16);

impl AbiId {
    /// Unset personality; only valid before a task is initialized.
    pub const UNKNOWN: Self = Self(0);
    /// Kavrion Native ABI 1 (default).
    pub const NATIVE: Self = Self(1);
    /// Optional Linux userspace compatibility personality.
    pub const LINUX: Self = Self(2);

    pub const fn new(id: u16) -> Self {
        Self(id)
    }

    pub const fn get(self) -> u16 {
        self.0
    }

    pub const fn is_known(self) -> bool {
        matches!(self.0, 1 | 2)
    }
}

/// Capability bits declared by an ABI personality descriptor.
pub const ABI_CAP_NONE: u64 = 0;
/// The personality routes calls through the KNA-1 dispatcher.
pub const ABI_CAP_NATIVE: u64 = 1 << 0;
/// The personality exposes a Linux-compatible syscall table.
pub const ABI_CAP_LINUX_COMPAT: u64 = 1 << 1;
/// The personality supports handle transfer over IPC channels.
pub const ABI_CAP_HANDLE_TRANSFER: u64 = 1 << 2;
/// The personality can run alongside another personality in the same system.
pub const ABI_CAP_COEXISTENT: u64 = 1 << 3;

/// All capability bits known by this contract version.
pub const ABI_CAPABILITIES: u64 =
    ABI_CAP_NATIVE | ABI_CAP_LINUX_COMPAT | ABI_CAP_HANDLE_TRANSFER | ABI_CAP_COEXISTENT;

/// Static description of an ABI personality.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbiDescriptor {
    /// Personality identifier.
    pub id: AbiId,
    /// Contract major version.
    pub abi_major: u16,
    /// Contract minor version.
    pub abi_minor: u16,
    /// Personality-specific version major.
    pub runtime_major: u16,
    pub runtime_minor: u16,
    /// Declared capabilities (see `ABI_CAP_*`).
    pub capabilities: u64,
    /// Human-readable personality name.
    pub name: &'static str,
}

impl AbiDescriptor {
    /// Native KNA-1 personality descriptor.
    pub const NATIVE: Self = Self {
        id: AbiId::NATIVE,
        abi_major: crate::syscall::KNA_VERSION_MAJOR,
        abi_minor: crate::syscall::KNA_VERSION_MINOR,
        runtime_major: 1,
        runtime_minor: 0,
        capabilities: ABI_CAP_NATIVE | ABI_CAP_HANDLE_TRANSFER | ABI_CAP_COEXISTENT,
        name: "kna-1",
    };

    /// Whether the descriptor declares `capability`.
    pub const fn has_capability(self, capability: u64) -> bool {
        (self.capabilities & capability) == capability
    }
}

/// Contract implemented by every kernel-side ABI personality adapter.
///
/// The core dispatcher reads the task's [`AbiId`], selects the matching
/// adapter and forwards the raw syscall registers. Adapters translate their
/// native contract into neutral core requests; they never call another
/// personality directly.
pub trait AbiPersonality: Send + Sync {
    /// Static descriptor (version and capabilities).
    fn descriptor(&self) -> AbiDescriptor;

    /// Whether this adapter handles calls for `id`.
    fn matches(&self, id: AbiId) -> bool {
        self.descriptor().id == id
    }

    /// Dispatch one raw syscall request and return the raw result.
    fn dispatch(&self, number: u64, args: [u64; 6]) -> i64;

    /// Convert a neutral error into this personality's raw error value.
    fn error_value(&self, error: crate::KvError) -> i64;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_descriptor_is_coexistent() {
        let descriptor = AbiDescriptor::NATIVE;
        assert_eq!(descriptor.id, AbiId::NATIVE);
        assert!(descriptor.has_capability(ABI_CAP_NATIVE));
        assert!(descriptor.has_capability(ABI_CAP_HANDLE_TRANSFER));
        assert!(descriptor.has_capability(ABI_CAP_COEXISTENT));
        assert!(!descriptor.has_capability(ABI_CAP_LINUX_COMPAT));
        assert_eq!(descriptor.abi_major, 1);
        assert_eq!(descriptor.name, "kna-1");
    }

    #[test]
    fn personality_ids_are_distinct() {
        assert!(!AbiId::UNKNOWN.is_known());
        assert!(AbiId::NATIVE.is_known());
        assert!(AbiId::LINUX.is_known());
        assert_ne!(AbiId::NATIVE, AbiId::LINUX);
        assert_eq!(AbiId::new(7).get(), 7);
    }
}
